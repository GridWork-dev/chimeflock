//! Optional per-pass GPU timestamps for frame profiles. The host numbers
//! its passes from 0 to `N - 1` and asks for query writes as it begins
//! each one. An idle timer writes no queries and changes no draw.
//!
//! Metal samples a render pass at the start of its vertex stage and the end
//! of its fragment stage. On a tile GPU the next pass starts its vertex work
//! early and its fragments wait for the previous pass, so raw spans overlap.
//! Each pass is charged only for the time its span extends past the end of
//! every earlier pass. The charges add up to the frame span less idle gaps.
use crate::gpu::{Metal, Result};
use std::{cell::Cell, sync::mpsc};
use wgpu as w;

/// Milliseconds per pass for one frame. `None` means the pass did not run.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Times<const N: usize> {
    /// Time beyond the end of every earlier pass.
    pub passes: [Option<f64>; N],
    /// First pass start to last pass end.
    pub total: Option<f64>,
}
impl<const N: usize> Default for Times<N> {
    fn default() -> Self {
        Self {
            passes: [None; N],
            total: None,
        }
    }
}

struct Queries<const N: usize> {
    set: w::QuerySet,
    resolve: w::Buffer,
    readback: w::Buffer,
    nanoseconds_per_tick: f64,
    used: [Cell<bool>; N],
}
impl<const N: usize> Queries<N> {
    const COUNT: u32 = 2 * N as u32;
    const BYTES: u64 = Self::COUNT as u64 * w::QUERY_SIZE as u64;

    fn new(gpu: &Metal) -> Result<Self> {
        if !gpu.device.features().contains(w::Features::TIMESTAMP_QUERY) {
            return Err("This Metal device was opened without timestamp queries".into());
        }
        let d = &gpu.device;
        let buffer = |label, usage| {
            d.create_buffer(&w::BufferDescriptor {
                label: Some(label),
                size: Self::BYTES,
                usage,
                mapped_at_creation: false,
            })
        };
        Ok(Self {
            set: d.create_query_set(&w::QuerySetDescriptor {
                label: Some("Pass timestamps"),
                ty: w::QueryType::Timestamp,
                count: Self::COUNT,
            }),
            resolve: buffer(
                "Resolved timestamps",
                w::BufferUsages::QUERY_RESOLVE | w::BufferUsages::COPY_SRC,
            ),
            readback: buffer(
                "Timestamp readback",
                w::BufferUsages::MAP_READ | w::BufferUsages::COPY_DST,
            ),
            nanoseconds_per_tick: f64::from(gpu.queue.get_timestamp_period()),
            used: std::array::from_fn(|_| Cell::new(false)),
        })
    }
}

/// Timestamp queries for `N` numbered passes. Off until [`Timer::time`].
pub struct Timer<const N: usize> {
    queries: Option<Queries<N>>,
}
impl<const N: usize> Default for Timer<N> {
    fn default() -> Self {
        Self { queries: None }
    }
}
impl<const N: usize> Timer<N> {
    /// Start or stop timing. Starting needs a device opened with
    /// [`Metal::connect_timed`] on an adapter that offers timestamps.
    pub fn time(&mut self, gpu: &Metal, on: bool) -> Result<()> {
        self.queries = if on { Some(Queries::new(gpu)?) } else { None };
        Ok(())
    }

    /// Query writes for pass `index`, or `None` when timing is off or the
    /// index is out of range.
    pub fn writes(&self, index: usize) -> Option<w::RenderPassTimestampWrites<'_>> {
        let queries = self.queries.as_ref()?;
        queries.used.get(index)?.set(true);
        let first = 2 * index as u32;
        Some(w::RenderPassTimestampWrites {
            query_set: &queries.set,
            beginning_of_pass_write_index: Some(first),
            end_of_pass_write_index: Some(first + 1),
        })
    }

    /// Read the last submitted frame. Blocks until the device finishes it.
    /// A resolve in the frame's own command buffer can run before Metal
    /// stores the last pass's end sample, so resolve after completion.
    pub fn read(&self, gpu: &Metal) -> Result<Option<Times<N>>> {
        let Some(q) = &self.queries else {
            return Ok(None);
        };
        let used = q.used.each_ref().map(|flag| flag.replace(false));
        if !used.contains(&true) {
            return Ok(None);
        }
        gpu.device.poll(w::PollType::wait_indefinitely())?;
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        encoder.resolve_query_set(&q.set, 0..Queries::<N>::COUNT, &q.resolve, 0);
        encoder.copy_buffer_to_buffer(&q.resolve, 0, &q.readback, 0, Queries::<N>::BYTES);
        gpu.queue.submit([encoder.finish()]);
        let (tx, rx) = mpsc::channel();
        let slice = q.readback.slice(..);
        slice.map_async(w::MapMode::Read, move |value| {
            let _ = tx.send(value);
        });
        gpu.device.poll(w::PollType::wait_indefinitely())?;
        rx.recv()??;
        let mut ticks = vec![0u64; 2 * N];
        {
            let bytes = slice.get_mapped_range()?;
            for (tick, raw) in ticks.iter_mut().zip(bytes.chunks_exact(8)) {
                *tick = u64::from_le_bytes(raw.try_into()?);
            }
        }
        q.readback.unmap();
        Ok(Some(spans(&ticks, &used, q.nanoseconds_per_tick)))
    }
}

fn spans<const N: usize>(ticks: &[u64], used: &[bool; N], nanoseconds_per_tick: f64) -> Times<N> {
    let mut times = Times::default();
    let mut bounds: Option<(u64, u64)> = None;
    let ms = |ticks: u64| ticks as f64 * nanoseconds_per_tick / 1e6;
    for (pass, (slot, &ran)) in times.passes.iter_mut().zip(used).enumerate() {
        let i = 2 * pass;
        let (Some(&start), Some(&end)) = (ticks.get(i), ticks.get(i + 1)) else {
            continue;
        };
        // Zero, all ones (Metal's counter error value) and reversed pairs
        // mean the pass was not sampled.
        if !ran || start == 0 || end == u64::MAX || end < start {
            continue;
        }
        let from = bounds.map_or(start, |(_, last)| start.max(last));
        *slot = Some(ms(end.saturating_sub(from)));
        bounds = Some(bounds.map_or((start, end), |(a, b)| (a.min(start), b.max(end))));
    }
    times.total = bounds.map(|(a, b)| ms(b - a));
    times
}

#[cfg(test)]
mod tests {
    use super::*;

    const PASSES: usize = 7;

    #[test]
    fn spans_skip_passes_that_did_not_run_and_measure_the_whole_frame() {
        let mut ticks = [0u64; 2 * PASSES];
        let mut at = 1_000;
        for pass in 0..PASSES {
            ticks[2 * pass] = at;
            ticks[2 * pass + 1] = at + 500_000;
            at += 400_000;
        }
        // Stale values from an earlier frame must not count for an unused pass.
        let mut used = [true; PASSES];
        used[1] = false;
        let times = spans(&ticks, &used, 1.);
        assert_eq!(times.passes[1], None);
        // Without pass 1 the GPU idles 0.3 ms between passes 0 and 2.
        // Every later pass overlaps its predecessor by 0.1 ms.
        assert_eq!(times.passes[0], Some(0.5));
        assert_eq!(times.passes[2], Some(0.5));
        assert_eq!(times.passes[3], Some(0.4));
        assert_eq!(times.passes[6], Some(0.4));
        assert_eq!(times.total, Some(2.9));
        let charged: f64 = times.passes.iter().flatten().sum();
        assert!((charged - 2.6).abs() < 1e-9, "{charged}");
        let doubled = spans(&ticks, &used, 2.);
        assert_eq!(doubled.total, Some(5.8));
    }

    #[test]
    fn spans_reject_unsampled_or_reversed_counters() {
        let mut ticks = [0u64; 2 * PASSES];
        ticks[0] = 10;
        ticks[1] = u64::MAX;
        ticks[4] = 50;
        ticks[5] = 40;
        let mut used = [false; PASSES];
        used[0] = true;
        used[2] = true;
        assert_eq!(spans(&ticks, &used, 1.), Times::default());
    }

    #[test]
    fn an_idle_timer_writes_no_queries() {
        let timer = Timer::<PASSES>::default();
        assert!(timer.writes(0).is_none());
        assert!(timer.writes(PASSES).is_none());
    }
}
