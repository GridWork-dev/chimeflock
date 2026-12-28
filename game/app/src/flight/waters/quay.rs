//! One ticket in the boatman's hand, its other half sewn into a folded sleeve.
use super::*;
use crate::flight::pageant::Cut;

pub(super) fn crossing(m: &mut Mesh, n: &Journey, p: Pose, quiet: bool) {
    let chapter = n.progress.outing.chapter;
    let ticket = chapter >= Chapter::Ticket;
    let landing = chapter >= Chapter::Landing;
    let first = FERRY.with_y(0.) - Vec3::X * 1.96;
    let last = DOCK.with_y(0.) + vec3(-0.82, 0., 1.97);
    walk(m, FERRY.z, -4.74);
    walk(m, LANDING.z, LANDING.x + 1.98);
    walk(m, DOCK.z, DOCK.x - 1.53);
    for (base, sign, lit) in [(first, 1., ticket), (last, -1., landing)] {
        let phase = p.time * 1.81 + sign;
        let hull = base + Vec3::Y * if quiet { 0. } else { 0.038 * phase.sin() };
        boat(m, hull, sign, lit, p.time, quiet);
        if sign > 0. {
            actors::ferryman(m, hull + vec3(0.57, 0.53, -1.07), p, ticket);
        }
    }
    bench(m, landing || chapter == Chapter::Ticket, p.time);
}

pub(super) fn walk(m: &mut Mesh, z: f32, end: f32) {
    m.material = Material::Timber;
    let start = 2.59 * end.signum();
    let ends = end - start;
    let count = (ends.abs() * 2.4).ceil() as usize;
    let plank = ends / count as f32;
    for i in 0..count {
        let q = vec3(start + (i as f32 + 0.5) * plank, 0.021, z);
        let x = Vec3::X * (plank * 0.47);
        let y = Vec3::Y * 0.037;
        let span = Vec3::Z * (1.35 - 0.04 * (i as f32 * 1.8).sin());
        m.quad(
            q - x + y - span,
            q - x + y + span,
            q + x + y + span,
            q + x + y - span,
            if i % 2 == 0 { MULBERRY } else { 0x773345 },
            0.21,
        );
        for s in [-1., 1.] {
            let base = q + span * s;
            m.quad(base - x, base + x, base + x + y, base - x + y, INK, 0.19);
            diamond(
                m,
                base + y * 1.09 - span * (0.22 * s),
                x * 0.46,
                span * 0.039,
                YELLOW,
                0.82,
            );
        }
    }
    for side in [-1., 1.] {
        let edge = vec3(start, 0.054, z + 1.22 * side);
        cord(m, edge, edge.with_x(end), 0.043, OCHRE, 0.55);
    }
}

fn boat(m: &mut Mesh, hull: Vec3, sign: f32, lit: bool, t: f32, quiet: bool) {
    m.material = Material::Timber;
    let frame = |x, y, z| hull + vec3(x * sign, y, z * sign);
    let rib = |i: usize, side: f32, depth: f32| {
        let u = i as f32 / 7. - 1.;
        let rise = u.powi(4);
        frame(
            side * (1.14 - depth * 0.38) * (1. - rise),
            0.55 + rise * 0.64 - depth * 0.74,
            u * 3.04,
        )
    };
    let paint = if sign > 0. { TEAL } else { RED };
    for side in [-1., 1.] {
        for i in 0..14 {
            let a = rib(i, side, 0.);
            let b = rib(i + 1, side, 0.);
            let left = rib(i, 0., 0.);
            let right = rib(i + 1, 0., 0.);
            m.quad(
                a,
                b,
                right,
                left,
                if i % 2 == 0 { OAK } else { 0x643241 },
                0.2,
            );
            m.quad(a, b, rib(i + 1, side, 1.), rib(i, side, 1.), DEEP, 0.18);
            let edge = Vec3::X * (0.021 * sign * side);
            m.letter(
                [
                    a + edge,
                    b + edge,
                    rib(i + 1, side, 0.35) + edge,
                    rib(i, side, 0.35) + edge,
                ],
                paint,
                0.51,
                if i % 2 == 0 { b'V' } else { b'Y' },
                [0, 255],
            );
            cord(m, a, b, 0.062, YELLOW, 0.8);
        }
        for z in [-2.4, -1.77, 1.77, 2.4] {
            let tie = frame(
                side * (if z == 2.4 || z == -2.4 { 0.69 } else { 0.98 }),
                0.85,
                z,
            );
            m.tube(tie - Vec3::Y * 0.34, tie, 0.087, 0.086, 5, MULBERRY, 0.31);
            m.tube(tie, tie + Vec3::Y * 0.096, 0.053, 0.096, 5, YELLOW, 0.64);
        }
    }
    // Folded rush shelter. The side panels carry the long crest read
    // from the steps. A double row of teeth marks the shorter bow end.
    let arch = |i: usize, u: f32| {
        let a = i as f32 * PI / 10.;
        frame(
            1.18 * a.cos(),
            1.14 + 1.11 * a.sin() + 0.19 * u * u,
            0.79 + u * 1.01,
        )
    };
    for i in 0..10 {
        for j in 0..3 {
            let a = j as f32 * 2. / 3. - 1.;
            let b = a + 2. / 3.;
            let color = if i % 3 == 0 { paint } else { DEEP };
            m.letter(
                [arch(i, a), arch(i + 1, a), arch(i + 1, b), arch(i, b)],
                color,
                0.29,
                b'~',
                [0, 255],
            );
        }
        for u in [-1., 1.] {
            let (a, b) = (arch(i, u), arch(i + 1, u));
            cord(m, a, b, 0.062, HONEY, 0.87);
            let tip = (a + b) * 0.5 - Vec3::Y * (0.15 + 0.21 * (i % 2) as f32);
            m.tri(a, b, tip, paint, 0.73);
        }
    }
    for side in [-1., 1.] {
        for z in [-0.22, 1.8] {
            let p = frame(1.07 * side, 0.56, z);
            cord(m, p, p + Vec3::Y * 0.85, 0.061, YELLOW, 0.57);
        }
        let p = frame(1.13 * side, 0.92, 0.79);
        let x = Vec3::Z * 0.97;
        let y = Vec3::Y * 0.32;
        m.quad(p - x - y, p + x - y, p + x + y, p - x + y, paint, 0.41);
        moon(
            m,
            p + Vec3::X * (sign * side * 0.016),
            x * 0.45,
            y * 0.89,
            HONEY,
            0.96,
        );
    }
    let mast = frame(0., 0., 2.44);
    let lamp = mast + Vec3::Y * 3.13;
    cord(m, mast + Vec3::Y * 0.79, lamp, 0.087, INK, 0.24);
    lamp_box(m, lamp, lit, sign, Cut::Fine);
    if lit && !quiet {
        ripples(m, mast, 0.5 + 0.23 * (t * 2.).sin(), YELLOW, 1.);
    }
}

/// The ferry's square lamp. Carried ashore, it leaves the tassels on the boat.
pub(super) fn lamp_box(m: &mut Mesh, lamp: Vec3, lit: bool, sign: f32, cut: Cut) {
    m.material = Material::Silk;
    let flame = if sign > 0. { HONEY } else { MINT };
    let light = if lit { 2.32 } else { 0.54 };
    m.block(
        lamp,
        Vec3::splat(1.14),
        if lit { flame } else { 0xc47a4a },
        light,
    );
    for color in [INK, OCHRE] {
        let inner = color == INK;
        if !inner && !cut.fine() {
            continue;
        }
        for s in [-1., 1.] {
            let d = if inner { 0.59 } else { 0.662 };
            let width = if inner { 1.41 } else { 1.19 };
            m.block(
                lamp + Vec3::Y * (s * d),
                vec3(width, if inner { 0.12 } else { 0.04 }, width),
                color,
                0.58,
            );
        }
    }
    for i in 0..4 {
        let q = Quat::from_rotation_y(i as f32 * FRAC_PI_2);
        let y = Vec3::Y;
        let x = q * Vec3::X;
        let face = lamp + q * Vec3::Z * 0.582;
        let edge = face - x * 0.565;
        m.block(edge, vec3(0.091, 1.17, 0.091), NIGHT, 0.17);
        moon(m, face, x * 0.417, y * 0.39, MULBERRY, 0.09);
        if !cut.fine() {
            continue;
        }
        let tassel = edge - y * 0.66;
        cord(m, tassel, tassel - y * 0.39, 0.026, HONEY, 0.86);
        m.tube(
            tassel - y * 0.33,
            tassel - y * 0.66,
            0.042,
            0.088,
            4,
            RED,
            0.9,
        );
    }
    m.tube(
        lamp + Vec3::Y * 0.69,
        lamp + Vec3::Y * 1.01,
        0.55,
        0.042,
        4,
        MULBERRY,
        0.25,
    );
    cut.oval(
        m,
        lamp + Vec3::Y * 1.04,
        Vec3::splat(0.097),
        6,
        3,
        YELLOW,
        0.83,
    );
}

pub(super) fn ticket(m: &mut Mesh, center: Vec3, x: Vec3, y: Vec3) {
    m.material = Material::Silk;
    let n = x.cross(y).normalize_or_zero();
    let right = center + x;
    let a = center - x;
    m.quad(a - y, right - y, right + y, a + y, IVORY, 1.01);
    for sign in [-1., 1.] {
        let p = center + n * (0.009 * sign);
        moon(m, p - x * 0.19, x * 0.54, y * 0.68, RED, 0.36);
        let f = p + x * 0.62;
        m.quad(
            f - y,
            f - y + x * 0.071,
            f + y + x * 0.071,
            f + y,
            RED,
            0.22,
        );
    }
}

fn bench(m: &mut Mesh, lit: bool, t: f32) {
    let seat = LANDING.with_y(0.54) + Vec3::Z * 0.45;
    m.material = Material::Timber;
    for i in 0..4 {
        let z = (i as f32 - 1.5) * 0.23;
        m.block(seat + Vec3::Z * z, vec3(2.97, 0.12, 0.21), OAK, 0.32);
    }
    for s in [-1., 1.] {
        let a = seat + Vec3::X * 1.26 * s;
        for z in [-0.31, 0.31] {
            let d = if z > 0. { 1.54 } else { 0.85 };
            m.block(
                a + vec3(0., d * 0.5 - 0.48, z),
                vec3(0.158, d, 0.158),
                MULBERRY,
                0.35,
            );
            m.block(
                a + vec3(0., d - 0.48, z),
                vec3(0.19, 0.07, 0.19),
                YELLOW,
                0.73,
            );
        }
        m.block(a + vec3(0., 0.34, 0.), vec3(0.21, 0.07, 0.84), RED, 0.41);
    }
    for (h, c) in [(0.41, RED), (0.85, MULBERRY)] {
        m.block(seat + vec3(0., h, 0.33), vec3(2.82, 0.19, 0.13), c, 0.31);
    }
    m.material = Material::Silk;
    for i in -5..=5 {
        let p = seat + vec3(i as f32 * 0.21, 0.644, 0.285);
        diamond(m, p, Vec3::X * 0.109, Vec3::Y * 0.177, YELLOW, 0.89);
    }
    // A sleeve laid over the front edge. Gold darning tracks the broken
    // diagonal over every pleat. The paper lies within a hand's breadth.
    let point = |u: f32, v: f32| {
        let fold = 0.044 * (u * 5. * PI).cos();
        let drop = (v - 0.6).max(0.);
        seat + vec3(
            -0.49 + 0.82 * u,
            0.12 + fold - drop * 1.14,
            0.23 - 1.18 * v + drop * (1.03 + 0.12 * t.sin()),
        )
    };
    for i in 0..12 {
        let u = i as f32 / 6. - 1.;
        let v = u + 1. / 6.;
        for (start, end, color) in [
            (0., 0.6, TEAL),
            (0.6, 0.84, DEEP),
            (0.84, 0.92, HONEY),
            (0.92, 1., RED),
        ] {
            m.letter(
                [
                    point(u, start),
                    point(v, start),
                    point(v, end),
                    point(u, end),
                ],
                color,
                0.68,
                b'/',
                [0, 255],
            );
        }
        let d = Vec3::Y * 0.012;
        cord(
            m,
            point(u, 0.29 + u * 0.21) + d,
            point(v, 0.29 + v * 0.21) + d,
            0.019,
            HONEY,
            1.12,
        );
    }
    ticket(
        m,
        seat + vec3(0.74, 0.087, -0.14),
        vec3(0.34, 0., 0.052),
        vec3(0.035, 0., -0.189),
    );
    // A garden bough and three paper blossoms over the empty seat.
    let base = seat + vec3(1.53, -0.46, 0.42);
    let tip = base + vec3(-0.84, 2.25, 0.12);
    cord(
        m,
        base,
        base + vec3(0.21, 1.89, 0.13),
        0.093,
        MULBERRY,
        0.23,
    );
    cord(m, base + vec3(0.21, 1.89, 0.13), tip, 0.053, OAK, 0.39);
    for i in 0..3 {
        let a = tip + vec3(i as f32 * 0.414, -0.055 - (i as f32 * 0.36).powi(2), 0.);
        cord(m, tip, a, 0.023, OAK, 0.28);
        for j in 0..5 {
            let (s, c) = (j as f32 * TAU / 5. + i as f32).sin_cos();
            let r = vec3(s, c, 0.);
            let tangent = vec3(c, -s, 0.);
            diamond(
                m,
                a + r * 0.129,
                tangent * 0.094,
                r * 0.118 - Vec3::Z * 0.073,
                if j % 2 == 0 { IVORY } else { 0xff9696 },
                if lit { 1.35 } else { 0.48 },
            );
        }
        m.oval(a, Vec3::splat(0.061), 5, 3, YELLOW, 1.05);
    }
}
