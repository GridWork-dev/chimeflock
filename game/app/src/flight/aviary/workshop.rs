//! Narrow galleries packed with bolts of silk flank the open practice lane.
//! Hanging strips reach across one corner of the balcony, leaving both
//! approaches to the round post clear.
use super::*;
use cf_gameplay::flight::layout::{AVIARY, Block};

const VIOLET: u32 = 0x62448e;
const WEFT: u32 = 0xe89361;
const REED: u32 = 0x223946;

/// Which solid of the aviary's court each piece stands for, in the
/// solver's order: the arch deck and its west and east piers, the practice
/// post, the bench, the perch block and the side lintel, then for each
/// side, west first, its gallery, gallery roof, rail, five rail posts and
/// side gate post.
pub(super) mod piece {
    pub const ARCH: (usize, [usize; 2]) = (0, [1, 2]);
    pub const POST: usize = 3;
    pub const BENCH: usize = 4;
    pub const PERCH: usize = 5;
    /// The side gate's lintel and its west and east posts.
    pub const SIDE_GATE: (usize, [usize; 2]) = (6, [15, 24]);
    fn base(side: f32) -> usize {
        if side < 0. { 7 } else { 16 }
    }
    pub fn rail(side: f32) -> usize {
        base(side) + 2
    }
    /// Rail post `j`, counted from the first along -z.
    pub fn rail_post(side: f32, j: usize) -> usize {
        base(side) + 3 + j
    }
}

pub(super) fn build(m: &mut Mesh, fit: &mut Fitter) {
    let aviary = cf_gameplay::flight::layout::AVIARY;
    let (pier, post) = (aviary.mirrored.arch_pier, aviary.side_gate_post);
    let arch = (pier.center[0], pier.size[1]);
    gate(m, fit, piece::ARCH, GATE.with_y(0.), arch, false);
    let side = (post.offset, post.size[1]);
    gate(m, fit, piece::SIDE_GATE, WATER_GATE, side, true);
    for s in [-1., 1.] {
        gallery(m, s);
        warp(m, s);
        bower(m, s, fit);
    }
    fit.part(m, piece::BENCH, sewing_table);
    fit.part(m, piece::POST, corner);
    fit.part(m, piece::PERCH, perch);
}

/// The rules' gallery: its inner face and its run along z.
const GALLERY: Block = AVIARY.mirrored.gallery;
const INNER: f32 = GALLERY.center[0] - GALLERY.size[0] * 0.5;
const MID: f32 = GALLERY.center[2];
/// The drawn roof's eaves, inward from the inner face. A test keeps them on
/// the rules' gallery roof; they are not derived because the arithmetic
/// would move the front eave by a rounding step.
const ROOF_FRONT: f32 = 1.36;
const ROOF_BACK: f32 = -9.26;

fn gallery(m: &mut Mesh, s: f32) {
    m.material = Material::Timber;
    let at = |d: f32, h: f32, z: f32| vec3(s * (INNER - d), h, z);
    let x = Vec3::X * (-s);
    m.block(
        at(-4.5, 3.31, MID),
        vec3(8.91, 6.62, GALLERY.size[2]),
        NIGHT,
        0.,
    );
    for h in [0.23, 0.6, 3.82, 4.31, 5.16] {
        m.block(at(0.11, h, MID), vec3(0.32, 0.17, 21.03), MULBERRY, 0.08);
        m.block(
            at(0.28, h + 0.048, MID),
            vec3(0.016, 0.052, GALLERY.size[2]),
            GOLD,
            0.39,
        );
    }
    // Stretched silks. Light from the looms breaks up at each folded edge.
    for bay in 0..5 {
        let z = 7.6 + bay as f32 * 4.2;
        let lit = (bay % 2 == 0) == (s < 0.);
        let glow = if lit { GINGER } else { 0x7cadae };
        m.block(
            at(0., 2.24, z),
            vec3(0.11, 3.15, 3.98),
            glow,
            if lit { 0.88 } else { 0.35 },
        );
        for k in -6..=6 {
            let p = at(0.12, 2.24, z + k as f32 * 0.31);
            let width = if k % 3 == 0 { 0.083 } else { 0.023 };
            m.block(
                p,
                vec3(0.103, 3.18, width),
                if k % 3 == 0 { TIMBER } else { OAK },
                0.07,
            );
        }
        for h in [0.74, 1.06, 1.72, 3.13, 3.46, 3.77] {
            m.block(at(0.135, h, z), vec3(0.13, 0.055, 4.15), TIMBER, 0.08);
        }
        for h in [1.34, 3.39] {
            for k in -3..=3 {
                let p = at(0.14, h, z + k as f32 * 0.5);
                m.oriented(
                    p,
                    vec3(0.08, 0.345, 0.345),
                    Quat::from_rotation_x(FRAC_PI_4),
                    OAK,
                    0.15,
                );
                m.oriented(
                    p + x * 0.03,
                    vec3(0.08, 0.255, 0.255),
                    Quat::from_rotation_x(FRAC_PI_4),
                    glow,
                    0.92,
                );
            }
        }
        m.block(at(0.25, 1.68, z), vec3(0.5, 0.13, 4.1), TIMBER, 0.);
        for j in -3..=3 {
            let cloth = [VIOLET, JADE, WEFT, SEA, POPPY, CLAY, GOLD][(3 + j) as usize];
            let p = at(0.3, 1.72, z + j as f32 * 0.435);
            let top = p + Vec3::Y * (0.59 + 0.17 * ((j + 4 * bay) as f32 * 2.).sin());
            m.tube(p, top, 0.176, 0.176, 7, cloth, 0.33);
            m.tube(top, top + Vec3::Y * 0.047, 0.12, 0.12, 6, TIMBER, 0.);
            let mid = p.lerp(top, 0.65);
            m.tube(mid, mid + Vec3::Y * 0.048, 0.181, 0.181, 7, PAPER, 0.6);
        }
        for k in [-1., 1.] {
            let p = at(0.18, 0., z + k * 2.02);
            m.tube(p, p + Vec3::Y * 5.3, 0.25, 0.18, 8, TIMBER, 0.22);
        }
        let a = at(0.21, 4.14, z);
        cord(m, a, a + Vec3::X * (-s * 1.4), 0.061, GOLD);
        let p = a + Vec3::X * (-s * 1.17);
        cord(m, p, p - Vec3::Y * 0.43, 0.025, TIMBER);
        lamp(
            m,
            p - Vec3::Y * 1.01,
            0.39,
            1.13,
            if lit { GINGER } else { GLASS },
        );
        let silk = if lit { 0x9c3542 } else { 0x395f7b };
        m.material = Material::Silk;
        for j in -3..=3 {
            let z0 = z + j as f32 * 0.57;
            let a = at(0.32, 5.43, z0);
            let w = Vec3::Z * 0.278;
            let b = at(0.47, 4.34 - 0.17 * (j as f32).cos(), z0);
            m.letter(
                [b - w, b + w, a + w, a - w],
                silk,
                0.22,
                if j % 2 == 0 { b'V' } else { b'*' },
                [0, 255],
            );
        }
        m.material = Material::Timber;
    }

    // Shaded roof above player height. Clipped wings and rows of brass caps
    // echo the silhouette of a folded bird, even when seen from above.
    let ridge = |d: f32, u: f32| {
        at(
            d,
            6.745 - 0.013 * (d + 8.) + u.abs().powi(8) * 0.199,
            MID + u * (AVIARY.mirrored.gallery_roof.size[2] * 0.5),
        )
    };
    m.block(at(0.17, 5.84, MID), vec3(0.43, 0.87, 20.95), TIMBER, 0.12);
    for h in [5.43, 6.15] {
        m.block(at(0.39, h, MID), vec3(0.11, 0.054, 20.98), GOLD, 0.47);
    }
    for i in -21..21 {
        let (a, b) = (i as f32 / 21., (i + 1) as f32 / 21.);
        let front = ROOF_FRONT;
        let back = ROOF_BACK;
        m.quad(
            ridge(front, a),
            ridge(front, b),
            ridge(back, b),
            ridge(back, a),
            REED,
            0.,
        );
        cord(m, ridge(front, a), ridge(back, a), 0.068, JADE);
        cord(m, ridge(front, a), ridge(front, b), 0.095, GOLD);
        cord(m, ridge(back, a), ridge(back, b), 0.12, SEA);
        let e = ridge(front, a);
        m.tube(e, e + x * 0.12, 0.124, 0.102, 6, OAK, 0.15);
    }
    for edge in [5.48_f32, 26.52] {
        let side = (edge - 16.).signum();
        let axis = Vec3::Z * side;
        for bay in 0..3 {
            let p = at(-1.5 - 3. * bay as f32, 3.15, edge);
            m.block(p, vec3(2.61, 4.12, 0.14), WEFT, 0.85);
            let face = p + axis * 0.11;
            for k in -4..=4 {
                m.block(
                    face + Vec3::X * (k as f32 * 0.29),
                    vec3(0.061, 4.26, 0.055),
                    TIMBER,
                    0.,
                );
            }
            for k in -5..=5 {
                m.block(
                    face + Vec3::Y * (k as f32 * 0.411),
                    vec3(2.58, 0.064, 0.065),
                    TIMBER,
                    0.,
                );
            }
            let logo = face + axis * 0.11;
            m.tube(logo, logo + axis * 0.071, 1.13, 1.12, 16, INDIGO, 0.16);
            let outer = logo + axis * 0.077;
            loop_band(m, outer, Vec3::X, Vec3::Y, 0.92, GOLD, 0.76);
            plume(m, outer + axis * 0.01, Vec3::X * 0.72, Vec3::Y * 0.76, SEA);
        }
    }
}

/// An openwork feather cut into a pair of broad, shallow vanes.
fn plume(m: &mut Mesh, p: Vec3, x: Vec3, y: Vec3, c: u32) {
    let root = p - x * 0.63 - y * 0.67;
    let point = p + x * 0.65 + y * 0.97;
    cord(m, root, point, 0.021, PAPER);
    for i in 0..5 {
        let t = i as f32 * 0.134 + 0.145;
        for sign in [-1., 1.] {
            let a = root.lerp(point, t);
            let b = root.lerp(point, t + 0.137);
            let l = (x - y) * sign * (1. - (2. * t - 1.).powi(2)) * 0.428;
            m.quad(
                a,
                b,
                root.lerp(point, t + 0.28) + l * 0.77,
                root.lerp(point, t + 0.19) + l,
                c,
                0.92,
            );
        }
    }
}

/// Loom cords converge over the workshop, then unfurl at the eaves.
fn warp(m: &mut Mesh, s: f32) {
    m.material = Material::Silk;
    for (z, h, c) in [(19., 7.3, VIOLET), (12.2, 7.7, JADE), (6.25, 7.05, VIOLET)] {
        let rail = |u: f32| vec3(s * 9.4 * u, h - 1.74 * (PI * u * 0.74).sin(), z);
        let up = Vec3::Y;
        for j in 0..16 {
            let f = j as f32 / 16.;
            let a = rail(f);
            let b = rail(f + 1. / 16.);
            cord(m, a, b, 0.036, GOLD);
            let span = |k: f32| up * (0.19 + 0.3 * (k * TAU).sin().powi(2) + 0.54 * k);
            let v = a - span(f);
            let w = b - span(f + 1. / 16.);
            m.quad(a, b, w, v, c, 0.36);
            cord(m, v, w, 0.037, if j % 2 == 0 { SEA } else { LEMON });
            if j == 6 || j == 11 {
                let down = if j == 11 { 2.27 } else { 0.85 };
                cord(m, v, v - up * down, 0.018, MULBERRY);
                lamp(
                    m,
                    v - up * down,
                    0.32,
                    0.87,
                    if j == 11 { GINGER } else { SEA },
                );
            }
        }
        if s < 0. {
            lamp(m, rail(0.) - up * 0.47, 0.45, 0.98, LEMON);
        }
    }
}

pub(super) fn streamers(m: &mut Mesh, s: f32, t: f32, wake: &Wake) {
    // Woven streamers, hung low on the wings, above the open route.
    m.material = Material::Silk;
    for i in 0..3 {
        let p = vec3(s * (6.92 + 0.442 * i as f32), 5.51, 13.4 + 0.68 * i as f32);
        let hook = vec3(s * 9.4, 5.88, p.z);
        cord(m, hook, p, 0.037, GOLD);
        let depth = 9 + i;
        let push = wake.pressure(p - Vec3::Y * 1.58, 4.56);
        let edge = |j: f32| {
            let u = j / depth as f32;
            let curl = push * u * u;
            let wind = (2.7 * t - 0.4 * j + 0.53 * i as f32).sin();
            p + vec3(
                (0.17 * j).sin() * 0.29 + s * curl * 0.47,
                -0.24 * j + curl * 0.32,
                j * 0.024 + wind * 0.23 * u - curl * (0.97 - wind * 0.25),
            )
        };
        let w = Vec3::X * 0.195;
        for j in 0..depth {
            let a = edge(j as f32);
            let b = edge(j as f32 + 1.);
            let c = [JADE, VIOLET, MULBERRY][i];
            if j + 2 == depth {
                m.letter([b - w, b + w, a + w, a - w], c, 0.53, b'V', [0, 255]);
            } else {
                m.quad(a - w, a + w, b + w, b - w, c, 0.49);
            }
            cord(m, a - w, b - w, 0.019, GOLD);
        }
    }
}

// A folded vine on the outside of the rail. Two ink planes catch
// different light, and the open spaces leave the lower rail visible.
fn vine(m: &mut Mesh, root: Vec3, side: f32, phase: f32) {
    let stem = |t: f32| {
        root + vec3(
            side * (0.09 + 0.08 * (t * 8. + phase).sin()),
            -0.39 * (t * std::f32::consts::PI).sin(),
            -3.7 * t,
        )
    };
    for j in 0..12 {
        let t = j as f32 / 12.;
        let a = stem(t);
        let b = stem(t + 1. / 12.);
        let width = Vec3::Y * 0.018;
        m.quad(a - width, b - width, b + width, a + width, 0x85612b, 0.09);
        let turn = if j % 2 == 0 { 1. } else { -1. };
        let tip = a + vec3(side * 0.12, -0.31 + turn * 0.15, turn * 0.27)
            * (0.94 + 0.23 * (phase + t * 12.).sin());
        let mid = a.lerp(tip, 0.48);
        let fold = mid + Vec3::X * side * 0.067;
        let span = vec3(0., 0.065 * turn, 0.084);
        m.quad(a, mid + span, tip, fold, 0x57c997, 0.12);
        m.quad(a, fold, tip, mid - span, 0x116064, 0.04);
    }
}

fn bower(m: &mut Mesh, s: f32, fit: &mut Fitter) {
    // The balcony overlooks an open court. Low light-catching rails and empty
    // hoops read as a habitat rather than a second street of shops.
    m.material = Material::Timber;
    // Posts on the rules' rail posts, with one more between each pair.
    let posts = AVIARY.rail_posts;
    let start = vec3(posts.x * s, 0., posts.first_z);
    for k in 0..9 {
        let p = start - Vec3::Z * (k as f32 * (posts.spacing * 0.5));
        // Every other drawn post stands on a rules post; the ones between,
        // and the bars, belong to the rail.
        let post = if k % 2 == 0 {
            piece::rail_post(s, k / 2)
        } else {
            piece::rail(s)
        };
        fit.part(m, post, |m| {
            m.block(p + Vec3::Y * 0.634, vec3(0.32, 1.268, 0.32), INDIGO, 0.);
            m.tube(
                p + Vec3::Y * 1.268,
                p + Vec3::Y * 1.548,
                0.26,
                0.07,
                5,
                GOLD,
                0.65,
            );
        });
        if k == 8 {
            continue;
        }
        fit.part(m, piece::rail(s), |m| {
            vine(m, p + Vec3::Y * 1.21, s, k as f32);
            for h in [0.26, 0.87, 1.21] {
                m.block(p + vec3(0., h, -1.85), vec3(0.13, 0.12, 3.7), OAK, 0.);
            }
        });
        if k % 2 == 0 {
            fit.part(m, piece::rail_post(s, k / 2), |m| hoop(m, p, s, k));
        }
    }
}

/// The branch, hoop, lamp and birds hung from rail post `k` on the `s` side.
fn hoop(m: &mut Mesh, p: Vec3, s: f32, k: usize) {
    let branch = p + Vec3::Y * 6.2;
    cord(m, p + Vec3::Y * 1.18, branch, 0.102, JADE);
    let tip = branch + Vec3::X * s * -2.3;
    cord(m, branch, tip, 0.096, JADE);
    let center = tip - Vec3::Y * 1.74;
    loop_band(m, center, Vec3::X * 1.72, Vec3::Y * 1.74, 0.957, GOLD, 0.77);
    cord(
        m,
        center - Vec3::X * 1.46 - Vec3::Y * 0.81,
        center + Vec3::X * 1.46 - Vec3::Y * 0.81,
        0.046,
        GOLD,
    );
    lamp(
        m,
        tip - Vec3::Y * 0.6,
        0.382,
        0.9,
        if k == 0 { GLASS } else { LEMON },
    );
    for j in -1..=1 {
        let q = center + vec3(0.43 * j as f32, -0.67, 0.);
        m.oval(q, vec3(0.15, 0.165, 0.248), 6, 4, INK, 0.17);
        m.oval(
            q + vec3(-0.074 * s, 0.157, 0.),
            Vec3::splat(0.11),
            5,
            4,
            INDIGO,
            0.18,
        );
        m.tri(
            q - Vec3::X * 0.14,
            q + Vec3::X * 0.14,
            q + Vec3::Z * 0.45,
            INK,
            0.08,
        );
    }
}

fn sewing_table(m: &mut Mesh) {
    m.material = Material::Timber;
    let bench = TABLE;
    for x in [-1.39, 1.39] {
        for z in [-0.5, 0.5] {
            m.block(bench + vec3(x, 0.501, z), vec3(0.15, 1., 0.15), OAK, 0.);
        }
    }
    m.block(bench + Vec3::Y * 0.963, vec3(3.25, 0.154, 1.35), TIMBER, 0.);
    m.block(bench + Vec3::Y * 0.994, vec3(3.27, 0.032, 1.37), GOLD, 0.52);
    m.material = Material::Silk;
    // The unfinished sleeve still has its basting marks.
    for i in 0..9 {
        let at = |i: i32| {
            let u = i as f32 / 9.;
            let p = bench + vec3(-0.179 + 1.407 * u, 1.078 + 0.016 * (TAU * u * 2.).cos(), 0.);
            [
                p - Vec3::Z * 0.51,
                p + Vec3::Z * 0.705,
                p + vec3(0., -0.752 + 0.123 * u, 0.801 + 0.06 * (TAU * u * 2.).cos()),
            ]
        };
        let [a, b, c] = at(i);
        let [d, e, f] = at(i + 1);
        m.quad(a, b, e, d, INDIGO, 0.);
        m.letter(
            [c, f, e, b],
            if i % 2 == 0 { INDIGO } else { JADE },
            0.13,
            b'V',
            [0, 255],
        );
        cord(m, c, f, 0.031, GOLD);
    }
    for i in 0..4 {
        let p = bench + vec3(-1.22 + i as f32 * 0.27, 1.04, -0.28);
        let up = Vec3::Y * 0.37;
        m.tube(p, p + up, 0.078, 0.078, 7, OAK, 0.);
        m.tube(
            p + up * 0.1,
            p + up * 0.86,
            0.124,
            0.124,
            8,
            [POPPY, VIOLET, SEA, LEMON][i],
            0.67,
        );
    }
    let pin = bench + vec3(-0.79, 1.07, 0.32);
    m.oval(pin, vec3(0.23, 0.11, 0.19), 9, 4, CLAY, 0.);
    for j in -2..=2 {
        let tip = pin + vec3(0.086 * j as f32, 0.25, 0.052 * (j as f32).sin());
        cord(m, pin, tip, 0.009, GOLD);
        m.oval(tip, Vec3::splat(0.027), 5, 3, LEMON, 1.);
    }
    lamp(m, bench + vec3(-1.381, 1.386, 0.25), 0.23, 0.611, LEMON);
}

fn corner(m: &mut Mesh) {
    // The turn is a giant thread spool. Two lines of silk leave its shoulder
    // and support the free ribbons that respond to actual flock contact.
    m.material = Material::Timber;
    for (lo, hi, a, b, ink) in [
        (0., 0.24, 0.65, 0.62, NIGHT),
        (0.24, 0.42, 0.59, 0.55, GOLD),
        (0.42, 0.68, 0.52, 0.5, JADE),
        (0.68, 3.94, 0.49, 0.49, REED),
        (3.94, 4.21, 0.51, 0.58, JADE),
        (4.21, 4.43, 0.61, 0.61, GOLD),
        (4.43, 4.84, 0.52, 0.33, INDIGO),
        (4.83, 5., 0.33, 0.21, GOLD),
    ] {
        m.tube(Vec3::Y * lo, Vec3::Y * hi, a, b, 12, ink, 0.27);
    }
    for i in 0..15 {
        let h = 0.87 + i as f32 * 0.203;
        m.tube(
            Vec3::Y * h,
            Vec3::Y * (h + 0.077),
            0.5,
            0.5,
            12,
            if i % 3 == 0 { GOLD } else { JADE },
            0.5,
        );
    }
    let frame = [
        Vec3::Y * 4.16,
        vec3(-1., 4.21, -1.33),
        vec3(-2.4, 4.33, -2.),
        vec3(-4.2, 4.27, -2.),
        vec3(-6., 4.57, -2.),
        vec3(-6.69, 5.14, -2.),
    ];
    for pair in frame.windows(2) {
        let a = pair[0];
        let b = pair[1];
        cord(m, a, b, 0.071, TIMBER);
        cord(m, a + Vec3::Y * 0.077, b + Vec3::Y * 0.077, 0.026, GOLD);
    }
    let end = frame[5];
    cord(m, Vec3::Y * 4.87, end, 0.038, SEA);
    m.oval(end, Vec3::splat(0.142), 7, 4, LEMON, 1.14);
    // Inlaid outlines projected to the actual flight paths at foot height.
    for (r, ink) in [(2.4, GOLD), (6., SEA)] {
        for i in -13..14 {
            let a = i as f32 * 0.078;
            let v = vec3(-a.cos(), 0., a.sin());
            let side = Vec3::Y.cross(v) * 0.029;
            let p = Vec3::Y * 0.016;
            let q = p + v * r;
            let cut = vec3(a.sin(), 0., a.cos()) * (0.018 * r);
            m.quad(
                q - cut - side,
                q - cut + side,
                q + cut + side,
                q + cut - side,
                ink,
                0.51,
            );
        }
    }
}

fn perch(m: &mut Mesh) {
    m.material = Material::Porcelain;
    let p = |h| BOWL + Vec3::Y * h;
    for (lo, hi, a, b, c) in [
        (0., 0.07, 0.58, 0.54, INDIGO),
        (0.07, 0.19, 0.52, 0.4, JADE),
        (0.19, 0.74, 0.4, 0.23, NIGHT),
        (0.72, 0.81, 0.29, 0.26, GOLD),
        (0.8, 1.05, 0.25, 0.71, 0xcfe3d4),
        (1.05, 1.105, 0.72, 0.70, GOLD),
        (1.105, 1.11, 0.58, 0.57, JADE),
    ] {
        m.tube(p(lo), p(hi), a, b, 20, c, 0.27);
    }
    m.band(p(0.3), p(0.53), 0.391, 0.322, 12, JADE, 0.24, b"oOo");
    for r in [1.08, 1.2] {
        loop_band(m, p(0.02), Vec3::X * r, Vec3::Z * r, 0.975, SEA, 0.34);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The roof eaves are drawing literals; they must stay on the rules'
    // gallery roof, which the mask lands on.
    #[test]
    fn the_drawn_gallery_roof_spans_the_rules_roof() {
        let roof = AVIARY.mirrored.gallery_roof;
        let (lo, hi) = (
            roof.center[0] - roof.size[0] * 0.5,
            roof.center[0] + roof.size[0] * 0.5,
        );
        assert!((INNER - ROOF_FRONT - lo).abs() < 1e-4, "{lo}");
        assert!((INNER - ROOF_BACK - hi).abs() < 1e-4, "{hi}");
    }

    // Each piece index names the solid of the aviary's court it is fitted
    // onto, by kind and by the centre the court gives it.
    #[test]
    fn every_piece_index_names_its_solid() {
        use cf_gameplay::flight::{Kind, journey::Place};
        let court = Place::Aviary.court();
        let at = |i: usize, kind: Kind, c: [f32; 3]| {
            let s = court.solids[i];
            assert_eq!(s.kind, kind, "solid {i}");
            let centre = (s.min + s.max) * 0.5;
            assert!(centre.distance(Vec3::from(c)) < 1e-3, "solid {i}: {centre}");
        };
        let x = |side: f32, c: [f32; 3]| [side * c[0], c[1], c[2]];
        let (deck, piers) = piece::ARCH;
        at(deck, Kind::Deck, AVIARY.solid.arch_deck.center);
        at(piece::POST, Kind::Pier, AVIARY.solid.post.center);
        at(piece::BENCH, Kind::Tower, AVIARY.solid.bench.center);
        at(piece::PERCH, Kind::Tower, AVIARY.solid.perch_block.center);
        let (lintel, posts) = piece::SIDE_GATE;
        at(lintel, Kind::Deck, AVIARY.solid.side_lintel.center);
        let gate = AVIARY.side_gate_post;
        for (side, (pier, post)) in [-1., 1.].into_iter().zip(piers.into_iter().zip(posts)) {
            at(pier, Kind::Pier, x(side, AVIARY.mirrored.arch_pier.center));
            let c = gate.center;
            at(post, Kind::Pier, [c[0] + side * gate.offset, c[1], c[2]]);
            at(
                piece::rail(side),
                Kind::Pier,
                x(side, AVIARY.mirrored.rail.center),
            );
            let rail = AVIARY.rail_posts;
            for j in 0..rail.count {
                let z = rail.first_z - rail.spacing * j as f32;
                at(
                    piece::rail_post(side, usize::from(j)),
                    Kind::Pier,
                    [
                        side * rail.x,
                        if j + 1 == rail.count { 0.774 } else { rail.y },
                        z,
                    ],
                );
            }
        }
    }
}
