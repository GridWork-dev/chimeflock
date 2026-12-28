//! An ASCII compositor for linear, lit 3D surfaces. The lighting texture's alpha
//! is a flat material index. A separate bloom texture never selects characters.
//! The scene supplies the vocabularies and the host supplies a local typeface.
mod outline;
use bytemuck::{Pod, Zeroable};
pub use outline::raster;
use ttf_parser::Face;
use wgpu::{self as w, util::DeviceExt};

pub const MAX_MATERIALS: usize = 32;

#[derive(Clone, Copy)]
pub struct Alphabet {
    /// Four choices for each step from sparse to dense coverage.
    pub tone: [&'static [u8; 4]; 4],
    /// Vertical, horizontal, descending and ascending edge cuts.
    pub edges: &'static [u8; 4],
    /// Ink coverage, slant, row curvature and fine silhouette retention.
    pub fit: [f32; 4],
    /// Letter height relative to the base page grid.
    pub scale: f32,
    /// Linear RGB exposure and halo multiplier.
    pub light: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Row {
    tone: [u32; 4],
    edge: [u32; 4],
    fit: [f32; 4],
    size: [f32; 4],
    light: [f32; 4],
}
impl Row {
    fn make(a: Alphabet) -> Result<Self, &'static str> {
        if !a
            .tone
            .into_iter()
            .chain([a.edges])
            .flatten()
            .all(|c| (32..=126).contains(c))
        {
            return Err("The print alphabet must contain printable ASCII");
        }
        if !(0.5..=2.5).contains(&a.scale) {
            return Err("Print scale must be between 0.5 and 2.5");
        }
        if !a.light.iter().all(|v| (0.0..=4.).contains(v)) {
            return Err("Invalid print light");
        }
        if !a.fit.iter().all(|v| v.is_finite()) {
            return Err("Non-finite print tuning");
        }
        Ok(Self {
            tone: a.tone.map(|g| u32::from_le_bytes(*g)),
            edge: a.edges.map(u32::from),
            fit: a.fit,
            size: [a.scale, 0., 0., 0.],
            light: a.light,
        })
    }
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Spec {
    rows: [Row; MAX_MATERIALS],
}

const PITCH: usize = 18;
const HEIGHT: usize = 30;
const WIDTH: usize = PITCH * 16;
const LINES: usize = HEIGHT * 6;
fn atlas(font: &Face<'_>) -> Result<Vec<u8>, &'static str> {
    let mut pixels = vec![0u8; WIDTH * LINES];
    let scale = 26. / f32::from(font.units_per_em());
    for code in 32..=126u8 {
        let id = font
            .glyph_index(char::from(code))
            .ok_or("Missing ASCII glyph")?;
        let width = f32::from(font.glyph_hor_advance(id).unwrap_or(0)) * scale;
        let start = usize::from(code - 32);
        let offset = (start / 16 * HEIGHT) * WIDTH + start % 16 * PITCH;
        raster(
            font,
            id,
            [PITCH, HEIGHT],
            [(PITCH as f32 - width) * 0.5, 22.8],
            scale,
            |x, y, a| {
                pixels[offset + y * WIDTH + x] = a;
            },
        );
    }
    Ok(pixels)
}

/// A validated set of material alphabets, reusable across target sizes.
pub struct PrintStyle([Row; MAX_MATERIALS]);
impl PrintStyle {
    pub fn new(alphabet: impl AsRef<[Alphabet]>) -> Result<Self, &'static str> {
        let alphabet = alphabet.as_ref();
        if alphabet.is_empty() || alphabet.len() > MAX_MATERIALS {
            return Err("Expected one to 32 print alphabets");
        }
        let mut rows = [Row::make(alphabet[0])?; MAX_MATERIALS];
        for (row, &a) in rows.iter_mut().zip(alphabet) {
            *row = Row::make(a)?;
        }
        Ok(Self(rows))
    }
}

/// Immutable pipeline and in-memory atlas shared across window resizes.
pub struct Press {
    program: w::RenderPipeline,
    blocks: w::TextureView,
    sampler: w::Sampler,
    rows: [Row; MAX_MATERIALS],
}
/// Resource bindings for one specific render size.
pub struct Page {
    bindings: w::BindGroup,
}
impl Press {
    pub fn new(
        device: &w::Device,
        queue: &w::Queue,
        format: w::TextureFormat,
        font: &Face<'_>,
        alphabet: impl AsRef<[Alphabet]>,
    ) -> Result<Self, &'static str> {
        let rows = PrintStyle::new(alphabet)?.0;
        let pixels = atlas(font)?;
        let tex = device.create_texture(&w::TextureDescriptor {
            label: Some("ASCII punches"),
            size: w::Extent3d {
                width: WIDTH as u32,
                height: LINES as u32,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: w::TextureDimension::D2,
            format: w::TextureFormat::R8Unorm,
            usage: w::TextureUsages::COPY_DST | w::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        queue.write_texture(
            tex.as_image_copy(),
            &pixels,
            w::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(WIDTH as u32),
                rows_per_image: None,
            },
            tex.size(),
        );
        let shader = device.create_shader_module(w::ShaderModuleDescriptor {
            label: Some("Material ASCII compositor"),
            source: w::ShaderSource::Wgsl(
                [crate::scatter::WGSL, include_str!("compose.wgsl")]
                    .concat()
                    .into(),
            ),
        });
        let program = device.create_render_pipeline(&w::RenderPipelineDescriptor {
            label: Some("Character fit and ink"),
            layout: None,
            vertex: w::VertexState {
                module: &shader,
                entry_point: Some("page"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(w::FragmentState {
                module: &shader,
                entry_point: Some("print"),
                compilation_options: Default::default(),
                targets: &[Some(w::ColorTargetState {
                    format,
                    blend: None,
                    write_mask: w::ColorWrites::ALL,
                })],
            }),
            primitive: Default::default(),
            multisample: Default::default(),
            depth_stencil: None,
            cache: None,
            multiview_mask: None,
        });
        let sampler = device.create_sampler(&w::SamplerDescriptor {
            mag_filter: w::FilterMode::Linear,
            min_filter: w::FilterMode::Linear,
            ..Default::default()
        });
        Ok(Self {
            program,
            blocks: tex.create_view(&Default::default()),
            sampler,
            rows,
        })
    }
    /// Reuse the same glyphs for type attached to geometry. Six rows of
    /// sixteen cells, in printable ASCII order beginning with space.
    pub fn atlas(&self) -> &w::TextureView {
        &self.blocks
    }

    pub fn bind(&self, device: &w::Device, lit: &w::TextureView, bloom: &w::TextureView) -> Page {
        self.bind_rows(device, lit, bloom, self.rows)
    }
    pub fn variant(
        &self,
        device: &w::Device,
        lit: &w::TextureView,
        bloom: &w::TextureView,
        variant: &PrintStyle,
    ) -> Page {
        self.bind_rows(device, lit, bloom, variant.0)
    }
    fn bind_rows(
        &self,
        device: &w::Device,
        lit: &w::TextureView,
        bloom: &w::TextureView,
        rows: [Row; MAX_MATERIALS],
    ) -> Page {
        let parameters = device.create_buffer_init(&w::util::BufferInitDescriptor {
            label: Some("Material alphabets"),
            contents: bytemuck::bytes_of(&Spec { rows }),
            usage: w::BufferUsages::UNIFORM,
        });
        let bindings = device.create_bind_group(&w::BindGroupDescriptor {
            label: Some("Print sheet"),
            layout: &self.program.get_bind_group_layout(0),
            entries: &[
                w::BindGroupEntry {
                    binding: 0,
                    resource: w::BindingResource::TextureView(lit),
                },
                w::BindGroupEntry {
                    binding: 1,
                    resource: w::BindingResource::Sampler(&self.sampler),
                },
                w::BindGroupEntry {
                    binding: 2,
                    resource: w::BindingResource::TextureView(bloom),
                },
                w::BindGroupEntry {
                    binding: 3,
                    resource: w::BindingResource::TextureView(&self.blocks),
                },
                w::BindGroupEntry {
                    binding: 4,
                    resource: parameters.as_entire_binding(),
                },
            ],
        });
        Page { bindings }
    }
    pub fn draw(&self, pass: &mut w::RenderPass<'_>, page: &Page, viewport: [u32; 2]) {
        pass.set_pipeline(&self.program);
        pass.set_bind_group(0, &page.bindings, &[]);
        // A single procedural triangle has no instance streams. Carry the
        // two pixel dimensions in first_instance, avoiding per-tile uploads.
        let [width, height] = viewport.map(|n| n.clamp(1, 65534));
        let size = width | (height << 16);
        pass.draw(0..3, size..size + 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const BASE: Alphabet = Alphabet {
        tone: [b" .-:"; 4],
        edges: b"|-/\\",
        fit: [1., 0., 0., 0.],
        scale: 1.,
        light: [1.; 4],
    };
    #[test]
    fn missing_or_unprintable_marks_and_bad_tuning_are_rejected() {
        assert!(Row::make(BASE).is_ok());
        for scale in [0., f32::NAN, 3.] {
            assert!(Row::make(Alphabet { scale, ..BASE }).is_err());
        }
        assert!(
            Row::make(Alphabet {
                edges: b"\0/--",
                ..BASE
            })
            .is_err()
        );
        assert!(
            Row::make(Alphabet {
                tone: [b"\x7f??*"; 4],
                ..BASE
            })
            .is_err()
        );
        assert!(
            Row::make(Alphabet {
                fit: [f32::NAN; 4],
                ..BASE
            })
            .is_err()
        );
    }
    #[test]
    fn a_ninth_alphabet_is_distinct_and_tables_are_bounded() {
        let mut letters = [BASE; 9];
        letters[8].scale = 1.7;
        let style = PrintStyle::new(letters).ok();
        assert_eq!(
            style.map(|s| [s.0[8].size[0], s.0[9].size[0]]),
            Some([1.7, 1.])
        );
        assert!(PrintStyle::new([]).is_err());
        assert!(PrintStyle::new([BASE; MAX_MATERIALS + 1]).is_err());
        letters[8].scale = f32::NAN;
        assert!(PrintStyle::new(letters).is_err());
    }
    #[test]
    fn packed_rows_match_shader_byte_order_and_layout() {
        assert_eq!(size_of::<Spec>(), MAX_MATERIALS * 80);
        let row = Row::make(BASE).ok();
        assert_eq!(row.map(|r| r.tone[0]), Some(0x3a2d2e20));
    }
}
