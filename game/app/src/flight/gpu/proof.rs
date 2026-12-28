//! Print material swatches, narrow lamps and the moving sky through the real compositor.
use super::{Geometry, Mesh, Metal, Renderer, Result, Scene, View, begin, texture, w};
use crate::flight::ink::Material;
use bytemuck::Zeroable;
use glam::{Mat4, vec3};

fn swatch(gpu: &Metal, width: u32, height: u32, pixels: &[[u8; 4]]) -> w::TextureView {
    let image = texture(
        &gpu.device,
        "Print proof",
        width,
        height,
        w::TextureFormat::Rgba8Unorm,
        w::TextureUsages::COPY_DST | w::TextureUsages::TEXTURE_BINDING,
    );
    gpu.queue.write_texture(
        image.as_image_copy(),
        bytemuck::cast_slice(pixels),
        w::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(width * 4),
            rows_per_image: None,
        },
        image.size(),
    );
    image.create_view(&Default::default())
}

impl Renderer {
    /// A reference print with every surface going through the coverage shader.
    pub(in crate::flight) fn coverage_reference(
        &mut self,
        gpu: &Metal,
        output: &w::TextureView,
        frame: super::Frame<'_>,
    ) {
        let opaque = std::mem::replace(&mut self.city.opaque, false);
        self.frame(gpu, output, frame);
        self.city.opaque = opaque;
    }

    pub(in crate::flight) fn check_print(
        &self,
        gpu: &Metal,
        output: &w::TextureView,
        read: impl Fn() -> Result<Vec<u8>>,
    ) -> Result<()> {
        let (w, h) = (self.targets.width, self.targets.height);
        let print = |art: &w::TextureView, halo: &w::TextureView| -> Result<Vec<u8>> {
            let press = &self.programs.finish;
            let page = press.bind(&gpu.device, art, halo);
            let mut encoder = gpu.device.create_command_encoder(&Default::default());
            press.draw(
                &mut begin(&mut encoder, "Print proof", Some(output), None),
                &page,
                [w, h],
            );
            gpu.queue.submit([encoder.finish()]);
            let rgba = read()?;
            if rgba.len() != (w * h * 4) as usize {
                return Err("Print proof needs a 1:1 target".into());
            }
            Ok(rgba)
        };
        // Three blue pixels between six red ones, narrower than a letter and
        // out of step with its pitch. Alpha zero and one are exact plate IDs.
        let render = |tone, green| -> Result<Vec<u8>> {
            let row: Vec<_> = (0..w)
                .map(|x| {
                    if x < w / 3 {
                        [tone, tone, tone, 0]
                    } else if x % 9 < 3 {
                        [3, 8, 213, 255]
                    } else {
                        [214, 8, 3, 0]
                    }
                })
                .collect();
            let art = swatch(gpu, w, h, &row.repeat(h as usize));
            let halo = swatch(gpu, 1, 1, &[[0, green, 0, 0]]);
            print(&art, &halo)
        };
        let ink = render(47, 0)?;
        let lifted = render(48, 0)?;
        let glow = render(47, 212)?;
        let (mut stain, mut low, mut high, mut wash) = (0, 255, 0, 255);
        let mut jump = 0;
        for y in h * 2 / 5..h * 3 / 5 {
            // A one-code lift of the grey patch must retain the cut.
            for x in w / 10..w / 4 {
                let i = ((y * w + x) * 4) as usize;
                jump = jump.max(ink[i].abs_diff(lifted[i]));
            }
            // Keep vignette variation small in the red/blue measurement.
            for x in w * 2 / 5..w * 3 / 5 {
                let i = ((y * w + x) * 4) as usize;
                let red = x % 9 >= 3;
                stain = stain.max(ink[i + if red { 2 } else { 0 }]);
                if red {
                    low = low.min(ink[i]);
                    high = high.max(ink[i]);
                }
                wash = wash.min(glow[i + 1].saturating_sub(ink[i + 1]));
            }
        }
        let reading = format!(
            "Cross-channel {stain}, red range {low}–{high}, green wash +{wash}, largest tone step {jump}."
        );
        if stain > 65 || high.saturating_sub(low) < 30 || wash < 36 || jump > 15 {
            return Err(format!("Printed material check failed. {reading}").into());
        }
        eprintln!("PASS Printed plates. {reading}");
        self.check_optics(gpu, print)?;
        self.check_light(gpu, print)
    }

    fn check_light(
        &self,
        gpu: &Metal,
        print: impl Fn(&w::TextureView, &w::TextureView) -> Result<Vec<u8>>,
    ) -> Result<()> {
        let black = swatch(gpu, 1, 1, &[[0; 4]]);
        let (w, h) = (self.targets.width, self.targets.height);
        let layer = &self.targets.lit;
        let expose = |scene: &Scene, card: Option<&Geometry>| {
            gpu.queue
                .write_buffer(&layer.scene, 0, bytemuck::bytes_of(scene));
            let mut encoder = gpu.device.create_command_encoder(&Default::default());
            {
                let mut pass = begin(
                    &mut encoder,
                    "Light proof",
                    Some(&layer.color),
                    Some((&layer.depth, w::StoreOp::Discard)),
                );
                if let Some(card) = card {
                    pass.set_pipeline(&self.programs.world);
                    pass.set_bind_group(0, &layer.world, &[]);
                    card.draw(&mut pass);
                } else {
                    pass.set_pipeline(&self.programs.sky);
                    pass.set_bind_group(0, &layer.sky, &[]);
                    pass.draw(0..3, 0..1);
                }
            }
            gpu.queue.submit([encoder.finish()]);
            print(&layer.color, &black)
        };
        // A lateral camera move has no parallax at infinity. Aim at the
        // moon with an exactly representable heading to isolate drift.
        let sky = |x| {
            let eye = vec3(x, 16., 3.);
            let v = View {
                eye,
                aim: eye + vec3(9.25, 8.75, -29.5),
                fov: 55f32.to_radians(),
                aspect: w as f32 / h as f32,
            };
            expose(
                &Scene {
                    view: v.matrix().to_cols_array(),
                    eye_time: eye.extend(0.).to_array(),
                    ..Scene::zeroed()
                },
                None,
            )
        };
        let first = sky(0.)?;
        let center = ((h / 2 * w + w / 2) * 4) as usize;
        let drift = first
            .iter()
            .zip(sky(23.)?)
            .map(|(a, b)| a.abs_diff(b))
            .max()
            .unwrap_or(0);
        if first[center + 1] < 175 || drift > 1 {
            return Err(
                format!("Moon missed the lens or shifted during a strafe. Drift {drift}.").into(),
            );
        }

        // Cut two swatches from the same mid-tone. Only the metal should
        // catch the full bell flash. Keep the neighbouring wing dark.
        let mut card = Mesh::default();
        for (material, side) in [(Material::Feather, -1.), (Material::Bronze, 1.)] {
            card.material = material;
            card.quad(
                vec3(0., -1., 0.5),
                vec3(side, -1., 0.5),
                vec3(side, 1., 0.5),
                vec3(0., 1., 0.5),
                0x685d47,
                0.,
            );
        }
        let mesh = Geometry::new(&gpu.device, &card);
        let mut scene = Scene {
            view: Mat4::IDENTITY.to_cols_array(),
            light: Mat4::from_translation(vec3(3., 0., 0.)).to_cols_array(),
            lamps: cf_gameplay::flight::layout::SQUARE.lighting.into(),
            surfaces: super::super::ink::SURFACES,
            studio: crate::flight::study::Tuning::default().light(),
            actor: [0., -10., 0., 0.],
            eye_time: [0., 0., 2.5, 0.],
            plane: [w as f32, h as f32, 0., 0.],
            ..Scene::zeroed()
        };
        scene.accent.source = [0., 0., 1.5, 0.];
        scene.accent.tint = [1., 0.48, 0.105, 1.12];
        let image = expose(&scene, Some(&mesh))?;
        let mean_red = |x| {
            let half = (w.min(h) / 45).max(1);
            let strip = h / 2 - half..h / 2 + half;
            let pixels =
                strip.flat_map(|y| (x - half..x + half).map(move |u| (y * w + u) as usize));
            pixels.map(|i| u32::from(image[i * 4])).sum::<u32>() / (4 * half * half)
        };
        let feather = mean_red(w / 2 - w / 32);
        let bronze = mean_red(w / 2 + w / 32);
        let reading = format!("Feather red {feather}, bronze red {bronze}.");
        if bronze < 200 || bronze < feather + 34 {
            return Err(format!("Bell light flattened the two materials. {reading}").into());
        }
        eprintln!("PASS Printed gloss. {reading} Sky drift {drift}.");
        Ok(())
    }

    fn check_optics(
        &self,
        gpu: &Metal,
        print: impl Fn(&w::TextureView, &w::TextureView) -> Result<Vec<u8>>,
    ) -> Result<()> {
        let (w, h) = (self.targets.width, self.targets.height);
        // At 4K the lighting buffer is about 7/12 the drawable size on each
        // axis. On a flat plate the strokes should coincide within one code.
        let flat = |x, y| swatch(gpu, x, y, &vec![[24, 24, 24, 0]; (x * y) as usize]);
        let art = flat(w, h);
        let black = swatch(gpu, 1, 1, &[[0; 4]]);
        let full = print(&art, &black)?;
        let pitch = (h as f32 / 82.).round_ties_even().max(6.) as usize;
        if !lines_repeat(&full, w, pitch) {
            return Err(
                format!("Printed rows lost their {pitch} pixel spacing at {w}×{h}.").into(),
            );
        }
        let scaled = print(&flat(w * 7 / 12, h * 7 / 12), &black)?;
        let drift = full
            .iter()
            .zip(scaled)
            .map(|(a, b)| a.abs_diff(b))
            .max()
            .unwrap_or(0);

        // The cross is one bloom texel wide. A one-pixel filament steps
        // through all four positions in a block alongside it.
        // Composite over the same flat sheet to isolate the halo.
        let lamps: Vec<_> = (0..w * h)
            .map(|i| {
                let (x, y) = (i % w, i / w);
                if x / 4 == w / 8 || y / 4 == h / 8 || x == w * 3 / 4 + y / 16 % 4 {
                    [0, 255, 0, 0]
                } else {
                    [0; 4]
                }
            })
            .collect();
        let source = swatch(gpu, w, h, &lamps);
        // The same glow program and kernel size as the frame, fed the lamps.
        let bloom = &self.programs.bloom;
        let glow = bloom.bind(&gpu.device, &source, [w, h]);
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        bloom.draw(&mut encoder, &glow, |_| None);
        gpu.queue.submit([encoder.finish()]);
        let lit = print(&art, glow.view())?;
        let green = |x, y| {
            let i = ((y * w + x) * 4 + 1) as usize;
            u32::from(lit[i].saturating_sub(full[i]))
        };
        let x = falloff(w, h, green);
        let y = falloff(h, w, |y, x| green(x, y));
        let (filament, _) = falloff(w, h, |x, y| green(x + w / 4, y));
        let reading = format!(
            "{pitch} px rows, scaled ink drift {drift}, lamp falloff and rebound {x:?} by {y:?}, filament +{filament}."
        );
        if drift > 1 || x.0.min(y.0) < 3 || x.1.max(y.1) > 1 || filament < 2 {
            return Err(format!("Printed optics check failed. {reading}").into());
        }
        eprintln!("PASS Printed optics. {reading}");
        Ok(())
    }
}

// On flat timber each line of type leaves the same band of denser ink.
// The scanline contrast should repeat much more closely one cell apart
// than a pixel to either side. This also catches an oversized minimum.
fn lines_repeat(image: &[u8], width: u32, pitch: usize) -> bool {
    let contrast: Vec<u32> = image
        .chunks_exact(width as usize * 4)
        .map(|row| {
            row.windows(5)
                .step_by(4)
                .map(|p| u32::from(p[0].abs_diff(p[4])))
                .sum()
        })
        .collect();
    let error = |lag| {
        contrast
            .iter()
            .zip(contrast.iter().skip(lag))
            .map(|(a, b)| a.abs_diff(*b))
            .sum::<u32>()
    };
    error(pitch) * 2 < error(pitch - 1).min(error(pitch + 1))
}

// Average a strip clear of the intersection, stepping out one bloom texel at
// a time. A second rise above the running minimum indicates a detached copy.
fn falloff(width: u32, height: u32, gain: impl Fn(u32, u32) -> u32) -> (u32, u32) {
    let mut low = 255;
    let mut peak = 0;
    let mut rebound = 0;
    let steps = ((width / 4).saturating_sub(2) / 4).min(16);
    for step in 0..=steps {
        let x = width / 8 * 4 + 1 + step * 4;
        let strip = height / 8..height / 4;
        let count = strip.len() as u32;
        let mean = (strip.map(|y| gain(x, y)).sum::<u32>() + count / 2) / count;
        peak = peak.max(mean);
        low = low.min(mean);
        rebound = rebound.max(mean - low);
    }
    (peak - low, rebound)
}
