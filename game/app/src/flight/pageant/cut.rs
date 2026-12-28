//! How finely a figure is folded. At home the tailor, the children and the
//! sisters are met at arm's length. In the gathered square they share one
//! frame with the Ox, so the same drawing uses fewer, broader facets and
//! leaves out the caps hidden inside the next piece of cloth.
use super::super::mesh::Mesh;
use glam::Vec3;
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::flight) enum Cut {
    #[default]
    Fine,
    Broad,
}

impl Cut {
    pub fn fine(self) -> bool {
        self == Self::Fine
    }

    #[allow(clippy::too_many_arguments)]
    pub fn tube(
        self,
        m: &mut Mesh,
        a: Vec3,
        b: Vec3,
        ra: f32,
        rb: f32,
        sides: usize,
        color: u32,
        glow: f32,
    ) {
        if self.fine() {
            m.tube(a, b, ra, rb, sides, color, glow);
            return;
        }
        let axis = (b - a).normalize_or_zero();
        if axis == Vec3::ZERO {
            return;
        }
        let u = axis.any_orthonormal_vector();
        let v = axis.cross(u);
        let sides = (sides * 3).div_ceil(5).clamp(3, 5);
        let ray = |i: usize| {
            let (s, c) = (TAU * (i % sides) as f32 / sides as f32).sin_cos();
            u * c + v * s
        };
        for i in 0..sides {
            let (d, e) = (ray(i), ray(i + 1));
            m.quad(a + d * ra, a + e * ra, b + e * rb, b + d * rb, color, glow);
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn oval(
        self,
        m: &mut Mesh,
        center: Vec3,
        radii: Vec3,
        longitude: usize,
        latitude: usize,
        color: u32,
        glow: f32,
    ) {
        let (longitude, latitude) = if self.fine() {
            (longitude, latitude)
        } else {
            (
                (longitude * 3).div_ceil(5).max(4),
                (latitude * 3 / 4).max(2),
            )
        };
        m.oval(center, radii, longitude, latitude, color, glow);
    }
}
