//! Celadon, a repaired seam, and a plum drop caught in the crane's beak.
use super::*;
use cf_gameplay::flight::layout::GARDEN;
use glam::Quat;
use std::f32::consts::{FRAC_PI_2, PI};

const PEACH: u32 = 0xffb5ba;
const BLOOM: u32 = 0xf77896;
const WINE: u32 = 0x893e68;
const PEARL: u32 = 0xc6ffff;
const LAGOON: u32 = 0x37a9ac;
/// The pool's island stands under the rules' garden pillar.
const ISLAND: Vec3 = vec3(
    GARDEN.solid.pillar.center[0],
    0.,
    GARDEN.solid.pillar.center[2],
);
const SPOUT: Vec3 = vec3(-1.57, 1.59, 1.38);
const RIM: f32 = 7.6;
const TILE_TOP: f32 = 0.211;

/// Which solid of the garden's court each piece stands for, in the
/// solver's order: the arch deck and its piers (1 and 2, drawn by the
/// shared gateway), the pillar, then for each
/// side, west first, its screen wall, gate pier and four cloister piers.
pub(super) mod piece {
    pub const ARCH_DECK: usize = 0;
    pub const PILLAR: usize = 3;
    fn side_base(side: f32) -> usize {
        if side < 0. { 4 } else { 10 }
    }
    pub fn screen_wall(side: f32) -> usize {
        side_base(side)
    }
    pub fn gate_pier(side: f32) -> usize {
        side_base(side) + 1
    }
    pub fn cloister(side: f32, i: usize) -> usize {
        side_base(side) + 2 + i
    }
}

pub(super) fn build(m: &mut Mesh, fit: &mut Fitter) {
    basin(m);
    moon_gate(m, fit);
    fit.part(m, piece::PILLAR, crane);
    screen(m, fit);
    // A plum tree stands on each of the rules' cloister piers.
    for side in [-1., 1.] {
        for (i, [x, _, z]) in GARDEN.cloister.centers.into_iter().enumerate() {
            fit.part(m, piece::cloister(side, i), |m| {
                plum(m, vec3(side * x, 0., z), side, i as f32 * 1.77 + side);
            });
        }
    }
}

fn outward(a: f32) -> Vec3 {
    vec3(a.sin(), 0., a.cos())
}

fn basin(m: &mut Mesh) {
    m.material = Material::Porcelain;
    // Concentric glaze bands, with a deliberately dark joint between each
    // pair of curved rim tiles. The shallow lip is a runnable step.
    let profile = [
        (RIM - 0.62, SURFACE, LAGOON, 0.21),
        (RIM - 0.44, 0.154, BLUE, 0.12),
        (RIM - 0.41, TILE_TOP, GOLD, 0.65),
        (RIM - 0.34, TILE_TOP, 0x9ce2d3, 0.39),
        (RIM - 0.18, TILE_TOP, JADE, 0.27),
        (RIM + 0.17, TILE_TOP, 0x98c9ca, 0.33),
        (RIM + 0.32, TILE_TOP, GOLD, 0.65),
        (RIM + 0.37, TILE_TOP, BLUE, 0.16),
        (RIM + 0.42, 0.089, JADE, 0.28),
        (RIM + 0.48, 0.074, INK, 0.14),
        (RIM + 0.54, 0.019, INK, 0.15),
    ];
    const SEGMENTS: usize = 144;
    let origin = Vec3::Y * SURFACE;
    for i in 0..SEGMENTS {
        let a = i as f32 * TAU / SEGMENTS as f32;
        let b = (i + 1) as f32 * TAU / SEGMENTS as f32;
        let previous = m.material;
        m.material = Material::Water;
        m.tri(
            origin,
            origin + outward(a) * 7.06,
            origin + outward(b) * 7.06,
            LAGOON,
            0.,
        );
        m.material = previous;
        for band in profile.windows(2) {
            let (r0, y0, tint, glow) = band[0];
            let (r1, y1, ..) = band[1];
            let point = |angle: f32, r, y: f32| outward(angle) * r + Vec3::Y * y;
            m.quad(
                point(a, r0, y0),
                point(b, r0, y0),
                point(b, r1, y1),
                point(a, r1, y1),
                tint,
                glow,
            );
        }
        if i % 2 == 0 {
            let normal = outward(a);
            let tangent = outward(a + FRAC_PI_2);
            let seam = normal * RIM + Vec3::Y * (TILE_TOP + 0.004);
            let y = normal * 0.37;
            let x = tangent * 0.013;
            m.quad(
                seam - x - y,
                seam + x - y,
                seam + x + y,
                seam - x + y,
                BLUE,
                0.19,
            );
            let c = outward(b) * RIM + Vec3::Y * (TILE_TOP + 0.007);
            m.quad(
                c + tangent * 0.165,
                c - normal * 0.092,
                c - tangent * 0.165,
                c + normal * 0.092,
                if i % 6 == 0 { GOLD } else { CELADON },
                0.65,
            );
        }
        for (r, width, tint) in [
            (8.62, 0.036, GOLD),
            (11.1, 0.032, LAGOON),
            (11.21, 0.024, CELADON),
        ] {
            let at = |angle: f32, h: f32| outward(angle) * (r + h) + Vec3::Y * 0.016;
            if i % 4 != 0 {
                m.quad(at(a, 0.), at(b, 0.), at(b, width), at(a, width), tint, 0.5);
            }
        }
    }

    // The break runs from the inside to the far side of the path, forking
    // into warm seams under the glaze. Keep clear of the player's footing.
    let break_line = [
        (-0.72, -0.85),
        (-0.45, -1.55),
        (-0.58, -2.31),
        (0.35, -3.08),
        (0.14, -3.72),
        (0.41, -4.46),
        (-0.11, -5.70),
        (0.23, -6.21),
        (-0.17, -6.95),
        (-0.06, -7.21),
        (-0.17, -7.63),
        (0.18, -7.95),
        (0.07, -8.11),
        (0.34, -8.51),
        (-0.14, -9.22),
        (0.27, -9.76),
        (0.17, -10.3),
        (0.65, -11.27),
        (0.53, -11.53),
    ];
    fracture(m, &break_line, 0.071);
    for branch in [
        [
            (0.35, -3.08),
            (1.23, -3.48),
            (1.53, -4.07),
            (2.40, -4.15),
            (2.57, -4.41),
        ],
        [
            (-0.11, -5.70),
            (-1.52, -5.90),
            (-1.98, -5.41),
            (-2.89, -5.32),
            (-3.37, -5.75),
        ],
        [
            (-0.14, -9.22),
            (-0.69, -9.54),
            (-0.84, -10.14),
            (-1.58, -10.31),
            (-1.91, -10.83),
        ],
        [
            (0.18, -7.95),
            (1.04, -8.46),
            (1.22, -9.06),
            (1.92, -9.6),
            (2.19, -10.12),
        ],
    ] {
        fracture(m, &branch, 0.031);
    }
    for i in 0..16 {
        let a = TAU * (i as f32 + 0.35) / 16.;
        let base = outward(a) * 6.4;
        let n = outward(a + FRAC_PI_2);
        for j in 0..4 {
            let h = 0.18 + 0.32 * (a * 11. + j as f32).sin().abs();
            let root = base + n * (j as f32 * 0.079);
            let tip = root + Vec3::Y * h + outward(a + j as f32 * 1.5) * 0.22;
            m.tri(root - n * 0.027, root + n * 0.027, tip, CELADON, 0.26);
        }
    }
}

fn fracture(m: &mut Mesh, points: &[(f32, f32)], width: f32) {
    let pos = |(x, z): (f32, f32)| {
        let y = match x.hypot(z) {
            ..7.0 => 0.047,
            7.0..8.0 => TILE_TOP + 0.022,
            8.0..8.15 => 0.087,
            _ => 0.028,
        };
        vec3(x, y, z)
    };
    let mut previous = Vec3::X * width;
    for (i, pair) in points.windows(2).enumerate() {
        let a = pos(pair[0]);
        let b = pos(pair[1]);
        let half = width * (0.64 + (i as f32 * 2.52).sin() * 0.35);
        let next = (b - a).cross(Vec3::Y).normalize_or_zero() * half;
        for (wide, color, g) in [(1.92, BLUE, 0.19), (1., GOLD, 1.78)] {
            let rise = Vec3::Y * (g * 0.003);
            m.quad(
                a - previous * wide + rise,
                a + previous * wide + rise,
                b + next * wide + rise,
                b - next * wide + rise,
                color,
                g,
            );
        }
        previous = next;
    }
}

// The pointed petals have a crease down each centre. The wax-paper
// underside is a different shade so the shape remains legible from above.
fn lotus(m: &mut Mesh, base: Vec3, r: f32, spread: f32) {
    m.material = Material::Silk;
    for j in 0..13 {
        let a = TAU * j as f32 / 14.;
        let b = TAU * (j + 1) as f32 / 14.;
        let v0 = base + outward(a) * r;
        let v1 = base + outward(b) * r;
        m.tri(
            base + Vec3::Y * 0.056,
            v0,
            v1,
            if j % 2 == 0 { 0x206768 } else { 0x245557 },
            0.09,
        );
    }
    for inner in [false, true] {
        for i in 0..8 {
            let a = TAU * (i as f32 + if inner { 0.5 } else { 0. }) / 8. + base.z;
            let d = outward(a) * r;
            let side = outward(a + FRAC_PI_2) * r;
            let y = Vec3::Y * r;
            let start = base + y * 0.072;
            let tip = start
                + if inner {
                    d * (0.365 + 0.35 * spread) + y * (0.79 - 0.245 * spread)
                } else {
                    d * (0.82 + 0.08 * spread) + y * (0.36 - 0.26 * spread)
                };
            let middle = start
                + if inner {
                    d * (0.35 + 0.15 * spread) + y * (0.32 - 0.15 * spread)
                } else {
                    d * 0.48 + y * (0.125 - 0.073 * spread)
                };
            let width = if inner { 0.152 } else { 0.23 };
            for sign in [-1., 1.] {
                let ridge = middle + y * 0.1;
                let lip = middle + side * (sign * width);
                m.tri(start, lip, ridge, if inner { PEACH } else { BLOOM }, 0.61);
                m.tri(
                    lip,
                    tip,
                    ridge,
                    if sign > 0. { PORCELAIN } else { PEACH },
                    0.73,
                );
            }
        }
    }
    m.oval(
        base + Vec3::Y * r * 0.51,
        Vec3::splat(r * 0.176),
        6,
        4,
        GLOW,
        2.35 + 1.31 * spread,
    );
}

// A pair of fans forms one circular aureole over the entrance. The rib
// spacing reverses at the keystone and the tips carry a gold cap.
fn moon_gate(m: &mut Mesh, fit: &mut Fitter) {
    let (deck, pier) = (&GARDEN.solid.arch_deck, &GARDEN.mirrored.arch_pier);
    gateway(m, fit, (deck, pier), CELADON, JADE, PEARL);
    m.material = Material::Porcelain;
    for sign in [-1., 1.] {
        fit.part(m, piece::ARCH_DECK, |m| aureole(m, sign, deck));
        fit.part(m, piece::gate_pier(sign), |m| gate_cap(m, sign));
    }
    fit.part(m, piece::ARCH_DECK, moon);
}

/// One fan of the aureole over the entrance, on the `sign` side.
fn aureole(m: &mut Mesh, sign: f32, deck: &Block) {
    let o = vec3(0., 4.02, deck.center[2]);
    {
        let point = |a: f32, r: f32, h: f32| o + vec3(sign * a.sin() * r, a.cos() * r, h);
        for i in 0..25 {
            let angle = |j| PI * (j as f32 - 0.01) / 39.;
            let a = angle(i);
            let b = angle(i + 1);
            for (lo, hi, z, tint, glow) in [
                (4.48, 4.62, 1.18, PEARL, 1.05),
                (4.62, 4.82, 1.17, INK, 0.14),
                (4.82, 4.93, 1.21, GOLD, 0.83),
                (4.93, 5.58, 1.18, BLUE, 0.25),
                (5.58, 5.75, 1.23, LAGOON, 0.74),
                (5.75, 5.84, 1.19, GOLD, 0.86),
            ] {
                for h in [-z, z] {
                    m.quad(
                        point(a, lo, h),
                        point(a, hi, h),
                        point(b, hi, h),
                        point(b, lo, h),
                        tint,
                        glow,
                    );
                }
            }
            for r in [4.48, 5.84] {
                m.quad(
                    point(a, r, -1.18),
                    point(a, r, 1.18),
                    point(b, r, 1.18),
                    point(b, r, -1.18),
                    JADE,
                    0.48,
                );
            }
            let mid = 0.5 * (a + b);
            m.quad(
                point(a, 5.26, 1.22),
                point(mid, 5.53, 1.22),
                point(b, 5.26, 1.22),
                point(mid, 4.98, 1.22),
                if i % 2 == 0 { CELADON } else { GOLD },
                0.91,
            );
        }
        for j in 0..13 {
            let a = 0.044 + 0.12 * j as f32;
            let reach = 6.54 + 2.29 * (0.075 + 3.5 * a).sin().abs();
            let root = point(a, 5.69, 0.);
            let tip = point(a, reach, 0.);
            let crest = point(a, 5.98 + (reach - 6.) * 0.28, 0.52);
            for d in [-1., 1.] {
                let corner = point(a + d * 0.063, 6.34 + (reach - 6.5) * 0.28, 0.);
                m.tri(root, corner, crest, JADE, 0.35);
                m.tri(
                    crest,
                    corner,
                    tip,
                    if d > 0. { CELADON } else { 0x4f87a2 },
                    0.35,
                );
            }
            m.tube(crest, tip, 0.03, 0.071, 5, GOLD, 0.76);
            m.oval(tip, Vec3::splat(0.1), 5, 4, PEARL, 1.56);
        }
    }
}

/// The lotus cap on the gate pier on the `sign` side.
fn gate_cap(m: &mut Mesh, sign: f32) {
    let post = GARDEN.mirrored.gate_pier.center;
    let cap = vec3(sign * post[0], 0., post[2]);
    for (y, r, h, c) in [
        (0., 1.18, 0.33, BLUE),
        (0.33, 0.85, 1.2, JADE),
        (1.53, 1.15, 0.17, GOLD),
        (1.7, 1.27, 0.14, BLUE),
    ] {
        m.tube(cap + Vec3::Y * y, cap + Vec3::Y * (y + h), r, r, 8, c, 0.39);
    }
    lotus(m, cap + Vec3::Y * 1.84, 1.42, 0.);
}

/// The gold moon on the arch's face.
fn moon(m: &mut Mesh) {
    let moon = vec3(0., 9.18, -24.73);
    m.oval(moon, vec3(1.18, 1.18, 0.24), 24, 14, GOLD, 1.1);
    m.oval(
        moon + Vec3::Z * 0.12,
        vec3(1.06, 1.06, 0.26),
        24,
        14,
        JADE,
        0.43,
    );
    for i in 0..9 {
        let a = TAU * i as f32 / 9.;
        let radial = |k: f32| Vec3::new(k.sin(), k.cos(), 0.);
        let center = moon + Vec3::Z * 0.416;
        m.quad(
            center + radial(a) * 0.09,
            center + radial(a - 0.18) * 0.51,
            center + radial(a) * 0.93,
            center + radial(a + 0.18) * 0.51,
            if i % 3 == 0 { PEARL } else { GLOW },
            1.42,
        );
    }
}

fn crane(m: &mut Mesh) {
    m.material = Material::Porcelain;
    let at = |x, y, z| ISLAND + vec3(x, y, z);
    for i in 0..9 {
        let a = i as f32 * TAU / 9.;
        let s = 0.42 + 0.15 * (a * 3. + 0.7).sin();
        let base = ISLAND + outward(a) * 0.82 + Vec3::Y * 0.08;
        m.oval(
            base,
            vec3(s, s * 0.68, s),
            6,
            4,
            if i % 2 == 0 { BLUE } else { JADE },
            0.14,
        );
    }
    m.tube(at(0., 0., 0.), at(0., 0.41, 0.), 1.08, 0.89, 12, INK, 0.17);
    m.band(
        at(0., 0.4, 0.),
        at(0., 0.61, 0.),
        0.89,
        0.86,
        12,
        JADE,
        0.21,
        b"/\\",
    );
    m.tube(
        at(0., 0.6, 0.),
        at(0., 0.66, 0.),
        0.92,
        0.89,
        12,
        GOLD,
        0.63,
    );
    for sign in [-1., 1.] {
        let knee = at(-0.09, 1.34, sign * 0.173);
        let foot = at(0.01 + sign * 0.15, 0.655, sign * 0.17);
        m.tube(foot, knee, 0.04, 0.053, 6, BLUE, 0.25);
        m.tube(
            knee,
            at(0., 2.02, sign * 0.175),
            0.065,
            0.097,
            6,
            GOLD,
            0.35,
        );
        m.oval(knee, Vec3::splat(0.076), 7, 4, GOLD, 0.75);
        for dir in [-1., 0., 1.] {
            m.tube(
                foot,
                foot + vec3(0.34 - dir * dir * 0.08, 0., dir * 0.12),
                0.036,
                0.017,
                5,
                BLUE,
                0.16,
            );
        }
    }
    m.oval(
        at(-0.05, 2.12, 0.),
        vec3(0.82, 0.46, 0.49),
        14,
        9,
        PORCELAIN,
        0.24,
    );
    // A folded porcelain neck, dipping to a single gilded drop.
    let spine = [
        (0.39, 2.08, 0., 0.34),
        (0.72, 2.42, 0.04, 0.19),
        (0.69, 2.76, 0.12, 0.116),
        (0.47, 3.04, 0.14, 0.113),
        (0.56, 3.37, 0.18, 0.129),
        (0.84, 3.58, 0.24, 0.153),
        (1.13, 3.46, 0.36, 0.174),
    ];
    for pair in spine.windows(2) {
        let (x0, y0, z0, r0) = pair[0];
        let (x1, y1, z1, r1) = pair[1];
        m.tube(at(x0, y0, z0), at(x1, y1, z1), r0, r1, 9, PEARL, 0.28);
        m.oval(at(x1, y1, z1), Vec3::splat(r1), 9, 5, PORCELAIN, 0.34);
    }
    let head = at(1.17, 3.42, 0.39);
    m.oval(head, vec3(0.285, 0.21, 0.24), 10, 6, PORCELAIN, 0.27);
    m.oval(
        head + vec3(-0.086, 0.133, -0.021),
        vec3(0.199, 0.092, 0.155),
        9,
        6,
        RUST,
        0.55,
    );
    let beak = head + vec3(0.15, -0.088, 0.06);
    m.tube(beak, SPOUT, 0.128, 0.022, 6, GOLD, 0.62);
    for sign in [-1., 1.] {
        let eye = head + vec3(0.044, 0.029, sign * 0.225);
        m.oval(eye, Vec3::splat(0.057), 7, 4, BLUE, 0.27);
        m.oval(
            eye + Vec3::Z * sign * 0.043,
            Vec3::splat(0.027),
            5,
            3,
            GLOW,
            1.27,
        );
        // Overlapping printed vanes curve down into dark lapis tips.
        for i in 0..9 {
            let f = i as f32 / 8.;
            let root = at(0.38 - f * 0.76, 2.29, sign * 0.32);
            let elbow = at(-0.34 - f * 0.62, 2.14 + f * 0.37, sign * (0.61 - 0.17 * f));
            let tip = at(-1.00 - f * 0.63, 1.54 + f * 0.97, sign * (0.31 + f * 0.19));
            let vane = vec3(0., 0.122, 0.055 * sign);
            m.quad(
                root,
                elbow + vane,
                tip,
                elbow - vane,
                if i % 2 == 0 { JADE } else { BLUE },
                0.22,
            );
            let ridge = elbow + Vec3::Z * sign * 0.052;
            m.tri(root, elbow + vane, ridge, PORCELAIN, 0.46);
            m.tri(
                elbow + vane,
                tip,
                ridge,
                if i % 3 == 0 { CELADON } else { INK },
                0.33,
            );
            m.tri(root, ridge, elbow - vane, PEARL, 0.35);
            m.tri(root, ridge, ridge + Vec3::Y * 0.026, GOLD, 0.71);
        }
    }
}

// The east screen wall (mirrored west): centre and size of the panel, the
// centre line of its trims, and the cap's centre height and thickness. A
// test keeps them inside and level with the rules' garden wall.
// The drawn screen stands in the rules' garden wall: its trim runs along the
// wall's centre line, the panel sits a little outboard and the cap finishes
// just under the wall top.
const SCREEN: cf_gameplay::flight::layout::Block = GARDEN.mirrored.screen_wall;
const TRIM_LINE: f32 = SCREEN.center[0];
const WALL_TOP: f32 = SCREEN.center[1] + SCREEN.size[1] * 0.5;
const WALL: [Vec3; 2] = [
    vec3(TRIM_LINE + 0.06, 2.06, SCREEN.center[2]),
    vec3(0.31, 4.12, SCREEN.size[2]),
];
const CAP: [f32; 2] = [WALL_TOP - 0.01, 0.045];

// A cloister of circular pierced screens quiets the festival behind the
// garden. The middle is left open to the skyline above the painted rail.
fn screen(m: &mut Mesh, fit: &mut Fitter) {
    m.material = Material::Timber;
    for side in [-1., 1.] {
        fit.part(m, piece::screen_wall(side), |m| screen_side(m, side));
    }
}

/// The screen wall on the `side` side, its trims, screens, posts and lamps.
fn screen_side(m: &mut Mesh, side: f32) {
    {
        let along = |x: f32, y, z| vec3(x * side, y, z);
        m.block(
            along(WALL[0].x, WALL[0].y, WALL[0].z),
            WALL[1],
            0x334561,
            0.13,
        );
        for (y, w, h, c, g) in [
            (0.34, 0.62, 0.68, BLUE, 0.12),
            (0.73, 0.72, 0.088, GOLD, 0.42),
            (3.96, 0.65, 0.12, JADE, 0.27),
            (4.18, 0.84, 0.32, INK, 0.11),
            (CAP[0], 0.87, CAP[1], CELADON, 0.45),
        ] {
            m.block(along(TRIM_LINE, y, 0.), vec3(w, h, WALL[1].z), c, g);
        }
        for i in -4..=4 {
            let z = i as f32 * 6.84;
            let center = along(23.768, 2.34, z);
            let x = Vec3::X * side;
            let point = |t: f32, r: f32| center + vec3(0., t.cos(), t.sin()) * r;
            for j in 0..24 {
                let a = j as f32 * TAU / 24.;
                let b = (j + 1) as f32 * TAU / 24.;
                m.tri(
                    center,
                    point(a, 1.23),
                    point(b, 1.23),
                    if i % 2 == 0 { 0xffbb92 } else { 0x80cde4 },
                    0.94,
                );
                m.quad(
                    point(a, 1.18) - x * 0.05,
                    point(b, 1.18) - x * 0.05,
                    point(b, 1.29) - x * 0.05,
                    point(a, 1.29) - x * 0.05,
                    GOLD,
                    0.55,
                );
                let tip = center - x * 0.075;
                let strut = point(a, 1.175) - x * 0.075;
                let ridge = point(a + TAU / 48., 0.64) - x * 0.075;
                m.tri(tip, strut, ridge, BLUE, 0.13);
            }
            let post = along(23.64, 0., z - 3.37);
            m.block(post + Vec3::Y * 2.28, vec3(0.38, 4.56, 0.42), INK, 0.27);
            let light = post + Vec3::Y * 4.87;
            lamp(m, light, 0.34, if i % 2 == 0 { PEARL } else { PEACH });
            m.tube(
                light + Vec3::Y * 0.36,
                light + Vec3::Y * 0.71,
                0.48,
                0.06,
                8,
                JADE,
                0.24,
            );
        }
    }
}

fn plum(m: &mut Mesh, base: Vec3, side: f32, seed: f32) {
    m.material = Material::Timber;
    let wind = seed.sin();
    m.tube(base, base + Vec3::Y * 0.64, 1.43, 1.17, 10, JADE, 0.14);
    m.tube(
        base + Vec3::Y * 0.56,
        base + Vec3::Y * 0.66,
        1.25,
        1.25,
        10,
        CELADON,
        0.42,
    );
    let bend = base + vec3(0.36 * side, 2.66 + wind * 0.55, wind * 0.39);
    let fork = bend + vec3(-0.62 * side, 1.46, 0.21);
    m.tube(base, bend, 0.56, 0.31, 8, INK, 0.16);
    m.tube(bend, fork, 0.33, 0.22, 8, INK, 0.17);
    for j in 0..6 {
        let a = seed + j as f32 * 2.4;
        let dir = outward(a);
        let right = outward(a + FRAC_PI_2);
        let root = if j % 2 == 0 { fork } else { bend };
        let shoulder = root + dir * 1.17 + Vec3::Y * (1.13 + j as f32 * 0.21);
        let tip = shoulder + dir * 1.54 + vec3(-side * 0.52, 0.55, 0.);
        m.tube(root, shoulder, 0.194, 0.126, 6, INK, 0.17);
        m.tube(shoulder, tip, 0.134, 0.067, 6, WINE, 0.09);
        for k in [-1., 0., 1.] {
            let p = tip + right * k * 0.88 + Vec3::Y * ((a + k * 8.).sin() * 0.61 + 0.34);
            m.tube(tip - dir * 0.21, p, 0.064, 0.027, 5, INK, 0.14);
            m.oval(
                p,
                vec3(1.38, 0.64, 1.08),
                7,
                4,
                if k > 0. { 0x7b3558 } else { WINE },
                0.16,
            );
            m.oval(
                p + dir * 0.22 + Vec3::Y * 0.29,
                vec3(1.28, 0.56, 1.12),
                7,
                4,
                if (a + k).cos() > 0. { 0xdb628a } else { BLOOM },
                0.39,
            );
            for bud in 0..12 {
                let b = bud as f32 * 2.4 + k;
                let here = p + outward(b) * 1.14 + Vec3::Y * (0.29 + 0.41 * (a + b * 7.1).sin());
                let axis = outward(b + FRAC_PI_2) * 0.19;
                let y = Vec3::Y * 0.156;
                m.quad(here + axis, here + y, here - axis, here - y, PEACH, 0.49);
                m.quad(
                    here + axis * 0.76,
                    here + dir * 0.28,
                    here - axis * 0.76,
                    here - dir * 0.28,
                    PORCELAIN,
                    0.52,
                );
            }
        }
        if j % 2 == 0 {
            let light = tip - Vec3::Y * (1.23 + 0.4 * wind);
            m.tube(tip, light, 0.026, 0.022, 4, BLUE, 0.19);
            lamp(m, light, 0.37, PEACH);
            m.tube(
                light - Vec3::Y * 0.38,
                light - Vec3::Y * 1.08,
                0.032,
                0.12,
                6,
                WINE,
                0.45,
            );
        }
    }
}

pub(super) fn breathe(m: &mut Mesh, t: f32, wake: &Wake, quiet: bool) {
    // Lily pads are sparse near the broad side of the turn.
    for (x, z, r) in [
        (-5.1, 2.87, 0.82),
        (-1.9, 4.84, 0.74),
        (-0.94, 5.64, 0.5),
        (2.72, 4.13, 0.96),
        (4.43, 3.55, 0.53),
        (5.64, -1.59, 0.58),
        (3.92, -2.85, 0.8),
        (-3.74, -3.68, 0.68),
        (-4.84, -3.26, 0.45),
        (-2.11, -0.65, 0.56),
        (0.83, 1.76, 0.6),
        (1.6, -5.29, 0.4),
    ] {
        let p = vec3(x, 0.046, z);
        let wash = wake.pressure(p + Vec3::Y * 0.53, 3.85);
        let bob = wash * (0.058 + 0.041 * (7.3 * t + z).sin());
        lotus(m, p + Vec3::Y * bob, r, wash);
    }

    m.material = Material::Porcelain;
    let age = (t * 1.32).fract();
    let drop = SPOUT.with_y(SPOUT.y - (SPOUT.y - SURFACE) * age * age);
    m.oval(
        drop,
        vec3(0.039, 0.06 + age * 0.039, 0.039),
        6,
        4,
        PEARL,
        1.42,
    );
    let origin = SPOUT.with_y(SURFACE + 0.008);
    for tail in [0., 1.] {
        let k = age + tail;
        let r = 0.031 + 0.46 * k;
        for i in 0..24 {
            let a = i as f32 * TAU / 24.;
            let b = (i + 1) as f32 * TAU / 24.;
            let w = r + 0.041 - 0.017 * k;
            m.quad(
                origin + outward(a) * r,
                origin + outward(b) * r,
                origin + outward(b) * w,
                origin + outward(a) * w,
                if tail == 0. { PEARL } else { CELADON },
                1.11 - k * 0.37,
            );
        }
    }
    if quiet {
        return;
    }
    ripples(m, wake, |p| p.x * p.x + p.z * p.z < 6.94 * 6.94);
    // Paper plum petals catch long enough on the air to follow from an
    // elevated orbit. Let them thin out near the creature's flight path.
    m.material = Material::Silk;
    for i in 0..102 {
        let f = i as f32;
        let k = (t * 0.137 + f * 0.527).fract();
        let side = if i % 2 == 0 { 1. } else { -1. };
        let p = vec3(
            side * (18. - k * 6.21) + 1.52 * (t * 1.3 + f * 2.43).sin(),
            7.85 * (1. - k),
            23. * (f * 45.16).sin() + 1.17 * (t + f * 1.17).cos(),
        );
        let lift = wake.pressure(p, 4.15);
        let curl = f * 2.412 + t + lift * 2.49;
        let p = p + vec3(0.52 * curl.cos(), 1.33, 0.52 * curl.sin()) * lift;
        let rot =
            Quat::from_rotation_y(curl) * Quat::from_rotation_x(f * 5.12 + t * 2.5 + lift * 3.1);
        let x = rot * Vec3::X * 0.045;
        let y = rot * Vec3::Y * 0.11;
        m.quad(
            p + x,
            p + y,
            p - x,
            p - y,
            if i % 4 == 0 { BLOOM } else { PEACH },
            0.73,
        );
    }
}

#[cfg(test)]
mod layout {
    use super::*;
    use cf_gameplay::flight::{Kind, journey::Place};

    // Each piece index names the solid of the garden's court it is fitted
    // onto, by kind and by the centre its layout table gives.
    #[test]
    fn every_piece_index_names_its_solid() {
        use cf_gameplay::flight::{Kind, journey::Place};
        let court = Place::Garden.court();
        let at = |i: usize, kind: Kind, c: [f32; 3]| {
            let s = court.solids[i];
            assert_eq!(s.kind, kind, "solid {i}");
            assert!(
                ((s.min + s.max) * 0.5).distance(Vec3::from(c)) < 1e-4,
                "solid {i}"
            );
        };
        at(piece::ARCH_DECK, Kind::Deck, GARDEN.solid.arch_deck.center);
        at(piece::PILLAR, Kind::Tower, GARDEN.solid.pillar.center);
        for side in [-1., 1.] {
            let x = |c: [f32; 3]| [side * c[0], c[1], c[2]];
            let pier = GARDEN.mirrored.arch_pier.center;
            at(if side < 0. { 1 } else { 2 }, Kind::Pier, x(pier));
            let wall = GARDEN.mirrored.screen_wall.center;
            at(piece::screen_wall(side), Kind::Tower, x(wall));
            let gate = GARDEN.mirrored.gate_pier.center;
            at(piece::gate_pier(side), Kind::Pier, x(gate));
            for (i, c) in GARDEN.cloister.centers.into_iter().enumerate() {
                at(piece::cloister(side, i), Kind::Pier, x(c));
            }
        }
        assert_eq!(court.solids.len(), 16);
    }

    // The drawn screen is placed from the rules' garden wall. The panel must
    // stay inside it and the cap must finish level with its top.
    #[test]
    fn the_drawn_screen_wall_matches_the_physical_wall() {
        let court = Place::Garden.court();
        for side in [-1., 1.] {
            let wall = court
                .solids
                .iter()
                .find(|s| s.kind == Kind::Tower && s.over(vec3(side * TRIM_LINE, 0., 0.), 0.));
            let Some(wall) = wall else {
                unreachable!("the garden court has no wall at x = {}", side * TRIM_LINE);
            };
            let (near, far) = (
                side * (WALL[0].x - WALL[1].x * 0.5),
                side * (WALL[0].x + WALL[1].x * 0.5),
            );
            for x in [near, far] {
                assert!((wall.min.x..=wall.max.x).contains(&x), "{x} {wall:?}");
            }
            assert_eq!(side * TRIM_LINE, wall.center().x);
            assert_eq!(WALL[1].z, wall.size().z);
            let cap = CAP[0] + CAP[1] * 0.5;
            assert!((cap - wall.max.y).abs() < 0.02, "{cap} {wall:?}");
        }
    }
}
