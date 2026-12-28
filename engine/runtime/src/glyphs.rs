//! Screen-space lettering and panels. Two faces of printable ASCII are
//! rasterized into one small atlas with a solid strip along the bottom.
//! The host lays out text and shapes into a vertex list in its own screen
//! units; [`SHADER`] draws them with coverage filtering for small type and
//! signed-distance rounded panels with an optional border.
use crate::{
    gpu::{Metal, texture},
    print::raster,
};
use bytemuck::{Pod, Zeroable};
use glam::{Vec2, vec2};
use ttf_parser::Face;
use wgpu as w;

/// Atlas cell size in texels. Sixteen cells per row, six rows per face.
pub const CELL: usize = 80;
/// Atlas width in texels.
pub const W: usize = CELL * 16;
// Four transparent rows separate the final serif tiles from solid ink.
// Without them, bilinear filtering underlines words ending in p through z.
/// Atlas height in texels, including the solid strip.
pub const H: usize = CELL * 12 + 8;
/// The em size the faces are rasterized at, in texels.
pub const EM: f32 = 53.;
/// A texel inside the solid strip, for untextured shapes.
pub const SOLID: Vec2 = Vec2::new(1., H as f32 - 2.);
/// Where each glyph's origin sits inside its cell.
const ORIGIN: [f32; 2] = [9., 57.];

/// The lettering shader: vertex `ink`, fragment `letter`. Bind the atlas
/// view and a linear sampler to group 0.
pub const SHADER: &str = include_str!("glyphs.wgsl");

/// One screen-space vertex.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Ink {
    /// Clip-space position.
    pub p: [f32; 2],
    /// Normalized atlas UV, or a panel corner's offset from its centre.
    pub uv: [f32; 2],
    pub rgba: [u8; 4],
    // Zero selects the glyph atlas or solid ink. Rounded panels carry
    // their edge colour and one plus the line width in sixteenths.
    pub edge: [u8; 4],
}
impl Ink {
    pub const LAYOUT: w::VertexBufferLayout<'static> = w::VertexBufferLayout {
        array_stride: size_of::<Self>() as u64,
        step_mode: w::VertexStepMode::Vertex,
        attributes: &w::vertex_attr_array![0=>Float32x2,1=>Float32x2,2=>Unorm8x4,3=>Uint8x4],
    };
}

/// A text shadow drawn under every glyph.
#[derive(Clone, Copy)]
pub struct Shadow {
    pub offset: Vec2,
    pub color: u32,
    pub alpha: f32,
}

/// The rasterized faces and their advances. Plain data: a host may build
/// an empty atlas for layout tests, and [`Atlas::texture`] uploads a blank
/// page when `pixels` is not `W` by `H`.
pub struct Atlas {
    /// Single-channel coverage, `W` by `H`, row-major.
    pub pixels: Vec<u8>,
    /// Advance of each slot in ems. See [`Atlas::slot`].
    pub advances: [f32; 192],
}
impl Atlas {
    /// Rasterize printable ASCII from a sans face and a serif face.
    pub fn new(faces: [&Face<'_>; 2]) -> Self {
        let mut pixels = vec![0u8; W * H];
        let mut advances = [0.; 192];
        for (index, font) in faces.into_iter().enumerate() {
            let scale = EM / f32::from(font.units_per_em());
            for code in 32..=126u8 {
                let Some(id) = font.glyph_index(char::from(code)) else {
                    continue;
                };
                let slot = usize::from(code - 32) + index * 96;
                advances[slot] = f32::from(font.glyph_hor_advance(id).unwrap_or(0)) * scale / EM;
                raster(font, id, [CELL, CELL], ORIGIN, scale, |x, y, alpha| {
                    pixels[(slot / 16 * CELL + y) * W + slot % 16 * CELL + x] = alpha;
                });
            }
        }
        pixels[W * (H - 4)..].fill(255);
        Self { pixels, advances }
    }
    /// The atlas cell of a byte. Bytes outside printable ASCII clamp.
    pub fn slot(byte: u8, serif: bool) -> usize {
        usize::from(byte.clamp(32, 126) - 32) + usize::from(serif) * 96
    }
    /// Advance of a slot in ems.
    pub fn advance(&self, slot: usize) -> f32 {
        self.advances.get(slot).copied().unwrap_or(0.)
    }
    pub fn width(&self, text: &str, em: f32, serif: bool) -> f32 {
        text.bytes()
            .map(|c| self.advance(Self::slot(c, serif)) * em)
            .sum()
    }
    /// Upload the atlas as an `R8Unorm` texture.
    pub fn texture(&self, gpu: &Metal) -> w::TextureView {
        let blank;
        let pixels = if self.pixels.len() == W * H {
            &self.pixels
        } else {
            blank = vec![0; W * H];
            &blank
        };
        let atlas = texture(
            &gpu.device,
            "Letter atlas",
            W as u32,
            H as u32,
            w::TextureFormat::R8Unorm,
            w::TextureUsages::TEXTURE_BINDING | w::TextureUsages::COPY_DST,
        );
        gpu.queue.write_texture(
            atlas.as_image_copy(),
            pixels,
            w::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(W as u32),
                rows_per_image: Some(H as u32),
            },
            atlas.size(),
        );
        atlas.create_view(&Default::default())
    }
}

/// A vertex at `p` on a screen of `size` units, with `uv` in atlas texels
/// and a 0xRRGGBB color.
pub fn ink(size: Vec2, p: Vec2, uv: Vec2, color: u32, alpha: f32) -> Ink {
    let [_, r, g, b] = color.to_be_bytes();
    let clip = p / size * vec2(2., -2.) + vec2(-1., 1.);
    Ink {
        p: clip.to_array(),
        uv: (uv / vec2(W as f32, H as f32)).to_array(),
        rgba: [r, g, b, (alpha.clamp(0., 1.) * 255.) as u8],
        edge: [0; 4],
    }
}

/// An axis-aligned rectangle from `p` spanning `span`, textured from `uv`
/// over a square of `extent` texels. Two triangles.
#[allow(clippy::too_many_arguments)]
pub fn quad(
    out: &mut Vec<Ink>,
    size: Vec2,
    p: Vec2,
    span: Vec2,
    uv: Vec2,
    extent: f32,
    color: u32,
    alpha: f32,
) {
    let x = vec2(span.x, 0.);
    let y = vec2(0., span.y);
    let u = vec2(extent, 0.);
    let v = vec2(0., extent);
    let tl = ink(size, p, uv, color, alpha);
    let tr = ink(size, p + x, uv + u, color, alpha);
    let bl = ink(size, p + y, uv + v, color, alpha);
    let br = ink(size, p + span, uv + u + v, color, alpha);
    out.extend_from_slice(&[tl, tr, bl, tr, br, bl]);
}

/// A solid diamond of radius `r` around `at`.
pub fn diamond(out: &mut Vec<Ink>, size: Vec2, at: Vec2, r: f32, color: u32, alpha: f32) {
    let make = |offset: Vec2| ink(size, at + offset * r, SOLID, color, alpha);
    let [top, right, bottom, left] = [Vec2::NEG_Y, Vec2::X, Vec2::Y, Vec2::NEG_X].map(make);
    out.extend_from_slice(&[top, right, bottom, bottom, left, top]);
}

/// A solid rectangle with one alpha per corner, clockwise from `from`.
pub fn wash(out: &mut Vec<Ink>, size: Vec2, from: Vec2, to: Vec2, color: u32, alpha: [f32; 4]) {
    let pts = [from, vec2(to.x, from.y), to, vec2(from.x, to.y)];
    let v = |j: usize| ink(size, pts[j], SOLID, color, alpha[j]);
    let corners = [v(0), v(1), v(2), v(3)];
    for i in [0, 1, 2, 2, 3, 0] {
        out.push(corners[i]);
    }
}

/// Lay out `text` with its baseline origin at `start` and an em of `em`
/// screen units. Spaces advance without drawing. A shadow goes under each
/// glyph.
#[allow(clippy::too_many_arguments)]
pub fn text(
    out: &mut Vec<Ink>,
    size: Vec2,
    atlas: &Atlas,
    text: &str,
    start: Vec2,
    em: f32,
    color: u32,
    serif: bool,
    shadow: Option<Shadow>,
) {
    let scale = em / EM;
    let mut p = start - Vec2::from(ORIGIN) * scale;
    for byte in text.bytes() {
        let index = Atlas::slot(byte, serif);
        let uv = vec2((index % 16 * CELL) as f32, (index / 16 * CELL) as f32);
        if byte != b' ' {
            let cell = Vec2::splat(CELL as f32 * scale);
            if let Some(s) = shadow {
                quad(
                    out,
                    size,
                    p + s.offset,
                    cell,
                    uv,
                    CELL as f32,
                    s.color,
                    s.alpha,
                );
            }
            quad(out, size, p, cell, uv, CELL as f32, color, 1.);
        }
        p.x += atlas.advance(index) * em;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vertices_map_screen_units_to_clip_space_and_texels_to_uv() {
        let v = ink(vec2(200., 100.), vec2(50., 25.), SOLID, 0x10_20_30, 2.);
        assert_eq!(v.p, [-0.5, 0.5]);
        assert_eq!(v.uv, [1. / W as f32, (H as f32 - 2.) / H as f32]);
        assert_eq!(v.rgba, [0x10, 0x20, 0x30, 255]);
        let mut out = Vec::new();
        diamond(&mut out, Vec2::ONE, Vec2::ZERO, 1., 0, 0.5);
        wash(
            &mut out,
            Vec2::ONE,
            Vec2::ZERO,
            Vec2::ONE,
            0,
            [0., 0.25, 0.5, 1.],
        );
        assert_eq!(out.len(), 12);
        assert_eq!(out[6].rgba[3], 0);
        assert_eq!(out[8].rgba[3], 127);
    }

    #[test]
    fn slots_clamp_to_printable_ascii_in_two_faces() {
        assert_eq!(Atlas::slot(b' ', false), 0);
        assert_eq!(Atlas::slot(b'~', true), 94 + 96);
        assert_eq!(Atlas::slot(0, false), 0);
        assert_eq!(Atlas::slot(200, true), 94 + 96);
        assert_eq!(SOLID.y as usize / CELL, 12);
    }
}
