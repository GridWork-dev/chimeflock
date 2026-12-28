//! Nothing on the bench is a switch. Cloth, pin and thread are a record
//! of what happened on the water and the current cut of the pattern.
use super::*;

pub(super) fn paper(m: &mut Mesh, t: f32, tight: bool, wake: &Wake) {
    let gust = wake.pressure(TABLE + Vec3::Y, 2.8);
    // The scale holds the front edge. Folding up the last third of
    // the paper turns the blue reverse out toward the visitor.
    let scale = TABLE + vec3(0.514, 1.076, 0.82);
    let fold = f32::from(tight);
    let hem = |i: i32, side: f32| {
        let f = i as f32 / 10.;
        let curl = (f * 2.4).sin() + f * f * (t * 2.6 - f * 5.).sin() * 0.23;
        let turn = (f - 0.7).max(0.) * fold;
        scale
            + vec3(
                side * (0.47 - f * 0.06) + f * 0.065,
                -0.734 * f + 1.36 * turn + 0.03 * f * side,
                0.149 * curl + 0.62 * turn + f * gust * 0.29,
            )
    };
    m.material = Material::Silk;
    let back = TABLE + vec3(0.514, 1.101, -0.431);
    let edge = back + Vec3::Z * 1.115;
    let across = Vec3::X * 0.47;
    m.quad(
        back - across,
        back + across,
        edge + across,
        edge - across,
        PAPER,
        0.35,
    );
    m.quad(
        edge - across,
        edge + across,
        hem(0, 1.),
        hem(0, -1.),
        LEMON,
        0.47,
    );
    for i in 0..10 {
        let (a, b, c, d) = (hem(i, -1.), hem(i, 1.), hem(i + 1, 1.), hem(i + 1, -1.));
        let col = if tight && i >= 7 { JADE } else { PAPER };
        m.quad(a, b, c, d, col, 0.42);
        // Running stitch describing the two reaches on the rolled pattern.
        let ink = Vec3::Z * 0.012;
        let stitch = |i| {
            let u = i as f32 / 10.;
            hem(i, 0.21 - 0.84 * u.powi(3)) + ink
        };
        if i >= 2 {
            let start = stitch(i);
            cord(
                m,
                start,
                start.lerp(stitch(i + 1), 0.67),
                0.019,
                if tight && i >= 7 { PAPER } else { INDIGO },
            );
        }
        for (lo, hi) in [(a, d), (b, c)] {
            cord(m, lo, hi, 0.017, GINGER);
        }
    }
    // A fluted scale, damascened spine and the head of the actual pin.
    let pin = scale + vec3(0.013, 0.066, 0.103);
    let rim = |i: i32| {
        let a = (i as f32 / 9. - 0.5) * PI * 0.76;
        pin + vec3(
            a.sin() * 0.203,
            -0.087 - a.cos() * 0.218,
            0.04 + 0.043 * a.cos(),
        )
    };
    m.material = Material::Bronze;
    for i in 0..9 {
        m.tri(
            pin,
            rim(i),
            rim(i + 1),
            if i % 2 == 0 { GOLD } else { GINGER },
            0.61,
        );
        cord(m, rim(i), rim(i + 1), 0.014, LEMON);
    }
    cord(m, pin, rim(4).lerp(rim(5), 0.5), 0.018, PAPER);
    cord(m, edge, pin, 0.024, GOLD);
    diamond(m, pin, 0.117, JADE, 0.39);
    diamond(m, pin + Vec3::Z * 0.015, 0.059, GLASS, 0.8);

    // A spare bobbin rod lives over the back of the bench. The starling
    // pulls twice, sidles along it and lets the red thread sag again.
    let rail = TABLE + vec3(0.68, 1.451, -0.56);
    for side in [-1., 1.] {
        let end = rail + Vec3::X * (0.749 * side);
        cord(m, end, end - Vec3::Y * 0.412, 0.044, OAK);
        diamond(m, end, 0.103, GOLD, 0.34);
    }
    m.beam(
        rail - Vec3::X * 0.77,
        rail + Vec3::X * 0.77,
        0.041,
        TIMBER,
        0.27,
    );
    let pull = (t * 2.47).sin().max(0.) * (t * 7.41).cos().powi(4);
    let along = (t * 1.15).sin();
    let at = rail + vec3(0.33 * along + 0.096 * pull, 0.265, 0.);
    let face = vec3(-0.5 - 0.4 * along, 0., 1.).normalize();
    let beak = fitting::bird(m, t, at, face, -0.67 + pull * 0.42, gust, 0.);
    let end = back + Vec3::X * 0.093;
    let thread = |j: i32| {
        let u = j as f32 / 7.;
        end.lerp(beak, u)
            + vec3(
                0.021 * (u * PI + t * 2.6).sin(),
                -0.123 + 0.114 * pull,
                0.092,
            ) * (PI * u).sin()
    };
    for i in 0..7 {
        cord(m, thread(i), thread(i + 1), 0.014, POPPY);
    }
}

pub(super) fn cord_from_the_child(m: &mut Mesh, t: f32, wake: &Wake) {
    const BLUE: u32 = 0x3a659d;
    let pin = TABLE + vec3(-0.79, 1.16, 0.34);
    let at = TABLE + vec3(-0.67, 1.082, 0.724);
    let gust = wake.pressure(at, 2.4);
    m.material = Material::Silk;
    cord(m, pin, at, 0.026, BLUE);
    // The shorter loop crosses over the longer one a little off centre.
    for side in [-1., 1.] {
        let loop_at = |i: i32| {
            let a = i as f32 * TAU / 9.;
            at + vec3(
                (1. - a.cos()) * (0.129 * side + 0.034),
                0.092 * a.sin() - 0.062 * side * a.cos(),
                0.034 * a.sin(),
            )
        };
        for i in 0..9 {
            cord(
                m,
                loop_at(i),
                loop_at(i + 1),
                0.028,
                if side < 0. { POPPY } else { BLUE },
            );
        }
        let strand = |i: i32| {
            let u = i as f32 / 18.;
            let a = u * 16.2;
            at + vec3(
                u * 0.1 + 0.027 * a.sin() * side,
                -u * 0.744,
                0.027 * a.cos() * side
                    + u * 0.114
                    + u * u * (gust * 0.154 + 0.063 * (t * 3.1 - a * 0.24).sin()),
            )
        };
        for i in 0..18 {
            let c = if side > 0. {
                POPPY
            } else if i % 4 == 0 {
                PAPER
            } else {
                BLUE
            };
            cord(m, strand(i), strand(i + 1), 0.032, c);
        }
        let foot = strand(18);
        let tip = foot + vec3(0.092 * side, -0.116, 0.028 * side);
        m.tri(
            foot,
            foot - Vec3::Y * 0.104,
            tip,
            if side < 0. { PAPER } else { GINGER },
            0.67,
        );
    }
    diamond(m, at, 0.136, LEMON, 0.62);
    diamond(m, at + Vec3::Z * 0.023, 0.082, POPPY, 0.59);
}
