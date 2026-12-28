//! The playable bridge and terraces use the same extents as the collision world.
use super::{city, mesh::Mesh};
use cf_gameplay::flight::{Court, HALF_DEPTH, HALF_WIDTH, Kind, Solid, layout};
use glam::{Quat, Vec3, vec3};
use std::{
    f32::consts::{FRAC_PI_4, TAU},
    ops::Range,
};

const INK: u32 = 0x1b2338;
const BEAM: u32 = 0x48252c;
const RED: u32 = 0xbd3929;
const GOLD: u32 = 0xe9ae56;
const STONE: u32 = 0x44556a;
const TILE: u32 = 0x567081;

pub(super) fn build() -> Mesh {
    build_parts().0
}

/// The court floor, its edges and the city, baked once for every district.
/// Also returns each edge post that stands at a terrace's top, with the
/// built terrace it stands on and its vertex range.
pub(super) fn build_parts() -> (Mesh, Vec<(Solid, Range<usize>)>) {
    let mut m = Mesh::default();
    let x = Vec3::X * HALF_WIDTH;
    let z = Vec3::Z * HALF_DEPTH;
    m.material = super::ink::Material::Paving;
    m.quad(-x + z, x + z, x - z, -x - z, 0xffffff, 0.);
    m.material = super::ink::Material::Timber;
    let raised = edges(&mut m);
    city::build(&mut m);
    (m, raised)
}

/// Draw the square's pieces. Returns the vertex ranges drawn for each solid
/// of `court`, in order; the Ox has none, since its own model draws it.
///
/// Each piece is drawn as designed for its box as built, then fitted onto
/// the box the run uses ([`Fit`]), so trim, feet, lanterns and studs follow
/// a moved or resized box. A box as built is drawn exactly as designed.
pub(super) fn props(m: &mut Mesh, court: &Court) -> Vec<Vec<Range<usize>>> {
    let built = Court::square(&layout::SQUARE);
    let mut pieces = Vec::with_capacity(court.solids.len());
    for (i, &to) in court.solids.iter().enumerate() {
        let fit = Fit {
            from: built_box(&built, court, i),
            to,
        };
        let start = m.vertices.len();
        let s = fit.from;
        match s.kind {
            Kind::Deck => bridge(m, s),
            Kind::Pier => pier(m, s),
            Kind::Tower => tower(m, s),
            Kind::Terrace | Kind::Step => steps(m, s),
            Kind::Ox => {}
        }
        fit.apply(m, start);
        let end = m.vertices.len();
        pieces.push(if end > start {
            std::iter::once(start..end).collect()
        } else {
            Vec::new()
        });
    }
    pieces
}

/// Draws a court's pieces part by part, each as designed for its box in the
/// court as built, and fits each part onto the same box in the run's court
/// ([`Fit`]). The two courts must list the same solids in the same order,
/// as a court whose counts the layout cannot change does. Records the
/// vertex ranges drawn for each solid, so parts drawn far apart in the mesh
/// still name their box.
pub(super) struct Fitter {
    built: Court,
    now: Court,
    pub ranges: Vec<Vec<Range<usize>>>,
}

impl Fitter {
    /// A fitter from the court as built to the court a run uses. A set's
    /// parts name the solids as built by index, so a court whose count
    /// changed cannot be fitted: then every part is drawn as built and no
    /// piece is named, which the reload guard refuses.
    pub fn new(built: Court, now: Court) -> Self {
        let ranges = vec![Vec::new(); now.solids.len()];
        let now = if now.solids.len() == built.solids.len() {
            now
        } else {
            built.clone()
        };
        Self { built, now, ranges }
    }

    /// Draw part of solid `i`'s piece, in the frame of the court as built.
    pub fn part(&mut self, m: &mut Mesh, i: usize, draw: impl FnOnce(&mut Mesh)) {
        let start = m.vertices.len();
        draw(m);
        let (from, to) = (self.built.solids[i], self.now.solids[i]);
        Fit { from, to }.apply(m, start);
        if self.ranges.len() == self.built.solids.len() {
            self.ranges[i].push(start..m.vertices.len());
        }
    }
}

/// The box as built that solid `i` of `court` stands for: the one of the
/// same kind with the same rank among them. A kind whose count changed (the
/// steps) is two mirrored runs: a box keeps its run and its place in it, and
/// one beyond the run as built takes the run's last. Pairing by run rather
/// than by the sign of x keeps the ranks when the two runs meet or cross.
/// A kind the square never built stands for itself.
fn built_box(built: &Court, court: &Court, i: usize) -> Solid {
    let s = court.solids[i];
    let of_kind = |c: &Court| -> Vec<Solid> {
        c.solids
            .iter()
            .filter(|t| t.kind == s.kind)
            .copied()
            .collect()
    };
    let (now, was) = (of_kind(court), of_kind(built));
    let rank = court.solids[..i]
        .iter()
        .filter(|t| t.kind == s.kind)
        .count();
    let Some(last) = was.len().checked_sub(1) else {
        return s;
    };
    if now.len().is_multiple_of(2) && was.len().is_multiple_of(2) {
        let (n, w) = (now.len() / 2, was.len() / 2);
        return was[(rank / n) * w + (rank % n).min(w - 1)];
    }
    was[rank.min(last)]
}

/// Carries a piece drawn for a box as built onto the box a run uses.
///
/// The rule, axis by axis, for a built extent `e` and a new extent `e'`:
/// each end keeps a margin of `m = min(e/4, e'/3)`. A point outside the
/// built box keeps its distance from the nearer face. A point in the outer
/// quarter of the built box keeps its place within the margin, scaled by
/// `m / (e/4)`, which is 1 while `e'` is at least three quarters of `e`.
/// The middle half fills what is left, never thinner than a margin. The
/// map is continuous and strictly increasing for every extent above zero,
/// so no face flattens and no triangle turns over. So a moved box moves
/// its whole piece, and a resized one keeps its trim, feet, lanterns, rails
/// and studs at their distances from the faces they stand on while the
/// body between them stretches; a box shrunk below three quarters
/// compresses its trim with it.
#[derive(Clone, Copy)]
struct Fit {
    from: Solid,
    to: Solid,
}

impl Fit {
    fn axis(self, v: f32, k: usize) -> f32 {
        let (lo, hi) = (self.from.min[k], self.from.max[k]);
        let (lo2, hi2) = (self.to.min[k], self.to.max[k]);
        if lo == lo2 && hi == hi2 {
            return v;
        }
        let quarter = (hi - lo) * 0.25;
        let margin = quarter.min((hi2 - lo2) / 3.);
        let scale = margin / quarter;
        if v <= lo {
            v + (lo2 - lo)
        } else if v >= hi {
            v + (hi2 - hi)
        } else if v <= lo + quarter {
            lo2 + (v - lo) * scale
        } else if v >= hi - quarter {
            hi2 - (hi - v) * scale
        } else {
            let band = (hi2 - lo2 - 2. * margin) / (hi - lo - 2. * quarter);
            lo2 + margin + (v - lo - quarter) * band
        }
    }

    fn point(self, p: Vec3) -> Vec3 {
        vec3(self.axis(p.x, 0), self.axis(p.y, 1), self.axis(p.z, 2))
    }

    /// Fit the vertices drawn since `start`. A triangle that only moves
    /// keeps its normal; one that stretches gets its new face normal, from
    /// its winding as the mesh draws it.
    fn apply(self, m: &mut Mesh, start: usize) {
        if self.from.min == self.to.min && self.from.max == self.to.max {
            return;
        }
        for tri in m.vertices[start..].chunks_exact_mut(3) {
            let was: [Vec3; 3] = std::array::from_fn(|i| Vec3::from(tri[i].position));
            let now = was.map(|p| self.point(p));
            let shift = now[0] - was[0];
            let rigid = (1..3).all(|i| now[i] - was[i] == shift);
            for (v, p) in tri.iter_mut().zip(now) {
                v.position = p.to_array();
            }
            if rigid {
                continue;
            }
            let normal = (now[1] - now[0]).cross(now[2] - now[0]).normalize_or_zero();
            if normal != Vec3::ZERO {
                for v in tri.iter_mut() {
                    v.normal = normal.to_array();
                }
            }
        }
    }
}

// The lens can swing through one of these. Nothing else that glows stands
// where it can go.
fn lantern(m: &mut Mesh, p: Vec3, r: f32, red: bool) {
    m.hanging(|m| paper(m, p, r, red));
}

fn paper(m: &mut Mesh, p: Vec3, r: f32, red: bool) {
    let y = Vec3::Y * r;
    let flame = if red { 0xff5324 } else { 0xffab44 };
    m.oval(
        p,
        vec3(1., 1.28, 1.) * r,
        10,
        6,
        flame,
        if red { 2.3 } else { 2.8 },
    );
    for sign in [-1., 1.] {
        let axis = y * sign;
        m.tube(
            p + axis * 1.06,
            p + axis * 1.32,
            r * 0.68,
            r * 0.66,
            8,
            BEAM,
            0.,
        );
        m.tube(
            p + axis * 1.13,
            p + axis * 1.2,
            r * 0.7,
            r * 0.7,
            8,
            GOLD,
            0.75,
        );
    }
    m.tube(p - y * 1.32, p - y * 1.72, 0.11 * r, 0.11 * r, 5, GOLD, 0.8);
    m.tube(p - y * 1.67, p - y * 2.57, 0.12 * r, 0.31 * r, 6, RED, 0.45);
    for j in 0..8 {
        let a = j as f32 * TAU / 8.;
        let d = vec3(a.sin(), 0., a.cos()) * r;
        let point = |v: f32| p + y * v * 1.27 + d * (1. - v * v).sqrt();
        let mut prev = point(-0.83);
        for v in [-0.5, 0., 0.5, 0.83] {
            let b = point(v);
            m.quad(
                prev - y * 0.026,
                b - y * 0.026,
                b + y * 0.026,
                prev + y * 0.026,
                0xec5425,
                0.6,
            );
            prev = b;
        }
    }
}

/// Posts along the world's edge. On the east and west edges, a post beside
/// a terrace of the square as built stands at the terrace's top.
fn edges(m: &mut Mesh) -> Vec<(Solid, Range<usize>)> {
    let terraces: Vec<Solid> = Court::square(&layout::SQUARE)
        .solids
        .into_iter()
        .filter(|s| s.kind == Kind::Terrace)
        .collect();
    let mut raised = Vec::new();
    for sign in [-1., 1.] {
        for (axis, length, count) in [(Vec3::X, HALF_WIDTH, 3), (Vec3::Z, HALF_DEPTH, 3)] {
            let p = axis * (length + 0.30) * sign;
            let side = axis.cross(Vec3::Y);
            for j in -count..=count {
                let start = m.vertices.len();
                let base = p + side * j as f32 * 7.5;
                let terrace = terraces.iter().find(|t| {
                    axis == Vec3::X
                        && t.center().x.signum() == sign
                        && (t.min.z..=t.max.z).contains(&base.z)
                });
                let h = terrace.map_or(0., |t| t.max.y);
                let bottom = base + Vec3::Y * h;
                m.block(bottom + Vec3::Y * 0.39, vec3(0.54, 0.78, 0.54), STONE, 0.);
                m.block(bottom + Vec3::Y * 1.95, vec3(0.21, 3.38, 0.21), BEAM, 0.);
                m.block(
                    bottom + Vec3::Y * 3.55 - axis * 0.47 * sign,
                    axis * 1.4 + Vec3::splat(0.13),
                    RED,
                    0.,
                );
                m.oval(
                    bottom + Vec3::Y * 3.87,
                    vec3(0.14, 0.22, 0.14),
                    6,
                    4,
                    GOLD,
                    0.65,
                );
                let center = bottom + Vec3::Y * 2.74 - axis * sign * 1.03;
                m.beam(center, center + Vec3::Y * 0.85, 0.025, INK, 0.);
                lantern(m, center, 0.43, j % 2 == 0);
                if j != count {
                    for y in [0.47, 0.94] {
                        m.block(
                            bottom + Vec3::Y * y + side * 3.75,
                            side.abs() * 7.5 + Vec3::splat(0.14),
                            RED,
                            0.,
                        );
                    }
                }
                if let Some(&t) = terrace {
                    raised.push((t, start..m.vertices.len()));
                }
            }
        }
    }
    raised
}

fn bridge(m: &mut Mesh, s: Solid) {
    let center = s.center();
    let size = s.size();
    m.block(center, size, BEAM, 0.);
    let boards = 32;
    let width = size.x / boards as f32;
    for j in 0..boards {
        let base = vec3(
            s.min.x + (j as f32 + 0.5) * width,
            s.max.y - 0.037,
            center.z,
        );
        m.block(
            base,
            vec3(width - 0.011, 0.08, size.z),
            if j % 2 == 0 { 0x80463c } else { 0x6b3a36 },
            0.,
        );
        for a in [-1., 1.] {
            let at = base + Vec3::Z * (size.z * 0.5 - 0.22) * a;
            m.block(at, vec3(0.053, 0.09, 0.053), GOLD, 0.13);
        }
    }
    for a in [-1., 1.] {
        let side = center + Vec3::Z * (size.z * 0.5) * a;
        for (dy, dy_size, z, c, g) in [
            (-0.245, 0.1, 0.21, INK, 0.),
            (-0.182, 0.036, 0.19, GOLD, 0.65),
            (0., 0.29, 0.09, RED, 0.1),
            (0.196, 0.05, 0.19, GOLD, 0.6),
            (0.262, 0.081, 0.17, BEAM, 0.),
        ] {
            m.block(side + Vec3::Y * dy, vec3(size.x + 0.13, dy_size, z), c, g);
        }
        for j in -13..=13 {
            let p = side + vec3(j as f32 * 0.674, 0., 0.063 * a);
            m.oriented(
                p,
                vec3(0.17, 0.17, 0.055),
                Quat::from_rotation_z(FRAC_PI_4),
                GOLD,
                0.52,
            );
            m.oriented(
                p + Vec3::Z * 0.029 * a,
                vec3(0.085, 0.085, 0.01),
                Quat::from_rotation_z(FRAC_PI_4),
                BEAM,
                0.,
            );
        }
    }
    for j in -11..=11 {
        m.block(
            vec3(j as f32 * 0.79, s.min.y + 0.065, center.z),
            vec3(0.17, 0.17, size.z - 0.29),
            RED,
            0.1,
        );
    }
}

fn pier(m: &mut Mesh, s: Solid) {
    let base = s.center().with_y(0.);
    m.block(s.center(), s.size() * vec3(0.93, 1., 0.96), BEAM, 0.);
    for (h, w, c) in [
        (0.27, 0.54, STONE),
        (0.58, 0.12, TILE),
        (0.77, 0.16, INK),
        (0.89, 0.07, GOLD),
        (3.58, 0.12, GOLD),
        (3.85, 0.34, RED),
        (4.16, 0.31, INK),
    ] {
        m.block(base + Vec3::Y * h, s.size().with_y(w), c, 0.12);
    }
    for a in [-1., 1.] {
        let p = base + Vec3::Z * a;
        for b in [-1., 1.] {
            let foot = p + Vec3::X * 0.63 * b;
            m.tube(foot, foot + Vec3::Y * 4.13, 0.17, 0.15, 8, RED, 0.2);
        }
        m.block(
            p + vec3(0., 3.99, a * 0.37),
            vec3(0.18, 0.175, 1.08),
            GOLD,
            0.42,
        );
        let mid = p + vec3(0., 2.84, a * 0.78);
        m.beam(mid, mid + Vec3::Y * 1.17, 0.037, INK, 0.);
        lantern(m, mid, 0.51, false);
    }
}

fn steps(m: &mut Mesh, s: Solid) {
    let upper = s.center().with_y(s.max.y);
    m.block(s.center(), s.size() - Vec3::Y * 0.013, STONE, 0.);
    m.block(upper - Vec3::Y * 0.048, s.size().with_y(0.096), TILE, 0.);
    let x = -upper.x.signum();
    let lip = upper + Vec3::X * x * (s.size().x * 0.5 - 0.055);
    m.block(lip, s.size().with_x(0.038).with_y(0.009), GOLD, 0.32);
    for j in 1..s.size().z as i32 {
        m.block(
            upper + Vec3::Z * (s.size().z * 0.5 - j as f32),
            vec3(s.size().x, 0.005, 0.016),
            INK,
            0.,
        );
    }
    if s.kind == Kind::Terrace {
        for i in 1..7 {
            m.block(
                upper + Vec3::X * (3.5 - i as f32),
                vec3(0.014, 0.006, 14.),
                INK,
                0.,
            );
        }
        for sign in [-1., 1.] {
            let at = upper + Vec3::Z * 6.96 * sign;
            m.block(at - Vec3::Y * 0.31, vec3(7., 0.14, 0.12), INK, 0.);
            m.block(at - Vec3::Y * 0.45, vec3(7., 0.042, 0.12), GOLD, 0.42);
        }
    }
}

fn tower(m: &mut Mesh, s: Solid) {
    let base = s.center().with_y(0.);
    let column = |m: &mut Mesh, h: f32, height: f32, side: f32, c: u32, g: f32| {
        m.block(base + Vec3::Y * h, vec3(side, height, side), c, g);
    };
    column(m, 0.74, 1.48, 2.5, STONE, 0.);
    column(m, 1.45, 0.37, 2.55, INK, 0.);
    column(m, 1.67, 0.10, 2.54, GOLD, 0.55);
    column(m, 3.94, 4.48, 2.26, BEAM, 0.);
    for i in 0..4 {
        let r = Quat::from_rotation_y(i as f32 * TAU / 4.);
        let d = r * Vec3::Z;
        let side = r * Vec3::X;
        let p = base + d * 1.13;
        let h = 2.75 + 0.235 * i as f32;
        m.block(
            p + side * 1.11 + Vec3::Y * 3.96,
            vec3(0.23, 4.83, 0.23),
            RED,
            0.26,
        );
        m.oriented(
            p + Vec3::Y * 4.1,
            vec3(1.65, 3.82, 0.065),
            r,
            0xff9c44,
            1.87,
        );
        for j in -2..=2 {
            m.oriented(
                p + d * 0.047 + Vec3::Y * 4.1 + side * j as f32 * 0.39,
                vec3(0.044, 3.79, 0.065),
                r,
                BEAM,
                0.1,
            );
        }
        for y in [2.27, 2.53, 4.1, 5.67, 5.93] {
            m.oriented(
                p + d * 0.049 + Vec3::Y * y,
                vec3(1.7, 0.069, 0.063),
                r,
                BEAM,
                0.1,
            );
        }
        let b = p + d * 0.11 + Vec3::Y * h;
        for (radius, c) in [(0.82, INK), (0.69, RED), (0.53, GOLD)] {
            m.oriented(
                b + d * (0.82 - radius) * 0.085 + Vec3::Y * 0.94,
                vec3(radius, radius, 0.02),
                r * Quat::from_rotation_z(FRAC_PI_4),
                c,
                0.32,
            );
        }
    }
    for (h, w, d, c) in [
        (6.23, 0.28, 2.55, INK),
        (6.42, 0.102, 2.55, GOLD),
        (6.61, 0.31, 2.46, RED),
        (6.89, 0.29, 2.31, INK),
        (7.17, 0.26, 2.14, TILE),
    ] {
        column(m, h, w, d, c, 0.12);
    }
}
