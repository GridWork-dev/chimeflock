//! Flat-shaded triangle geometry. Distinct normals preserve the planes of the
//! print. The host owns the vertex list. Its [`Style`] chooses the material
//! byte and the sight tag of every face, so the builder names no surface class.
use bytemuck::{Pod, Zeroable};
use glam::{Quat, Vec3, vec3};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    /// Linear RGB, then the material byte from [`Style::material`].
    pub color: [u8; 4],
    pub glow: f32,
    /// Object-local UV, printable ASCII code, then the sight tag. The tag
    /// is independent from the material. See [`Style::sight`].
    pub impression: [u8; 4],
}

#[cfg(target_os = "macos")]
impl Vertex {
    pub const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: size_of::<Self>() as u64,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &wgpu::vertex_attr_array![0=>Float32x3,1=>Float32x3,2=>Unorm8x4,3=>Float32,4=>Unorm8x4],
    };
}

/// The host's surface vocabulary.
pub trait Style {
    /// The current surface class of new faces.
    type Material: Copy + Default;
    /// A per-face tag the host's shaders read. The default tag marks a face
    /// that needs no special treatment, see [`opaque`].
    type Sight: Copy + Default + Into<u8>;
    /// The material byte for a face of the given color.
    fn material(material: Self::Material, rgb: [u8; 3]) -> u8;
    /// The tag of a new face from the current tag and the face's glow.
    fn sight(sight: Self::Sight, glow: f32) -> Self::Sight;
}

/// Appends faces to a host-owned vertex list with the current material and
/// sight tag. Borrow one per drawing call.
pub struct Builder<'a, S: Style> {
    pub vertices: &'a mut Vec<Vertex>,
    pub material: S::Material,
    pub sight: S::Sight,
}

/// True when every face carries the default sight tag.
pub fn opaque<S: Style>(vertices: &[Vertex]) -> bool {
    let plain: u8 = S::Sight::default().into();
    vertices.iter().all(|v| v.impression[3] == plain)
}

impl<S: Style> Builder<'_, S> {
    pub fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, color: u32, glow: f32) {
        let normal = (b - a).cross(c - a).normalize_or_zero();
        if normal == Vec3::ZERO {
            return;
        }
        let [_, r, g, b8] = color.to_be_bytes();
        let material = S::material(self.material, [r, g, b8]);
        let tag: u8 = S::sight(self.sight, glow).into();
        let attrs = Vertex {
            position: a.to_array(),
            normal: normal.to_array(),
            color: [r, g, b8, material],
            glow,
            impression: [0, 0, 0, tag],
        };
        self.vertices.extend_from_slice(&[
            attrs,
            Vertex {
                position: b.to_array(),
                ..attrs
            },
            Vertex {
                position: c.to_array(),
                ..attrs
            },
        ]);
    }
    pub fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, color: u32, glow: f32) {
        self.tri(a, b, c, color, glow);
        self.tri(a, c, d, color, glow);
    }
    /// One atlas cell can cross a fold. Keep the ridge at exactly the same
    /// horizontal coordinate on both halves even when the cloth bends.
    pub fn letter(&mut self, corners: [Vec3; 4], color: u32, glow: f32, code: u8, span: [u8; 2]) {
        let start = self.vertices.len();
        let [a, b, c, d] = corners;
        self.quad(a, b, c, d, color, glow);
        if self.vertices.len() != start + 6 || !(33..=126).contains(&code) {
            return;
        }
        let [l, r] = span;
        let uv = [[l, 0], [r, 0], [r, 255], [l, 0], [r, 255], [l, 255]];
        for (vertex, [u, v]) in self.vertices[start..].iter_mut().zip(uv) {
            vertex.impression[..3].copy_from_slice(&[u, v, code]);
        }
    }

    pub fn block(&mut self, center: Vec3, size: Vec3, color: u32, glow: f32) {
        self.oriented(center, size, Quat::IDENTITY, color, glow);
    }
    pub fn oriented(&mut self, center: Vec3, size: Vec3, rot: Quat, color: u32, glow: f32) {
        let x = rot * Vec3::X * size.x * 0.5;
        let y = rot * Vec3::Y * size.y * 0.5;
        let z = rot * Vec3::Z * size.z * 0.5;
        for (a, b, n) in [(x, y, z), (y, z, x), (z, x, y)] {
            let f = center + n;
            let k = center - n;
            self.quad(f - a - b, f + a - b, f + a + b, f - a + b, color, glow);
            self.quad(k - a - b, k - a + b, k + a + b, k + a - b, color, glow);
        }
    }
    pub fn beam(&mut self, a: Vec3, b: Vec3, radius: f32, color: u32, glow: f32) {
        self.tube(a, b, radius, radius, 8, color, glow);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn tube(
        &mut self,
        a: Vec3,
        b: Vec3,
        ra: f32,
        rb: f32,
        sides: usize,
        color: u32,
        glow: f32,
    ) {
        self.band(a, b, ra, rb, sides, color, glow, &[]);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn band(
        &mut self,
        a: Vec3,
        b: Vec3,
        ra: f32,
        rb: f32,
        sides: usize,
        color: u32,
        glow: f32,
        sequence: &[u8],
    ) {
        let axis = (b - a).normalize_or_zero();
        if axis == Vec3::ZERO || sides < 3 {
            return;
        }
        let u = axis.any_orthonormal_vector();
        let v = axis.cross(u);
        let mut prev = u;
        for i in 1..=sides {
            let angle = TAU * (i % sides) as f32 / sides as f32;
            let dir = u * angle.cos() + v * angle.sin();
            let (a0, a1, b0, b1) = (a + prev * ra, a + dir * ra, b + prev * rb, b + dir * rb);
            if sequence.is_empty() {
                self.quad(a0, a1, b1, b0, color, glow);
            } else {
                self.letter(
                    [a0, a1, b1, b0],
                    color,
                    glow,
                    sequence[(i - 1) % sequence.len()],
                    [0, 255],
                );
            }
            self.tri(a, a1, a0, color, glow);
            self.tri(b, b0, b1, color, glow);
            prev = dir;
        }
    }
    pub fn oval(
        &mut self,
        center: Vec3,
        radii: Vec3,
        longitude: usize,
        latitude: usize,
        color: u32,
        glow: f32,
    ) {
        let mut row: Vec<Vec3> = vec![center - Vec3::Y * radii.y; longitude];
        for i in 1..=latitude {
            let lat = (i as f32 / latitude as f32 - 0.5) * PI;
            let circle = |j: usize| {
                if i == latitude {
                    return center + Vec3::Y * radii.y;
                }
                let a = j as f32 * TAU / longitude as f32;
                center + vec3(lat.cos() * a.sin(), lat.sin(), lat.cos() * a.cos()) * radii
            };
            let mut last = circle(longitude - 1);
            let mut prev = row[longitude - 1];
            for (j, p) in row.iter_mut().enumerate() {
                let v = circle(j);
                self.quad(prev, *p, v, last, color, glow);
                prev = *p;
                *p = v;
                last = v;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Materials and tags pass through. A negative glow clears the tag.
    struct Plain;
    impl Style for Plain {
        type Material = u8;
        type Sight = u8;
        fn material(material: u8, _: [u8; 3]) -> u8 {
            material
        }
        fn sight(sight: u8, glow: f32) -> u8 {
            if glow < 0. { 0 } else { sight }
        }
    }

    fn pen(vertices: &mut Vec<Vertex>, sight: u8) -> Builder<'_, Plain> {
        Builder {
            vertices,
            material: 0,
            sight,
        }
    }

    #[test]
    fn lettering_crosses_a_fold_and_cannot_bleed_into_the_next_object() {
        let mut vertices = Vec::new();
        let ridge = Vec3::X + Vec3::Z * 0.4;
        let edge = Vec3::X * 2.;
        for (a, b, span) in [(Vec3::ZERO, ridge, [0, 128]), (ridge, edge, [128, 255])] {
            pen(&mut vertices, 255).letter(
                [a, b, b + Vec3::Y, a + Vec3::Y],
                0xe13815,
                0.2,
                b'V',
                span,
            );
        }
        assert_eq!(vertices.len(), 12);
        for v in &vertices {
            let [x, y, _] = v.position;
            let u = if x == 1. {
                128
            } else if x == 2. {
                255
            } else {
                0
            };
            assert_eq!(v.impression, [u, (y * 255.) as u8, b'V', 255]);
        }
        pen(&mut vertices, 0).letter(
            [Vec3::ZERO, Vec3::X, Vec3::ONE, Vec3::Y],
            0,
            0.,
            0,
            [0, 255],
        );
        assert!(vertices[12..].iter().all(|v| v.impression == [0; 4]));
    }

    #[test]
    fn faces_carry_color_material_and_tag_and_degenerate_faces_vanish() {
        let mut vertices = Vec::new();
        let mut m = pen(&mut vertices, 0);
        m.material = 7;
        m.tri(Vec3::ZERO, Vec3::X, Vec3::Y, 0x00_10_20_30, 0.5);
        m.tri(Vec3::ZERO, Vec3::X, Vec3::X * 2., 0, 0.);
        assert_eq!(m.vertices.len(), 3);
        assert_eq!(m.vertices[0].color, [0x10, 0x20, 0x30, 7]);
        assert_eq!(m.vertices[0].normal, [0., 0., 1.]);
        assert!(opaque::<Plain>(m.vertices));
        m.sight = 64;
        m.block(Vec3::ZERO, Vec3::ONE, 0, 0.);
        assert_eq!(vertices.len(), 3 + 36);
        assert!(vertices[3..].iter().all(|v| v.impression[3] == 64));
        assert!(!opaque::<Plain>(&vertices));
        pen(&mut vertices, 64).tri(Vec3::ZERO, Vec3::X, Vec3::Y, 0, -1.);
        assert_eq!(vertices[39].impression[3], 0);
    }
}
