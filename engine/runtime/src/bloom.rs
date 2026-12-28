//! A two-lobe glow at quarter resolution. The host passes a linear HDR
//! view and receives a glow view to composite. Three passes run in order:
//! a bright pass that thresholds and averages each 4 by 4 block of the
//! source, then a horizontal and a vertical Gaussian blur. The blur kernel
//! is fixed until the source changes size.
use crate::gpu::{Program, begin_timed, bindings, pipeline, shader, target};
use wgpu::{self as w, util::DeviceExt};

/// One glow pass, in the order [`Bloom::draw`] encodes them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Bright,
    Horizontal,
    Vertical,
}
impl Step {
    pub const ALL: [Self; 3] = [Self::Bright, Self::Horizontal, Self::Vertical];
}

/// The three glow programs and their filter. Build once per device.
pub struct Bloom {
    format: w::TextureFormat,
    passes: [w::RenderPipeline; 3],
    filter: w::Sampler,
}

/// Glow targets and bindings for one source view and size. Bind again
/// when the source changes.
pub struct Glow {
    targets: [w::TextureView; 2],
    groups: [w::BindGroup; 3],
}
impl Glow {
    /// The finished glow, a quarter of the source size on each axis.
    pub fn view(&self) -> &w::TextureView {
        &self.targets[0]
    }
}

impl Bloom {
    /// `format` is the glow format. It must be renderable and filterable.
    pub fn new(device: &w::Device, format: w::TextureFormat) -> Self {
        let shader = shader(device, "Bloom", include_str!("bloom.wgsl"));
        let passes = ["bright", "horizontal", "vertical"].map(|fragment| {
            pipeline(
                device,
                Program {
                    shader: &shader,
                    vertex: "vs",
                    fragment: Some(fragment),
                    buffers: &[],
                    format,
                    blend: None,
                    depth: None,
                },
            )
        });
        Self {
            format,
            passes,
            filter: device.create_sampler(&w::SamplerDescriptor {
                mag_filter: w::FilterMode::Linear,
                min_filter: w::FilterMode::Linear,
                ..Default::default()
            }),
        }
    }

    /// Glow for `source`, whose size is `[width, height]`. A source under
    /// 4 pixels on an axis still gets one glow texel there.
    pub fn bind(&self, device: &w::Device, source: &w::TextureView, size: [u32; 2]) -> Glow {
        let size = size.map(|s| (s / 4).max(1));
        let targets =
            std::array::from_fn(|_| target(device, "Bloom", size[0], size[1], self.format));
        let [bright, horizontal, vertical] = &self.passes;
        let lens = |pass, image, vertical| {
            let kernel = device.create_buffer_init(&w::util::BufferInitDescriptor {
                label: Some("Bloom kernel"),
                contents: bytemuck::bytes_of(&taps(size, vertical)),
                usage: w::BufferUsages::UNIFORM,
            });
            bindings(
                device,
                pass,
                &[
                    w::BindingResource::TextureView(image),
                    w::BindingResource::Sampler(&self.filter),
                    kernel.as_entire_binding(),
                ],
            )
        };
        let groups = [
            bindings(device, bright, &[w::BindingResource::TextureView(source)]),
            lens(horizontal, &targets[0], false),
            lens(vertical, &targets[1], true),
        ];
        Glow { targets, groups }
    }

    /// Encode the three passes. `timestamps` may return query writes for
    /// each step, for profiling.
    pub fn draw<'t>(
        &self,
        encoder: &mut w::CommandEncoder,
        glow: &Glow,
        mut timestamps: impl FnMut(Step) -> Option<w::RenderPassTimestampWrites<'t>>,
    ) {
        for (i, step) in Step::ALL.into_iter().enumerate() {
            let mut pass = begin_timed(
                encoder,
                "Bloom",
                Some(&glow.targets[i % 2]),
                None,
                timestamps(step),
            );
            pass.set_pipeline(&self.passes[i]);
            pass.set_bind_group(0, &glow.groups[i], &[]);
            pass.draw(0..3, 0..1);
        }
    }
}

/// Each entry fits one uniform slot with a UV offset, normalized weight
/// and padding. bloom.wgsl reads eleven.
type Taps = [[f32; 4]; 11];

fn taps(size: [u32; 2], vertical: bool) -> Taps {
    let axis = usize::from(vertical);
    let (pairs, narrow, wide) = if vertical {
        (7, 2.1, 4.9)
    } else {
        (10, 2.4, 7.8)
    };
    let scale = (size[1] as f32 / 225.).clamp(0.55, 1.25);
    let profile = |x: f32| {
        let falloff = |sigma: f32| (-0.5 * (x / (sigma * scale)).powi(2)).exp();
        falloff(narrow) + 0.36 * falloff(wide)
    };
    let mut taps = Taps::default();
    let mut sum = profile(0.);
    taps[0][2] = sum;
    for (i, tap) in taps[1..=pairs].iter_mut().enumerate() {
        // One bilinear read at the weighted midpoint reconstructs two
        // adjacent samples. Mirror that read on the other side of the core.
        let x = (2 * i + 1) as f32;
        let (a, b) = (profile(x), profile(x + 1.));
        tap[axis] = (x + b / (a + b)) / size[axis] as f32;
        tap[2] = a + b;
        sum += 2. * (a + b);
    }
    for tap in &mut taps {
        tap[2] /= sum;
    }
    taps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bilinear_taps_reproduce_every_texel_of_the_two_lobes() {
        for size in [[1, 1], [241, 135], [400, 225], [480, 270], [590, 332]] {
            for (axis, count, narrow, wide) in [(0, 20, 2.4, 7.8), (1, 14, 2.1, 4.9)] {
                let kernel = taps(size, axis == 1);
                let scale = (f64::from(size[1]) / 225.).clamp(0.55, 1.25);
                let mut sum = kernel[0][2];
                assert_eq!(kernel[0][..2], [0.; 2]);
                for (i, tap) in kernel.iter().enumerate().skip(1) {
                    if i * 2 > count {
                        assert_eq!(tap[2], 0.);
                        continue;
                    }
                    sum += 2. * tap[2];
                    assert_eq!(tap[1 - axis], 0.);
                    let center = f64::from(tap[axis]) * f64::from(size[axis]);
                    for j in [i * 2 - 1, i * 2] {
                        let x = j as f64;
                        let lobe = |s: f64| (-x * x / (2. * (scale * s).powi(2))).exp();
                        let expected = (lobe(narrow) + 0.36 * lobe(wide)) / 1.36;
                        let fraction = 1. - (x - center).abs();
                        let actual = fraction * f64::from(tap[2] / kernel[0][2]);
                        assert!(
                            (expected - actual).abs() < 0.000002,
                            "{size:?} axis {axis} at {j}"
                        );
                    }
                }
                assert!((sum - 1.).abs() < 0.000001);
            }
        }
    }
}
