//! The default output device through cpal. Nothing here runs in tests:
//! hosts render the same [`Render`] implementation into offline buffers.
use super::{Consumer, Transport};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::Arc;
use std::time::Duration;

pub use cpal::{FromSample, Sample, SizedSample};

/// Fill one device buffer of interleaved frames from the shared transport.
/// The callback owns the transport's consumer and lends it to each call.
pub trait Render<H = ()>: Send + 'static {
    fn render<T: Sample + FromSample<f32>>(
        &mut self,
        transport: &Transport<H>,
        consumer: &mut Consumer,
        output: &mut [T],
        channels: usize,
    );
}

/// A playing output stream. Dropping it stops playback.
pub struct Output {
    _stream: cpal::Stream,
}

/// Interleave stereo frames into any channel count. Mono takes the mean
/// and channels beyond the first two stay at equilibrium. Zero channels
/// hold no frames: the buffer is left at equilibrium and `next` never runs.
pub fn interleave<T: Sample + FromSample<f32>>(
    output: &mut [T],
    channels: usize,
    mut next: impl FnMut() -> [f32; 2],
) {
    if channels == 0 {
        output.fill(T::EQUILIBRIUM);
        return;
    }
    for frame in output.chunks_mut(channels) {
        let [left, right] = next();
        match frame {
            [mono] => *mono = T::from_sample((left + right) * 0.5),
            [a, b, extra @ ..] => {
                *a = T::from_sample(left);
                *b = T::from_sample(right);
                extra.fill(T::EQUILIBRIUM);
            }
            [] => {}
        }
    }
}

/// Open the default output at its default format and give the callback
/// the transport's consumer. `make` receives the sample rate. A device
/// error marks the transport as failed.
pub fn start<H, R>(
    transport: &Arc<Transport<H>>,
    consumer: Consumer,
    make: impl FnOnce(u32) -> R,
) -> Option<Output>
where
    H: Send + Sync + 'static,
    R: Render<H>,
{
    use cpal::SampleFormat as Format;

    let device = cpal::default_host().default_output_device()?;
    let supported = device.default_output_config().ok()?;
    let config = supported.config();
    if config.channels == 0 || config.sample_rate == 0 {
        return None;
    }

    let renderer = make(config.sample_rate);
    let stream = match supported.sample_format() {
        Format::F32 => build::<f32, H, R>(&device, config, transport, consumer, renderer),
        Format::F64 => build::<f64, H, R>(&device, config, transport, consumer, renderer),
        Format::I8 => build::<i8, H, R>(&device, config, transport, consumer, renderer),
        Format::I16 => build::<i16, H, R>(&device, config, transport, consumer, renderer),
        Format::I24 => build::<cpal::I24, H, R>(&device, config, transport, consumer, renderer),
        Format::I32 => build::<i32, H, R>(&device, config, transport, consumer, renderer),
        Format::I64 => build::<i64, H, R>(&device, config, transport, consumer, renderer),
        Format::U8 => build::<u8, H, R>(&device, config, transport, consumer, renderer),
        Format::U16 => build::<u16, H, R>(&device, config, transport, consumer, renderer),
        Format::U24 => build::<cpal::U24, H, R>(&device, config, transport, consumer, renderer),
        Format::U32 => build::<u32, H, R>(&device, config, transport, consumer, renderer),
        Format::U64 => build::<u64, H, R>(&device, config, transport, consumer, renderer),
        _ => None,
    }?;
    stream.play().ok()?;
    Some(Output { _stream: stream })
}

fn build<T, H, R>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    transport: &Arc<Transport<H>>,
    mut consumer: Consumer,
    mut renderer: R,
) -> Option<cpal::Stream>
where
    T: SizedSample + FromSample<f32>,
    H: Send + Sync + 'static,
    R: Render<H>,
{
    let channels = usize::from(config.channels);
    let shared = Arc::clone(transport);
    let status = Arc::clone(transport);
    device
        .build_output_stream(
            config,
            move |output: &mut [T], _| renderer.render(&shared, &mut consumer, output, channels),
            move |_| status.fail(),
            Some(Duration::from_secs(1)),
        )
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_fill_mono_stereo_and_extra_channels_in_device_formats() {
        let mut values = [[0.5, -0.25], [1., 1.]].into_iter();
        let mut mono = [0f32; 2];
        interleave(&mut mono, 1, || values.next().unwrap_or_default());
        assert_eq!(mono, [0.125, 1.]);
        let mut quad = [7u16; 4];
        interleave(&mut quad, 4, || [0., 0.]);
        assert_eq!(quad, [32768; 4]);
        let mut stereo = [0f32; 6];
        interleave(&mut stereo, 3, || [0.5, -0.5]);
        assert_eq!(stereo, [0.5, -0.5, 0., 0.5, -0.5, 0.]);
        let mut none = [7i16; 3];
        let mut calls = 0;
        interleave(&mut none, 0, || {
            calls += 1;
            [1., 1.]
        });
        assert_eq!((none, calls), ([0; 3], 0));
    }
}
