//! The procession passes fruit baskets, fans, paper faces and under strings
//! of lanterns. The display cases occupy the two rows outside the flight lane.
use super::*;
use cf_gameplay::flight::layout::STREET;
mod awning;

// z, anchor height, count, paper and the fraction of each side kept
// clear in the middle. Frame the first high crossing from street level.
const STRINGS: [(f32, f32, usize, u32, f32); 5] = [
    (19., 9.3, 8, GINGER, 0.14),
    (13.45, 12.15, 8, POPPY, 0.24),
    (-2.3, 9.45, 11, GINGER, 0.),
    (-10.4, 8.97, 9, POPPY, 0.),
    (-17.4, 8.22, 7, LEMON, 0.),
];

/// Which solid of the street's court each piece stands for, in the solver's
/// order: the arch deck and its west and east piers, then for each side,
/// west first, its shopfront, counter and shop roof, and the canopy.
pub(super) mod piece {
    pub const ARCH: (usize, [usize; 2]) = (0, [1, 2]);
    pub const CANOPY: usize = 9;
}

pub(super) fn build(m: &mut Mesh, fit: &mut Fitter) {
    let pier = STREET.mirrored.arch_pier;
    let size = (pier.center[0], pier.size[1]);
    gate(m, fit, piece::ARCH, GATE.with_y(0.), size, false);
    fit.part(m, piece::CANOPY, awning::frame);
    for s in [-1., 1.] {
        arcade(m, s);
        for j in 0..8 {
            let position = vec3(s * 10., 0., -20.125 + 5.75 * j as f32);
            let stand = Stand {
                p: position,
                facing: -s,
            };
            stand.build(m, j + if s > 0. { 1 } else { 0 });
        }
    }
    for (z, height, ..) in STRINGS {
        string(m, z, height);
    }
    // A common clothesline brackets the red paper ox in the dye yard.
    let bar = clothesline();
    for s in [-1., 1.] {
        let tip = bar + Vec3::Z * s * 2.47;
        cord(m, tip, tip - Vec3::X * 1.91, 0.066, TIMBER);
        cord(m, tip, tip - Vec3::X * 1.74 + Vec3::Y * 0.72, 0.034, GOLD);
    }
    cord(m, bar - Vec3::Z * 2.59, bar + Vec3::Z * 2.59, 0.058, GOLD);
    // Petal inlay points to the gate even with guidance hidden.
    m.material = Material::Bronze;
    for side in [-1., 1.] {
        let x = Vec3::X * side;
        for i in 0..14 {
            let p = vec3(side * 6.74, 0.017, -23.8 + 3.69 * i as f32);
            let shoulder = p + x * 0.121;
            let tip = p - Vec3::Z * 0.38;
            m.quad(
                p + Vec3::Z * 0.38,
                shoulder,
                tip,
                p - x * 0.12,
                0xd78b33,
                0.43,
            );
            m.tri(shoulder, shoulder + Vec3::X * side * 0.36, tip, GOLD, 0.52);
            m.tri(p - x * 0.12, p - x * 0.48, tip, GOLD, 0.52);
        }
    }
}

fn clothesline() -> Vec3 {
    TOY + vec3(-1.49, 2.29, 0.)
}

/// A wave travels down all three pieces as if the same gust had caught
/// the paper ox. The gaps between them remain open even at full deflection.
pub(super) fn swatches(m: &mut Mesh, t: f32, wake: &Wake) {
    m.material = Material::Silk;
    for (i, ink) in [0x176c87, INDIGO, 0x305875].into_iter().enumerate() {
        let base = clothesline() + Vec3::Z * ((i as f32 - 1.) * 1.81);
        let pressure = wake.pressure(base - Vec3::Y * 1.83, 3.42);
        let row = |j: i32| {
            let u = j as f32 / 8.;
            // The upper seam stays on the rail. A passing wing sweeps the
            // hem back against the stall with a small travelling fold.
            let fold = pressure * u * u;
            let a = t * 3.17 - 3.11 * u + i as f32 * 0.49;
            let center = base
                + vec3(
                    0.227 * u * a.cos() - fold * (0.85 + 0.15 * (2. * a).sin()),
                    -2.76 * u + 0.067 * u * a.sin() + fold * 0.43,
                    0.094 * u * (a - 1.).sin() - fold * 0.46,
                );
            let width = vec3(
                0.135 * u * (a + 2.).sin(),
                0.051 * u * (a + 1.21).cos(),
                0.612,
            );
            (center - width, center + width)
        };
        for j in 0..8 {
            let (a, b) = row(j);
            let (d, c) = row(j + 1);
            if j == 3 {
                m.letter([d, c, b, a], ink, 0.44, b'~', [0, 255]);
            } else {
                let body = if j == 1 || j == 6 { SEA } else { ink };
                m.quad(a, b, c, d, body, 0.43);
            }
            cord(m, a, d, 0.018, PAPER);
            cord(m, b, c, 0.018, PAPER);
            if j == 7 {
                cord(m, d, c, 0.031, GOLD);
            }
        }
    }
}

fn arcade(m: &mut Mesh, s: f32) {
    let at = |x: f32, y: f32, z: f32| vec3(s * x, y, z);
    // The rules' shopfront and roof set the arcade's run and roof line.
    let (front, cover) = (STREET.mirrored.shopfront, STREET.mirrored.shop_roof);
    let run = front.size[2];
    m.material = Material::Timber;
    // Deep bays under a pitched roof, with a glazed clerestory for reflected light.
    m.block(at(15.72, 3.02, 0.), vec3(8.55, 6.04, run), NIGHT, 0.);
    m.block(at(10.72, 0.326, 0.), vec3(1.46, 0.652, run), TIMBER, 0.);
    m.block(at(10.72, 4.85, 0.), vec3(1.46, 2.64, run), MULBERRY, 0.19);
    for h in [3.81, 4.31, 5.72, 6.01] {
        m.block(at(9.88, h, 0.), vec3(0.28, 0.159, run), TIMBER, 0.1);
    }
    for k in -4..=4 {
        let z = k as f32 * 5.75;
        m.tube(at(10., 0., z), at(10., 5.91, z), 0.223, 0.17, 8, CLAY, 0.18);
        for h in [0.42, 3.36, 4.19, 5.81] {
            m.tube(
                at(10., h - 0.068, z),
                at(10., h + 0.068, z),
                0.239,
                0.239,
                7,
                GOLD,
                0.64,
            );
        }
    }
    // The roof follows the rules' shop roof: ridge, eaves and ends.
    let ridge = cover.center[0];
    let end = front.size[2] * 0.5;
    let roof = |x: f32, z: f32| {
        let y = 6.39 + 0.136 * (1. - ((x - ridge) / 5.6).abs()) + 0.19 * (z / end).abs().powi(14);
        at(x, y, z)
    };
    let eave = cover.size[0] * 0.5;
    for x in [ridge - eave, ridge + eave] {
        for j in -44..44 {
            let z = j as f32 * 0.53;
            let a = roof(x, z);
            let b = roof(x, z + 0.53);
            let c = roof(ridge, z + 0.53);
            let d = roof(ridge, z);
            m.quad(a, b, c, d, if j % 2 == 0 { INDIGO } else { 0x354667 }, 0.04);
            cord(m, a, d, 0.067, 0x54607a);
            cord(m, a, b, 0.081, MULBERRY);
            cord(m, c, d, 0.12, JADE);
            if x < 10. {
                let p = a - Vec3::Y * 0.148;
                let q = at(9.94, p.y - 0.136, z);
                m.tube(p, q, 0.119, 0.112, 6, CLAY, 0.21);
                m.tube(p, p - Vec3::X * (0.06 * s), 0.087, 0.089, 6, GOLD, 0.97);
            }
        }
    }
    // Large fan silhouettes make the two end walls legible from above.
    for sign in [-1., 1.] {
        let center = at(15., 1.26, 23.101 * sign);
        let face = Vec3::Z * sign;
        m.block(
            at(front.center[0], 3., end * sign),
            vec3(front.size[0], 6., 0.14),
            TIMBER,
            0.07,
        );
        fan(
            m,
            center,
            Vec3::X,
            face,
            4.13,
            if sign < 0. { CLAY } else { JADE },
        );
        for x in [10.75, 19.25] {
            let p = at(x, 4.3, 23.54 * sign);
            cord(m, p, p + Vec3::Y * 1.42, 0.06, OAK);
            lamp(m, p, 0.49, 1.82, GINGER);
        }
    }
}

fn suspension(z: f32, h: f32, u: f32) -> Vec3 {
    // The crossed line of chimes hangs under the high end of the last
    // two garlands, leaving room to land on silk between them.
    let rise = if z < -6. {
        2.93 * (u * 2.9).clamp(0., 1.)
    } else {
        0.
    };
    vec3(u * 9.98, h + rise - 1.64 * (1. - u * u), z + u * 0.53)
}

fn string(m: &mut Mesh, z: f32, h: f32) {
    m.material = Material::Silk;
    let at = |u: f32| suspension(z, h, u);
    for j in 0..24 {
        let u = j as f32 / 12. - 1.;
        let v = (j + 1) as f32 / 12. - 1.;
        cord(m, at(u), at(v), 0.037, TIMBER);
    }
    for s in [-1., 1.] {
        let p = at(s);
        m.tube(
            p.with_y(4.12),
            p + Vec3::Y * 0.23,
            0.11,
            0.091,
            6,
            MULBERRY,
            0.,
        );
        m.oval(p + Vec3::Y * 0.28, Vec3::splat(0.13), 6, 4, LEMON, 1.);
    }
}

pub(super) fn crossing(
    m: &mut Mesh,
    t: f32,
    n: &cf_gameplay::flight::journey::Journey,
    wake: &Wake,
    mark: Waymark,
) {
    awning::crossing(m, t, n, wake, mark);
}

pub(super) fn lanterns(m: &mut Mesh, t: f32, wake: &Wake) {
    m.material = Material::Silk;
    for (z, h, count, paper, gap) in STRINGS {
        for j in 0..count {
            let u = (j as f32 + 0.5) / count as f32 * 2. - 1.;
            let u = u * (1. - gap) + u.signum() * gap;
            let base = suspension(z, h, u);
            let size = if j % 2 == 0 { 0.34 } else { 0.263 };
            let rest = base - Vec3::Y * 0.74;
            let push = wake.pressure(rest, 3.8);
            let phase = 2.81 * t + 0.31 * z - 3.6 * u;
            let lean = 0.048 * phase.sin() + push * u.signum() * (1.1 + 0.11 * phase.cos());
            let tilt = Quat::from_rotation_z(lean)
                * Quat::from_rotation_x(0.057 * (phase * 0.83).cos() + push * 0.33);
            let center = base - tilt * Vec3::Y * 0.74;
            cord(m, base, center, 0.024, MULBERRY);
            hanging_lamp(
                m,
                center,
                size,
                size * 2.64,
                if j % 3 == 0 { LEMON } else { paper },
                Some(tilt),
            );
        }
    }
}

fn fan(m: &mut Mesh, base: Vec3, right: Vec3, face: Vec3, size: f32, cloth: u32) {
    let ray = |j: i32, r: f32| {
        let angle = (j - 8) as f32 * 0.161;
        let z = 0.04 * (j % 2) as f32;
        base + (right * angle.sin() + Vec3::Y * angle.cos() + face * z) * r * size
    };
    for j in 0..16 {
        let (a, b) = (ray(j, 1.), ray(j + 1, 1.));
        let (c, d) = (ray(j, 0.364), ray(j + 1, 0.364));
        let ink = if j % 2 == 0 { cloth } else { 0xf2b46f };
        m.quad(a, b, d, c, ink, 0.51);
        cord(m, base, a, 0.013 * size, GOLD);
        cord(m, a, b, 0.024 * size, LEMON);
    }
    m.oval(base, Vec3::splat(0.053 * size), 8, 4, PAPER, 0.67);
}

#[derive(Clone, Copy)]
struct Stand {
    p: Vec3,
    facing: f32,
}
impl Stand {
    fn at(self, d: f32, h: f32, u: f32) -> Vec3 {
        self.p + vec3(self.facing * d, h, u * self.facing)
    }

    fn build(self, m: &mut Mesh, index: usize) {
        let at = |d, h, u| self.at(d, h, u);
        let mode = index % 4;
        let (cloth, sign, paper) = [
            (0x9e2c32, 0x662d50, GINGER),
            (0x225b78, JADE, LEMON),
            (0xcd4a3d, 0x983631, POPPY),
            (JADE, INDIGO, 0xffc36b),
        ][mode];
        let face = Vec3::X * self.facing;
        let right = Vec3::Z * self.facing;
        m.material = Material::Timber;
        m.block(
            at(-1.36, 2.08, 0.),
            vec3(0.075, 2.91, 5.42),
            if mode == 1 { 0xffce91 } else { 0xa94832 },
            0.61,
        );
        for k in -5..=5 {
            let z = 0.467 * k as f32;
            let c = at(-1.25, 2.13, z);
            let u = right * 0.031;
            let h = Vec3::Y * 1.39;
            m.quad(c - h - u, c - h + u, c + h + u, c + h - u, TIMBER, 0.09);
        }
        m.block(at(0.057, 5., 0.), vec3(0.128, 1.24, 5.51), paper, 0.64);
        for j in -4..=4 {
            let p = at(0.14, 5., j as f32 * 0.6);
            let u = right * 0.028;
            let h = Vec3::Y * 0.65;
            m.quad(p - h - u, p - h + u, p + h + u, p + h - u, TIMBER, 0.);
            let z = p + right * 0.238;
            for sign in [-1., 1.] {
                let q = z + Vec3::Y * 0.241 * sign;
                let x = right * 0.223;
                let y = Vec3::Y * 0.223;
                m.quad(
                    q + x,
                    q + y,
                    q - x,
                    q - y,
                    if sign < 0. { cloth } else { OAK },
                    0.33,
                );
            }
        }
        m.block(at(0.23, 5.02, 0.), vec3(0.12, 0.11, 5.71), TIMBER, 0.);
        for s in [-1., 1.] {
            let peg = at(0.64, 3.62, s * 2.283);
            m.beam(peg, peg - Vec3::Y * 0.755, 0.026, TIMBER, 0.);
            lamp(m, peg - Vec3::Y * 1.06, 0.261, 0.846, paper);
        }
        // The shopfront has a scalloped fabric roof and a second edge of
        // dusk-blue shadow. Each printed tab hangs from the same seam.
        m.material = Material::Silk;
        for k in -4..4 {
            let z = k as f32 * 0.658;
            let edge = |u: f32| at(1.09, 3.42, u);
            let peak = |u: f32| at(-0.026, 4.16, u);
            let col = if k % 2 == 0 { cloth } else { sign };
            let a = edge(z);
            let b = edge(z + 0.658);
            m.quad(a, b, peak(z + 0.658), peak(z), col, 0.31);
            let c = a.lerp(b, 0.5) - Vec3::Y * 0.323;
            let join = Vec3::Y * 0.205;
            m.quad(a - join, b - join, b, a, col, 0.3);
            if k % 2 == 0 {
                let center = a.lerp(b, 0.5) - join * 0.612 + face * 0.023;
                let r = right * 0.096;
                let u = Vec3::Y * 0.101;
                m.quad(center + r, center + u, center - r, center - u, GOLD, 0.72);
            }
            m.tri(a - join, b - join, c, col, 0.29);
            cord(m, a - join, c, 0.017, GOLD);
            cord(m, b - join, c, 0.017, GOLD);
        }
        m.block(at(-0.25, 0.87, 0.), vec3(1.63, 0.56, 5.26), sign, 0.14);
        m.block(at(-0.25, 1.15, 0.), vec3(1.73, 0.082, 5.32), GOLD, 0.39);
        m.block(at(-0.25, 0.38, 0.), vec3(1.55, 0.72, 5.21), TIMBER, 0.06);
        match mode {
            0 => self.fruit(m),
            1 => {
                for k in -1..=1 {
                    let p = at(-0.35, 1.198, k as f32 * 1.53);
                    fan(
                        m,
                        p,
                        right,
                        face,
                        if k == 0 { 1.39 } else { 0.939 },
                        if k == 0 { CLAY } else { JADE },
                    );
                }
            }
            2 => {
                for k in -2..=2 {
                    let p = at(-0.16, 1.16, k as f32 * 0.87);
                    let height = if k % 2 == 0 { 0.64 } else { 1.04 };
                    cord(m, p, p + Vec3::Y * height, 0.035, TIMBER);
                    face_mask(
                        m,
                        p + Vec3::Y * height,
                        right,
                        face,
                        if k % 2 == 0 { LEMON } else { SEA },
                    );
                }
            }
            _ => {
                for k in -3..=3 {
                    let p = at(-0.21, 3.36, k as f32 * 0.618);
                    let y = if k % 2 == 0 { 1.02 } else { 1.62 };
                    cord(m, p, p - Vec3::Y * y, 0.026, GOLD);
                    lamp(
                        m,
                        p - Vec3::Y * y,
                        0.268,
                        0.837,
                        if k % 2 == 0 { 0xf77e52 } else { LEMON },
                    );
                }
            }
        }
        // A round hanging shop sign, perpendicular to the street so it can
        // be read on approach instead of only when facing the stall.
        let axis = at(1.28, 4.64 + 0.248 * mode as f32, -2.56);
        m.material = Material::Bronze;
        cord(m, axis - face * 1.64, axis + face * 0.24, 0.07, GOLD);
        let center = axis - Vec3::Y * 0.71;
        m.tube(
            center - Vec3::Z * 0.098,
            center + Vec3::Z * 0.098,
            0.628,
            0.628,
            16,
            sign,
            0.49,
        );
        for s in [-1., 1.] {
            let p = center + Vec3::Z * 0.105 * s;
            loop_band(m, p, Vec3::X * 0.625, Vec3::Y * 0.625, 0.911, GOLD, 0.96);
            crest(m, p, mode, s);
        }
    }

    fn fruit(self, m: &mut Mesh) {
        m.material = Material::Timber;
        for k in -1..=1 {
            let p = self.at(-0.07, 1.16, k as f32 * 1.57);
            m.tube(p, p + Vec3::Y * 0.232, 0.54, 0.657, 9, OAK, 0.);
            m.tube(
                p + Vec3::Y * 0.207,
                p + Vec3::Y * 0.271,
                0.668,
                0.652,
                9,
                GOLD,
                0.41,
            );
            let color = [0xe35025, 0xffb12d, 0x96c04b][(k + 1) as usize];
            for i in 0..7 {
                let a = i as f32 * TAU / 7.;
                let q = p + vec3(a.sin() * 0.394, 0.328, a.cos() * 0.394);
                m.oval(q, Vec3::splat(0.186), 6, 4, color, 0.39);
            }
            m.oval(p + Vec3::Y * 0.48, Vec3::splat(0.228), 6, 4, color, 0.38);
        }
    }
}

/// Tiny illuminated cut-outs: fruit and leaf, an open fan, a fox and a lamp.
/// The crest is visible from either end without reversed lettering.
fn crest(m: &mut Mesh, p: Vec3, mode: usize, side: f32) {
    let x = Vec3::X;
    let y = Vec3::Y;
    let lift = Vec3::Z * (side * 0.015);
    let q = |u: f32, v: f32| p + x * u + y * v;
    match mode {
        0 => {
            for sign in [-1., 1.] {
                let c = q(sign * 0.179, -0.104);
                loop_band(m, c, x * 0.198, y * 0.197, 0., LEMON, 1.19);
                m.tri(
                    q(0., 0.134),
                    q(0.314 * sign, 0.338),
                    q(0.077 * sign, 0.248),
                    SEA,
                    1.41,
                );
            }
        }
        1 => {
            let stem = q(0., -0.269);
            for j in -4..=4 {
                let angle = j as f32 * 0.242;
                let tip = |r: f32, v: f32| stem + vec3(v.sin(), v.cos(), 0.) * r;
                m.quad(
                    tip(0.54, angle - 0.119),
                    tip(0.54, angle + 0.119),
                    tip(0.282, angle + 0.119),
                    tip(0.282, angle - 0.119),
                    if j % 2 == 0 { LEMON } else { GINGER },
                    1.09,
                );
                m.tri(
                    stem,
                    tip(0.282, angle - 0.057),
                    tip(0.282, angle + 0.057),
                    PAPER,
                    0.81,
                );
            }
        }
        2 => {
            for s in [-1., 1.] {
                m.quad(
                    q(0., -0.364),
                    q(0.319 * s, -0.04),
                    q(0.383 * s, 0.366),
                    q(0., 0.075),
                    PAPER,
                    1.12,
                );
                m.tri(
                    q(0.037 * s, -0.073) + lift,
                    q(0.288 * s, 0.051) + lift,
                    q(0.166 * s, -0.132) + lift,
                    CLAY,
                    0.21,
                );
            }
        }
        _ => {
            loop_band(m, p, x * 0.245, y * 0.316, 0., GINGER, 1.55);
            for s in [-1., 1.] {
                let c = q(0., 0.296 * s) + lift;
                let a = x * 0.156;
                let b = y * 0.029;
                m.quad(c - a - b, c + a - b, c + a + b, c - a + b, LEMON, 1.37);
            }
            m.tri(
                q(-0.094, -0.423),
                q(0.094, -0.423),
                q(0., -0.28),
                PAPER,
                0.9,
            );
        }
    }
}

/// Paper fox masks with tall ears and a folded muzzle, distinct from the Saint.
fn face_mask(m: &mut Mesh, p: Vec3, x: Vec3, z: Vec3, c: u32) {
    m.material = Material::Porcelain;
    let point = |u: f32, v: f32, w: f32| p + x * u + Vec3::Y * v + z * w;
    let nose = point(0., -0.151, 0.218);
    let brow = point(0., 0.198, 0.119);
    for side in [-1., 1.] {
        let cheek = point(side * 0.361, -0.025, 0.);
        let ear = point(side * 0.396, 0.563, -0.065);
        let chin = point(0., -0.335, 0.061);
        m.tri(cheek, brow, ear, c, 0.42);
        m.tri(cheek, nose, brow, c, 0.56);
        m.tri(cheek, nose, chin, c, 0.23);
        let eye = point(side * 0.184, 0.027, 0.131);
        m.tri(
            eye - Vec3::Y * 0.075,
            eye + x * side * 0.142 + Vec3::Y * 0.037,
            eye - x * side * 0.128,
            INK,
            0.,
        );
        m.tri(
            cheek.lerp(brow, 0.196),
            brow.lerp(cheek, 0.327),
            ear.lerp(nose, 0.29) + z * 0.019,
            CLAY,
            0.43,
        );
    }
    m.oval(nose, Vec3::splat(0.042), 5, 3, NIGHT, 0.);
}

#[cfg(test)]
mod layout {
    use super::*;
    use cf_gameplay::flight::{Kind, journey::Place};

    // Each piece index names the solid of the street's court it is fitted
    // onto, by kind and by the centre the court gives it.
    #[test]
    fn every_piece_index_names_its_solid() {
        let court = Place::Street.court();
        let at = |i: usize, kind: Kind, c: Vec3| {
            let s = court.solids[i];
            assert_eq!(s.kind, kind, "solid {i}");
            let centre = (s.min + s.max) * 0.5;
            assert!(centre.distance(c) < 1e-3, "solid {i}: {centre}");
        };
        let (deck, piers) = piece::ARCH;
        at(deck, Kind::Deck, Vec3::from(STREET.solid.arch_deck.center));
        let pier = Vec3::from(STREET.mirrored.arch_pier.center);
        for (side, i) in [-1., 1.].into_iter().zip(piers) {
            at(i, Kind::Pier, pier * vec3(side, 1., 1.));
        }
        let canopy = STREET.canopy;
        let centre = (Vec3::from(canopy.min) + Vec3::from(canopy.max)) * 0.5;
        at(piece::CANOPY, Kind::Deck, centre);
    }
}
