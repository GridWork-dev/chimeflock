//! Queue device actions at fixed simulation steps. Press edges stay in their
//! step until it runs, so a tap shorter than a frame is never lost. Motion
//! deltas accumulate per step. The host supplies the action type and the
//! control state that interprets it.
use glam::Vec2;
use std::collections::VecDeque;

// Bound the work on one redraw separately from the active time we can
// recover. A single blocked draw can take a few frames to catch up.
pub const MAX_FRAME: f64 = 0.1;
pub const MAX_PENDING: f64 = 0.5;

/// Control state that consumes queued actions.
pub trait Controls<A> {
    /// Apply one action at its step, in arrival order. Return `true` for an
    /// action addressed to the host rather than the controls, such as a
    /// camera recentre.
    fn apply(&mut self, action: A) -> bool;
    /// An interruption drops every queued action. Let held controls relax
    /// here, but never start a queued one-shot action.
    fn pause(&mut self, action: A);
}

#[derive(Clone)]
struct Tick<A> {
    motion: Vec2,
    actions: Vec<A>,
}

impl<A> Default for Tick<A> {
    fn default() -> Self {
        Self {
            motion: Vec2::ZERO,
            actions: Vec::new(),
        }
    }
}

/// Actions waiting for their step. `HZ` is the simulation step rate.
#[derive(Clone)]
pub struct Timeline<A, const HZ: u32> {
    ticks: VecDeque<Tick<A>>,
    deferred: f64,
}

impl<A, const HZ: u32> Default for Timeline<A, HZ> {
    fn default() -> Self {
        Self {
            ticks: VecDeque::new(),
            deferred: 0.,
        }
    }
}

impl<A: Copy, const HZ: u32> Timeline<A, HZ> {
    const LAST_SLOT: usize = (MAX_PENDING * HZ as f64) as usize;

    /// Offsets start at the last simulated instant. Inputs arriving during
    /// catch-up must stay behind any remaining ticks from the blocked draw.
    pub fn elapsed(&self, seconds: f64) -> f64 {
        (self.deferred + seconds.max(0.)).min(MAX_PENDING)
    }
    pub fn advance(&mut self, seconds: f64) -> f64 {
        let elapsed = self.elapsed(seconds);
        let step = elapsed.min(MAX_FRAME);
        self.deferred = elapsed - step;
        step
    }
    fn slot(&mut self, step: usize) -> &mut Tick<A> {
        let index = step.min(Self::LAST_SLOT);
        if index >= self.ticks.len() {
            self.ticks.resize_with(index + 1, Tick::default);
        }
        &mut self.ticks[index]
    }
    pub fn pause(&mut self, controls: &mut impl Controls<A>) {
        for tick in &self.ticks {
            for &action in &tick.actions {
                controls.pause(action);
            }
        }
        self.clear();
    }
    pub fn clear(&mut self) {
        self.deferred = 0.;
        for tick in &mut self.ticks {
            tick.actions.clear();
            tick.motion = Vec2::ZERO;
        }
    }
    pub fn push(&mut self, step: usize, action: A) {
        self.slot(step).actions.push(action);
    }
    pub fn motion(&mut self, step: usize, delta: Vec2) {
        self.slot(step).motion += delta;
    }
    pub fn pending_look(&self) -> Vec2 {
        self.ticks.front().map_or(Vec2::ZERO, |tick| tick.motion)
    }
    /// Run the next step's actions. Returns its motion and whether any
    /// action was addressed to the host.
    pub fn apply(&mut self, controls: &mut impl Controls<A>) -> (Vec2, bool) {
        let Some(slot) = self.ticks.front_mut() else {
            return (Vec2::ZERO, false);
        };
        let delta = std::mem::take(&mut slot.motion);
        let mut host = false;
        for action in slot.actions.drain(..) {
            host |= controls.apply(action);
        }
        self.ticks.rotate_left(1);
        (delta, host)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Log {
        applied: Vec<(u8, bool)>,
        paused: Vec<(u8, bool)>,
    }

    impl Controls<(u8, bool)> for Log {
        fn apply(&mut self, action: (u8, bool)) -> bool {
            self.applied.push(action);
            action.0 == 0
        }
        fn pause(&mut self, action: (u8, bool)) {
            self.paused.push(action);
        }
    }

    #[test]
    fn a_tap_inside_one_step_keeps_its_order_and_reaches_that_step_once() {
        let mut timeline = Timeline::<(u8, bool), 120>::default();
        let mut log = Log::default();
        timeline.push(1, (7, true));
        timeline.push(1, (7, false));
        timeline.motion(1, Vec2::X);
        timeline.motion(1, Vec2::Y);
        assert_eq!(timeline.apply(&mut log), (Vec2::ZERO, false));
        assert!(log.applied.is_empty());
        assert_eq!(timeline.apply(&mut log), (Vec2::ONE, false));
        assert_eq!(log.applied, [(7, true), (7, false)]);
        assert_eq!(timeline.apply(&mut log), (Vec2::ZERO, false));
        assert_eq!(log.applied.len(), 2);
    }

    #[test]
    fn late_inputs_share_the_last_slot_and_a_pause_drops_the_queue() {
        let mut timeline = Timeline::<(u8, bool), 120>::default();
        let mut log = Log::default();
        timeline.push(500, (0, true));
        timeline.push(60, (3, true));
        assert_eq!(timeline.ticks.len(), 61);
        timeline.pause(&mut log);
        assert_eq!(log.paused, [(0, true), (3, true)]);
        for _ in 0..61 {
            assert_eq!(timeline.apply(&mut log), (Vec2::ZERO, false));
        }
        assert!(log.applied.is_empty());
        timeline.push(0, (0, true));
        assert_eq!(timeline.apply(&mut log), (Vec2::ZERO, true));
    }

    #[test]
    fn a_blocked_draw_catches_up_in_bounded_frames() {
        let mut timeline = Timeline::<(u8, bool), 120>::default();
        assert_eq!(timeline.advance(0.25), MAX_FRAME);
        assert!((timeline.elapsed(0.) - 0.15).abs() < 1e-12);
        assert_eq!(timeline.advance(9.), MAX_FRAME);
        assert!((timeline.elapsed(0.) - (MAX_PENDING - MAX_FRAME)).abs() < 1e-12);
        timeline.clear();
        assert_eq!(timeline.elapsed(-1.), 0.);
    }
}
