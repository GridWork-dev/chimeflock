//! The City of Ten Thousand Lanterns, built once around the Festival Square court.
//!
//! Everything here is deterministic and stands outside `|x| < 24, |z| < 31`.
//! Distances are metres, `+Y` is up and the main vista faces `-Z`.
//! Layout reads from the court outward: promenade, shop rows, hill terraces,
//! far roofs, then three printed mountain ranges.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use glam::{Quat, Vec3};

use super::{ink::mix, mesh::Mesh};

/// Printed colour and its glow.
type Ink = (u32, f32);

// Timber, plaster and stone.
const SOOT: u32 = 0x17131f;
const TIMBER: u32 = 0x38232b;
const OAK: u32 = 0x4d3030;
const LACQUER: u32 = 0x9c2f2b;
const VERMILION: u32 = 0xc4452f;
const PLASTER: u32 = 0x35485a;
const STONE: u32 = 0x3a4863;
const STONE_PALE: u32 = 0x566a88;
const STONE_DARK: u32 = 0x232e48;

// Glazed roofs. Each has a cover-tile tone a step lighter than its bed.
const INDIGO: [u32; 2] = [0x202d58, 0x3a4f86];
const TEAL: [u32; 2] = [0x15434f, 0x2c6d77];
const JADE: [u32; 2] = [0x1d4c46, 0x3c7d6c];
const PLUM: [u32; 2] = [0x35274f, 0x584678];
const SLATE: [u32; 2] = [0x232f48, 0x43577b];

// Light and ornament.
const GOLD: Ink = (0xdca64c, 0.35);
const GILT: Ink = (0xffcf70, 1.1);
const PAPER: Ink = (0xffae52, 1.15);
const PAPER_PALE: Ink = (0xffd592, 1.1);
const PAPER_DEEP: Ink = (0xf07f38, 1.0);
const LAMP_RED: Ink = (0xff5532, 1.35);
const LAMP_GOLD: Ink = (0xffb648, 1.7);
const LAMP_CREAM: Ink = (0xffe2a6, 1.5);
const UNDERLIGHT: Ink = (0x7a4126, 0.4);
const CLOTH_CREAM: Ink = (0xf0dfba, 0.5);
const THREAD: Ink = (0xe0322b, 0.7);

// ---------------------------------------------------------------------------
// Brush lettering. Strokes sit in a unit square, x right and y up.
// ---------------------------------------------------------------------------

type Glyph = &'static [&'static [[f32; 2]]];

/// Ten thousand.
const G_MYRIAD: Glyph = &[
    &[[0.08, 0.86], [0.93, 0.86]],
    &[[0.36, 0.58], [0.8, 0.58], [0.73, 0.1], [0.56, 0.17]],
    &[[0.43, 0.84], [0.37, 0.45], [0.1, 0.06]],
];
/// Lamp.
const G_LAMP: Glyph = &[
    &[[0.08, 0.68], [0.14, 0.5]],
    &[[0.44, 0.72], [0.35, 0.55]],
    &[[0.26, 0.93], [0.25, 0.5], [0.05, 0.07]],
    &[[0.27, 0.42], [0.43, 0.2]],
    &[[0.5, 0.82], [0.97, 0.82]],
    &[[0.75, 0.8], [0.75, 0.08], [0.6, 0.17]],
];
/// Moon.
const G_MOON: Glyph = &[
    &[[0.28, 0.92], [0.27, 0.4], [0.12, 0.05]],
    &[[0.28, 0.92], [0.78, 0.92], [0.78, 0.07], [0.63, 0.14]],
    &[[0.28, 0.66], [0.76, 0.66]],
    &[[0.28, 0.42], [0.76, 0.42]],
];
/// Fire.
const G_FIRE: Glyph = &[
    &[[0.2, 0.68], [0.3, 0.45]],
    &[[0.82, 0.74], [0.66, 0.5]],
    &[[0.5, 0.95], [0.48, 0.5], [0.12, 0.05]],
    &[[0.5, 0.48], [0.92, 0.05]],
];
/// Mountain.
const G_MOUNTAIN: Glyph = &[
    &[[0.5, 0.94], [0.5, 0.14]],
    &[[0.14, 0.62], [0.14, 0.14], [0.86, 0.14]],
    &[[0.86, 0.64], [0.86, 0.06]],
];
/// Rice.
const G_RICE: Glyph = &[
    &[[0.22, 0.88], [0.34, 0.67]],
    &[[0.79, 0.9], [0.66, 0.67]],
    &[[0.07, 0.55], [0.93, 0.55]],
    &[[0.5, 0.96], [0.5, 0.03]],
    &[[0.46, 0.52], [0.1, 0.1]],
    &[[0.54, 0.52], [0.92, 0.1]],
];
/// Tea.
const G_TEA: Glyph = &[
    &[[0.08, 0.86], [0.92, 0.86]],
    &[[0.32, 0.97], [0.32, 0.75]],
    &[[0.68, 0.97], [0.68, 0.75]],
    &[[0.5, 0.75], [0.06, 0.42]],
    &[[0.5, 0.75], [0.95, 0.42]],
    &[[0.26, 0.4], [0.74, 0.4]],
    &[[0.5, 0.55], [0.5, 0.03]],
    &[[0.36, 0.28], [0.18, 0.1]],
    &[[0.64, 0.28], [0.83, 0.1]],
];
/// Heaven.
const G_HEAVEN: Glyph = &[
    &[[0.18, 0.86], [0.82, 0.86]],
    &[[0.08, 0.56], [0.92, 0.56]],
    &[[0.5, 0.86], [0.46, 0.5], [0.08, 0.05]],
    &[[0.5, 0.54], [0.93, 0.05]],
];
/// Light.
const G_LIGHT: Glyph = &[
    &[[0.5, 0.97], [0.5, 0.58]],
    &[[0.22, 0.88], [0.34, 0.67]],
    &[[0.79, 0.9], [0.66, 0.67]],
    &[[0.07, 0.55], [0.93, 0.55]],
    &[[0.38, 0.54], [0.33, 0.26], [0.07, 0.05]],
    &[[0.61, 0.54], [0.61, 0.11], [0.92, 0.11], [0.93, 0.28]],
];
/// Robe.
const G_ROBE: Glyph = &[
    &[[0.5, 0.98], [0.5, 0.84]],
    &[[0.08, 0.78], [0.92, 0.78]],
    &[[0.5, 0.76], [0.08, 0.35]],
    &[[0.34, 0.54], [0.34, 0.07], [0.52, 0.2]],
    &[[0.85, 0.64], [0.6, 0.45]],
    &[[0.48, 0.66], [0.93, 0.05]],
];
/// Market.
const G_MARKET: Glyph = &[
    &[[0.5, 0.98], [0.5, 0.84]],
    &[[0.08, 0.79], [0.92, 0.79]],
    &[[0.22, 0.58], [0.22, 0.18]],
    &[[0.22, 0.58], [0.79, 0.58], [0.79, 0.2], [0.67, 0.26]],
    &[[0.5, 0.79], [0.5, 0.02]],
];
/// Thousand.
const G_THOUSAND: Glyph = &[
    &[[0.77, 0.94], [0.22, 0.8]],
    &[[0.07, 0.52], [0.93, 0.52]],
    &[[0.5, 0.84], [0.5, 0.03]],
];

// ---------------------------------------------------------------------------
// Small tools.
// ---------------------------------------------------------------------------

/// A repeatable xorshift stream. Never seeded from a clock.
struct Dice(u32);

impl Dice {
    fn new(seed: u32) -> Self {
        Self(seed.wrapping_mul(0x9e37_79b9) ^ 0x5bd1_e995 | 1)
    }

    fn roll(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 16_777_216.0
    }

    fn span(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.roll()
    }

    fn pick<T: Copy>(&mut self, from: &[T], fallback: T) -> T {
        let index = (self.roll() * from.len() as f32) as usize;
        from.get(index).copied().unwrap_or(fallback)
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Draws a quad so its front faces `out`, dropping collapsed edges.
fn face(m: &mut Mesh, q: [Vec3; 4], out: Vec3, ink: Ink) {
    let [a, b, c, d] = q;
    let normal = (c - a).cross(d - b);
    let [a, b, c, d] = if normal.dot(out) < 0.0 {
        [d, c, b, a]
    } else {
        q
    };
    let same = |p: Vec3, r: Vec3| p.distance_squared(r) < 1e-7;
    if same(a, d) && same(b, c) || same(a, b) && same(c, d) {
        return;
    }
    if same(a, b) {
        m.tri(b, c, d, ink.0, ink.1);
    } else if same(b, c) {
        m.tri(a, b, d, ink.0, ink.1);
    } else if same(c, d) || same(d, a) {
        m.tri(a, b, c, ink.0, ink.1);
    } else {
        m.quad(a, b, c, d, ink.0, ink.1);
    }
}

/// True when no eye in or near the court can see this plane's front.
///
/// The volume allows for a camera trailing a few metres outside the walls.
/// Only ornament is dropped; walls and roof beds always stay closed.
fn unseen(at: Vec3, normal: Vec3) -> bool {
    let eyes = [(-32.0, -40.0), (32.0, -40.0), (-32.0, 40.0), (32.0, 40.0)];
    eyes.iter().all(|&(x, z)| {
        [0.0, 24.0]
            .iter()
            .all(|&y| normal.dot(Vec3::new(x, y, z) - at) < 0.0)
    })
}

/// A local drawing space. Façades face local `+Z` with `+X` to the viewer's right.
#[derive(Clone, Copy)]
struct Frame {
    origin: Vec3,
    turn: Quat,
}

impl Frame {
    fn new(x: f32, y: f32, z: f32, yaw: f32) -> Self {
        Self {
            origin: Vec3::new(x, y, z),
            turn: Quat::from_rotation_y(yaw),
        }
    }

    fn p(self, x: f32, y: f32, z: f32) -> Vec3 {
        self.origin + self.turn * Vec3::new(x, y, z)
    }

    fn v(self, local: Vec3) -> Vec3 {
        self.origin + self.turn * local
    }

    fn dir(self, x: f32, y: f32, z: f32) -> Vec3 {
        self.turn * Vec3::new(x, y, z)
    }

    fn at(self, x: f32, y: f32, z: f32) -> Self {
        Self {
            origin: self.p(x, y, z),
            turn: self.turn,
        }
    }

    fn yaw(self, angle: f32) -> Self {
        Self {
            origin: self.origin,
            turn: self.turn * Quat::from_rotation_y(angle),
        }
    }

    fn block(self, m: &mut Mesh, centre: [f32; 3], size: [f32; 3], ink: Ink) {
        let [x, y, z] = centre;
        m.oriented(
            self.p(x, y, z),
            Vec3::from_array(size),
            self.turn,
            ink.0,
            ink.1,
        );
    }

    /// A flat sheet `[x0, y0, x1, y1]` at depth `z`, facing `+Z`.
    fn panel(self, m: &mut Mesh, r: [f32; 4], z: f32, ink: Ink) {
        let [x0, y0, x1, y1] = r;
        m.quad(
            self.p(x0, y0, z),
            self.p(x1, y0, z),
            self.p(x1, y1, z),
            self.p(x0, y1, z),
            ink.0,
            ink.1,
        );
    }

    /// A raised board without its hidden back.
    fn board(self, m: &mut Mesh, r: [f32; 4], z: [f32; 2], ink: Ink) {
        let [x0, y0, x1, y1] = r;
        self.panel(m, r, z[1], ink);
        let corners = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
        for i in 0..4 {
            let (ax, ay) = corners[i];
            let (bx, by) = corners[(i + 1) % 4];
            m.quad(
                self.p(ax, ay, z[0]),
                self.p(bx, by, z[0]),
                self.p(bx, by, z[1]),
                self.p(ax, ay, z[1]),
                ink.0,
                ink.1,
            );
        }
    }

    /// An upright baluster: front and two cheeks.
    fn slat(self, m: &mut Mesh, r: [f32; 4], z: [f32; 2], ink: Ink) {
        let [x0, y0, x1, y1] = r;
        self.panel(m, r, z[1], ink);
        for (x, side) in [(x0, -1.0), (x1, 1.0)] {
            face(
                m,
                [
                    self.p(x, y0, z[0]),
                    self.p(x, y0, z[1]),
                    self.p(x, y1, z[1]),
                    self.p(x, y1, z[0]),
                ],
                self.dir(side, 0.0, 0.0),
                ink,
            );
        }
    }

    /// A flat brush line between two points on the sheet at depth `z`.
    fn line(self, m: &mut Mesh, a: [f32; 2], b: [f32; 2], width: f32, z: f32, ink: Ink) {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let length = (dx * dx + dy * dy).sqrt().max(1e-4);
        let (nx, ny) = (-dy / length * width * 0.5, dx / length * width * 0.5);
        m.quad(
            self.p(a[0] - nx, a[1] - ny, z),
            self.p(b[0] - nx, b[1] - ny, z),
            self.p(b[0] + nx, b[1] + ny, z),
            self.p(a[0] + nx, a[1] + ny, z),
            ink.0,
            ink.1,
        );
    }
}

/// A sweep laid on a roof, without the underside nobody can reach.
fn crest(m: &mut Mesh, path: &[(Vec3, f32, f32)], ink: Ink) {
    section(m, path, ink, 1);
}

fn sweep(m: &mut Mesh, path: &[(Vec3, f32, f32)], ink: Ink) {
    section(m, path, ink, 0);
}

/// Sweeps a tapering rectangular section `(centre, width, height)` along a path.
fn section(m: &mut Mesh, path: &[(Vec3, f32, f32)], ink: Ink, first: usize) {
    let count = path.len();
    if count < 2 {
        return;
    }
    let ring = |i: usize| {
        let (centre, width, height) = path[i];
        let tangent =
            (path[(i + 1).min(count - 1)].0 - path[i.saturating_sub(1)].0).normalize_or(Vec3::X);
        let side = tangent.cross(Vec3::Y).normalize_or(Vec3::X);
        let up = side.cross(tangent);
        let (s, u) = (side * width * 0.5, up * height * 0.5);
        [
            centre - s - u,
            centre + s - u,
            centre + s + u,
            centre - s + u,
        ]
    };
    let mut last = ring(0);
    let start = path[0].0 - path[1].0;
    face(m, last, start, ink);
    for (i, point) in path.iter().enumerate().skip(1) {
        let next = ring(i);
        let middle = (point.0 + path[i - 1].0) * 0.5;
        for k in first..4 {
            let j = (k + 1) % 4;
            let quad = [last[k], last[j], next[j], next[k]];
            let heart = (last[k] + last[j] + next[j] + next[k]) * 0.25;
            face(m, quad, heart - middle, ink);
        }
        last = next;
    }
    face(m, last, -start, ink);
}

/// Turns a `(radius, height)` profile about a vertical axis, one ink per band.
fn lathe(
    m: &mut Mesh,
    base: Vec3,
    profile: &[(f32, f32)],
    sides: usize,
    ink: &dyn Fn(usize) -> Ink,
) {
    for (band, pair) in profile.windows(2).enumerate() {
        let &[(r0, y0), (r1, y1)] = pair else {
            continue;
        };
        let tone = ink(band);
        for side in 0..sides {
            let a = side as f32 / sides as f32 * TAU;
            let b = (side + 1) as f32 / sides as f32 * TAU;
            let at = |r: f32, y: f32, t: f32| base + Vec3::new(r * t.cos(), y, r * t.sin());
            let middle = (a + b) * 0.5;
            let rise = y1 - y0;
            let out = Vec3::new(middle.cos() * rise, r0 - r1, middle.sin() * rise);
            face(
                m,
                [at(r0, y0, a), at(r1, y1, a), at(r1, y1, b), at(r0, y0, b)],
                out,
                tone,
            );
        }
    }
}

/// Battered masonry: a rectangular block with sloping sides.
fn batter(m: &mut Mesh, f: Frame, low: [f32; 2], high: [f32; 2], y: [f32; 2], ink: Ink) {
    let corner = |h: [f32; 2], y: f32, i: usize| {
        let (sx, sz) = [(1.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)][i % 4];
        f.p(h[0] * sx, y, h[1] * sz)
    };
    for i in 0..4 {
        let quad = [
            corner(low, y[0], i),
            corner(low, y[0], i + 1),
            corner(high, y[1], i + 1),
            corner(high, y[1], i),
        ];
        let heart = (quad[0] + quad[1] + quad[2] + quad[3]) * 0.25;
        face(m, quad, (heart - f.origin) * Vec3::new(1.0, 0.0, 1.0), ink);
    }
    let top = [0, 1, 2, 3].map(|i| corner(high, y[1], i));
    face(m, top, Vec3::Y, ink);
}

fn rope(m: &mut Mesh, path: &[Vec3], width: f32, ink: Ink) {
    for pair in path.windows(2) {
        let &[a, b] = pair else { continue };
        let side = (b - a).cross(Vec3::Y).normalize_or(Vec3::X) * width * 0.5;
        let up = side.cross(b - a).normalize_or(Vec3::Z) * width * 0.5;
        m.quad(a - side, b - side, b + side, a + side, ink.0, ink.1);
        m.quad(a - up, b - up, b + up, a + up, ink.0, ink.1);
    }
}

fn hanging(a: Vec3, b: Vec3, sag: f32, parts: usize) -> Vec<Vec3> {
    (0..=parts)
        .map(|i| {
            let t = i as f32 / parts as f32;
            a.lerp(b, t) - Vec3::Y * sag * 4.0 * t * (1.0 - t)
        })
        .collect()
}

/// Paints one glyph through `map`, which places the unit square in the world.
fn glyph(m: &mut Mesh, g: Glyph, map: &dyn Fn(f32, f32) -> Vec3, weight: f32, ink: Ink) {
    for stroke in g {
        let parts = stroke.len().saturating_sub(1).max(1) as f32;
        for (i, pair) in stroke.windows(2).enumerate() {
            let &[a, b] = pair else { continue };
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let length = (dx * dx + dy * dy).sqrt().max(1e-4);
            let (ux, uy) = (dx / length, dy / length);
            // A loaded brush lands wide and lifts thin.
            let wide = weight * (1.15 - 0.55 * i as f32 / parts);
            let thin = weight * (1.15 - 0.55 * (i + 1) as f32 / parts);
            let lead = wide * 0.35;
            let a = [a[0] - ux * lead, a[1] - uy * lead];
            let b = [b[0] + ux * thin * 0.3, b[1] + uy * thin * 0.3];
            m.quad(
                map(a[0] + uy * wide * 0.5, a[1] - ux * wide * 0.5),
                map(b[0] + uy * thin * 0.5, b[1] - ux * thin * 0.5),
                map(b[0] - uy * thin * 0.5, b[1] + ux * thin * 0.5),
                map(a[0] - uy * wide * 0.5, a[1] + ux * wide * 0.5),
                ink.0,
                ink.1,
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Lanterns.
// ---------------------------------------------------------------------------

/// A ribbed paper lantern hung from `top`. `fine` adds the fold lines and tassel.
fn lantern(m: &mut Mesh, top: Vec3, radius: f32, height: f32, paper: Ink, fine: bool) {
    let cord = height * 0.22;
    let foot = top - Vec3::Y * (cord + height);
    let (bands, sides) = if fine { (6, 9) } else { (3, 6) };
    let profile: Vec<(f32, f32)> = (0..=bands)
        .map(|i| {
            let t = i as f32 / bands as f32;
            let belly = (PI * t).sin().max(0.0).powf(0.6);
            (radius * (0.52 + 0.48 * belly), height * t)
        })
        .collect();
    lathe(m, foot, &profile, sides, &|band| {
        let t = (band as f32 + 0.5) / bands as f32;
        let heart = 1.0 - (t - 0.42).abs() * 1.1;
        let fold = if band % 2 == 0 { 1.0 } else { 0.86 };
        (
            mix(mix(paper.0, 0x7a1f1c, 0.42), paper.0, heart),
            paper.1 * heart.clamp(0.5, 1.0) * fold,
        )
    });
    let lid = |_: usize| (SOOT, 0.05);
    let crown = [(radius * 0.6, -height * 0.03), (0.0, height * 0.13)];
    lathe(m, top - Vec3::Y * cord, &crown, sides, &lid);
    let base = [(0.0, -height * 0.13), (radius * 0.6, height * 0.03)];
    lathe(m, foot, &base, sides, &lid);
    rope(m, &[top, top - Vec3::Y * cord], 0.035, (SOOT, 0.0));
    let tail = foot - Vec3::Y * height * 0.08;
    let drop = if fine { height * 0.5 } else { height * 0.3 };
    rope(m, &[tail, tail - Vec3::Y * drop], radius * 0.16, THREAD);
    if fine {
        let knot = tail - Vec3::Y * drop * 0.72;
        spark(m, knot, radius * 0.24, (0xffc46a, 0.68));
        let axis = Vec3::new(0.84, 0., 0.54) * radius;
        for side in [-1., 1.] {
            let tip = knot + axis * side * 0.28 - Vec3::Y * height * (0.33 + side * 0.055);
            let w = axis * 0.085;
            face(
                m,
                [knot - w, knot + w, tip + w, tip - w],
                Vec3::new(-0.54, 0., 0.84),
                (0xe34628, 0.26),
            );
        }
    }
}

/// A far lantern reduced to one bright printed diamond.
fn spark(m: &mut Mesh, at: Vec3, radius: f32, ink: Ink) {
    let ring = [Vec3::X, Vec3::Z, -Vec3::X, -Vec3::Z];
    for i in 0..4 {
        let (a, b) = (ring[i] * radius, ring[(i + 1) % 4] * radius);
        for tip in [1.25, -1.25] {
            let end = Vec3::Y * radius * tip;
            face(m, [at + a, at + b, at + end, at + end], a + b + end, ink);
        }
    }
}

/// Lanterns strung along a sagging cord.
fn garland(m: &mut Mesh, a: Vec3, b: Vec3, sag: f32, count: usize, size: f32) {
    rope(m, &hanging(a, b, sag, count + 1), 0.045, (SOOT, 0.1));
    for i in 1..=count {
        let t = i as f32 / (count + 1) as f32;
        let at = a.lerp(b, t) - Vec3::Y * sag * 4.0 * t * (1.0 - t);
        let paper = [LAMP_RED, LAMP_GOLD, LAMP_CREAM][i % 3];
        let swell = [1.0, 0.82, 0.92][i % 3];
        lantern(m, at, size * swell, size * 2.1 * swell, paper, false);
    }
}

/// A squat stone lamp with a lit chamber.
fn stone_lamp(m: &mut Mesh, at: Vec3, scale: f32) {
    let profile = [
        (0.46, 0.0),
        (0.42, 0.22),
        (0.16, 0.34),
        (0.14, 1.1),
        (0.4, 1.28),
        (0.3, 1.36),
        (0.3, 1.82),
        (0.62, 1.84),
        (0.2, 2.16),
        (0.0, 2.42),
    ]
    .map(|(r, y)| (r * scale, y * scale));
    lathe(m, at, &profile, 5, &|band| match band {
        5 => LAMP_GOLD,
        7 | 8 => (STONE_PALE, 0.0),
        _ => (STONE, 0.0),
    });
}

// ---------------------------------------------------------------------------
// Roofs.
// ---------------------------------------------------------------------------

/// How much a roof slope is worked up.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Work {
    /// No slope on this side.
    Absent,
    /// Glazed bed only.
    Plain,
    /// Cover-tile rows.
    Tiled,
    /// Cover tiles, round eave ends, pendants and rafters.
    Dressed,
}

/// A sagging tiled roof centred on its frame. Half extents are `[x, z]`.
struct Roof {
    inner: [f32; 2],
    outer: [f32; 2],
    /// Walls below, where the soffit lands.
    wall: [f32; 2],
    top: f32,
    eave: f32,
    /// How far the corners sweep up.
    lift: f32,
    gable: bool,
    /// Distance between cover-tile rows.
    tile: f32,
    glaze: [u32; 2],
    trim: Ink,
    /// Front `+Z`, right `+X`, back, left.
    work: [Work; 4],
}

impl Roof {
    /// Broad tiles mark roofs that are only ever seen from a distance.
    fn far(&self) -> bool {
        self.tile > 1.0
    }

    fn half(&self, axis: usize, v: f32) -> f32 {
        lerp(self.inner[axis], self.outer[axis], v)
    }

    /// Converts a side's lateral, height and outward depth to local space.
    fn side(side: usize, lateral: f32, y: f32, depth: f32) -> Vec3 {
        match side {
            0 => Vec3::new(lateral, y, depth),
            1 => Vec3::new(depth, y, -lateral),
            2 => Vec3::new(-lateral, y, -depth),
            _ => Vec3::new(-depth, y, lateral),
        }
    }

    /// A point on one slope. `v` runs from ridge to eave.
    fn point(&self, side: usize, lateral: f32, v: f32) -> Vec3 {
        let axis = side % 2;
        let half = self.half(axis, v);
        let u = if half > 1e-4 {
            (lateral / half).clamp(-1.0, 1.0).abs()
        } else {
            0.0
        };
        let drop = 0.36 * v + 0.64 * (1.0 - (1.0 - v).powf(2.1));
        let sweep = if self.gable {
            u.powi(3) * (0.65 + 0.35 * v)
        } else {
            u.powf(3.4) * v * v
        };
        let y = lerp(self.top, self.eave, drop) + self.lift * sweep;
        Self::side(side, lateral, y, self.half(1 - axis, v))
    }

    fn draw(&self, m: &mut Mesh, f: Frame) {
        for side in 0..4 {
            let work = self.work[side];
            if work != Work::Absent {
                self.slope(m, f, side, work);
                // The eave is the flattest part, so it is the last to vanish.
                let (high, low) = (self.point(side, 0.0, 0.7), self.point(side, 0.0, 1.0));
                let fall = low - high;
                let run = Vec3::new(fall.x, 0.0, fall.z);
                let normal = run.normalize_or_zero() * -fall.y + Vec3::Y * run.length();
                if unseen(f.v(low), f.turn * normal) {
                    continue;
                }
                if work >= Work::Tiled {
                    self.tiles(m, f, side, work == Work::Dressed);
                }
                if work == Work::Dressed {
                    self.rafters(m, f, side);
                }
            }
        }
        self.ridges(m, f);
    }

    fn slope(&self, m: &mut Mesh, f: Frame, side: usize, work: Work) {
        let axis = side % 2;
        let (across, down) = match work {
            Work::Dressed => (8, 3),
            Work::Tiled if self.far() => (if self.gable { 4 } else { 6 }, 2),
            Work::Tiled => (6, 3),
            _ => (4, 2),
        };
        let out = f.turn * Self::side(side, 0.0, 1.6, 1.0);
        let at = |i: usize, v: f32| {
            let u = i as f32 / across as f32 * 2.0 - 1.0;
            self.point(side, u * self.half(axis, v), v)
        };
        for i in 0..across {
            for j in 0..down {
                let (v0, v1) = (j as f32 / down as f32, (j + 1) as f32 / down as f32);
                let tone = mix(self.glaze[0], self.glaze[1], 0.28 * v0);
                let quad = [at(i, v1), at(i + 1, v1), at(i + 1, v0), at(i, v0)].map(|p| f.v(p));
                face(m, quad, out, (tone, 0.04));
            }
            // Fascia and lamplit soffit.
            let (a, b) = (at(i, 1.0), at(i + 1, 1.0));
            let thick = Vec3::Y * 0.2;
            let front = f.turn * Self::side(side, 0.0, 0.0, 1.0);
            let fascia = [a - thick, b - thick, b, a].map(|p| f.v(p));
            face(m, fascia, front, self.trim);
            let wall = |i: usize| {
                let u = i as f32 / across as f32 * 2.0 - 1.0;
                Self::side(
                    side,
                    u * self.wall[axis],
                    self.eave + 0.12,
                    self.wall[1 - axis],
                )
            };
            if work == Work::Plain {
                continue;
            }
            let soffit = [a - thick, b - thick, wall(i + 1), wall(i)].map(|p| f.v(p));
            face(m, soffit, -Vec3::Y, UNDERLIGHT);
        }
        // Close the triangular ends of gables and lean-to roofs.
        if self.gable {
            for end in [-1.0_f32, 1.0] {
                let lateral = end * self.wall[axis];
                for j in 0..down {
                    let a = self.point(side, lateral, j as f32 / down as f32);
                    let b = self.point(side, lateral, (j + 1) as f32 / down as f32);
                    let floor = self.eave - 0.05;
                    let (c, d) = (
                        Vec3::new(b.x, floor.min(b.y), b.z),
                        Vec3::new(a.x, floor, a.z),
                    );
                    let normal = f.turn * Self::side(side, end, 0.0, 0.0);
                    face(m, [a, b, c, d].map(|p| f.v(p)), normal, (PLASTER, 0.03));
                }
            }
        }
    }

    /// Rows of rounded cover tiles, finished with a disc over each eave.
    fn tiles(&self, m: &mut Mesh, f: Frame, side: usize, dressed: bool) {
        let axis = side % 2;
        let reach = self.outer[axis];
        let count = (2.0 * reach / self.tile).floor() as usize;
        let parts = if dressed { 3 } else { 2 };
        let r = self.tile * 0.2;
        let lateral = Self::side(side, 1.0, 0.0, 0.0);
        let out = Self::side(side, 0.0, 0.0, 1.0);
        for i in 0..count {
            let s = (i as f32 + 0.5 - count as f32 * 0.5) * self.tile;
            let spread = self.outer[axis] - self.inner[axis];
            let start = if spread > 1e-3 {
                ((s.abs() - self.inner[axis]) / spread).clamp(0.0, 1.0)
            } else {
                0.0
            };
            if start > 0.9 {
                continue;
            }
            let at = |k: usize| self.point(side, s, lerp(start, 1.0, k as f32 / parts as f32));
            for k in 0..parts {
                let (a, b) = (at(k), at(k + 1));
                let crown = Vec3::Y * r * 1.5;
                if self.far() {
                    // One raised ribbon reads as a tile row from here.
                    let (w, up) = (lateral * r * 0.9, crown * 0.6);
                    let quad = [a - w + up, b - w + up, b + w + up, a + w + up].map(|p| f.v(p));
                    let normal = f.turn * (out * 0.5 + Vec3::Y);
                    face(m, quad, normal, (self.glaze[1], 0.05));
                    continue;
                }
                for hand in [-1.0, 1.0] {
                    let foot = lateral * r * hand;
                    let quad = [a + foot, b + foot, b + crown, a + crown].map(|p| f.v(p));
                    let tone = if hand > 0.0 {
                        self.glaze[1]
                    } else {
                        mix(self.glaze[1], self.glaze[0], 0.35)
                    };
                    let normal = f.turn * (lateral * hand + Vec3::Y * 0.6);
                    face(m, quad, normal, (tone, 0.05));
                }
            }
            if !dressed {
                continue;
            }
            let heart = at(parts) + out * 0.04 + Vec3::Y * r * 0.15;
            let rim = |k: usize| {
                let angle = k as f32 / 6.0 * TAU;
                f.v(heart + (lateral * angle.cos() + Vec3::Y * angle.sin()) * r * 1.35)
            };
            let disc = (mix(self.glaze[1], 0xa9c4d8, 0.35), 0.08);
            let normal = f.turn * out;
            face(m, [rim(0), rim(1), rim(2), rim(3)], normal, disc);
            face(m, [rim(3), rim(4), rim(5), rim(0)], normal, disc);
            if i + 1 < count {
                let a = heart + lateral * r;
                let b = self.point(side, s + self.tile, 1.0) + out * 0.04 - lateral * r;
                let tip = (a + b) * 0.5 - Vec3::Y * r * 2.2;
                let drip = [a, b, tip, tip].map(|p| f.v(p));
                face(m, drip, normal, (self.glaze[1], 0.04));
            }
        }
    }

    fn rafters(&self, m: &mut Mesh, f: Frame, side: usize) {
        let axis = side % 2;
        let count = (2.0 * self.wall[axis] / 0.78).floor().max(1.0) as usize;
        let lateral = Self::side(side, 0.075, 0.0, 0.0);
        for i in 0..count {
            let s = (i as f32 + 0.5 - count as f32 * 0.5) * 0.78;
            let tip = self.point(side, s, 0.97) - Vec3::Y * 0.24;
            let root = Self::side(side, s, self.eave + 0.06, self.wall[1 - axis]);
            let depth = Vec3::Y * 0.13;
            let ink = (VERMILION, 0.3);
            let under = [
                root - lateral - depth,
                root + lateral - depth,
                tip + lateral - depth,
                tip - lateral - depth,
            ];
            face(m, under.map(|p| f.v(p)), -Vec3::Y, ink);
            for hand in [-1.0, 1.0] {
                let edge = lateral * hand;
                let cheek = [
                    root + edge - depth,
                    tip + edge - depth,
                    tip + edge,
                    root + edge,
                ];
                face(m, cheek.map(|p| f.v(p)), f.turn * edge, ink);
            }
        }
    }

    /// Ridge, hips and their upturned horns.
    fn ridges(&self, m: &mut Mesh, f: Frame) {
        let dressed = self.work.contains(&Work::Dressed);
        let widest = if self.inner[1] > 0.0 { 0.6 } else { 0.4 };
        let thick = (self.tile * 0.6).clamp(0.2, widest);
        let steps = match (dressed, self.far()) {
            (true, _) => 6,
            (false, false) => 4,
            (false, true) => 3,
        };
        let cap = (mix(self.glaze[1], 0x8fb0c8, 0.22), 0.05);
        if self.inner[1] < 1e-3 && self.inner[0] > 1e-3 && self.work[2] != Work::Absent {
            let reach = self.inner[0];
            let crown = |u: f32| self.point(0, u * reach, 0.0) + Vec3::Y * thick * 0.45;
            let spine: Vec<_> = (0..=steps)
                .map(|i| {
                    let u = i as f32 / steps as f32 * 2.0 - 1.0;
                    (f.v(crown(u)), thick, thick * 1.5)
                })
                .collect();
            crest(m, &spine, cap);
            if dressed {
                let cord: Vec<_> = spine
                    .iter()
                    .map(|&(p, _, _)| (p + Vec3::Y * thick * 0.85, thick * 0.5, thick * 0.3))
                    .collect();
                crest(m, &cord, self.trim);
            }
            for end in [-1.0_f32, 1.0] {
                let root = crown(end);
                let horn = [
                    (-0.1, 0.0, 1.0, 1.6),
                    (0.55, 0.5, 0.9, 1.35),
                    (0.95, 1.6, 0.65, 0.95),
                    (0.5, 2.7, 0.4, 0.6),
                    (-0.2, 3.1, 0.16, 0.2),
                ]
                .map(|(x, y, w, h)| {
                    let at = root + Vec3::new(end * x, y, 0.0) * thick;
                    (f.v(at), w * thick, h * thick)
                });
                let ink = (mix(self.trim.0, GOLD.0, 0.5), 0.2);
                if dressed {
                    sweep(m, &horn, ink);
                } else {
                    sweep(m, &[horn[0], horn[2], horn[4]], ink);
                }
            }
        }
        for side in 0..4 {
            let next = (side + 1) % 4;
            if self.work[side] == Work::Absent {
                continue;
            }
            if self.gable {
                // Barge boards on the open ends.
                for end in [-1.0_f32, 1.0] {
                    let axis = side % 2;
                    let parts = (steps / 2).max(2);
                    let board: Vec<_> = (0..=parts)
                        .map(|i| {
                            let v = i as f32 / parts as f32;
                            let lateral = end * (self.half(axis, v) - 0.04);
                            let at = self.point(side, lateral, v) - Vec3::Y * 0.06;
                            (f.v(at), 0.14, 0.4)
                        })
                        .collect();
                    if self.far() {
                        let edge: Vec<_> = board.iter().map(|b| b.0).collect();
                        rope(m, &edge, 0.4, self.trim);
                    } else {
                        sweep(m, &board, self.trim);
                    }
                }
            } else if self.work[next] != Work::Absent {
                let parts = if self.far() { 2 } else { 4 };
                let mut hip: Vec<_> = (0..=parts)
                    .map(|i| {
                        let v = i as f32 / parts as f32;
                        let at = self.point(side, self.half(side % 2, v), v);
                        (f.v(at + Vec3::Y * thick * 0.3), thick * 0.8, thick)
                    })
                    .collect();
                if let [.., before, last] = hip[..] {
                    let away = (last.0 - before.0) * Vec3::new(1.0, 0.0, 1.0);
                    let away = away.normalize_or(Vec3::X) * thick;
                    let rise = Vec3::Y * thick;
                    hip.push((last.0 + away * 0.8 + rise * 0.6, thick * 0.6, thick * 0.8));
                    hip.push((last.0 + away * 1.1 + rise * 1.8, thick * 0.2, thick * 0.25));
                }
                crest(m, &hip, cap);
            }
        }
    }
}

/// An undulating bell-shaped gable over an entrance, facing `+Z`.
fn bell_gable(m: &mut Mesh, f: Frame, half: f32, rise: f32, depth: f32, glaze: [u32; 2]) {
    let parts = 14;
    let crest = |i: usize| {
        let u = i as f32 / parts as f32 * 2.0 - 1.0;
        let bell = (-(u * 2.1).powi(2)).exp();
        let flare = 0.2 * u.abs().powi(5);
        (u * half, rise * (bell + flare))
    };
    for i in 0..parts {
        let (a, b) = (crest(i), crest(i + 1));
        let quad = [
            f.p(a.0, a.1, depth),
            f.p(b.0, b.1, depth),
            f.p(b.0, b.1, 0.0),
            f.p(a.0, a.1, 0.0),
        ];
        let tone = glaze[i % 2];
        face(m, quad, Vec3::Y, (tone, 0.05));
        let base = -0.35;
        let fill = [
            f.p(a.0, base, depth - 0.3),
            f.p(b.0, base, depth - 0.3),
            f.p(b.0, b.1, depth - 0.3),
            f.p(a.0, a.1, depth - 0.3),
        ];
        face(m, fill, f.dir(0.0, 0.0, 1.0), (LACQUER, 0.22));
    }
    for (drop, push, width, height, ink) in [
        (0.0, 0.05, 0.3, 0.42, (glaze[1], 0.1)),
        (0.42, 0.0, 0.22, 0.2, GOLD),
    ] {
        let edge: Vec<_> = (0..=parts)
            .map(|i| {
                let (x, y) = crest(i);
                (
                    f.p(x * (1.0 - drop * 0.05), y - drop, depth + push),
                    width,
                    height,
                )
            })
            .collect();
        sweep(m, &edge, ink);
    }
    // A gilt flame jewel under the crest.
    let jewel = f.at(0.0, rise * 0.36, depth - 0.22);
    for (w, h, ink) in [(0.62, 0.8, GOLD), (0.36, 0.5, GILT)] {
        let z = if w > 0.5 { 0.0 } else { 0.05 };
        face(
            m,
            [
                jewel.p(-w, 0.0, z),
                jewel.p(0.0, -h * 0.6, z),
                jewel.p(w, 0.0, z),
                jewel.p(0.0, h, z),
            ],
            f.dir(0.0, 0.0, 1.0),
            ink,
        );
    }
}

// ---------------------------------------------------------------------------
// Windows, cloth and signs.
// ---------------------------------------------------------------------------

/// Lattice patterns, each a different joiner's hand.
#[derive(Clone, Copy)]
enum Lattice {
    Grid,
    Slats,
    Diamond,
    Nested,
    Cross,
}

/// Lit paper behind timber lattice, filling `[x0, y0, x1, y1]`.
fn window(m: &mut Mesh, f: Frame, r: [f32; 4], lattice: Lattice, dice: &mut Dice) {
    let [x0, y0, x1, y1] = r;
    let (w, h) = (x1 - x0, y1 - y0);
    // One room in eight is asleep, which keeps the lit ones precious.
    let asleep = dice.roll() < 0.125;
    let paper = if asleep {
        (0x50607c, 0.42)
    } else {
        dice.pick(&[PAPER, PAPER, PAPER_PALE, PAPER_DEEP], PAPER)
    };
    for i in 0..2 {
        for j in 0..3 {
            let (a, b) = (i as f32 / 2.0, j as f32 / 3.0);
            let cell = [
                x0 + w * a,
                y0 + h * b,
                x0 + w * (a + 0.5),
                y0 + h * (b + 1.0 / 3.0),
            ];
            let fade = [1.0, 0.94, 0.8][j] * dice.span(0.9, 1.06);
            let dusk = if asleep { 0x26324c } else { 0xb8492c };
            let tone = mix(paper.0, dusk, [0.0, 0.1, 0.32][j]);
            f.panel(m, cell, 0.03, (tone, paper.1 * fade));
        }
    }
    if !asleep && dice.roll() < 0.42 && h > 1.2 {
        shadow_play(m, f.at(x0 + w * dice.span(0.3, 0.7), y0, 0.045), h, dice);
    }
    let bar = (mix(TIMBER, SOOT, 0.3), 0.04);
    let across = (w / 0.36).round().max(2.0) as usize;
    let z = 0.075;
    match lattice {
        Lattice::Grid => {
            let rows = (h / 0.42).round().max(2.0) as usize;
            for i in 1..across {
                let x = x0 + w * i as f32 / across as f32;
                f.panel(m, [x - 0.022, y0, x + 0.022, y1], z, bar);
            }
            for j in 1..rows {
                let y = y0 + h * j as f32 / rows as f32;
                f.panel(m, [x0, y - 0.022, x1, y + 0.022], z, bar);
            }
        }
        Lattice::Slats => {
            let count = across * 2;
            for i in 1..count {
                let x = x0 + w * i as f32 / count as f32;
                f.slat(m, [x - 0.03, y0, x + 0.03, y1], [0.03, 0.12], bar);
            }
            f.panel(m, [x0, y0 + h * 0.62, x1, y0 + h * 0.67], 0.125, bar);
        }
        Lattice::Diamond => {
            let cols = (w / 0.62).round().max(2.0) as usize;
            let rows = (h / 0.62).round().max(2.0) as usize;
            let (cw, ch) = (w / cols as f32, h / rows as f32);
            for i in 0..cols {
                for j in 0..rows {
                    let (x, y) = (x0 + cw * i as f32, y0 + ch * j as f32);
                    f.line(m, [x, y], [x + cw, y + ch], 0.04, z, bar);
                    f.line(m, [x, y + ch], [x + cw, y], 0.04, z + 0.005, bar);
                }
            }
        }
        Lattice::Nested => {
            for k in 0..3 {
                let inset = 0.12 + k as f32 * (w.min(h) * 0.15);
                let (a, b, c, d) = (x0 + inset, y0 + inset, x1 - inset, y1 - inset);
                if c - a < 0.1 || d - b < 0.1 {
                    break;
                }
                f.line(m, [a, b], [c, b], 0.045, z, bar);
                f.line(m, [a, d], [c, d], 0.045, z, bar);
                f.line(m, [a, b], [a, d], 0.045, z, bar);
                f.line(m, [c, b], [c, d], 0.045, z, bar);
            }
            let (cx, cy) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5);
            f.line(m, [x0, cy], [x1, cy], 0.04, z, bar);
            f.line(m, [cx, y0], [cx, y1], 0.04, z, bar);
        }
        Lattice::Cross => {
            for t in [0.25, 0.5, 0.75] {
                let x = x0 + w * t;
                f.panel(m, [x - 0.03, y0, x + 0.03, y1], z, bar);
            }
            for t in [0.3, 0.72, 0.8] {
                let y = y0 + h * t;
                f.panel(m, [x0, y - 0.025, x1, y + 0.025], z, bar);
            }
        }
    }
    let frame = (OAK, 0.1);
    f.board(m, [x0 - 0.08, y0 - 0.1, x1 + 0.08, y0], [0.0, 0.17], frame);
    f.board(m, [x0 - 0.08, y1, x1 + 0.08, y1 + 0.09], [0.0, 0.15], frame);
}

/// Someone, or something feathered, on the other side of the paper.
fn shadow_play(m: &mut Mesh, f: Frame, h: f32, dice: &mut Dice) {
    let ink = (0x7c3420, 0.75);
    match (dice.roll() * 3.0) as u32 {
        0 => {
            f.line(m, [0.0, 0.0], [0.0, h * 0.42], 0.52, 0.0, ink);
            f.line(m, [-0.1, h * 0.42], [0.1, h * 0.6], 0.24, 0.002, ink);
            f.line(m, [-0.2, h * 0.6], [0.16, h * 0.66], 0.1, 0.003, ink);
        }
        1 => {
            f.line(m, [0.0, 0.0], [0.0, 0.34], 0.26, 0.0, ink);
            f.line(m, [0.0, 0.3], [0.18, h * 0.5], 0.04, 0.001, ink);
            f.line(m, [0.1, h * 0.38], [-0.22, h * 0.6], 0.035, 0.002, ink);
            f.line(m, [0.17, h * 0.48], [0.4, h * 0.62], 0.03, 0.003, ink);
        }
        _ => {
            let y = h * 0.5;
            f.line(m, [-0.4, y], [0.4, y], 0.035, 0.0, ink);
            for (x, s) in [(-0.2, 1.0), (0.16, -1.0)] {
                f.line(
                    m,
                    [x - 0.12 * s, y + 0.08],
                    [x + 0.08 * s, y + 0.2],
                    0.13,
                    0.001,
                    ink,
                );
                f.line(
                    m,
                    [x + 0.06 * s, y + 0.2],
                    [x + 0.18 * s, y + 0.23],
                    0.05,
                    0.002,
                    ink,
                );
            }
        }
    }
}

/// A round window with a plum branch across the moon of paper.
fn moon_window(m: &mut Mesh, f: Frame, x: f32, y: f32, radius: f32) {
    let spot = f.at(x, y, 0.0);
    let parts = 20;
    let rim = |i: usize, r: f32, z: f32| {
        let a = i as f32 / parts as f32 * TAU;
        spot.p(a.cos() * r, a.sin() * r, z)
    };
    for i in 0..parts {
        let heart = spot.p(0.0, -radius * 0.2, 0.03);
        let (a, b) = (rim(i, radius, 0.03), rim(i + 1, radius, 0.03));
        m.tri(heart, a, b, PAPER_PALE.0, 1.2);
        let ring = [
            rim(i, radius, 0.14),
            rim(i, radius * 1.16, 0.1),
            rim(i + 1, radius * 1.16, 0.1),
            rim(i + 1, radius, 0.14),
        ];
        m.quad(ring[0], ring[1], ring[2], ring[3], LACQUER, 0.25);
    }
    let twig = (SOOT, 0.1);
    let r = radius;
    spot.line(
        m,
        [-0.9 * r, -0.3 * r],
        [0.1 * r, 0.05 * r],
        0.1 * r,
        0.05,
        twig,
    );
    spot.line(
        m,
        [0.05 * r, 0.02 * r],
        [0.75 * r, 0.5 * r],
        0.06 * r,
        0.052,
        twig,
    );
    spot.line(
        m,
        [-0.3 * r, -0.1 * r],
        [-0.2 * r, 0.6 * r],
        0.05 * r,
        0.054,
        twig,
    );
    for (px, py) in [
        (-0.2, 0.6),
        (0.3, 0.2),
        (0.74, 0.5),
        (-0.28, 0.25),
        (0.5, 0.36),
    ] {
        let at = [px * r, py * r];
        spot.line(
            m,
            [at[0] - 0.07 * r, at[1]],
            [at[0] + 0.07 * r, at[1]],
            0.14 * r,
            0.056,
            (VERMILION, 0.8),
        );
    }
}

/// Split door curtains carrying one brushed character.
fn curtain(m: &mut Mesh, f: Frame, r: [f32; 4], cloth: u32, mark: Glyph) {
    let [x0, y0, x1, y1] = r;
    f.panel(m, [x0, 0.1, x1, y1 + 0.3], 0.02, (0xd8742f, 0.95));
    f.panel(m, [x0, 0.1, x1, 0.9], 0.025, (0x8a3d22, 0.75));
    let strips = 4;
    let w = (x1 - x0) / strips as f32;
    for i in 0..strips {
        let a = x0 + w * i as f32 + 0.03;
        let b = a + w - 0.06;
        let sway = [0.1, 0.22, 0.14, 0.26][i % 4];
        let middle = lerp(y1, y0, 0.55);
        let quad = |ya: f32, yb: f32, za: f32, zb: f32| {
            [
                f.p(a, yb, zb),
                f.p(b, yb, zb),
                f.p(b, ya, za),
                f.p(a, ya, za),
            ]
        };
        let front = f.dir(0.0, 0.0, 1.0);
        face(m, quad(y1, middle, 0.18, 0.2), front, (cloth, 0.2));
        let low = mix(cloth, SOOT, 0.2);
        face(m, quad(middle, y0, 0.2, 0.18 + sway), front, (low, 0.2));
    }
    f.board(m, [x0, y1 - 0.04, x1, y1 + 0.06], [0.1, 0.24], (OAK, 0.1));
    let size = ((y1 - y0) * 0.72).min((x1 - x0) * 0.84);
    let (gx, gy) = ((x0 + x1 - size) * 0.5, y1 - size - 0.14);
    let map = |u: f32, v: f32| f.p(gx + u * size, gy + v * size, 0.25);
    glyph(m, mark, &map, 0.13, CLOTH_CREAM);
}

/// A carved board with brushed characters, read across or down.
fn sign(m: &mut Mesh, f: Frame, marks: &[Glyph], size: f32, down: bool, inks: [Ink; 2]) {
    let count = marks.len().max(1) as f32;
    let (w, h) = if down {
        (size * 1.25, size * (count * 1.08 + 0.25))
    } else {
        (size * (count * 1.1 + 0.35), size * 1.25)
    };
    f.block(m, [0.0, 0.0, 0.0], [w, h, 0.14], inks[0]);
    let edge = GOLD;
    let t = 0.05 * size.max(0.8);
    for z in [0.07_f32, -0.07] {
        let side = if z > 0.0 { f } else { f.yaw(PI) };
        side.panel(m, [-w / 2.0, h / 2.0 - t, w / 2.0, h / 2.0], 0.08, edge);
        side.panel(m, [-w / 2.0, -h / 2.0, w / 2.0, t - h / 2.0], 0.08, edge);
        side.panel(m, [-w / 2.0, -h / 2.0, t - w / 2.0, h / 2.0], 0.08, edge);
        side.panel(m, [w / 2.0 - t, -h / 2.0, w / 2.0, h / 2.0], 0.08, edge);
        for (i, mark) in marks.iter().enumerate() {
            let step = (i as f32 - (count - 1.0) * 0.5) * size * 1.08;
            let (cx, cy) = if down { (0.0, -step) } else { (step, 0.0) };
            let map = |u: f32, v: f32| {
                side.p(
                    cx + (u - 0.5) * size * 0.9,
                    cy + (v - 0.5) * size * 0.9,
                    0.09,
                )
            };
            glyph(m, mark, &map, 0.12, inks[1]);
        }
    }
}

/// A tall festival banner on a pole, lettering printed through the cloth.
fn banner(m: &mut Mesh, f: Frame, height: f32, marks: &[Glyph], cloth: Ink, ink: Ink) {
    m.beam(f.p(0.0, 0.0, 0.0), f.p(0.0, height, 0.0), 0.06, OAK, 0.05);
    let arm = height - 0.25;
    m.beam(f.p(-0.12, arm, 0.0), f.p(1.22, arm, 0.0), 0.035, OAK, 0.05);
    spark(m, f.p(0.0, height + 0.16, 0.0), 0.15, GILT);
    let phase = f.origin.x * 0.7 + f.origin.z * 1.3;
    let (top, foot) = (arm - 0.05, height * 0.26);
    let drape = |x: f32, y: f32, off: f32| {
        let fall = (top - y) / (top - foot);
        let wave = (fall * 6.0 + phase).sin() * 0.16 * fall * (0.35 + x * 0.65);
        f.p(x, y + 0.05 * x * fall, wave + off)
    };
    let parts = 8;
    for i in 0..parts {
        let a = lerp(top, foot, i as f32 / parts as f32);
        let b = lerp(top, foot, (i + 1) as f32 / parts as f32);
        let tone = if i == 0 || i + 1 == parts {
            (mix(cloth.0, SOOT, 0.45), cloth.1)
        } else {
            cloth
        };
        for (x0, x1) in [(0.1, 0.6), (0.6, 1.12)] {
            let quad = [
                drape(x0, b, 0.0),
                drape(x1, b, 0.0),
                drape(x1, a, 0.0),
                drape(x0, a, 0.0),
            ];
            face(m, quad, f.dir(0.0, 0.0, 1.0), tone);
        }
    }
    let size = 0.84;
    for (i, mark) in marks.iter().enumerate() {
        let y = top - 0.75 - size - i as f32 * size * 1.18;
        for off in [0.03, -0.03] {
            let map = |u: f32, v: f32| drape(0.19 + u * size, y + v * size, off);
            glyph(m, mark, &map, 0.13, ink);
        }
    }
}

/// A striped awning reaching `+Z` with a scalloped hem.
fn awning(m: &mut Mesh, f: Frame, width: f32, reach: f32, drop: f32, stripes: [u32; 2]) {
    let count = (width / 0.42).round().max(3.0) as usize;
    let w = width / count as f32;
    for i in 0..count {
        let a = i as f32 * w - width * 0.5;
        let b = a + w;
        let ink = (stripes[i % 2], 0.2);
        let quad = [
            f.p(a, -drop, reach),
            f.p(b, -drop, reach),
            f.p(b, 0.0, 0.0),
            f.p(a, 0.0, 0.0),
        ];
        face(m, quad, Vec3::Y, ink);
        let hem = [
            f.p(a, -drop, reach),
            f.p(b, -drop, reach),
            f.p(b - w * 0.22, -drop - 0.26, reach + 0.02),
            f.p(a + w * 0.22, -drop - 0.26, reach + 0.02),
        ];
        face(m, hem, f.dir(0.0, 0.0, 1.0), ink);
    }
}

/// The Saint's porcelain mask, centred on its frame and facing `+Z`.
fn mask(m: &mut Mesh, f: Frame, size: f32, grid: usize) {
    let surface = |u: f32, v: f32, off: f32| {
        let width = 0.78 * (1.0 - v.abs().powf(2.6)).max(0.0).sqrt() * (1.0 + 0.14 * v);
        let ridge = 0.14 * (-(u / 0.17).powi(2)).exp() * smooth((v + 0.4) * 3.0);
        let ridge = ridge * smooth((0.55 - v) * 2.5);
        let depth = 0.44 * (1.0 - 0.9 * u * u) * (1.0 - 0.75 * v * v) + ridge + off;
        f.p(u * width * size, v * 1.08 * size, depth * size)
    };
    let front = f.dir(0.0, 0.0, 1.0);
    let step = 2.0 / grid as f32;
    for i in 0..grid {
        for j in 0..grid {
            let (u, v) = (i as f32 * step - 1.0, j as f32 * step - 1.0);
            let quad = [
                surface(u, v, 0.0),
                surface(u + step, v, 0.0),
                surface(u + step, v + step, 0.0),
                surface(u, v + step, 0.0),
            ];
            face(
                m,
                quad,
                front,
                (mix(0xc9bfc4, 0xfff4dc, 0.5 + 0.5 * v), 0.5),
            );
        }
    }
    let dark = (0x120d18, 0.3);
    for hand in [-1.0_f32, 1.0] {
        for i in 0..5 {
            let arc = |t: f32| {
                let u = hand * lerp(0.2, 0.78, t);
                let bend = 0.12 - 0.1 * (PI * t).sin() + 0.1 * t;
                (u, bend, 0.11 * (PI * t).sin())
            };
            let (a, b) = (arc(i as f32 / 5.0), arc((i + 1) as f32 / 5.0));
            let quad = [
                surface(a.0, a.1, 0.03),
                surface(b.0, b.1, 0.03),
                surface(b.0, b.1 + b.2, 0.03),
                surface(a.0, a.1 + a.2, 0.03),
            ];
            face(m, quad, front, dark);
        }
    }
    let red = (THREAD.0, 0.8);
    // Brow mark, mouth and the red thread running down one cheek.
    for (a, b, [wx, wy]) in [
        ([0.0, 0.5], [0.0, 0.82], [0.055, 0.0]),
        ([-0.2, -0.5], [0.2, -0.5], [0.0, 0.035]),
        ([0.52, 0.02], [0.46, -0.42], [0.025, 0.0]),
    ] {
        let quad = [
            surface(a[0] - wx, a[1] - wy, 0.04),
            surface(a[0] + wx, a[1] - wy, 0.04),
            surface(b[0] + wx, b[1] + wy, 0.04),
            surface(b[0] - wx, b[1] + wy, 0.04),
        ];
        face(m, quad, front, red);
    }
}

// ---------------------------------------------------------------------------
// Shop rows.
// ---------------------------------------------------------------------------

/// One storey. `bays` reads left to right:
/// `g` grid, `s` slats, `d` diamond, `r` nested, `x` cross, `o` moon window,
/// `n` curtained door, `#` plank shutters, `.` plain plaster.
///
/// Fields are bays, height, a lean-to roof over the front, and a balcony.
/// A tuple keeps the building lists below readable as tables.
struct Storey(&'static str, f32, bool, bool);

struct Shop {
    frame: Frame,
    width: f32,
    depth: f32,
    storeys: &'static [Storey],
    glaze: [u32; 2],
    wall: u32,
    cloth: u32,
    marks: &'static [Glyph],
    hip: bool,
    /// Close to the court, so it earns full joinery.
    near: bool,
}

/// Upper storeys step back by this much.
const SETBACK: f32 = 0.5;

fn shop(m: &mut Mesh, s: &Shop) {
    let seed = (s.frame.origin.x * 31.0 + s.frame.origin.z * 17.0 + 4000.0) as u32;
    let mut dice = Dice::new(seed);
    let half = s.width * 0.5;
    let mut floor = 0.0;
    let mut back = 0.0;
    s.frame.block(
        m,
        [0.0, 0.12, -s.depth * 0.5 + 0.2],
        [s.width + 0.2, 0.24, s.depth + 0.5],
        (STONE, 0.02),
    );
    for (level, st) in s.storeys.iter().enumerate() {
        let f = s.frame.at(0.0, floor, -back);
        let depth = s.depth - back;
        // Ground floors sit in lantern light; upper walls cool toward moonlight.
        let warmth = if level == 0 { 0.16 } else { 0.05 };
        let wall = if level == 0 {
            mix(s.wall, 0x7a4630, 0.35)
        } else {
            s.wall
        };
        f.block(
            m,
            [0.0, st.1 * 0.5, -depth * 0.5],
            [s.width, st.1, depth],
            (wall, warmth),
        );
        bays(m, f, s, st, level, &mut dice);
        flanks(m, f, s.width, depth, st.1);
        if st.3 {
            balcony(m, f.at(0.0, 0.3, 0.0), s.width, s.near);
        }
        if st.2 {
            let next = if level + 1 < s.storeys.len() {
                SETBACK
            } else {
                0.0
            };
            let roof = Roof {
                inner: [half + 0.1, 0.0],
                outer: [half + 0.22, 1.25 + next],
                wall: [half, next],
                top: 0.42,
                eave: -0.48,
                lift: 0.24,
                gable: true,
                tile: if s.near { 0.56 } else { 1.05 },
                glaze: s.glaze,
                trim: (LACQUER, 0.16),
                work: [
                    if s.near { Work::Dressed } else { Work::Tiled },
                    Work::Absent,
                    Work::Absent,
                    Work::Absent,
                ],
            };
            roof.draw(m, f.at(0.0, st.1, -next));
            let count = st.0.len().max(1);
            for i in 0..=count {
                if !s.near && i % 2 == 1 {
                    continue;
                }
                let x = (i as f32 / count as f32 - 0.5) * (s.width - 0.5);
                let paper = [LAMP_RED, LAMP_CREAM, LAMP_GOLD][(i + level) % 3];
                let grow = dice.span(0.9, 1.12);
                let at = f.p(x, st.1 - 0.6, 0.98);
                lantern(m, at, 0.27 * grow, 0.62 * grow, paper, false);
            }
        }
        floor += st.1;
        if level + 1 < s.storeys.len() {
            back += SETBACK;
        }
    }
    let depth = s.depth - back;
    let deep = depth * 0.5;
    let roof = Roof {
        inner: if s.hip {
            [(half - deep * 0.72).max(half * 0.34), 0.0]
        } else {
            [half + 0.42, 0.0]
        },
        outer: if s.hip {
            [half + 1.0, deep + 1.15]
        } else {
            [half + 0.34, deep + 1.15]
        },
        wall: [half, deep],
        top: deep * 0.82 + 0.4,
        eave: -0.22,
        lift: if s.hip { 0.95 } else { 0.5 },
        gable: !s.hip,
        tile: if s.near { 0.62 } else { 1.15 },
        glaze: s.glaze,
        trim: (mix(LACQUER, TIMBER, 0.35), 0.1),
        work: if s.near {
            let end = if s.hip { Work::Tiled } else { Work::Absent };
            [Work::Dressed, end, Work::Plain, end]
        } else {
            let end = if s.hip { Work::Plain } else { Work::Absent };
            [Work::Tiled, end, Work::Plain, end]
        },
    };
    roof.draw(m, s.frame.at(0.0, floor, -back - deep));
    if !s.marks.is_empty() {
        let ground = s.storeys.first().map_or(3.5, |st| st.1);
        let hand = if seed.is_multiple_of(2) { 1.0 } else { -1.0 };
        let size = 0.78;
        let tall = size * (s.marks.len() as f32 * 1.08 + 0.25);
        let y = if s.storeys.len() > 1 {
            ground + 0.9 + tall * 0.5
        } else {
            ground - 1.0
        };
        let post = s.frame.at(hand * (half - 0.45), y, 0.72);
        sign(
            m,
            post.yaw(FRAC_PI_2),
            s.marks,
            size,
            true,
            [(0x2a1a22, 0.1), GILT],
        );
        let arm = tall * 0.5 + 0.08;
        m.beam(
            post.p(0.0, arm, 0.6),
            post.p(0.0, arm, -1.3),
            0.05,
            OAK,
            0.05,
        );
    }
}

fn bays(m: &mut Mesh, f: Frame, s: &Shop, st: &Storey, level: usize, dice: &mut Dice) {
    let half = s.width * 0.5;
    let count = st.0.len().max(1) as f32;
    let pitch = s.width / count;
    let post = (if level == 0 { LACQUER } else { TIMBER }, 0.12);
    let head = st.1 - if st.2 { 0.62 } else { 0.42 };
    for (i, kind) in st.0.chars().enumerate() {
        let a = i as f32 * pitch - half + 0.2;
        let b = a + pitch - 0.4;
        let sill = if level == 0 { 0.95 } else { 0.72 };
        let lattice = match kind {
            'g' => Some(Lattice::Grid),
            's' => Some(Lattice::Slats),
            'd' => Some(Lattice::Diamond),
            'r' => Some(Lattice::Nested),
            'x' => Some(Lattice::Cross),
            _ => None,
        };
        if let Some(lattice) = lattice {
            window(m, f, [a, sill, b, head], lattice, dice);
            // Panelled apron below the sill.
            f.board(m, [a, 0.26, b, sill - 0.14], [0.0, 0.08], (OAK, 0.1));
            let middle = (a + b) * 0.5;
            for x in [lerp(a, middle, 0.5), middle, lerp(middle, b, 0.5)] {
                f.panel(
                    m,
                    [x - 0.02, 0.26, x + 0.02, sill - 0.14],
                    0.09,
                    (SOOT, 0.0),
                );
            }
            continue;
        }
        match kind {
            'n' => {
                let mark = s
                    .marks
                    .get(i % s.marks.len().max(1))
                    .copied()
                    .unwrap_or(G_LAMP);
                curtain(m, f, [a, 1.3, b, head], s.cloth, mark);
            }
            '#' => {
                let planks = ((b - a) / 0.34).round().max(2.0) as usize;
                let w = (b - a) / planks as f32;
                for k in 0..planks {
                    let x = a + w * k as f32;
                    let tone = mix(OAK, TIMBER, dice.roll());
                    f.panel(m, [x + 0.015, 0.2, x + w - 0.015, head], 0.07, (tone, 0.08));
                }
                for y in [0.7, head - 0.5] {
                    f.board(m, [a, y, b, y + 0.12], [0.07, 0.13], (TIMBER, 0.1));
                }
            }
            'o' => {
                let radius = ((b - a) * 0.42).min((head - 0.4) * 0.42);
                moon_window(m, f, (a + b) * 0.5, head * 0.54, radius);
            }
            _ => {
                f.line(m, [a, 0.3], [b, head], 0.1, 0.05, (TIMBER, 0.06));
            }
        }
    }
    for i in 0..=st.0.len() {
        let x = (i as f32 * pitch - half).clamp(0.11 - half, half - 0.11);
        f.slat(m, [x - 0.12, 0.0, x + 0.12, st.1], [0.0, 0.24], post);
    }
    f.board(m, [-half, head + 0.1, half, head + 0.32], [0.0, 0.2], post);
    f.board(m, [-half, 0.02, half, 0.2], [0.0, 0.22], (OAK, 0.1));
}

/// Half-timbering on the side walls, with one small lit window each.
fn flanks(m: &mut Mesh, f: Frame, width: f32, depth: f32, height: f32) {
    for hand in [-1.0_f32, 1.0] {
        let side = f
            .at(hand * width * 0.5, 0.0, -depth * 0.5)
            .yaw(hand * FRAC_PI_2);
        let half = depth * 0.5;
        let beam = (TIMBER, 0.04);
        for t in [-0.97, -0.34, 0.34, 0.97] {
            let x = t * half;
            side.panel(m, [x - 0.1, 0.0, x + 0.1, height], 0.03, beam);
        }
        for y in [0.1, height - 0.14] {
            side.panel(m, [-half, y - 0.1, half, y + 0.1], 0.035, beam);
        }
        side.panel(
            m,
            [-0.55, height * 0.38, 0.55, height * 0.72],
            0.03,
            PAPER_DEEP,
        );
        side.panel(m, [-0.03, height * 0.38, 0.03, height * 0.72], 0.04, beam);
        side.panel(m, [-0.55, height * 0.54, 0.55, height * 0.57], 0.04, beam);
    }
}

fn balcony(m: &mut Mesh, f: Frame, width: f32, near: bool) {
    let half = width * 0.5 - 0.1;
    let (out, tall) = (0.7, 0.86);
    let rail = (VERMILION, 0.16);
    f.block(
        m,
        [0.0, 0.0, out * 0.5],
        [half * 2.0, 0.12, out + 0.1],
        (OAK, 0.12),
    );
    for y in [0.28, tall] {
        f.block(m, [0.0, y, out], [half * 2.0 + 0.2, 0.09, 0.09], rail);
        for x in [-half, half] {
            f.block(m, [x, y, out * 0.5], [0.08, 0.08, out], rail);
        }
    }
    let gap = if near { 0.44 } else { 0.8 };
    let count = (half * 2.0 / gap).round().max(2.0) as usize;
    for i in 0..=count {
        let x = lerp(-half, half, i as f32 / count as f32);
        if i % 4 == 0 {
            f.block(m, [x, tall * 0.55, out], [0.13, tall * 1.1, 0.13], rail);
        } else {
            f.slat(
                m,
                [x - 0.025, 0.0, x + 0.025, tall],
                [out - 0.02, out + 0.02],
                rail,
            );
        }
    }
}

/// A night-market stall. Its counter faces `+Z`.
fn stall(m: &mut Mesh, f: Frame, goods: u8, stripes: [u32; 2]) {
    let mut dice = Dice::new(goods as u32 * 97 + 11);
    f.block(m, [0.0, 0.48, 0.0], [2.7, 0.86, 0.8], (OAK, 0.14));
    f.block(m, [0.0, 0.94, 0.02], [2.9, 0.08, 0.96], (0x7a5138, 0.2));
    f.panel(m, [-1.3, 0.14, 1.3, 0.82], 0.41, (stripes[0], 0.2));
    for x in [-1.35, 1.35] {
        m.beam(f.p(x, 0.0, -0.5), f.p(x, 2.75, -0.5), 0.05, TIMBER, 0.08);
        m.beam(f.p(x, 0.9, 0.5), f.p(x, 2.35, 0.55), 0.04, TIMBER, 0.08);
    }
    awning(m, f.at(0.0, 2.8, -0.55), 3.1, 1.35, 0.5, stripes);
    lantern(m, f.p(-0.9, 2.3, 0.55), 0.2, 0.42, LAMP_GOLD, false);
    lantern(m, f.p(0.9, 2.3, 0.55), 0.2, 0.42, LAMP_RED, false);
    match goods {
        0 => {
            // Masks for the procession, porcelain among the paper.
            f.block(m, [0.0, 1.7, -0.42], [2.6, 1.3, 0.06], (0x2c1c26, 0.1));
            for i in 0..5 {
                let x = (i as f32 - 2.0) * 0.5;
                let y = 1.72 + [0.18, -0.16, 0.22, -0.1, 0.14][i];
                mask(m, f.at(x, y, -0.36), 0.22, 4);
            }
        }
        1 => {
            for i in 0..7 {
                let x = (i as f32 - 3.0) * 0.36;
                let tall = dice.span(0.22, 0.46);
                let jar = [(0.05, 0.0), (0.15, tall * 0.45), (0.06, tall), (0.0, tall)];
                let tint = dice.pick(&[0x4f8f8c, 0xc9b690, 0x8e3c34], 0x4f8f8c);
                lathe(m, f.p(x, 0.98, 0.1), &jar, 6, &|_| (tint, 0.25));
            }
        }
        _ => {
            // Paper pinwheels on a rack.
            for i in 0..8 {
                let x = (i % 4) as f32 * 0.62 - 0.93;
                let y = 1.4 + (i / 4) as f32 * 0.52;
                let turn = dice.span(0.0, TAU);
                let tint = dice.pick(&[0xe25a3c, 0xf2c069, 0x62a7a4, 0xf0e2c4], 0xf2c069);
                for k in 0..4 {
                    let a = turn + k as f32 * FRAC_PI_2;
                    let vane = |r: f32, t: f32| f.p(x + r * t.cos(), y + r * t.sin(), 0.0);
                    let (hub, tip, curl) = (vane(0.0, a), vane(0.22, a), vane(0.17, a + 0.75));
                    m.tri(hub, tip, curl, tint, 0.4);
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Landmarks.
// ---------------------------------------------------------------------------

/// The north gate: four lacquered columns, tiered roofs and a clear central bay.
fn great_gate(m: &mut Mesh) {
    let f = Frame::new(0.0, 0.14, -34.3, 0.0);
    let red = (LACQUER, 0.16);
    for (x, radius, tall) in [(6.5, 0.52, 10.3), (11.4, 0.4, 7.5)] {
        for hand in [-1.0, 1.0] {
            let x = x * hand;
            m.tube(
                f.p(x, 0.0, 0.0),
                f.p(x, 0.55, 0.0),
                0.98,
                0.82,
                12,
                STONE_PALE,
                0.03,
            );
            m.tube(
                f.p(x, 0.55, 0.0),
                f.p(x, 0.95, 0.0),
                0.72,
                0.6,
                12,
                STONE,
                0.03,
            );
            m.tube(
                f.p(x, 0.95, 0.0),
                f.p(x, tall, 0.0),
                radius,
                radius * 0.9,
                14,
                red.0,
                red.1,
            );
            for (y, grow) in [(1.3, 1.1), (tall - 1.0, 1.07)] {
                let r = radius * grow;
                m.tube(
                    f.p(x, y, 0.0),
                    f.p(x, y + 0.34, 0.0),
                    r,
                    r,
                    14,
                    GOLD.0,
                    GOLD.1,
                );
            }
            // Raking braces keep the opening clear and the silhouette planted.
            for z in [-1.5, 1.5] {
                m.beam(f.p(x, 0.1, z), f.p(x, tall * 0.58, 0.0), 0.16, LACQUER, 0.1);
            }
        }
    }
    // Main ties, bowed like a drawn breath.
    for (y, reach, rise, w, h, ink) in [
        (8.1, 7.6, 0.0, 0.42, 0.6, red),
        (9.75, 8.5, 0.4, 0.62, 0.72, red),
        (10.32, 9.0, 0.55, 0.8, 0.34, GOLD),
    ] {
        let bow: Vec<_> = (0..=12)
            .map(|i| {
                let u = i as f32 / 6.0 - 1.0;
                (f.p(u * reach, y + rise * u * u, 0.0), w, h)
            })
            .collect();
        sweep(m, &bow, ink);
    }
    // Carved fretwork between the ties, left and right of the plaque.
    for hand in [-1.0_f32, 1.0] {
        for i in 0..4 {
            let x = hand * (2.75 + i as f32 * 0.95);
            f.block(m, [x, 8.88, 0.0], [0.12, 1.1, 0.2], red);
            let cell = f.at(x + hand * 0.47, 8.88, 0.06);
            cell.line(m, [-0.4, -0.42], [0.4, 0.42], 0.09, 0.0, GOLD);
            cell.line(m, [-0.4, 0.42], [0.4, -0.42], 0.09, 0.01, GOLD);
            let back = cell.at(0.0, 0.0, -0.12).yaw(PI);
            back.line(m, [-0.4, -0.42], [0.4, 0.42], 0.09, 0.0, GOLD);
            back.line(m, [-0.4, 0.42], [0.4, -0.42], 0.09, 0.01, GOLD);
        }
        // Side bays.
        f.block(m, [hand * 9.2, 7.0, 0.0], [6.4, 0.5, 0.42], red);
        f.block(m, [hand * 9.2, 5.95, 0.0], [5.4, 0.3, 0.3], red);
        for i in 0..5 {
            let x = hand * (7.5 + i as f32 * 0.85);
            f.block(m, [x, 6.45, 0.0], [0.14, 0.74, 0.18], GOLD);
        }
        lantern(m, f.p(hand * 9.0, 5.8, 0.0), 1.02, 2.5, LAMP_RED, true);
        let map =
            |off: f32| move |u: f32, v: f32| f.p(hand * 9.0 + (u - 0.5) * 1.15, 3.3 + v * 1.2, off);
        let mark = if hand < 0.0 { G_THOUSAND } else { G_LAMP };
        glyph(m, mark, &map(1.06), 0.15, (0x3a0f12, 0.6));
        let side = Roof {
            inner: [2.4, 0.0],
            outer: [3.3, 1.75],
            wall: [2.2, 0.35],
            top: 1.35,
            eave: 0.1,
            lift: 0.75,
            gable: false,
            tile: 0.42,
            glaze: TEAL,
            trim: (LACQUER, 0.2),
            work: [Work::Dressed, Work::Tiled, Work::Dressed, Work::Tiled],
        };
        side.draw(m, f.at(hand * 9.7, 7.6, 0.0));
    }
    // Bracket sets stepping out to carry the great eave.
    for i in 0..9 {
        let x = (i as f32 - 4.0) * 1.85;
        let base = 10.55 + 0.5 * (x / 9.0).powi(2);
        for (k, reach) in [0.5, 0.95, 1.45].into_iter().enumerate() {
            let y = base + k as f32 * 0.27;
            let ink = if k % 2 == 0 { (0x2c6f6c, 0.2) } else { GOLD };
            f.block(m, [x, y, 0.0], [0.26, 0.22, reach * 2.0], ink);
            f.block(m, [x, y + 0.08, 0.0], [0.5 + reach * 0.35, 0.16, 0.3], red);
        }
    }
    let crown = Roof {
        inner: [6.6, 0.0],
        outer: [10.6, 2.8],
        wall: [8.6, 0.8],
        top: 2.75,
        eave: 0.05,
        lift: 1.35,
        gable: false,
        tile: 0.46,
        glaze: TEAL,
        trim: (LACQUER, 0.22),
        work: [Work::Dressed, Work::Tiled, Work::Dressed, Work::Tiled],
    };
    crown.draw(m, f.at(0.0, 11.5, 0.0));
    for yaw in [0.0, PI] {
        let plaque = f.yaw(yaw).at(0.0, 9.0, 0.46);
        sign(
            m,
            plaque,
            &[G_MYRIAD, G_LAMP],
            1.45,
            false,
            [(0x15283f, 0.2), GILT],
        );
    }
    // Small wind bells under the eave and the red thread that ties the festival.
    for i in 0..8 {
        let x = (i as f32 - 3.5) * 2.5;
        let y = 11.2 + 1.3 * (x / 10.0).abs().powi(3);
        let bell = [(0.15, 0.0), (0.11, 0.2), (0.05, 0.3), (0.0, 0.32)];
        lathe(m, f.p(x, y - 0.42, 2.55), &bell, 6, &|_| GOLD);
    }
    for (a, b) in [(-6.5, -2.2), (-2.2, 2.2), (2.2, 6.5)] {
        let path = hanging(f.p(a, 7.7, 0.35), f.p(b, 7.7, 0.35), 0.42, 8);
        rope(m, &path, 0.13, THREAD);
    }
    for x in [-2.2, 2.2] {
        rope(m, &[f.p(x, 7.8, 0.35), f.p(x, 6.5, 0.35)], 0.15, THREAD);
    }
}

/// Round and square towers with tiered skirts share this description.
struct Tier {
    half: f32,
    height: f32,
    over: f32,
    rise: f32,
    open: bool,
}

const fn tier(half: f32, height: f32, over: f32, rise: f32, open: bool) -> Tier {
    Tier {
        half,
        height,
        over,
        rise,
        open,
    }
}

struct Tower<'a> {
    tiers: &'a [Tier],
    glaze: [u32; 2],
    body: u32,
    tile: f32,
    spire: f32,
    near: bool,
}

/// Builds a tower and returns the height of its highest tip above the frame.
fn tower(m: &mut Mesh, f: Frame, t: &Tower) -> f32 {
    let mut y = 0.0;
    let close = t.tile < 1.0;
    for (level, tier) in t.tiers.iter().enumerate() {
        let h = tier.half;
        let next = t.tiers.get(level + 1).map_or(0.0, |above| above.half);
        let post = (LACQUER, 0.18);
        f.block(
            m,
            [0.0, y + 0.15, 0.0],
            [h * 2.0 + 1.1, 0.3, h * 2.0 + 1.1],
            (OAK, 0.12),
        );
        if !tier.open {
            let core = [h * 2.0, tier.height, h * 2.0];
            f.block(m, [0.0, y + tier.height * 0.5, 0.0], core, (t.body, 0.1));
        }
        let bays = if h > 6.0 { 5 } else { 3 };
        for side in 0..4 {
            let wall = f.yaw(side as f32 * FRAC_PI_2).at(0.0, y, h);
            if !tier.open && unseen(wall.origin, wall.dir(0.0, 0.0, 1.0)) {
                continue;
            }
            let pitch = h * 2.0 / bays as f32;
            for i in 0..bays {
                let a = i as f32 * pitch - h;
                wall.slat(
                    m,
                    [a, 0.0, a + pitch * 0.14, tier.height],
                    [-0.05, 0.16],
                    post,
                );
                if tier.open {
                    continue;
                }
                let (x0, x1) = (a + pitch * 0.26, a + pitch * 0.9);
                let (y0, y1) = (tier.height * 0.3, tier.height * 0.76);
                let lit = [PAPER_PALE, PAPER, PAPER_DEEP][(i + level + side) % 3];
                wall.panel(m, [x0, y0, x1, y1], 0.03, (lit.0, lit.1 * 1.05));
                let bars = if t.near { 5 } else { 3 };
                for k in 1..bars {
                    let x = lerp(x0, x1, k as f32 / bars as f32);
                    let w = pitch * 0.018;
                    wall.panel(m, [x - w, y0, x + w, y1], 0.07, (TIMBER, 0.05));
                }
                let mid = lerp(y0, y1, 0.62);
                wall.panel(m, [x0, mid, x1, mid + 0.06], 0.08, (TIMBER, 0.05));
            }
            wall.board(
                m,
                [-h, tier.height * 0.82, h, tier.height * 0.9],
                [0.0, 0.2],
                post,
            );
            // Bracket teeth under the eave.
            let teeth = if h > 6.0 || t.near {
                bays * 2
            } else {
                bays + 1
            };
            for i in 0..teeth {
                let x = ((i as f32 + 0.5) / teeth as f32 - 0.5) * h * 2.0;
                let w = h * 0.045 + 0.05;
                wall.slat(
                    m,
                    [x - w, tier.height * 0.9, x + w, tier.height],
                    [0.0, tier.over * 0.4],
                    (0x2c6f6c, 0.18),
                );
            }
            // Gallery rail.
            let rail = (VERMILION, 0.2);
            for lift in [0.55, 0.95] {
                let reach = h * 2.0 + 1.1;
                wall.block(m, [0.0, lift, 0.5], [reach, 0.09, 0.09], rail);
            }
            let stakes = if t.near { 8 } else { bays + 1 };
            for i in 0..=stakes {
                let x = lerp(-h - 0.5, h + 0.5, i as f32 / stakes as f32);
                let r = [x - 0.04, 0.2, x + 0.04, 1.05];
                if close {
                    wall.slat(m, r, [0.46, 0.54], rail);
                } else {
                    wall.panel(m, r, 0.54, rail);
                }
            }
        }
        let top = y + tier.height;
        let seat = (next + 0.15).min(h);
        let roof = Roof {
            inner: if next > 0.0 { [seat, seat] } else { [0.0, 0.0] },
            outer: [h + tier.over, h + tier.over],
            wall: [h, h],
            top: tier.rise,
            eave: -0.1,
            lift: tier.over * 0.46,
            gable: false,
            tile: t.tile,
            glaze: t.glaze,
            trim: (LACQUER, 0.24),
            work: [if t.near { Work::Dressed } else { Work::Tiled }; 4],
        };
        roof.draw(m, f.at(0.0, top, 0.0));
        let corner = h + tier.over - 0.15;
        let size = (tier.over * 0.14).clamp(0.2, 0.6);
        for (sx, sz) in [(1.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)] {
            let at = f.p(sx * corner, top + tier.over * 0.3 - 0.2, sz * corner);
            if close {
                lantern(m, at, size, size * 2.2, LAMP_GOLD, false);
            } else {
                spark(m, at - Vec3::Y * size, size, LAMP_GOLD);
            }
        }
        y = top + tier.rise - if next > 0.0 { 0.25 } else { 0.0 };
    }
    let s = t.spire;
    let rings = [
        (0.34, -0.1),
        (0.42, 0.08),
        (0.12, 0.16),
        (0.12, 0.26),
        (0.3, 0.3),
        (0.09, 0.36),
        (0.25, 0.42),
        (0.08, 0.48),
        (0.2, 0.54),
        (0.06, 0.6),
        (0.15, 0.68),
        (0.0, 1.0),
    ]
    .map(|(r, h)| (r * s * 0.34, h * s));
    lathe(m, f.p(0.0, y, 0.0), &rings, 8, &|band| {
        if band > 8 { GILT } else { (GOLD.0, 0.55) }
    });
    y + s
}

/// The five-roofed Lantern Temple on its stepped mount.
fn temple(m: &mut Mesh) {
    let (x, z) = TEMPLE;
    let f = Frame::new(x, 0.0, z, 0.0);
    batter(
        m,
        f,
        [45.0, 33.0],
        [41.0, 29.0],
        [0.0, 5.0],
        (STONE_DARK, 0.1),
    );
    batter(m, f, [31.0, 25.0], [28.0, 22.0], [5.0, 10.0], (STONE, 0.1));
    for (w, d, y) in [(41.2, 29.2, 4.7), (28.2, 22.2, 9.7)] {
        f.block(
            m,
            [0.0, y, 0.0],
            [w * 2.0, 0.5, d * 2.0],
            (STONE_PALE, 0.06),
        );
    }
    // One broad stair, lamps climbing with it.
    for i in 0..24 {
        let y = i as f32 / 24.0 * 10.0;
        let depth = 34.0 - i as f32 * 0.55;
        let tone = if i % 2 == 0 { STONE_PALE } else { STONE };
        f.block(
            m,
            [0.0, y * 0.5 + 0.2, depth],
            [13.0, y + 0.4, 0.7],
            (tone, 0.1),
        );
        if i % 4 == 0 {
            for hand in [-7.4, 7.4] {
                stone_lamp(m, f.p(hand, y, depth), 1.7);
            }
        }
    }
    let great = Tower {
        tiers: &[
            tier(12.5, 8.6, 5.2, 4.2, false),
            tier(10.2, 6.4, 4.6, 3.8, false),
            tier(8.2, 5.6, 4.1, 3.4, false),
            tier(6.3, 5.0, 3.6, 3.0, false),
            tier(4.6, 4.6, 3.4, 4.2, false),
        ],
        glaze: JADE,
        body: 0x63302d,
        tile: 1.4,
        spire: 12.0,
        near: false,
    };
    tower(m, f.at(0.0, 10.0, -2.0), &great);
    // Wing halls give the mount a long, low shoulder line.
    for hand in [-1.0_f32, 1.0] {
        let wing = f.at(hand * 21.5, 10.0, 6.0);
        wing.block(m, [0.0, 2.2, 0.0], [10.0, 4.4, 9.0], (0x4c2a30, 0.12));
        for i in 0..4 {
            let a = -4.5 + i as f32 * 2.3;
            wing.panel(m, [a, 1.0, a + 1.8, 3.4], 4.55, PAPER);
            wing.panel(m, [a + 0.8, 1.0, a + 0.95, 3.4], 4.6, (TIMBER, 0.1));
        }
        let roof = Roof {
            inner: [3.2, 0.0],
            outer: [7.0, 6.2],
            wall: [5.0, 4.5],
            top: 4.0,
            eave: 0.0,
            lift: 1.5,
            gable: false,
            tile: 1.1,
            glaze: JADE,
            trim: (LACQUER, 0.22),
            work: [Work::Tiled, Work::Tiled, Work::Plain, Work::Tiled],
        };
        roof.draw(m, wing.at(0.0, 4.4, 0.0));
    }
}

/// A bronze bell with raised bands, mouth at the frame origin.
fn bronze_bell(m: &mut Mesh, f: Frame, size: f32) {
    let profile = [
        (0.0, 0.16),
        (0.46, 0.1),
        (0.52, 0.0),
        (0.5, 0.14),
        (0.45, 0.2),
        (0.42, 0.62),
        (0.44, 0.66),
        (0.4, 0.74),
        (0.34, 1.02),
        (0.18, 1.16),
        (0.0, 1.2),
    ]
    .map(|(r, y)| (r * size, y * size));
    lathe(m, f.origin, &profile, 14, &|band| match band {
        2 | 6 => (0xe0b060, 0.5),
        0 | 1 => (0x3c2a20, 0.2),
        _ => (0x7d6a44, 0.22),
    });
    m.beam(
        f.p(0.0, size * 1.15, 0.0),
        f.p(0.0, size * 1.5, 0.0),
        size * 0.07,
        GOLD.0,
        GOLD.1,
    );
}

/// The Ox Bell tower, north-east of the square.
fn bell_tower(m: &mut Mesh) {
    let f = Frame::new(34.5, 0.14, -43.0, -0.18);
    batter(m, f, [6.2, 6.2], [4.9, 4.9], [0.0, 9.0], (STONE, 0.05));
    for i in 1..6 {
        let y = i as f32 * 1.5;
        let half = lerp(6.2, 4.9, y / 9.0) + 0.05;
        f.block(
            m,
            [0.0, y, 0.0],
            [half * 2.0, 0.1, half * 2.0],
            (STONE_DARK, 0.03),
        );
    }
    f.block(m, [0.0, 9.1, 0.0], [10.8, 0.5, 10.8], (STONE_PALE, 0.05));
    for side in 0..4 {
        let wall = f.yaw(side as f32 * FRAC_PI_2).at(0.0, 0.0, 5.5);
        moon_window(m, wall.at(0.0, 0.0, 0.35), 0.0, 4.2, 1.15);
    }
    let belfry = Tower {
        tiers: &[
            tier(4.1, 6.2, 2.7, 2.2, true),
            tier(2.7, 2.7, 2.2, 3.0, false),
        ],
        glaze: PLUM,
        body: 0x553035,
        tile: 0.62,
        spire: 4.2,
        near: false,
    };
    tower(m, f.at(0.0, 9.35, 0.0), &belfry);
    bronze_bell(m, f.at(0.0, 10.7, 0.0), 3.3);
    m.beam(f.p(-4.0, 15.3, 0.0), f.p(4.0, 15.3, 0.0), 0.24, OAK, 0.12);
    // The striking log waits on its ropes.
    m.beam(
        f.p(-2.2, 12.1, 3.6),
        f.p(2.0, 12.1, 3.6),
        0.22,
        0x7a5138,
        0.2,
    );
    for x in [-1.6, 1.4] {
        rope(m, &[f.p(x, 12.2, 3.6), f.p(x, 15.4, 3.6)], 0.08, THREAD);
    }
}

/// A lower drum house answers it from the north-west, leaving the moon its sky.
fn drum_tower(m: &mut Mesh) {
    let f = Frame::new(-35.0, 0.14, -42.0, 0.32);
    batter(m, f, [6.8, 5.4], [5.6, 4.4], [0.0, 5.2], (STONE, 0.05));
    f.block(m, [0.0, 5.3, 0.0], [12.2, 0.4, 9.8], (STONE_PALE, 0.05));
    for x in [-4.6, -2.5, 2.5, 4.6] {
        for z in [-3.4, 3.4] {
            m.beam(f.p(x, 5.4, z), f.p(x, 9.6, z), 0.22, LACQUER, 0.16);
        }
    }
    let roof = Roof {
        inner: [3.4, 0.0],
        outer: [7.2, 5.7],
        wall: [5.0, 3.6],
        top: 3.5,
        eave: 0.0,
        lift: 1.35,
        gable: false,
        tile: 0.6,
        glaze: INDIGO,
        trim: (LACQUER, 0.2),
        work: [Work::Dressed, Work::Tiled, Work::Plain, Work::Tiled],
    };
    roof.draw(m, f.at(0.0, 9.6, 0.0));
    let (near, far) = (f.p(0.0, 7.6, 1.5), f.p(0.0, 7.6, -1.5));
    m.tube(far, near, 1.62, 1.62, 18, 0x8a3430, 0.22);
    m.tube(near, f.p(0.0, 7.6, 1.62), 1.5, 1.46, 18, 0xf0d9a8, 0.55);
    let map = |u: f32, v: f32| f.p((u - 0.5) * 1.9, 7.6 + (v - 0.5) * 1.9, 1.66);
    glyph(m, G_MOUNTAIN, &map, 0.12, (0x8c2a26, 0.5));
    for x in [-3.2, 3.2] {
        lantern(m, f.p(x, 9.3, 3.5), 0.5, 1.15, LAMP_GOLD, true);
    }
}

/// The south playhouse, where the Saint's mask looks down the court.
fn playhouse(m: &mut Mesh) {
    let f = Frame::new(0.0, 0.14, 34.2, PI);
    let house = Shop {
        frame: f,
        width: 25.0,
        depth: 13.0,
        storeys: &[
            Storey("gsgn.ngsg", 4.7, true, false),
            Storey("ddrr.rrdd", 3.9, false, true),
        ],
        glaze: INDIGO,
        wall: 0x4a2c36,
        cloth: 0x7e2430,
        marks: &[],
        hip: true,
        near: true,
    };
    shop(m, &house);
    // Entrance porch with the undulating gable and a pair of great lanterns.
    for x in [-3.6, 3.6] {
        m.tube(
            f.p(x, 0.0, 1.7),
            f.p(x, 5.2, 1.7),
            0.3,
            0.26,
            12,
            LACQUER,
            0.2,
        );
        m.tube(
            f.p(x, 0.0, 1.7),
            f.p(x, 0.4, 1.7),
            0.52,
            0.42,
            12,
            STONE_PALE,
            0.05,
        );
        lantern(m, f.p(x * 1.5, 4.0, 1.5), 0.62, 1.5, LAMP_RED, true);
    }
    f.block(m, [0.0, 5.15, 1.6], [8.2, 0.4, 0.4], (LACQUER, 0.2));
    bell_gable(m, f.at(0.0, 5.7, 0.0), 4.9, 1.9, 2.4, TEAL);
    // Mask and its sunburst, propped against the upper storey.
    let disc = f.at(0.0, 10.0, 0.35);
    let front = f.dir(0.0, 0.0, 1.0);
    for i in 0..32 {
        let a = i as f32 / 32.0 * TAU;
        let long = if i % 2 == 0 { 2.95 } else { 2.35 };
        let spoke = |r: f32, t: f32| disc.p(r * t.sin(), r * t.cos(), -0.1);
        let quad = [
            spoke(1.2, a - 0.07),
            spoke(long, a - 0.035),
            spoke(long, a + 0.035),
            spoke(1.2, a + 0.07),
        ];
        let ink = if i % 2 == 0 { GILT } else { GOLD };
        face(m, quad, front, ink);
    }
    m.tube(
        disc.p(0.0, 0.0, -0.3),
        disc.origin,
        1.95,
        1.95,
        28,
        0x6e2030,
        0.35,
    );
    mask(m, disc.at(0.0, 0.0, 0.05), 1.62, 12);
    for hand in [-1.0, 1.0] {
        let path = hanging(
            disc.p(hand * 1.2, 0.1, 0.2),
            f.p(hand * 9.8, 8.4, 0.9),
            1.1,
            10,
        );
        rope(m, &path, 0.1, THREAD);
    }
    // A small lantern turret lifts the roofline at one end.
    let turret = Tower {
        tiers: &[tier(1.7, 2.6, 1.5, 2.0, false)],
        glaze: TEAL,
        body: 0x553035,
        tile: 0.5,
        spire: 2.4,
        near: false,
    };
    tower(m, f.at(6.2, 11.4, -6.6), &turret);
}

// ---------------------------------------------------------------------------
// Gardens and small city.
// ---------------------------------------------------------------------------

/// Foliage tones, glow and how high each cloud of leaves domes.
#[derive(Clone, Copy)]
struct Leaf {
    tones: [u32; 2],
    glow: f32,
    dome: f32,
}

const PINE: Leaf = Leaf {
    tones: [0x12302f, 0x2f6a5a],
    glow: 0.1,
    dome: 0.42,
};
const GINKGO: Leaf = Leaf {
    tones: [0x9a5222, 0xf0b040],
    glow: 0.42,
    dome: 0.62,
};
const MAPLE: Leaf = Leaf {
    tones: [0x571a2a, 0xc4452f],
    glow: 0.24,
    dome: 0.6,
};

/// A leaning tree whose leaves gather in printed clouds. `near` fills it out.
fn tree(m: &mut Mesh, at: Vec3, tall: f32, lean: Vec3, leaf: Leaf, near: bool) {
    let mut dice = Dice::new((at.x * 13.0 + at.z * 29.0 + 9000.0) as u32);
    let bark = (0x3a2a30, 0.05);
    let mut path = vec![(at, tall * 0.1, tall * 0.1)];
    for i in 1..=4 {
        let t = i as f32 / 4.0;
        let bend = (t * 5.2).sin() * tall * 0.06;
        let side = lean.cross(Vec3::Y);
        let rise = Vec3::Y * tall * t * 0.8;
        let point = at + rise + lean * tall * t * t * 0.3 + side * bend;
        let thick = tall * lerp(0.085, 0.025, t);
        path.push((point, thick, thick));
    }
    sweep(m, &path, bark);
    let sides = if near { 8 } else { 6 };
    for (i, &(root, _, _)) in path.iter().enumerate().skip(2) {
        let crown = i == 4;
        let pads = match (crown, near) {
            (true, _) | (false, false) => 1,
            (false, true) => 5,
        };
        let turn = dice.span(0.0, TAU);
        for k in 0..pads {
            let angle = turn + k as f32 / pads as f32 * TAU + dice.span(-0.3, 0.3);
            let reach = if crown {
                0.0
            } else {
                tall * dice.span(0.12, 0.27)
            };
            let lift = tall * dice.span(-0.05, 0.1);
            let heart = root + Vec3::new(angle.cos() * reach, lift, angle.sin() * reach);
            if reach > 0.0 && near {
                let twig = tall * 0.022;
                rope(m, &[root, heart], twig, bark);
            }
            let spread = if near { 0.155 } else { 0.26 };
            let r = tall * spread * dice.span(0.8, 1.2) * if crown { 0.95 } else { 1.0 };
            let high = r * leaf.dome;
            let sun = dice.span(-0.16, 0.2);
            let pad = [
                (0.0, -0.16 * high),
                (0.86 * r, -0.2 * high),
                (r, 0.14 * high),
                (0.66 * r, 0.74 * high),
                (0.0, high),
            ];
            lathe(m, heart, &pad, sides, &|band| {
                let t = (band as f32 / 3.0 + sun).clamp(0.0, 1.0);
                (
                    mix(leaf.tones[0], leaf.tones[1], t),
                    leaf.glow * (0.55 + 0.45 * t),
                )
            });
        }
    }
}

/// A garden wall with a tiled coping. It runs along local X and faces `+Z`.
fn garden_wall(m: &mut Mesh, f: Frame, length: f32, tall: f32, moons: usize) {
    let half = length * 0.5;
    f.block(m, [0.0, 0.35, 0.0], [length, 0.7, 0.75], (STONE, 0.04));
    f.block(
        m,
        [0.0, tall * 0.5, 0.0],
        [length, tall, 0.5],
        (0x40506a, 0.05),
    );
    f.panel(
        m,
        [-half, tall - 0.5, half, tall - 0.38],
        0.27,
        (LACQUER, 0.15),
    );
    let coping = Roof {
        inner: [half, 0.0],
        outer: [half + 0.1, 0.72],
        wall: [half, 0.25],
        top: 0.5,
        eave: -0.02,
        lift: 0.12,
        gable: true,
        tile: 0.56,
        glaze: SLATE,
        trim: (TIMBER, 0.08),
        work: [Work::Tiled, Work::Absent, Work::Tiled, Work::Absent],
    };
    coping.draw(m, f.at(0.0, tall, 0.0));
    for i in 0..moons {
        let x = ((i as f32 + 0.5) / moons as f32 - 0.5) * length;
        moon_window(m, f.at(0.0, 0.0, 0.25), x, tall * 0.54, tall * 0.2);
    }
}

/// A complete small house for the second rows and the hillsides.
fn cottage(m: &mut Mesh, f: Frame, size: [f32; 3], dice: &mut Dice) {
    let [w, h, d] = size;
    let wall = dice.pick(&[0x2c3850, 0x3d2d3c, 0x35485a, 0x44303a], PLASTER);
    let glaze = dice.pick(&[INDIGO, TEAL, SLATE, PLUM, INDIGO, JADE], SLATE);
    f.block(m, [0.0, h * 0.5 - 0.5, 0.0], [w, h + 1.0, d], (wall, 0.08));
    let rows = if h > 4.4 { 2 } else { 1 };
    let count = (w / 2.6).round().max(2.0) as usize;
    // Houses face the court, so only that side is dressed.
    {
        let front = f.at(0.0, 0.0, d * 0.5);
        for row in 0..rows {
            let y = h * (0.3 + 0.48 * row as f32);
            let tall = (h / rows as f32 * 0.42).min(1.7);
            for i in 0..count {
                if dice.roll() < 0.3 {
                    continue;
                }
                let x = ((i as f32 + 0.5) / count as f32 - 0.5) * w;
                let half = w / count as f32 * 0.36;
                let lit = dice.pick(&[PAPER, PAPER_PALE, PAPER_DEEP], PAPER);
                let lit = (lit.0, lit.1 * dice.span(0.7, 1.05));
                front.panel(m, [x - half, y, x + half, y + tall], 0.03, lit);
                front.panel(m, [x - 0.06, y, x + 0.06, y + tall], 0.06, (SOOT, 0.05));
                let mid = y + tall * 0.6;
                front.panel(m, [x - half, mid, x + half, mid + 0.09], 0.07, (SOOT, 0.05));
            }
        }
        front.panel(m, [-w * 0.5, h * 0.94, w * 0.5, h], 0.04, (TIMBER, 0.05));
    }
    for side in [FRAC_PI_2, -FRAC_PI_2] {
        let end = f.yaw(side).at(0.0, 0.0, w * 0.5);
        end.panel(m, [-0.6, h * 0.45, 0.6, h * 0.75], 0.03, PAPER_DEEP);
        end.panel(m, [-0.05, h * 0.45, 0.05, h * 0.75], 0.05, (SOOT, 0.05));
    }
    let hip = dice.roll() < 0.35;
    let roof = Roof {
        inner: if hip {
            [w * 0.24, 0.0]
        } else {
            [w * 0.5 + 0.5, 0.0]
        },
        outer: if hip {
            [w * 0.5 + 1.0, d * 0.5 + 1.0]
        } else {
            [w * 0.5 + 0.45, d * 0.5 + 1.0]
        },
        wall: [w * 0.5, d * 0.5],
        top: d * 0.4 + 0.5,
        eave: -0.1,
        lift: if hip { 0.8 } else { 0.45 },
        gable: !hip,
        tile: 1.15,
        glaze,
        trim: (TIMBER, 0.1),
        work: if hip {
            [Work::Tiled, Work::Plain, Work::Plain, Work::Plain]
        } else {
            [Work::Tiled, Work::Absent, Work::Plain, Work::Absent]
        },
    };
    roof.draw(m, f.at(0.0, h, 0.0));
}

/// A far roof: six faces, a sag in the slope and a few lit windows.
fn far_house(m: &mut Mesh, f: Frame, size: [f32; 3], haze: f32, dice: &mut Dice) {
    let [w, h, d] = size;
    let dim = |c: u32| mix(c, HAZE, haze);
    let wall = dim(dice.pick(&[0x2a3450, 0x3a2c40, 0x30425a], PLASTER));
    let glaze = dice.pick(&[INDIGO, TEAL, SLATE, PLUM], SLATE);
    let (x, z) = (w * 0.5, d * 0.5);
    let rise = d * 0.42;
    let front = f.dir(0.0, 0.0, 1.0);
    let across = f.dir(1.0, 0.0, 0.0);
    for hand in [-1.0_f32, 1.0] {
        let (hx, hz) = (hand * x, hand * z);
        let wide = [
            f.p(-x, -1.0, hz),
            f.p(x, -1.0, hz),
            f.p(x, h, hz),
            f.p(-x, h, hz),
        ];
        face(m, wide, front * hand, (wall, 0.2));
        let deep = [
            f.p(hx, -1.0, -z),
            f.p(hx, -1.0, z),
            f.p(hx, h, z),
            f.p(hx, h, -z),
        ];
        face(m, deep, across * hand, (wall, 0.2));
        let peak = f.p(hx, h + rise * 0.9, 0.0);
        let gable = [f.p(hx, h, -z), f.p(hx, h, z), peak, peak];
        face(m, gable, across * hand, (wall, 0.2));
        let (reach, sag) = (x + 0.5, z * 0.52);
        for (z0, y0, z1, y1, t) in [
            (0.0, rise, sag, rise * 0.4, 0.5),
            (sag, rise * 0.4, z + 0.9, -0.1, 0.1),
        ] {
            let quad = [
                f.p(-reach, h + y1, hand * z1),
                f.p(reach, h + y1, hand * z1),
                f.p(reach, h + y0, hand * z0),
                f.p(-reach, h + y0, hand * z0),
            ];
            let tone = dim(mix(glaze[0], glaze[1], t));
            face(m, quad, Vec3::Y + front * hand * 0.5, (tone, 0.2));
        }
    }
    // A pale ridge line keeps each roof legible against the next.
    let pale = (dim(mix(glaze[1], 0x8fb0c8, 0.3)), 0.25);
    let (a, b) = (
        f.p(-x - 0.6, h + rise + 0.1, 0.0),
        f.p(x + 0.6, h + rise + 0.1, 0.0),
    );
    rope(m, &[a, b], 0.36, pale);
    for i in 0..3 {
        if dice.roll() < 0.3 {
            continue;
        }
        let a = (i as f32 - 1.5) * w * 0.3;
        let lit = dice.pick(&[PAPER, PAPER_PALE, PAPER_DEEP], PAPER);
        let sill = h * dice.span(0.28, 0.45);
        let (left, right) = (a + 0.2, a + w * 0.24);
        f.panel(m, [left, sill, right, sill + h * 0.32], z + 0.05, lit);
        let middle = (left + right) * 0.5;
        let bar = [middle - 0.05, sill, middle + 0.05, sill + h * 0.32];
        f.panel(m, bar, z + 0.09, (wall, 0.2));
    }
}

// ---------------------------------------------------------------------------
// Ground, hills and horizon.
// ---------------------------------------------------------------------------

/// Blue mist that distant ink settles toward.
const HAZE: u32 = 0x2b4168;
const TEMPLE: (f32, f32) = (10.0, -150.0);

/// Hill terraces as `[x0, x1, z0, z1, top]`. East climbs hard, west rolls.
const TERRACES: [[f32; 5]; 17] = [
    [48.0, 66.0, -58.0, -2.5, 3.4],
    [50.0, 66.0, 4.5, 64.0, 2.8],
    [65.0, 84.0, -78.0, -2.5, 7.6],
    [65.0, 84.0, 4.5, 58.0, 6.4],
    [83.0, 106.0, -88.0, 44.0, 12.4],
    [104.0, 132.0, -70.0, 26.0, 18.6],
    [128.0, 160.0, -46.0, 8.0, 25.5],
    [-70.0, -52.0, -34.0, 6.0, 2.4],
    [-72.0, -50.0, 5.0, 60.0, 3.6],
    [-96.0, -69.0, -26.0, 66.0, 6.2],
    [-126.0, -94.0, -8.0, 58.0, 10.4],
    [-158.0, -124.0, 6.0, 48.0, 15.0],
    [-46.0, 48.0, 62.0, 84.0, 2.6],
    [-60.0, 64.0, 83.0, 108.0, 6.0],
    [-38.0, 44.0, 107.0, 136.0, 10.5],
    [38.0, 66.0, -104.0, -76.0, 3.0],
    [60.0, 96.0, -136.0, -100.0, 8.0],
];

fn ground(x: f32, z: f32) -> f32 {
    TERRACES
        .iter()
        .filter(|[x0, x1, z0, z1, _]| x > *x0 && x < *x1 && z > *z0 && z < *z1)
        .fold(0.1, |height, t| height.max(t[4]))
}

/// The processional way bends east toward the temple stair.
fn avenue(z: f32) -> f32 {
    TEMPLE.0 * smooth((-z - 42.0) / 66.0)
}

fn paving(m: &mut Mesh) {
    let flat = |m: &mut Mesh, r: [f32; 4], y: f32, ink: Ink| {
        let [x0, z0, x1, z1] = r;
        m.quad(
            Vec3::new(x0, y, z1),
            Vec3::new(x1, y, z1),
            Vec3::new(x1, y, z0),
            Vec3::new(x0, y, z0),
            ink.0,
            ink.1,
        );
    };
    // Open country, kept below the court floor.
    for r in [
        [-340.0, -340.0, 340.0, -47.0],
        [-340.0, 47.0, 340.0, 340.0],
        [-340.0, -47.0, -40.0, 47.0],
        [40.0, -47.0, 340.0, 47.0],
    ] {
        flat(m, r, -0.25, (0x111b30, 0.12));
    }
    // Raised promenade around the court, with a pale kerb.
    let (x, z, y) = (24.12, 31.12, 0.14);
    let stone = (0x27334f, 0.03);
    for r in [
        [-48.0, -62.0, 48.0, -z],
        [-48.0, z, 48.0, 62.0],
        [-52.0, -z, -x, z],
        [x, -z, 52.0, z],
    ] {
        flat(m, r, y, stone);
    }
    let kerb = (STONE_PALE, 0.05);
    for hand in [-1.0, 1.0] {
        let side = Vec3::new(hand * (x + 0.082), 0.08, 0.0);
        m.block(side, Vec3::new(0.4, 0.22, z * 2.0 + 0.8), kerb.0, kerb.1);
        let end = Vec3::new(0.0, 0.08, hand * (z + 0.082));
        m.block(end, Vec3::new(x * 2.0, 0.22, 0.4), kerb.0, kerb.1);
    }
    // Printed joints in the promenade.
    let joint = (0x3a4a6b, 0.04);
    for i in 0..22 {
        let z = i as f32 * 2.9 - 30.4;
        for hand in [-1.0_f32, 1.0] {
            let (a, b) = (hand * 24.6, hand * 27.8);
            flat(m, [a.min(b), z, a.max(b), z + 0.06], y + 0.012, joint);
        }
    }
    // The avenue itself, banded like a bolt of silk.
    for i in 0..26 {
        let (a, b) = (-34.5 - i as f32 * 3.2, -34.5 - (i + 1) as f32 * 3.2);
        let (xa, xb) = (avenue(a), avenue(b));
        let lift = y + 0.02;
        for (from, to, ink) in [
            (-5.8, -5.2, (STONE_PALE, 0.12)),
            (-5.2, 5.2, ([0x324061, 0x2c3957][i % 2], 0.1)),
            (5.2, 5.8, (STONE_PALE, 0.12)),
        ] {
            m.quad(
                Vec3::new(xa + from, lift, a),
                Vec3::new(xa + to, lift, a),
                Vec3::new(xb + to, lift, b),
                Vec3::new(xb + from, lift, b),
                ink.0,
                ink.1,
            );
        }
    }
}

fn hills(m: &mut Mesh) {
    for (i, &[x0, x1, z0, z1, top]) in TERRACES.iter().enumerate() {
        let f = Frame::new((x0 + x1) * 0.5, 0.0, (z0 + z1) * 0.5, 0.0);
        let (hx, hz) = ((x1 - x0) * 0.5, (z1 - z0) * 0.5);
        let far = ((x0.abs().max(x1.abs()) - 50.0) / 130.0).clamp(0.0, 0.6);
        let wall = mix(mix(STONE_DARK, STONE, (i % 3) as f32 * 0.2), HAZE, far);
        let foot = top * 0.14;
        batter(
            m,
            f,
            [hx + foot, hz + foot],
            [hx, hz],
            [-0.3, top],
            (wall, 0.12),
        );
        let lip = mix(STONE_PALE, HAZE, far);
        f.block(
            m,
            [0.0, top, 0.0],
            [hx * 2.0 + 0.3, 0.3, hz * 2.0 + 0.3],
            (lip, 0.06),
        );
        let soil = mix(0x1a2b3c, HAZE, far * 0.6);
        f.block(
            m,
            [0.0, top + 0.02, 0.0],
            [hx * 2.0 - 0.8, 0.34, hz * 2.0 - 0.8],
            (soil, 0.08),
        );
    }
}

/// One printed mountain range, shaded from crest ink down to valley mist.
struct Range {
    radius: f32,
    tall: f32,
    phase: f32,
    crest: u32,
    mist: u32,
    parts: usize,
}

fn mountains(m: &mut Mesh) {
    for (layer, r) in [
        Range {
            radius: 205.0,
            tall: 25.0,
            phase: 0.7,
            crest: 0x17253f,
            mist: 0x243a5c,
            parts: 84,
        },
        Range {
            radius: 258.0,
            tall: 47.0,
            phase: 3.1,
            crest: 0x1f3355,
            mist: 0x33507a,
            parts: 96,
        },
        Range {
            radius: 318.0,
            tall: 78.0,
            phase: 5.4,
            crest: 0x2b456e,
            mist: 0x4a6b94,
            parts: 108,
        },
    ]
    .into_iter()
    .enumerate()
    {
        // Bearing zero is due north and grows toward the east.
        let height = |i: usize| {
            let t = (i % r.parts) as f32 / r.parts as f32 * TAU;
            let fold = (t * 3.0 + r.phase).sin().abs() * 0.4
                + (t * 7.0 + r.phase * 2.3).sin().abs() * 0.28
                + (t * 17.0 + r.phase * 1.7).sin() * 0.1
                + (t * 31.0 + r.phase * 4.1).sin() * 0.06;
            let north = (t + PI) % TAU - PI;
            // The northern saddle opens the horizon beyond the gate.
            let saddle = 1.0 - 0.62 * (-(north / 0.5).powi(2)).exp();
            // A lone holy peak stands north by north-west.
            let holy = if layer == 2 {
                let away = (north + 0.5).abs();
                88.0 * (1.0 - away / 0.34).max(0.0).powf(1.35)
            } else {
                0.0
            };
            (r.tall * (0.3 + fold) * saddle).max(holy).max(3.0)
        };
        let at = |i: usize, share: f32| {
            let t = i as f32 / r.parts as f32 * TAU;
            let cut = if i.is_multiple_of(2) { 4.0 } else { -4.0 };
            let radius = r.radius - 34.0 * (1.0 - share) + cut * share * (1.0 - share) * 4.0;
            Vec3::new(t.sin() * radius, height(i) * share - 0.4, -t.cos() * radius)
        };
        // Snow begins at a broken contour, so caps taper to nothing on low crests.
        let shoulder = |i: usize| {
            if layer == 2 {
                let line = 50.0 + [0.0, 7.0, 3.0, 9.0][i % 4];
                (line / height(i)).clamp(0.5, 1.0)
            } else {
                0.72
            }
        };
        for i in 0..r.parts {
            let (here, next) = (shoulder(i), shoulder(i + 1));
            let rows = [(0.0, 0.0), (0.34, 0.34), (here, next), (1.0, 1.0)];
            for (k, pair) in rows.windows(2).enumerate() {
                let &[(a0, b0), (a1, b1)] = pair else {
                    continue;
                };
                let quad = [at(i, a0), at(i + 1, b0), at(i + 1, b1), at(i, a1)];
                let inward = -(quad[0] + quad[1]) * Vec3::new(1.0, 0.0, 1.0);
                let holy = layer == 2 && k == 2;
                let tone = if holy {
                    0x9fb8d6
                } else {
                    mix(r.mist, r.crest, (k as f32 + 0.35 * (i % 2) as f32) / 2.2)
                };
                face(m, quad, inward, (tone, 0.72));
            }
        }
    }
}

/// A still lake to the north-west, under the moon, with boats and light on it.
fn lake(m: &mut Mesh) {
    let mut dice = Dice::new(404);
    let shore = |t: f32, r: f32| {
        let wobble = 1.0 + 0.12 * (t * 3.0 + 0.6).sin() + 0.07 * (t * 5.0).sin();
        Vec3::new(
            -104.0 + t.cos() * 56.0 * r * wobble,
            -0.1 + (1.0 - r) * 0.1,
            -112.0 + t.sin() * 44.0 * r * wobble,
        )
    };
    let parts = 28;
    for i in 0..parts {
        let a = i as f32 / parts as f32 * TAU;
        let b = (i + 1) as f32 / parts as f32 * TAU;
        for (r0, r1, ink) in [
            (1.05, 0.97, (0x3f5a80, 0.3)),
            (0.97, 0.6, (0x17355a, 0.45)),
            (0.6, 0.0, (0x21486f, 0.5)),
        ] {
            let quad = [shore(a, r0), shore(b, r0), shore(b, r1), shore(a, r1)];
            face(m, quad, Vec3::Y, ink);
        }
    }
    for _ in 0..70 {
        let t = dice.span(0.0, TAU);
        let heart = shore(t, dice.roll().sqrt() * 0.86) + Vec3::Y * 0.12;
        let long = dice.span(1.2, 5.0);
        let thin = dice.span(0.12, 0.3);
        let (a, b) = (Vec3::X * long, Vec3::Z * thin);
        let tone = mix(0x5f88b4, 0xc7dcf0, dice.roll());
        m.quad(heart - a, heart + b, heart + a, heart - b, tone, 0.8);
    }
    for (x, z, yaw) in [
        (-82.0, -100.0, 0.5),
        (-96.0, -118.0, -0.3),
        (-118.0, -104.0, 1.1),
        (-74.0, -126.0, 0.1),
        (-128.0, -124.0, 0.8),
    ] {
        let boat = Frame::new(x, 0.05, z, yaw);
        let hull = [
            (-3.2, 1.0, 0.1, 0.2),
            (-2.2, 0.45, 0.9, 0.6),
            (0.0, 0.3, 1.3, 0.7),
            (2.2, 0.45, 0.9, 0.6),
            (3.2, 1.0, 0.1, 0.2),
        ]
        .map(|(x, y, w, h)| (boat.p(x, y, 0.0), w, h));
        sweep(m, &hull, (0x3b2430, 0.15));
        m.beam(boat.p(2.1, 0.6, 0.0), boat.p(2.3, 2.5, 0.0), 0.05, OAK, 0.1);
        lantern(m, boat.p(2.3, 2.5, 0.0), 0.4, 0.85, LAMP_GOLD, false);
        boat.block(m, [-0.4, 1.2, 0.0], [2.0, 0.9, 1.0], (PAPER_DEEP.0, 0.9));
    }
}

/// Vermilion arches climbing the eastern hill between the shop rows.
fn hill_stair(m: &mut Mesh) {
    let z = 1.0;
    let climb = |x: f32| ((x - 41.0) / 43.0).clamp(0.0, 1.0) * 12.6;
    for i in 0..54 {
        let x = 41.0 + i as f32 * 0.8;
        let y = climb(x);
        let tone = if i % 2 == 0 { STONE_PALE } else { STONE };
        let at = Vec3::new(x, y * 0.5, z);
        m.block(at, Vec3::new(0.82, y + 0.35, 4.6), tone, 0.12);
    }
    for i in 0..15 {
        let x = 30.5 + i as f32 * 3.7;
        let y = climb(x) + 0.14;
        let f = Frame::new(x, y, z, -FRAC_PI_2);
        let red = (VERMILION, 0.3);
        for hand in [-1.0, 1.0] {
            let post = [
                (f.p(hand * 1.75, 0.0, 0.0), 0.28, 0.28),
                (f.p(hand * 1.62, 3.9, 0.0), 0.24, 0.24),
            ];
            sweep(m, &post, red);
            f.block(m, [hand * 1.75, 0.2, 0.0], [0.42, 0.4, 0.42], (SOOT, 0.05));
        }
        f.block(m, [0.0, 3.2, 0.0], [3.9, 0.2, 0.16], red);
        let bow =
            [-2.5_f32, -1.2, 0.0, 1.2, 2.5].map(|x| (f.p(x, 3.95 + 0.05 * x * x, 0.0), 0.3, 0.28));
        sweep(m, &bow, red);
        if i % 2 == 0 {
            lantern(m, f.p(0.0, 3.1, 0.0), 0.26, 0.56, LAMP_GOLD, false);
        }
    }
    // The hill shrine at the top of the climb.
    let shrine = Tower {
        tiers: &[
            tier(3.6, 4.4, 2.5, 2.3, false),
            tier(2.4, 3.2, 2.0, 2.8, false),
        ],
        glaze: TEAL,
        body: 0x6a3030,
        tile: 0.8,
        spire: 4.0,
        near: false,
    };
    tower(m, Frame::new(91.0, 12.5, 1.0, 0.0), &shrine);
}

/// Seven thin storeys on the western hill, a needle against the sky.
fn needle_pagoda(m: &mut Mesh) {
    let needle = Tower {
        tiers: &[
            tier(4.0, 4.2, 2.5, 1.5, false),
            tier(3.7, 3.4, 2.4, 1.5, false),
            tier(3.4, 3.2, 2.3, 1.4, false),
            tier(3.1, 3.0, 2.2, 1.4, false),
            tier(2.8, 2.9, 2.1, 1.3, false),
            tier(2.5, 2.8, 2.0, 1.3, false),
            tier(2.2, 2.7, 1.9, 2.6, false),
        ],
        glaze: INDIGO,
        body: 0x6b3434,
        tile: 1.8,
        spire: 8.0,
        near: false,
    };
    tower(m, Frame::new(-80.0, 6.3, 12.0, 0.3), &needle);
}

/// Places kept clear for landmarks and lanes as `[x, z, radius]`.
const CLEARINGS: [[f32; 3]; 11] = [
    [34.5, -43.0, 13.0],
    [-35.0, -42.0, 13.0],
    [-80.0, 12.0, 10.0],
    [91.0, 1.0, 10.0],
    [0.0, 42.0, 22.0],
    [10.0, -150.0, 52.0],
    [46.0, 1.0, 5.0],
    [56.0, 1.0, 5.0],
    [66.0, 1.0, 5.0],
    [76.0, 1.0, 5.0],
    [-104.0, -112.0, 66.0],
];

fn is_clear(x: f32, z: f32, reach: f32) -> bool {
    let lane = z < -34.0 && (x - avenue(z)).abs() < 13.0 + reach;
    !lane
        && CLEARINGS
            .iter()
            .all(|[cx, cz, r]| (x - cx).powi(2) + (z - cz).powi(2) > (r + reach * 0.5).powi(2))
}

/// Second rows, hillside streets and the roofs that fade into mist.
fn neighbourhoods(m: &mut Mesh) {
    let mut dice = Dice::new(1889);
    // Rows just behind the shops. Heights alternate so the skyline breathes.
    for hand in [-1.0_f32, 1.0] {
        for i in 0..6 {
            let z = -26.0 + i as f32 * 10.6 + dice.span(-0.8, 0.8);
            let x = hand * dice.span(42.0, 44.0);
            if !is_clear(x, z, 3.0) {
                continue;
            }
            let tall = [8.8, 5.4, 10.2, 6.2, 9.4, 4.8][(i + (hand > 0.0) as usize * 2) % 6];
            let f = Frame::new(x, 0.14, z, -hand * FRAC_PI_2 + dice.span(-0.06, 0.06));
            cottage(m, f, [dice.span(7.4, 9.0), tall, 6.4], &mut dice);
        }
    }
    // Hill streets on terrace contours.
    for (x, from, count, pitch) in [
        (57.0, -50.0, 9, 12.6),
        (74.5, -70.0, 10, 13.2),
        (-61.0, -28.0, 7, 12.8),
        (-82.0, -18.0, 7, 13.0),
        (95.0, -78.0, 9, 13.8),
        (-109.0, 0.0, 5, 13.0),
    ] {
        for i in 0..count {
            let z = from + i as f32 * pitch + dice.span(-1.4, 1.4);
            let x = x + dice.span(-2.2, 2.2);
            if !is_clear(x, z, 5.0) || dice.roll() < 0.08 {
                continue;
            }
            let yaw = -x.signum() * FRAC_PI_2 + dice.span(-0.14, 0.14);
            let f = Frame::new(x, ground(x, z) + 0.15, z, yaw);
            let size = [
                dice.span(6.4, 9.6),
                dice.span(3.2, 7.4),
                dice.span(5.6, 7.6),
            ];
            let plain = x.abs() > 88.0 || x.abs() > 68.0 && i % 2 == 1;
            if plain {
                far_house(m, f, size, 0.16, &mut dice);
            } else {
                cottage(m, f, size, &mut dice);
            }
        }
    }
    // South streets behind the playhouse.
    for (z, count) in [(57.0, 6), (73.0, 7), (94.0, 8)] {
        for i in 0..count {
            let x = (i as f32 - (count - 1) as f32 * 0.5) * 13.2 + dice.span(-1.5, 1.5);
            if !is_clear(x, z, 4.0) {
                continue;
            }
            let f = Frame::new(x, ground(x, z) + 0.15, z, PI + dice.span(-0.1, 0.1));
            let size = [
                dice.span(7.0, 10.0),
                dice.span(3.4, 7.0),
                dice.span(5.8, 7.4),
            ];
            if z > 60.0 {
                far_house(m, f, size, 0.08, &mut dice);
            } else {
                cottage(m, f, size, &mut dice);
            }
        }
    }
    // The far quarter, scattered but never on the lake, lane or mount.
    let mut placed = 0;
    for _ in 0..900 {
        if placed >= 165 {
            break;
        }
        let bearing = dice.span(0.0, TAU);
        let radius = dice.span(62.0, 182.0);
        let (x, z) = (bearing.sin() * radius, -bearing.cos() * radius);
        let on_hill = ground(x, z) > 1.0;
        let crowded = on_hill && x.abs() < 118.0 && z.abs() < 100.0;
        if crowded || z > 48.0 && z < 102.0 && x.abs() < 60.0 || !is_clear(x, z, 4.0) {
            continue;
        }
        placed += 1;
        let face_court = (-x).atan2(-z) + dice.span(-0.35, 0.35);
        let f = Frame::new(x, ground(x, z), z, face_court);
        let size = [
            dice.span(6.0, 11.0),
            dice.span(2.8, 6.4),
            dice.span(5.0, 8.0),
        ];
        let haze = ((radius - 60.0) / 190.0).clamp(0.0, 0.62);
        // Anyone hovering at the gate sees the first northern roofs up close.
        if z < -40.0 && radius < 78.0 {
            cottage(m, f, size, &mut dice);
        } else {
            far_house(m, f, size, haze, &mut dice);
        }
        if dice.roll() < 0.55 {
            let paper = dice.pick(&[LAMP_GOLD, LAMP_RED, LAMP_CREAM], LAMP_GOLD);
            let at = f.p(
                dice.span(-5.0, 5.0),
                dice.span(2.4, 3.4),
                dice.span(5.0, 7.0),
            );
            spark(m, at, dice.span(0.28, 0.5), paper);
        }
    }
}

/// Shops, lamps and garlands down the bending processional way.
fn procession(m: &mut Mesh) {
    let mut dice = Dice::new(77);
    type Front = (&'static [Storey], [u32; 2], u32, &'static [Glyph]);
    let fronts: [Front; 4] = [
        (
            &[
                Storey("gng", 3.7, true, false),
                Storey("dd", 3.0, false, true),
            ],
            PLUM,
            0x24506a,
            &[G_FIRE],
        ),
        (
            &[Storey("rnr", 3.9, true, false)],
            TEAL,
            0x8c2c2c,
            &[G_LIGHT],
        ),
        (
            &[
                Storey("xn", 3.6, true, false),
                Storey("rr", 3.2, false, false),
            ],
            INDIGO,
            0x8c2c2c,
            &[G_TEA],
        ),
        (
            &[
                Storey("sns", 3.8, true, false),
                Storey("gg", 3.1, false, true),
            ],
            JADE,
            0x2d3f74,
            &[G_MOON],
        ),
    ];
    for (i, (storeys, glaze, cloth, marks)) in fronts.into_iter().enumerate() {
        let hand = if i % 2 == 0 { -1.0 } else { 1.0 };
        let z = -44.5 - (i / 2) as f32 * 11.0 - (i % 2) as f32 * 2.0;
        shop(
            m,
            &Shop {
                frame: Frame::new(avenue(z) + hand * 9.6, 0.14, z, -hand * FRAC_PI_2),
                width: 8.2,
                depth: 7.0,
                storeys,
                glaze,
                wall: 0x3d2d3c,
                cloth,
                marks,
                hip: i == 1,
                near: false,
            },
        );
    }
    for i in 0..8 {
        let hand = if i % 2 == 0 { -1.0 } else { 1.0 };
        let z = -68.0 - (i / 2) as f32 * 11.0 - (i % 2) as f32 * 3.0;
        let f = Frame::new(avenue(z) + hand * 13.2, 0.1, z, -hand * FRAC_PI_2);
        let tall = [4.2, 7.4, 6.4, 3.8, 3.6, 6.8, 5.6, 4.4][i];
        cottage(m, f, [8.6, tall, 6.2], &mut dice);
    }
    for i in 0..9 {
        let z = -38.5 - i as f32 * 8.4;
        let x = avenue(z);
        for hand in [-1.0, 1.0] {
            stone_lamp(m, Vec3::new(x + hand * 6.5, 0.14, z), 1.15);
        }
        // Crossing garlands stay high enough to frame, never close, the view.
        if (2..8).contains(&i) {
            let tall = 8.6 + (i % 3) as f32 * 0.7;
            let (a, b) = (
                Vec3::new(x - 7.4, tall, z),
                Vec3::new(x + 7.4, tall, z - 2.5),
            );
            for pole in [a, b] {
                let foot = Vec3::new(pole.x, 0.0, pole.z);
                m.beam(foot, pole + Vec3::Y * 0.4, 0.09, OAK, 0.08);
            }
            garland(m, a, b, 1.0, 5, 0.36);
        }
    }
}

/// Kites held over the city on red thread.
fn kites(m: &mut Mesh) {
    for (at, tie, yaw, size, porcelain) in [
        (
            Vec3::new(46.0, 37.0, -74.0),
            Vec3::new(40.0, 6.0, -60.0),
            -0.5,
            3.4,
            true,
        ),
        (
            Vec3::new(52.0, 29.0, 22.0),
            Vec3::new(43.0, 8.0, 12.0),
            -1.7,
            2.6,
            false,
        ),
        (
            Vec3::new(-50.0, 31.0, 38.0),
            Vec3::new(-42.0, 9.0, 26.0),
            2.1,
            2.8,
            false,
        ),
    ] {
        let f = Frame {
            origin: at,
            turn: Quat::from_rotation_y(yaw) * Quat::from_rotation_x(0.32),
        };
        let front = f.dir(0.0, 0.0, 1.0);
        let s = size;
        if porcelain {
            mask(m, f, s * 0.8, 8);
        }
        // Swept wings in three feathered bands.
        for hand in [-1.0_f32, 1.0] {
            for (k, tone) in [0xd8452f, 0xf0c070, 0x2f6f86].into_iter().enumerate() {
                let (a, b) = (k as f32 * 0.34, k as f32 * 0.34 + 0.3);
                let wing = [
                    f.p(hand * s * 0.25, s * (0.55 - a), -0.1),
                    f.p(hand * s * (1.9 - a * 0.8), s * (0.95 - a * 0.9), -0.5),
                    f.p(hand * s * (1.75 - a * 0.8), s * (0.62 - b * 0.8), -0.5),
                    f.p(hand * s * 0.2, s * (0.55 - b), -0.1),
                ];
                face(m, wing, front, (tone, 0.42));
            }
        }
        if !porcelain {
            let body = [
                f.p(0.0, s * 0.95, 0.1),
                f.p(-s * 0.3, s * 0.3, 0.0),
                f.p(0.0, -s * 0.9, 0.0),
                f.p(s * 0.3, s * 0.3, 0.0),
            ];
            face(m, body, front, (CLOTH_CREAM.0, 0.45));
        }
        for (k, hand) in [-0.5_f32, 0.0, 0.5].into_iter().enumerate() {
            let tail: Vec<_> = (0..=9)
                .map(|i| {
                    let t = i as f32 / 9.0;
                    let wave = (t * 8.0 + k as f32).sin() * 0.5 * t;
                    f.p(hand * s + wave, -s * (0.6 + t * 2.4), -t * s * 0.8)
                })
                .collect();
            rope(m, &tail, 0.22, [THREAD, GILT, THREAD][k]);
        }
        rope(m, &hanging(at, tie, 3.0, 14), 0.07, THREAD);
    }
}

// ---------------------------------------------------------------------------
// The square.
// ---------------------------------------------------------------------------

/// West of the court: an old, uneven merchants' row broken by a lane.
fn west_row(m: &mut Mesh) {
    let row: [(f32, f32, f32, Shop); 6] = [
        place(
            25.4,
            9.2,
            0.0,
            &[
                Storey("gnng", 3.7, true, false),
                Storey("ddd", 3.1, false, true),
            ],
            INDIGO,
            &[G_TEA],
        ),
        place(
            17.0,
            6.6,
            0.9,
            &[Storey("#n#", 3.6, true, false)],
            TEAL,
            &[G_RICE],
        ),
        place(
            7.3,
            11.4,
            0.0,
            &[
                Storey("xgnngx", 4.0, true, false),
                Storey("ssss", 3.3, true, true),
                Storey("rrr", 2.9, false, true),
            ],
            PLUM,
            &[G_MOON, G_LIGHT],
        ),
        place(
            -6.6,
            8.0,
            0.4,
            &[
                Storey("gnx", 3.6, true, false),
                Storey("go.", 3.4, false, false),
            ],
            SLATE,
            &[G_FIRE],
        ),
        place(
            -14.8,
            7.6,
            1.3,
            &[
                Storey("sns", 3.9, true, false),
                Storey("dd", 3.3, true, true),
                Storey("gg", 2.9, false, false),
            ],
            JADE,
            &[G_HEAVEN],
        ),
        place(
            -24.2,
            9.6,
            0.0,
            &[
                Storey("rn#", 3.8, true, false),
                Storey("xx", 2.9, false, true),
            ],
            INDIGO,
            &[G_MARKET],
        ),
    ];
    for (i, (z, width, inset, mut s)) in row.into_iter().enumerate() {
        s.frame = Frame::new(-27.4 - inset, 0.14, z, FRAC_PI_2);
        s.width = width;
        s.hip = i == 2 || i == 1;
        s.wall = [0x3d2d3c, 0x35485a, 0x46303a, 0x31445a, 0x3b3350, 0x463038][i];
        s.cloth = [0x2d3f74, 0x8c2c2c, 0x6f2536, 0x1f5a5e, 0x8c2c2c, 0x2d3f74][i];
        shop(m, &s);
    }
    // A roofed footbridge joins the inn and its neighbour over the lane.
    let f = Frame::new(-31.4, 4.5, -0.5, FRAC_PI_2);
    f.block(m, [0.0, 0.0, 0.0], [4.6, 0.3, 2.2], (OAK, 0.14));
    for z in [-1.0, 1.0] {
        f.block(m, [0.0, 0.75, z], [4.6, 1.0, 0.1], (LACQUER, 0.2));
        for x in [-1.9, 0.0, 1.9] {
            f.block(m, [x, 1.5, z], [0.16, 2.8, 0.16], (LACQUER, 0.2));
        }
        lantern(m, f.p(0.0, -0.1, z), 0.34, 0.8, LAMP_RED, true);
    }
    let cover = Roof {
        inner: [2.5, 0.0],
        outer: [2.6, 1.7],
        wall: [2.3, 1.0],
        top: 1.1,
        eave: 0.0,
        lift: 0.35,
        gable: true,
        tile: 0.44,
        glaze: TEAL,
        trim: (LACQUER, 0.18),
        work: [Work::Dressed, Work::Absent, Work::Tiled, Work::Absent],
    };
    cover.draw(m, f.at(0.0, 2.9, 0.0));
}

/// East of the court: craftspeople, with the vermilion stair between them.
fn east_row(m: &mut Mesh) {
    let row: [(f32, f32, f32, Shop); 6] = [
        place(
            24.8,
            10.4,
            0.0,
            &[
                Storey("rnnr", 3.9, true, false),
                Storey("gog", 3.4, true, false),
                Storey("sss", 2.8, false, true),
            ],
            TEAL,
            &[G_ROBE],
        ),
        place(
            15.8,
            6.8,
            0.7,
            &[
                Storey("gn", 3.6, true, false),
                Storey("xx", 3.0, false, true),
            ],
            PLUM,
            &[G_LAMP],
        ),
        place(
            8.2,
            7.4,
            0.0,
            &[Storey("dnd", 3.9, true, false)],
            INDIGO,
            &[G_LIGHT],
        ),
        place(
            -6.4,
            9.0,
            0.0,
            &[
                Storey("xn#", 3.7, true, false),
                Storey("ddd", 3.2, false, true),
            ],
            JADE,
            &[G_RICE],
        ),
        place(
            -15.6,
            8.4,
            0.8,
            &[
                Storey("gnng", 4.0, true, false),
                Storey("rr", 3.3, true, true),
                Storey("oo", 3.2, false, false),
            ],
            INDIGO,
            &[G_THOUSAND, G_LAMP],
        ),
        place(
            -24.8,
            8.6,
            0.0,
            &[
                Storey("sns", 3.6, true, false),
                Storey("ggg", 3.0, false, false),
            ],
            SLATE,
            &[G_MOUNTAIN],
        ),
    ];
    for (i, (z, width, inset, mut s)) in row.into_iter().enumerate() {
        s.frame = Frame::new(27.4 + inset, 0.14, z, -FRAC_PI_2);
        s.width = width;
        s.hip = i == 2 || i == 4;
        s.wall = [0x46303a, 0x3b3350, 0x35485a, 0x463038, 0x3d2d3c, 0x31445a][i];
        s.cloth = [0x6f2536, 0x1f5a5e, 0x2d3f74, 0x8c2c2c, 0x2d3f74, 0x1f5a5e][i];
        shop(m, &s);
    }
    // The tailor hangs an unpainted face over the door.
    let trade = Frame::new(27.0, 5.75, 24.8, -FRAC_PI_2);
    mask(m, trade.at(0.0, 0.1, 0.3), 0.62, 8);
}

fn place(
    z: f32,
    width: f32,
    inset: f32,
    storeys: &'static [Storey],
    glaze: [u32; 2],
    marks: &'static [Glyph],
) -> (f32, f32, f32, Shop) {
    let shop = Shop {
        frame: Frame::new(0.0, 0.0, 0.0, 0.0),
        width,
        depth: 7.4,
        storeys,
        glaze,
        wall: PLASTER,
        cloth: LACQUER,
        marks,
        hip: false,
        near: true,
    };
    (z, width, inset, shop)
}

/// Banners, stalls, garlands, trees and walls at the edge of play.
fn festival_edge(m: &mut Mesh) {
    let red = (0xa52d2c, 0.2);
    let blue = (0x2b4480, 0.2);
    let ink = (0x2a1620, 0.1);
    for (x, z, tall, marks, cloth, tone) in [
        (-25.75, 21.0, 6.8, &[G_MYRIAD, G_LAMP][..], red, CLOTH_CREAM),
        (-25.75, 13.2, 6.2, &[G_MOON, G_LIGHT][..], CLOTH_CREAM, ink),
        (
            -25.75,
            -2.6,
            7.2,
            &[G_MYRIAD, G_LAMP][..],
            blue,
            CLOTH_CREAM,
        ),
        (
            -25.75,
            -10.8,
            6.4,
            &[G_HEAVEN, G_FIRE][..],
            CLOTH_CREAM,
            ink,
        ),
        (
            -25.75,
            -19.2,
            7.0,
            &[G_THOUSAND, G_LAMP][..],
            red,
            CLOTH_CREAM,
        ),
        (24.95, 19.2, 6.4, &[G_ROBE, G_MARKET][..], CLOTH_CREAM, ink),
        (24.95, 12.0, 7.0, &[G_MYRIAD, G_LAMP][..], blue, CLOTH_CREAM),
        (24.95, 4.0, 6.6, &[G_MOUNTAIN, G_MOON][..], red, CLOTH_CREAM),
        (24.95, -10.9, 7.2, &[G_MYRIAD, G_LAMP][..], red, CLOTH_CREAM),
        (
            24.95,
            -20.2,
            6.4,
            &[G_LIGHT, G_HEAVEN][..],
            CLOTH_CREAM,
            ink,
        ),
    ] {
        let yaw = if x < 0.0 { 0.5 } else { -0.5 };
        banner(m, Frame::new(x, 0.14, z, yaw), tall, marks, cloth, tone);
    }
    let stripes = [
        [0xa52d2c, 0xe8d5ae],
        [0x24506a, 0xe8d5ae],
        [0x1f5a5e, 0xd9a24a],
    ];
    for (i, (hand, z)) in [
        (-1.0, 29.0),
        (-1.0, -8.4),
        (-1.0, -27.6),
        (1.0, 28.6),
        (1.0, -5.4),
        (1.0, -26.0),
    ]
    .into_iter()
    .enumerate()
    {
        let f = Frame::new(hand * 25.85, 0.14, z, -hand * FRAC_PI_2);
        stall(m, f, [2, 1, 0, 0, 2, 1][i], stripes[i % 3]);
    }
    // North and south garden walls leave dark air between the landmarks.
    for hand in [-1.0_f32, 1.0] {
        garden_wall(m, Frame::new(hand * 20.2, 0.14, -33.6, 0.0), 14.0, 3.4, 2);
        garden_wall(m, Frame::new(hand * 22.0, 0.14, 34.4, PI), 14.0, 3.0, 2);
    }
    for (x, z, tall, lean, leaf) in [
        (-18.5, -38.5, 9.5, Vec3::new(0.4, 0.0, -0.6), GINKGO),
        (19.5, -38.0, 8.0, Vec3::new(-0.5, 0.0, -0.4), PINE),
        (25.0, -39.0, 6.4, Vec3::new(0.6, 0.0, 0.2), MAPLE),
        (-26.0, -37.0, 5.6, Vec3::new(-0.4, 0.0, 0.0), PINE),
        (-20.5, 39.5, 10.0, Vec3::new(0.2, 0.0, 0.6), PINE),
        (21.0, 39.5, 8.6, Vec3::new(-0.3, 0.0, 0.5), MAPLE),
        (-34.5, -0.5, 5.2, Vec3::new(-0.3, 0.0, 0.2), MAPLE),
    ] {
        tree(m, Vec3::new(x, 0.14, z), tall, lean, leaf, true);
    }
    // Pines keep the temple mount dark at its edges.
    for i in 0..12 {
        let hand = if i % 2 == 0 { -1.0 } else { 1.0 };
        let step = (i / 2) as f32;
        let at = Vec3::new(
            TEMPLE.0 + hand * (12.0 + step * 4.3),
            5.0,
            -125.5 - step * 1.1,
        );
        let tall = 6.5 + (i * 5 % 7) as f32 * 0.6;
        tree(m, at, tall, Vec3::new(hand * 0.4, 0.0, 0.2), PINE, false);
    }
    // Garlands follow the court edge from roof to roof, never across it.
    for hand in [-1.0_f32, 1.0] {
        for (a, b, ya, yb, count) in [
            (-30.0, -19.0, 6.2, 7.4, 5),
            (-19.0, -7.0, 7.4, 6.6, 6),
            (9.0, 20.0, 7.6, 6.2, 5),
            (20.0, 30.0, 6.2, 7.6, 5),
        ] {
            let x = hand * 25.1;
            garland(
                m,
                Vec3::new(x, ya, a),
                Vec3::new(x, yb, b),
                0.9,
                count,
                0.25,
            );
        }
        for z in [-30.0, -19.0, -7.0, 9.0, 20.0, 30.0] {
            let x = hand * 25.1;
            m.beam(Vec3::new(x, 0.1, z), Vec3::new(x, 7.7, z), 0.06, OAK, 0.06);
        }
        for x in [14.0, 19.0, 24.0] {
            stone_lamp(m, Vec3::new(hand * x, 0.14, -32.4), 0.9);
            stone_lamp(m, Vec3::new(hand * x, 0.14, 32.7), 0.9);
        }
    }
}

/// Builds the whole city into `m`. The result never varies.
pub(super) fn build(m: &mut Mesh) {
    paving(m);
    hills(m);
    mountains(m);
    lake(m);
    great_gate(m);
    playhouse(m);
    west_row(m);
    east_row(m);
    festival_edge(m);
    bell_tower(m);
    drum_tower(m);
    temple(m);
    needle_pagoda(m);
    hill_stair(m);
    procession(m);
    neighbourhoods(m);
    kites(m);
}
