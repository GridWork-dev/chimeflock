//! On the inner face of the west pier, two little shutters and a singer
//! cut from black paper. The writing follows the breath down the strip.
use super::*;

pub(super) fn shutter(m: &mut Mesh, n: &Journey, p: Pose) {
    let west = vec3(-5.055, 1.64, 0.);
    let heard = n.progress.outing.song;
    let t = p.time;
    let near = ease((11. - p.center().distance(PAPER)) * 0.129);
    let unsealed = n.waters.through_paper() || heard;
    let open = if unsealed { 1. } else { 0.16 + 0.26 * near };
    let up = Vec3::Y;
    let front = Vec3::X;
    m.material = Material::Timber;
    m.block(west, vec3(0.058, 2.32, 2.38), MULBERRY, 0.32);
    m.block(
        west + front * 0.059,
        vec3(0.026, 2.09, 2.15),
        if heard { MINT } else { HONEY },
        1.08,
    );
    for s in [-1., 1.] {
        m.block(west + up * 1.14 * s, vec3(0.26, 0.148, 2.74), OAK, 0.49);
        m.block(
            west + up * 1.18 * s + front * 0.14,
            vec3(0.023, 0.061, 2.86),
            YELLOW,
            0.81,
        );
        let q = west + vec3(0.142, 0., 1.09 * s);
        let frame = Quat::from_rotation_y(-s * open * 1.76);
        let hinge = frame * Vec3::Z * s;
        let base = q - hinge * 0.526;
        m.oriented(base, vec3(0.089, 2.014, 1.04), frame, DEEP, 0.23);
        for j in -4..=4 {
            let slat = base + up * (j as f32 * 0.213);
            m.oriented(
                slat,
                vec3(0.151, 0.061, 1.11),
                frame,
                if j % 4 == 0 { OCHRE } else { NIGHT },
                0.46,
            );
        }
        m.oriented(q - hinge * 1.03, vec3(0.129, 2.12, 0.086), frame, RED, 0.5);
    }
    let breath = if let Some(age) = n.waters.writing {
        (PI * ease(age / 1.31)).sin()
    } else {
        0.18 * (1. + (t * 2.83).sin())
    };
    let center = west + front * 0.091;
    shadow(m, center, breath);
    let written = n
        .waters
        .writing
        .map_or(if heard { 1. } else { 0. }, |age| ease((age - 0.17) * 0.92));
    let at = PAPER;
    m.material = Material::Silk;
    let support = at.with_y(3.063);
    cord(
        m,
        support - Vec3::X * 0.61,
        support + Vec3::X * 0.61,
        0.049,
        OCHRE,
        0.71,
    );
    for s in [-1., 1.] {
        let a = support + Vec3::X * 0.42 * s;
        cord(m, a, a + Vec3::Y * 0.247, 0.02, IVORY, 0.77);
        m.tube(
            a - Vec3::Y * 0.08,
            a - Vec3::Y * 0.29,
            0.032,
            0.072,
            4,
            RED,
            0.64,
        );
    }
    let point = |u: f32, x: f32| {
        support
            + vec3(
                x * (0.293 + 0.057 * u) + u * 0.094 * (t * 2.6 - 5.5 * u).sin(),
                -u * 2.23,
                u * ((u * 6.7 - t * 3.5).cos() * 0.076 + breath * 0.24),
            )
    };
    let letters = b"~s:'/|/j~";
    for (i, glyph) in letters.iter().enumerate() {
        let a = i as f32 / 9.;
        let b = a + 1. / 9.;
        let paint = if unsealed { IVORY } else { 0xffe1b1 };
        let line = [point(a, -1.), point(a, 1.), point(b, 1.), point(b, -1.)];
        if b <= written + 0.001 {
            m.letter(line, paint, 0.83, *glyph, [0, 255]);
            for s in [-1., 1.] {
                let ink = Vec3::Z * s * 0.008;
                let x = 0.19 * (i as f32 * 5.24).sin();
                let near = point(a + 0.028, x - 0.41) + ink;
                let far = point(b - 0.018, x + 0.37) + ink;
                m.quad(near, far, far + up * 0.027, near + up * 0.051, DEEP, 0.12);
                let dot = point(a + 0.031, x + 0.36) + ink;
                diamond(m, dot, Vec3::X * 0.029, Vec3::Y * 0.021, RED, 0.38);
            }
        } else {
            m.quad(line[0], line[1], line[2], line[3], paint, 0.83);
        }
        for s in [-1., 1.] {
            m.quad(
                point(a, s),
                point(b, s),
                point(b, s * 1.09),
                point(a, s * 1.09),
                if heard { TEAL } else { RED },
                0.67,
            );
        }
    }
    cord(m, point(1., -1.12), point(1., 1.12), 0.029, OCHRE, 0.77);
    for s in [-1., 1.] {
        let start = point(1., s * 0.41);
        m.tri(
            start - Vec3::X * 0.071,
            start + Vec3::X * 0.071,
            start - Vec3::Y * 0.34,
            RED,
            0.66,
        );
    }
}

fn shadow(m: &mut Mesh, center: Vec3, bow: f32) {
    m.material = Material::Feather;
    let x = Vec3::Z;
    let y = Vec3::Y;
    let shoulder = center + x * (0.17 * bow) + y * (0.23 - 0.13 * bow);
    let head = shoulder + y * (0.34 - 0.129 * bow) + x * (0.167 * bow);
    let waist = center - y * 0.32;
    let base = center - y * 1.041;
    m.quad(
        shoulder - x * 0.251,
        shoulder + x * 0.251,
        waist + x * 0.133,
        waist - x * 0.133,
        INK,
        0.1,
    );
    m.quad(
        waist - x * 0.133,
        waist + x * 0.133,
        base + x * 0.533,
        base - x * 0.533,
        NIGHT,
        0.12,
    );
    m.quad(
        shoulder - x * 0.091,
        head - x * 0.038,
        head + x * 0.103,
        shoulder + x * 0.073,
        INK,
        0.09,
    );
    m.oval(head, vec3(0.028, 0.205, 0.181), 8, 4, INK, 0.08);
    m.oval(
        head + y * 0.183 - x * 0.111,
        vec3(0.026, 0.117, 0.139),
        6,
        3,
        INK,
        0.11,
    );
    for s in [-1., 1.] {
        let wrist = shoulder + x * (0.741 * s) + y * (0.15 - 0.416 * bow);
        let arm = shoulder + x * (0.18 * s);
        let tip = wrist - y * (0.87 - 0.52 * bow) - x * 0.24 * s;
        m.tri(arm, wrist, tip, INK, 0.12);
        m.tri(arm, arm - y * 0.33, tip, NIGHT, 0.1);
        diamond(
            m,
            head + y * 0.164 + x * 0.271 * s,
            x * 0.164,
            y * 0.06,
            RED,
            0.38,
        );
    }
}
