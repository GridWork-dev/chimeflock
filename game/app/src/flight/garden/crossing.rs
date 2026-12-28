//! The water road home. The double line of brass stitches on the causeway
//! repeats in the bridge soffit and carries through to the tailor's needle.
use super::*;
use cf_gameplay::flight::{
    journey::{CORNER_LAMP, QUAY_ENDS, QUAY_LIGHTS, QUAY_SPAN, RAIL_END, quay_shops},
    layout::{Block, CANAL, v},
};
use glam::Quat;
use std::f32::consts::{FRAC_PI_4, PI};

const LACQUER: u32 = 0x3f1e39;
const CHERRY: u32 = 0xb82739;
const CLOTH: u32 = 0x974869;
const PLUM: u32 = 0x603664;
const VIOLET: u32 = 0xbd78d8;
const HONEY: u32 = 0xffb850;
const BARGE: u32 = 0x5c3038;
const ROOF: u32 = 0x413864;
const MIN_Z: f32 = QUAY_ENDS[0];
const MAX_Z: f32 = QUAY_ENDS[1];
const BANK: f32 = 2.42;

/// Which solid of the canal's court each piece stands for, in the solver's
/// order: the arch deck and its piers (drawn by the shared gateway), the
/// bridge deck, then for each side, west first, its bridge pier, the rail
/// and corner post at each end of the bridge, the quay posts at each quay
/// end, each shop's eave and three roof rows, the gate tower and the boats.
pub(super) mod piece {
    pub const ARCH_DECK: usize = 0;
    pub const BRIDGE_DECK: usize = 3;
    fn base(side: f32) -> usize {
        if side < 0. { 4 } else { 51 }
    }
    fn far(end: f32) -> usize {
        usize::from(end > 0.)
    }
    pub fn bridge_pier(side: f32) -> usize {
        base(side)
    }
    pub fn rail(side: f32, end: f32) -> usize {
        base(side) + 1 + 2 * far(end)
    }
    pub fn corner_post(side: f32, end: f32) -> usize {
        base(side) + 2 + 2 * far(end)
    }
    /// The quay post at quay end `end` (0 north, by the gate towers) and
    /// lamp `k` (0 to 2).
    pub fn quay_post(side: f32, end: usize, k: usize) -> usize {
        base(side) + 5 + 3 * end + k
    }
    pub fn gate_tower(side: f32) -> usize {
        base(side) + 43
    }
    pub fn boat(side: f32, i: usize) -> usize {
        base(side) + 44 + i
    }
}

pub(super) fn build(m: &mut Mesh, fit: &mut Fitter) {
    canal(m, fit);
    bridge(m, fit);
    window(m, fit);
    for side in [-1., 1.] {
        shops(m, side);
        // Each boat sits on the rules' mooring, east boats south, west north.
        for (i, [x, _, z]) in CANAL.boats.centers.into_iter().enumerate() {
            fit.part(m, piece::boat(side, i), |m| {
                sampan(m, vec3(x * side, 0., z + CANAL.boats.stagger * side), side);
            });
        }
    }
}

fn canal(m: &mut Mesh, fit: &mut Fitter) {
    m.material = Material::Timber;
    for sign in [-1., 1.] {
        let v = |x: f32, z: f32| vec3(x * sign, SURFACE, z);
        let previous = m.material;
        m.material = Material::Water;
        m.quad(
            v(BANK, MAX_Z),
            v(BANK, MIN_Z),
            v(22.9, MIN_Z),
            v(22.9, MAX_Z),
            0x2667a4,
            0.,
        );
        m.material = previous;
        // Low stones form a two-metre margin either side of the entrance.
        let stride = (MAX_Z - MIN_Z) / 27.;
        for j in 0..27 {
            let z = MIN_Z + stride * (j as f32 + 0.5);
            let center = vec3((BANK - 0.013) * sign, 0.047, z);
            m.block(
                center,
                vec3(0.36, 0.094, stride - 0.023),
                if j % 3 == 0 { 0x3d4767 } else { 0x343b5d },
                0.15,
            );
            let d = Vec3::Z * stride;
            for step in [-1., 1.] {
                let a = center + d * 0.245 * step;
                m.block(
                    a + Vec3::Y * 0.051,
                    vec3(0.035, 0.014, stride * 0.32),
                    GOLD,
                    0.77,
                );
            }
            if j % 3 == 0 {
                // Brass swallowtail insets point toward the lit windows.
                let p = center + Vec3::Y * 0.056;
                for k in [-1., 1.] {
                    m.tri(
                        p - d * 0.111,
                        p + Vec3::X * 0.125 * k + d * 0.056,
                        p + d * 0.009,
                        GLOW,
                        1.72,
                    );
                }
            }
        }
        // Break up a long view along the quay with reflected needle lights.
        // The third to fifth lamps stand on the rules' quay posts, each with
        // the slab under it; the sixth is already inside the shopfront.
        for (i, x) in QUAY_LIGHTS.into_iter().enumerate() {
            for (end, z) in QUAY_ENDS.into_iter().enumerate() {
                let base = vec3(sign * x, 0., z);
                let light = |m: &mut Mesh| {
                    m.block(base + Vec3::Y * 0.072, vec3(3.39, 0.144, 0.5), BLUE, 0.18);
                    m.block(base + Vec3::Y * 0.154, vec3(3.39, 0.03, 0.065), GOLD, 0.69);
                    if i > 1 {
                        m.block(base + Vec3::Y * 0.52, vec3(0.17, 1.04, 0.17), BARGE, 0.1);
                        lamp(m, base + Vec3::Y * 1.32, 0.247, HONEY);
                    }
                };
                match i {
                    2..=4 => fit.part(m, piece::quay_post(sign, end, i - 2), light),
                    _ => light(m),
                }
            }
        }
    }
}

// The rules' canal deck, which the solver and camera collide with. The
// lacquered deck runs from its underside to a reveal below the planks, and
// the planks finish level with its top.
const BRIDGE: Block = CANAL.solid.bridge_deck;
const UNDERSIDE: f32 = BRIDGE.center[1] - BRIDGE.size[1] * 0.5;
const WALKWAY: f32 = BRIDGE.center[1] + BRIDGE.size[1] * 0.5;
const REVEAL: f32 = 0.06;
const PLANK: f32 = 0.08;
const DECK_HEIGHT: f32 = WALKWAY - REVEAL - UNDERSIDE;
// Centre and size of the lacquered deck, then the plank centre height and
// thickness.
const DECK: [Vec3; 2] = [
    vec3(
        BRIDGE.center[0],
        UNDERSIDE + DECK_HEIGHT * 0.5,
        BRIDGE.center[2],
    ),
    vec3(BRIDGE.size[0], DECK_HEIGHT, BRIDGE.size[2]),
];
const PLANKS: [f32; 2] = [WALKWAY - PLANK * 0.5, PLANK];

// The sill matches the physical deck at y=3.3. The curved fascia runs up
// the front of that deck, keeping the centre lane clear under the arch.
fn bridge(m: &mut Mesh, fit: &mut Fitter) {
    m.material = Material::Timber;
    fit.part(m, piece::BRIDGE_DECK, deck);
    let pier = CANAL.mirrored.bridge_pier;
    for sign in [-1., 1.] {
        let center = Vec3::X * pier.center[0] * sign + Vec3::Z * pier.center[2];
        fit.part(m, piece::bridge_pier(sign), |m| pier_body(m, center));
        for end in [-1., 1.] {
            fit.part(m, piece::bridge_pier(sign), |m| pier_end(m, center, end));
            fit.part(m, piece::corner_post(sign, end), |m| corner(m, sign, end));
            fit.part(m, piece::BRIDGE_DECK, |m| knot(m, sign, end));
        }
    }
    // The rails stand on the rules' bridge rails, open over the walkway.
    let rail = CANAL.bridge_rail;
    for face in [-1., 1.] {
        let z = face * rail.z;
        for (h, high, wide, c, g) in [
            (3.93, 0.11, 0.26, CHERRY, 0.27),
            (4.04, 0.097, 0.18, GOLD, 0.76),
            (4.21, 0.15, 0.17, LACQUER, 0.15),
            (4.69, 0.09, 0.12, GOLD, 0.59),
            (4.77, 0.12, 0.18, CHERRY, 0.17),
        ] {
            // Keep the centre lane flush with the walkable deck. The
            // opening is real on both banks, even on a very low skim.
            if h < WALKWAY {
                fit.part(m, piece::BRIDGE_DECK, |m| {
                    m.block(vec3(0., h, z), vec3(rail.reach * 2., high, wide), c, g);
                });
            } else {
                let span = rail.reach - RAIL_END;
                for side in [-1., 1.] {
                    fit.part(m, piece::rail(side, face), |m| {
                        m.block(
                            vec3(side * (RAIL_END + span * 0.5), h, z),
                            vec3(span, high, wide),
                            c,
                            g,
                        );
                    });
                }
            }
        }
        for i in -14..=14 {
            let x = i as f32 * 0.55;
            if x.abs() < RAIL_END {
                continue;
            }
            fit.part(m, piece::rail(x.signum(), face), |m| {
                baluster(m, i, z, face)
            });
        }
        fit.part(m, piece::BRIDGE_DECK, |m| carp_arch(m, z, face));
    }
}

/// The lacquered deck, its planks and the gold beams under them.
fn deck(m: &mut Mesh) {
    m.block(DECK[0], DECK[1], LACQUER, 0.15);
    for i in 0..36 {
        let x = (i as f32 - 17.5) * DECK[1].x / 36.;
        m.block(
            vec3(x, PLANKS[0], 0.),
            vec3(DECK[1].x / 36. - 0.017, PLANKS[1], DECK[1].z),
            if i % 2 == 0 { BARGE } else { 0x783535 },
            0.23,
        );
        let at = vec3(x, 3.294, 0.);
        let w = Vec3::X * 0.057;
        let beam = Vec3::Z * 1.93;
        m.quad(
            at - w - beam,
            at + w - beam,
            at + w + beam,
            at - w + beam,
            GOLD,
            0.49,
        );
    }
}

/// A bridge pier's body and its trim bands.
fn pier_body(m: &mut Mesh, center: Vec3) {
    let pier = CANAL.mirrored.bridge_pier;
    {
        m.block(center + Vec3::Y * pier.center[1], v(pier.size), BLUE, 0.19);
        for (h, w, color) in [
            (0.2, 0.33, INK),
            (0.44, 0.074, GOLD),
            (2.84, 0.23, CHERRY),
            (3.15, 0.29, BARGE),
        ] {
            m.block(center + Vec3::Y * h, vec3(1.91, w, 3.59), color, 0.44);
        }
    }
}

/// The posts and lozenges on a bridge pier's `end` face.
fn pier_end(m: &mut Mesh, center: Vec3, end: f32) {
    {
        {
            let off = center + Vec3::Z * 1.76 * end;
            for x in [-0.57, 0.57] {
                m.block(off + vec3(x, 1.73, 0.), vec3(0.17, 2.5, 0.29), CHERRY, 0.18);
            }
            for (y, w, c, g) in [
                (1.69, 0.746, LACQUER, 0.2),
                (1.69, 0.59, GOLD, 0.92),
                (1.69, 0.46, CHERRY, 0.61),
            ] {
                m.oriented(
                    off + vec3(0., y, end * (0.28 - 0.3 * w)),
                    vec3(w, w, 0.097),
                    Quat::from_rotation_z(FRAC_PI_4),
                    c,
                    g,
                );
            }
        }
    }
}

/// The lamp pillar on the corner post at the `sign`, `end` corner.
fn corner(m: &mut Mesh, sign: f32, end: f32) {
    {
        {
            let pillar = CORNER_LAMP * vec3(sign, 1., end);
            m.block(
                pillar + Vec3::Y * 0.76,
                vec3(0.42, 1.62, 0.42),
                CHERRY,
                0.24,
            );
            m.block(pillar + Vec3::Y * 1.59, vec3(0.62, 0.14, 0.62), GOLD, 0.75);
            lamp(m, pillar + Vec3::Y * 2.16, 0.52, HONEY);
            m.tube(
                pillar + Vec3::Y * 2.72,
                pillar + Vec3::Y * 3.12,
                0.81,
                0.12,
                8,
                ROOF,
                0.23,
            );
            m.oval(
                pillar + Vec3::Y * 3.16,
                Vec3::splat(0.135),
                6,
                4,
                GOLD,
                0.84,
            );
        }
    }
}

/// The lamp hung under the deck's edge at the `sign`, `end` corner.
fn knot(m: &mut Mesh, sign: f32, end: f32) {
    {
        {
            let knot = vec3(sign * 4.085, 2.74, end * 1.89);
            lamp(m, knot, 0.31, 0xff6a34);
            m.tube(
                knot + Vec3::Y * 0.29,
                knot + Vec3::Y * 0.78,
                0.016,
                0.019,
                5,
                GOLD,
                0.64,
            );
            m.tube(
                knot - Vec3::Y * 0.31,
                knot - Vec3::Y * 0.94,
                0.036,
                0.093,
                5,
                CHERRY,
                0.47,
            );
        }
    }
}

/// A rail's baluster `i` along the `face` side, its cap and the lozenge
/// beside it.
fn baluster(m: &mut Mesh, i: i32, z: f32, face: f32) {
    {
        {
            let x = i as f32 * 0.55;
            let at = vec3(x, 4.51, z);
            m.block(at, vec3(0.098, 0.94, 0.12), CHERRY, 0.28);
            m.block(at + Vec3::Y * 0.49, vec3(0.171, 0.071, 0.16), GOLD, 0.77);
            if i != 14 && (x + 0.275).abs() > RAIL_END {
                let a = at + vec3(0.275, 0., 0.);
                let p = Vec3::X * 0.225;
                let y = Vec3::Y * 0.171;
                m.quad(a + p, a + y, a - p, a - y, GOLD, 0.49);
                let a = a + Vec3::Z * 0.032 * face;
                m.quad(
                    a + p * 0.69,
                    a + y * 0.66,
                    a - p * 0.69,
                    a - y * 0.66,
                    PLUM,
                    0.33,
                );
            }
        }
    }
}

/// The carp arch over the channel on the `face` side, with amber teeth.
fn carp_arch(m: &mut Mesh, z: f32, face: f32) {
    {
        // Fine amber teeth line the underside of the carp arch.
        let arc = |a: f32, delta: f32, z0: f32| {
            vec3(
                (5.87 + delta) * a.cos(),
                (3.71 + delta) * a.sin(),
                z + z0 * face,
            )
        };
        for i in 0..56 {
            let a = PI * i as f32 / 56.;
            let b = PI * (i + 1) as f32 / 56.;
            for (h0, h1, c, g) in [
                (-0.059, 0.035, GLOW, 1.65),
                (0.035, 0.258, CHERRY, 0.4),
                (0.258, 0.33, GOLD, 1.22),
            ] {
                m.quad(
                    arc(a, h0, 0.17),
                    arc(b, h0, 0.17),
                    arc(b, h1, 0.17),
                    arc(a, h1, 0.17),
                    c,
                    g,
                );
            }
            let mid = (a + b) * 0.5;
            m.quad(
                arc(mid, 0.065, 0.205),
                arc(a, 0.145, 0.205),
                arc(mid, 0.226, 0.205),
                arc(b, 0.145, 0.205),
                if i % 2 == 0 { GLOW } else { HONEY },
                0.94,
            );
            if (arc(mid, 0., 0.).x).abs() > 3. {
                let cap = |angle: f32| arc(angle, 0.076, 0.149).with_y(3.85);
                m.quad(
                    arc(a, 0.018, 0.149),
                    arc(b, 0.018, 0.149),
                    cap(b),
                    cap(a),
                    LACQUER,
                    0.24,
                );
            }
        }
    }
}

// Bright low panes send a warm streak of light back under the crossing.
// The house mark is a needle standing in a round paper window, with one
// strand of vermilion thread winding across its face.
fn window(m: &mut Mesh, fit: &mut Fitter) {
    let arch = (&CANAL.solid.arch_deck, &CANAL.mirrored.arch_pier);
    gateway(m, fit, arch, CHERRY, LACQUER, HONEY);
    fit.part(m, piece::ARCH_DECK, needle);
    m.material = Material::Timber;
    for side in [-1., 1.] {
        fit.part(m, piece::gate_tower(side), |m| gate_tower(m, side));
    }
}

/// The round paper window on the arch's face, its needle and thread.
fn needle(m: &mut Mesh) {
    let face = vec3(0., 9.78, -24.61);
    let at = |a: f32, r: f32| face + vec3(a.sin(), a.cos(), 0.) * r;
    m.material = Material::Silk;
    for i in 0..56 {
        let a = TAU * i as f32 / 56.;
        let b = TAU * (i + 1) as f32 / 56.;
        m.tri(face, at(a, 2.13), at(b, 2.13), GLOW, 1.77);
        for (l, h, c, g) in [
            (2.13, 2.21, LACQUER, 0.15),
            (2.21, 2.31, GOLD, 0.94),
            (2.31, 2.51, CHERRY, 0.33),
            (2.51, 2.54, GLOW, 1.54),
        ] {
            m.quad(at(a, l), at(b, l), at(b, h), at(a, h), c, g);
        }
        let edge = Vec3::Z * 0.39;
        m.quad(
            at(a, 2.54),
            at(a, 2.54) - edge,
            at(b, 2.54) - edge,
            at(b, 2.54),
            BARGE,
            0.15,
        );
    }
    let z = Vec3::Z * 0.12;
    let point = |x, y| face + vec3(x, y, 0.) + z;
    let hole = point(0.66, 1.11);
    let eye = |a: f32| {
        hole + vec3(
            0.20 * a.cos() + 0.21 * a.sin(),
            -0.11 * a.cos() + 0.38 * a.sin(),
            0.,
        )
    };
    let mut prior = eye(0.);
    for i in 1..=20 {
        let p = eye(i as f32 * TAU / 20.);
        m.tube(prior, p, 0.075, 0.075, 6, INK, 0.11);
        prior = p;
    }
    m.tri(
        point(-0.91, -1.64),
        point(0.28, 0.81),
        point(0.58, 0.64),
        INK,
        0.08,
    );
    let thread = |s: f32| {
        let x = 1.98 * s;
        let y = 0.71 + 0.42 * (s * 5.6).sin() + 0.036 * s;
        point(x, y) + Vec3::Z * (0.084 * (0.33 - s).tanh() + 0.114)
    };
    for j in 0..42 {
        let l = j as f32 / 21. - 1.;
        let r = (j + 1) as f32 / 21. - 1.;
        let up = Vec3::Y * 0.098;
        m.quad(
            thread(l) - up,
            thread(r) - up,
            thread(r) + up,
            thread(l) + up,
            CHERRY,
            0.47,
        );
    }
}

/// The gate tower on the `side` side: its body, lit panels, posts, eaves,
/// the valance over the lintel and the loom weights.
fn gate_tower(m: &mut Mesh, side: f32) {
    let tower = CANAL.mirrored.gate_tower;
    {
        let x = side * tower.center[0];
        let base = vec3(x, 0., tower.center[2]);
        m.block(
            base + Vec3::Y * tower.center[1],
            v(tower.size),
            LACQUER,
            0.26,
        );
        for j in 0..5 {
            let at = base + vec3((j as f32 - 2.) * 1.04, 0., 1.04);
            for (y, h, c, g) in [(2.42, 3.72, HONEY, 1.71), (6.37, 2.66, GLOW, 1.15)] {
                m.block(at + Vec3::Y * y, vec3(0.94, h, 0.057), c, g);
                for k in -2..=2 {
                    let p = at + vec3(0., y + k as f32 * h * 0.18, 0.061);
                    m.block(p, vec3(1.03, 0.041, 0.049), LACQUER, 0.17);
                }
            }
        }
        for j in [-1., 0., 1.] {
            let post = base + vec3(2.7 * j, 0., 1.25);
            m.block(post + Vec3::Y * 4.33, vec3(0.226, 8.66, 0.26), CHERRY, 0.32);
            for h in [0.27, 4.69, 8.41] {
                m.block(post + Vec3::Y * h, vec3(0.37, 0.14, 0.34), GOLD, 0.93);
            }
        }
        for h in [4.64, 8.46] {
            let eave = base + vec3(0., h, 1.42);
            m.block(eave, vec3(6.1, 0.39, 1.32), BARGE, 0.11);
            m.block(
                eave + vec3(0., -0.136, 0.68),
                vec3(6.1, 0.065, 0.093),
                GOLD,
                1.05,
            );
            m.oriented(
                eave + Vec3::Y * 0.29,
                vec3(6.38, 0.26, 1.85),
                Quat::from_rotation_x(0.19),
                ROOF,
                0.26,
            );
        }
        // A long dyed valance ends in a serrated tail above the lintel.
        for i in 0..22 {
            let j = i as f32;
            let height = 9.43 + 0.26 * (j * 0.71).cos() - 0.057 * j;
            let x = (2.28 + j * 0.49) * side;
            let cap = vec3(x, height, -25.3);
            let h = Vec3::Y * (0.38 + (j * 0.61).sin() * 0.17);
            let v = Vec3::X * 0.237;
            m.tri(
                cap - v,
                cap + v,
                cap - h,
                if i % 2 == 0 { GOLD } else { CHERRY },
                0.81,
            );
            m.block(cap + Vec3::Y * 0.053, vec3(0.53, 0.11, 0.19), BARGE, 0.18);
        }
        // Loom weights hang from the lower balcony on short threads.
        for i in 0..5 {
            let p = base + vec3((i as f32 - 2.) * 0.98, 4.44, 1.89);
            let drop = 0.57 + 0.17 * (i as f32 - 2.).abs();
            m.tube(p, p - Vec3::Y * drop, 0.02, 0.02, 5, GOLD, 0.52);
            lamp(
                m,
                p - Vec3::Y * drop,
                0.30,
                if i % 2 == 0 { 0xf63e22 } else { HONEY },
            );
        }
    }
}

fn shops(m: &mut Mesh, sign: f32) {
    m.material = Material::Timber;
    for (i, (base, height)) in quay_shops(sign).enumerate() {
        let x = Vec3::X * sign;
        let dye = match i % 3 {
            0 => CHERRY,
            1 => PLUM,
            _ => CLOTH,
        };
        let light = if (i % 2 == 0) == (sign > 0.) {
            HONEY
        } else {
            VIOLET
        };
        m.block(
            base + Vec3::Y * height * 0.5,
            vec3(2.46, height, 6.66),
            LACQUER,
            0.24,
        );
        let sill = base - x * 1.24;
        for j in 0..6 {
            let p = sill + Vec3::Z * 1.02 * (j as f32 - 2.5);
            m.block(
                p + Vec3::Y * 1.82,
                vec3(0.09, 2.46, 0.897),
                light,
                0.93 + 0.175 * (j as f32 * 2.71).sin(),
            );
            m.block(
                p + vec3(0., 1.77, 0.487),
                vec3(0.27, 3.42, 0.11),
                CHERRY,
                0.21,
            );
            for dy in [-0.79, -0.63, 0.63, 0.79] {
                m.block(
                    p - x * 0.067 + Vec3::Y * (1.82 + dy),
                    vec3(0.053, 0.058, 0.936),
                    BARGE,
                    0.2,
                );
            }
            let eave = p + Vec3::Y * height - x * 0.62;
            m.letter(
                [
                    eave - Vec3::Z * 0.5,
                    eave + Vec3::Z * 0.49,
                    eave + Vec3::Z * 0.48 - Vec3::Y * 0.68,
                    eave - Vec3::Z * 0.45 - Vec3::Y * 0.84,
                ],
                dye,
                0.57,
                b"<>**<>"[j],
                [0, 255],
            );
        }
        for h in [0.39, 3.17, height] {
            let center = sill + Vec3::Y * h - x * 0.32;
            m.block(center, vec3(1.06, 0.21, 6.61), INK, 0.17);
            m.block(center - x * 0.54, vec3(0.067, 0.062, 6.61), GOLD, 0.72);
        }
        for k in 0..17 {
            let above = base + vec3(0., height, 0.393 * (k as f32 - 8.));
            let p = above - x * 0.73 + Vec3::Y * (0.51 + 0.29 * ((k as f32 - 8.) * 0.129).powi(4));
            let tilt = Quat::from_rotation_z(sign * 0.245);
            m.oriented(
                p,
                vec3(4.41, 0.21, 0.394),
                tilt,
                if k % 2 == 0 { ROOF } else { BLUE },
                0.19,
            );
            m.oriented(
                p - x * 2.2 - Vec3::Y * 0.546,
                vec3(0.14, 0.22, 0.399),
                tilt,
                dye,
                0.44,
            );
        }
        for s in [-1., 1.] {
            let post = sill - x * 0.76 + Vec3::Z * 3.08 * s;
            m.block(
                post + Vec3::Y * height * 0.5,
                vec3(0.19, height, 0.26),
                CHERRY,
                0.19,
            );
            let anchor = post - x * 0.93 + Vec3::Y * (height + 0.064);
            m.tube(anchor, anchor - Vec3::Y, 0.035, 0.035, 5, INK, 0.11);
            lamp(
                m,
                anchor - Vec3::Y * 1.39,
                0.42,
                if i % 2 == 0 { VIOLET } else { 0xff612d },
            );
        }
    }
    // Tie each strand to a bridge finial and the nearest corner post.
    for dz in [-1., 1.] {
        let knot = CORNER_LAMP * vec3(sign, 1., dz) + Vec3::Y * 3.16;
        let post = vec3(sign * 20.71, 3.68, dz * (QUAY_SPAN * 2.5 + 3.08));
        let pos = |u: f32| knot.lerp(post, u) - Vec3::Y * (u * PI).sin() * 2.18;
        for i in 0..13 {
            let u = i as f32 / 13.;
            let p = pos(u);
            let q = pos((i + 1) as f32 / 13.);
            m.tube(p, q, 0.025, 0.025, 5, GOLD, 0.23);
            let mid = (p + q) * 0.5;
            if i % 3 == 1 {
                m.tube(mid, mid - Vec3::Y * 0.32, 0.024, 0.024, 5, GOLD, 0.46);
                lamp(
                    m,
                    mid - Vec3::Y * 0.72,
                    0.412,
                    if i % 2 == 0 { 0xff5828 } else { HONEY },
                );
            } else {
                let d = (q - p).normalize_or_zero() * 0.38;
                let tail = mid - Vec3::Y * (0.78 + 0.44 * (u * 9.).sin().abs());
                m.tri(
                    mid + d,
                    mid - d,
                    tail,
                    if i % 2 == 0 { VIOLET } else { CHERRY },
                    0.65,
                );
                m.tri(
                    mid + d * 0.77,
                    mid - d * 0.77,
                    tail + Vec3::Y * 0.26,
                    GLOW,
                    0.61,
                );
            }
        }
    }
}

fn sampan(m: &mut Mesh, base: Vec3, side: f32) {
    m.material = Material::Timber;
    let point = |z: f32, side: f32, down: f32| {
        let k = (z / 3.4).abs();
        base + vec3(
            side * (0.95 - 0.31 * down) * (1. - k.powf(3.1)),
            0.65 + 0.57 * k.powi(3) - 0.74 * down,
            z,
        )
    };
    for sign in [-1., 1.] {
        for j in 0..14 {
            let z = 6.8 * (j as f32 / 14. - 0.5);
            let end = 6.8 * ((j + 1) as f32 / 14. - 0.5);
            let a = point(z, sign, 0.);
            let b = point(end, sign, 0.);
            m.quad(a, b, point(end, sign, 1.), point(z, sign, 1.), BARGE, 0.28);
            m.quad(a, b, point(end, 0., 0.), point(z, 0., 0.), 0x473442, 0.28);
            m.tube(a, b, 0.056, 0.055, 4, GOLD, 0.72);
            let upper = Vec3::Y * 0.17;
            let trim = Vec3::Y * 0.054;
            m.quad(a - upper, b - upper, b - trim, a - trim, CHERRY, 0.64);
        }
    }
    let pole = base + vec3(side * 0.44, 0.71, -2.14);
    let hook = pole + vec3(-side * 0.88, 2.69, 0.);
    m.tube(pole, pole + Vec3::Y * 2.94, 0.079, 0.042, 6, BARGE, 0.27);
    m.tube(hook, pole + Vec3::Y * 2.69, 0.038, 0.057, 6, GOLD, 0.4);
    lamp(m, hook - Vec3::Y * 0.48, 0.41, HONEY);
    let roof = |i: usize, z: f32| {
        let a = PI * i as f32 / 10.;
        base + vec3(1.05 * a.cos(), 1.16 + 1.01 * a.sin(), z)
    };
    for i in 0..10 {
        let a = roof(i, -0.9);
        let b = roof(i + 1, -0.9);
        let c = roof(i + 1, 1.7);
        let d = roof(i, 1.7);
        m.quad(a, b, c, d, if i % 2 == 0 { CLOTH } else { CHERRY }, 0.57);
        m.tube(a, b, 0.029, 0.029, 4, GOLD, 0.86);
        m.tube(c, d, 0.029, 0.029, 4, GOLD, 0.86);
        m.tri(a, b, base + vec3(0., 0.94, -0.9), 0xf08246, 0.79);
        m.tri(c, d, base + vec3(0., 0.94, 1.7), HONEY, 0.81);
    }
    for sign in [-1., 1.] {
        m.block(
            base + vec3(0.94 * sign, 0.88, 0.4),
            vec3(0.069, 0.55, 2.42),
            HONEY,
            1.13,
        );
        for j in 0..7 {
            m.block(
                base + vec3(sign, 0.89, -0.86 + j as f32 * 0.411),
                vec3(0.087, 0.59, 0.082),
                BARGE,
                0.18,
            );
        }
    }
    let oar = base + vec3(-side * 0.86, 1.14, 1.66);
    m.tube(
        oar + Vec3::Y * 0.17,
        base + vec3(-side * 1.92, 0.06, 3.16),
        0.051,
        0.065,
        5,
        GOLD,
        0.47,
    );
}

pub(super) fn drift(m: &mut Mesh, t: f32, wake: &Wake, quiet: bool) {
    if !quiet {
        ripples(m, wake, |p| {
            (BANK + 0.19..21.45).contains(&p.x.abs()) && (MIN_Z..MAX_Z).contains(&p.z)
        });
    }
    m.material = Material::Silk;
    // Two opposed currents run beside the stones. The folds and flame
    // of each paper lamp rock about a shared keel.
    for j in 0..26 {
        let f = j as f32;
        let sign = if j % 2 == 0 { 1. } else { -1. };
        let age = (f * 0.377 + t * (0.016 + 0.004 * (f * 1.25).sin())).fract();
        let envelope = (age.min(1. - age) * 18.).min(1.);
        let z = sign * (22.7 - age * 44.);
        let phase = t * 1.7 + f * 1.43;
        let x = if j % 4 < 2 { 3.68 } else { 8.59 };
        let center = vec3(sign * (x + 0.47 * (t * 0.49 + f * 0.943).sin()), 0.056, z);
        let push = wake.pressure(center + Vec3::Y * 0.37, 3.82);
        let center = center + vec3(sign * 0.65, 0.12, -sign * 0.27) * push;
        let size = (0.81 + 0.19 * (f * 1.33).cos()) * envelope;
        let roll = Quat::from_rotation_x(0.092 * phase.sin() - 0.19 * push)
            * Quat::from_rotation_z(0.13 * (phase * 1.15).sin() - sign * push * 0.42);
        let side = roll * Vec3::X * size;
        let along = roll * Vec3::NEG_Z * (sign * size);
        let up = roll * Vec3::Y * size;
        let bow = center + along * 0.57 + up * 0.37;
        let stern = center - along * 0.57 + up * 0.37;
        for s in [-1., 1.] {
            let rail = center + side * s * 0.218 + up * 0.237;
            let keel = center + side * s * 0.109;
            let warm = if j % 3 == 0 { 0xff6734 } else { GOLD };
            m.tri(
                rail,
                keel,
                bow,
                if sign > 0. { PORCELAIN } else { HONEY },
                0.91,
            );
            m.tri(rail, stern, keel, warm, 1.19);
            m.tri(keel + along * 0.139, stern, bow, CLOTH, 0.69);
            let tail = center.with_y(0.032) + Vec3::X * s * size;
            let start = tail - along.with_y(0.) * 0.37 - Vec3::X * s * size * 0.76;
            let end = tail - along.with_y(0.) * 1.13 - Vec3::X * s * size * 0.41;
            m.tri(start, end, end + Vec3::Z * 0.091 * size, CELADON, 0.68);
        }
        let ember = center + up * (0.46 + 0.036 * (phase * 4.1).sin());
        let flame = if j % 4 == 2 { 0xff9688 } else { GLOW };
        m.oval(
            ember,
            vec3(0.118, 0.227, 0.119) * size,
            6,
            4,
            flame,
            2.73 + 1.16 * push,
        );
        for dir in [side, along] {
            let tip = ember + up * 0.37 + along * (0.07 * (phase * 4.1).sin());
            m.tri(ember - dir * 0.091, ember + dir * 0.091, tip, flame, 2.57);
        }
    }
}

#[cfg(test)]
mod layout {
    use super::*;
    use cf_gameplay::flight::{Kind, journey::Place};

    // Each piece index names the solid of the canal's court it is fitted
    // onto, by kind and by the centre the court gives it.
    #[test]
    fn every_piece_index_names_its_solid() {
        let court = Place::Canal.court();
        let at = |i: usize, kind: Kind, c: Vec3| {
            let s = court.solids[i];
            assert_eq!(s.kind, kind, "solid {i}");
            assert!(((s.min + s.max) * 0.5).distance(c) < 1e-3, "solid {i}");
        };
        at(
            piece::ARCH_DECK,
            Kind::Deck,
            v(CANAL.solid.arch_deck.center),
        );
        at(
            piece::BRIDGE_DECK,
            Kind::Deck,
            v(CANAL.solid.bridge_deck.center),
        );
        let x = |side: f32, c: [f32; 3]| vec3(side * c[0], c[1], c[2]);
        for side in [-1., 1.] {
            let pier = CANAL.mirrored.bridge_pier.center;
            at(piece::bridge_pier(side), Kind::Pier, x(side, pier));
            let rail = CANAL.bridge_rail;
            for end in [-1., 1.] {
                let mid = RAIL_END + (rail.reach - RAIL_END) * 0.5;
                at(
                    piece::rail(side, end),
                    Kind::Pier,
                    vec3(side * mid, rail.y, end * rail.z),
                );
                let lamp = CORNER_LAMP * vec3(side, 1., end) + Vec3::Y * CANAL.corner_post.rise;
                at(piece::corner_post(side, end), Kind::Pier, lamp);
            }
            for (e, z) in QUAY_ENDS.into_iter().enumerate() {
                for k in 0..3 {
                    let post = vec3(side * QUAY_LIGHTS[k + 2], CANAL.quay_post.y, z);
                    at(piece::quay_post(side, e, k), Kind::Pier, post);
                }
            }
            let tower = CANAL.mirrored.gate_tower.center;
            at(piece::gate_tower(side), Kind::Tower, x(side, tower));
            for (i, c) in CANAL.boats.centers.into_iter().enumerate() {
                let c = vec3(side * c[0], c[1], c[2] + side * CANAL.boats.stagger);
                at(piece::boat(side, i), Kind::Pier, c);
            }
        }
        assert_eq!(court.solids.len(), 98);
    }

    // The drawn bridge is a copy of the rules' deck. Keep them together.
    #[test]
    fn the_drawn_bridge_sits_on_the_physical_deck() {
        let court = Place::Canal.court();
        let deck = court
            .solids
            .iter()
            .find(|s| s.kind == Kind::Deck && s.over(Vec3::ZERO, 0.));
        let Some(deck) = deck else {
            unreachable!("the canal court has no bridge deck");
        };
        // Both are read from the layout the court was built from.
        let underside = DECK[0].y - DECK[1].y * 0.5;
        let planks = PLANKS[0] + PLANKS[1] * 0.5;
        assert!(
            (underside - deck.min.y).abs() < 1e-6,
            "{underside} {deck:?}"
        );
        assert!((planks - deck.max.y).abs() < 1e-6, "{planks} {deck:?}");
        assert_eq!((DECK[0].x, DECK[0].z), (deck.center().x, deck.center().z));
        assert_eq!((DECK[1].x, DECK[1].z), (deck.size().x, deck.size().z));
    }
}
