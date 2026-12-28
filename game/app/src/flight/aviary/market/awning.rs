//! A belled canopy above the eastern stalls. The stretched silk has a real
//! landing frame. The paper cords and tassels are soft, just like the float.
use super::*;
use cf_gameplay::flight::journey::{AWNING, CANOPY, Journey, StreetChime};

fn wire(x: f32) -> Vec3 {
    // Run diagonally across the street under the two strings of lamps.
    let shell = StreetChime::Shell.at();
    let z = AWNING.z + (x - AWNING.x) * (shell.z - AWNING.z) / (shell.x - AWNING.x);
    vec3(x, 8.62 + 0.009 * x * x, z)
}

pub(super) fn frame(m: &mut Mesh) {
    let (lo, hi) = (CANOPY.min, CANOPY.max);
    let face = |i: i32, z: f32| vec3(lo.x + CANOPY.size().x * (i as f32 / 8.), hi.y, z);
    let lip = Vec3::Y * (hi.y - lo.y);
    m.material = Material::Timber;
    let floor = CANOPY.center().with_y(lo.y + 0.064);
    m.block(floor, CANOPY.size().with_y(0.128), TIMBER, 0.08);
    m.material = Material::Silk;
    for i in 0..8 {
        let a = face(i, hi.z);
        let b = face(i + 1, hi.z);
        let c = face(i + 1, lo.z);
        let d = face(i, lo.z);
        let tint = if i % 2 == 0 { JADE } else { 0x193e54 };
        m.quad(a, b, c, d, tint, 0.32);
        for (l, r) in [(a, b), (c, d)] {
            m.quad(l, l - lip, r - lip, r, tint, 0.45);
            let point = (l + r) * 0.5 - lip * 1.47;
            m.tri(l - lip, point, r - lip, SEA, 0.94);
            cord(m, l - lip, point, 0.021, GLASS);
            cord(m, point, r - lip, 0.021, GLASS);
        }
        if i == 0 {
            m.quad(a, d, d - lip, a - lip, JADE, 0.38);
            cord(m, a, d, 0.041, GOLD);
        }
        // The three leaf spines bend toward the inner, descending edge.
        for row in 0..3 {
            let f = (row as f32 + 0.5) / 3.;
            let mut v = (a + b).lerp(c + d, f) * 0.5 + Vec3::Y * 0.012;
            v.z += (v.x - AWNING.x).abs() * 0.27;
            let rib = vec3(0.068, 0., -0.203);
            m.quad(
                v - Vec3::X * 0.232,
                v + rib,
                v + Vec3::X * 0.232,
                v - rib,
                SEA,
                0.63,
            );
        }
    }
    for z in [hi.z, lo.z] {
        let edge = vec3(lo.x, hi.y, z);
        cord(m, edge, edge.with_x(hi.x), 0.047, GOLD);
        // Cantilever from the stall. A diagonal stay across the silk
        // would cut straight through a runner on the landing line.
        let bracket = edge.with_x(hi.x) - lip * 0.36;
        cord(m, bracket - Vec3::X * 2.28, bracket - lip, 0.06, TIMBER);
        cord(m, bracket - Vec3::X * 1.68, bracket - lip, 0.028, GOLD);
    }
    for i in -10..10 {
        cord(m, wire(i as f32), wire(i as f32 + 1.), 0.037, TIMBER);
    }
    for x in [-10., 10.] {
        let tip = wire(x);
        cord(m, tip.with_y(6.34), tip, 0.093, MULBERRY);
        diamond(m, tip, 0.172, GOLD, 1.12);
    }
}

fn pulse(t: f32, stamp: Option<f32>) -> f32 {
    stamp.map_or(0., |at| {
        let age = (t - at).max(0.);
        (age * 13.).min(1.) * (1. - age / 1.36).clamp(0., 1.).powi(2)
    })
}

/// Hollow jade tubes with clapper knots and silk tails. Keep the control
/// string attached while the weight swings and the lighter tail lags behind.
fn tube(m: &mut Mesh, t: f32, wake: &Wake, at: Vec3, note: StreetChime, struck: Option<f32>) {
    let shell = note == StreetChime::Shell;
    let side = if at.x < AWNING.x { -1. } else { 1. };
    let phase = 3.31 * t + 4.1 * at.x;
    let gust = wake.pressure(at, 2.52);
    let ring = pulse(t, struck);
    let echo = struck.map_or(0., |start| ring * ((t - start) * 15.).sin());
    let hinge = wire(at.x);
    let tilt = Quat::from_rotation_z(phase.sin() * 0.065 + side * (0.94 * gust + echo * 0.46))
        * Quat::from_rotation_x(0.045 * phase.cos() + 0.58 * gust + echo * 0.29);
    let c = hinge + tilt * (at - hinge);
    let y = tilt * Vec3::Y;
    let top = c + y * 0.51;
    let end = c - y * 0.36;
    let light = 0.68 + 1.02 * ring + 0.28 * gust;
    let dye = if shell { PAPER } else { 0x69d8be };
    let enamel = if shell { CLAY } else { JADE };
    m.material = Material::Silk;
    cord(m, hinge, top, 0.028, GOLD);
    m.material = Material::Porcelain;
    m.tube(top, top - y * 0.094, 0.106, 0.163, 6, GOLD, light);
    m.band(top - y * 0.094, end, 0.141, 0.179, 6, dye, light, b"()|");
    m.tube(end, end - y * 0.058, 0.205, 0.219, 6, enamel, 0.44);
    for (row, radius) in [(0.286, 0.168), (-0.276, 0.192)] {
        let rim = c + y * row;
        m.tube(rim, rim + y * 0.044, radius, radius, 6, enamel, 0.18);
    }
    let knot = end - y * 0.2;
    m.tube(end, knot, 0.044, 0.076, 5, GOLD, 1.21);
    m.material = Material::Silk;
    let ribbon = (tilt * Vec3::X) * 0.107;
    let tip = knot - y * 0.58 + Vec3::X * (side * gust * 0.26 + 0.099 * (phase - 0.6).sin())
        - Vec3::Z * (0.15 + gust * 0.25);
    m.letter(
        [tip - ribbon, tip + ribbon, knot + ribbon, knot - ribbon],
        if shell { POPPY } else { SEA },
        light,
        b'v',
        [0, 255],
    );
    m.tri(tip - ribbon, tip - y * 0.134, tip + ribbon, GOLD, light);
}

/// A line of folded birds leads out of the paper float. On contact, the
/// next line opens in succession and carries the eye back to the gate.
// Bird trails lead from the street to each target and on to the landing.
// They show where to go, so they are guidance: hidden with guidance off
// and still under Steady camera. `t` times the response to a stamp.
fn folds(
    m: &mut Mesh,
    t: f32,
    start: Vec3,
    end: Vec3,
    dye: u32,
    stamp: Option<f32>,
    mark: Waymark,
) {
    if !mark.shown() {
        return;
    }
    let forward = (end - start).normalize();
    let right = forward.cross(Vec3::Y).normalize();
    m.material = Material::Silk;
    for i in 1..=7 {
        let u = i as f32 / 8.;
        let phase = 5.7 * mark.clock() - 10.4 * u;
        let time = t - u * 0.48;
        let beat = pulse(time, stamp);
        let open = stamp.map_or(1., |at| ((time - at) * 9.).clamp(0., 1.));
        if open == 0. {
            continue;
        }
        // Clear the lip on both legs. Climb early and stay over the silk
        // until there is room to dive below the gate.
        let height = if end.y > CANOPY.max.y {
            1. - (1. - u).powi(2)
        } else if start.y > CANOPY.max.y {
            ((u - 0.41) / 0.59).max(0.)
        } else {
            u
        };
        let p = start
            .lerp(end, u)
            .with_y(start.y + (end.y - start.y) * height)
            + right * ((PI * u).sin() * 0.72)
            + Vec3::Y * (0.045 * phase.sin() + beat * 0.42);
        let w = (0.19 + phase.cos() * 0.056 + beat * 0.13) * open;
        for side in [-1., 1.] {
            let tip =
                p + right * (w * side) - forward * 0.074 + Vec3::Y * ((0.058 + beat * 0.19) * open);
            m.tri(p, tip, p + forward * 0.18, dye, 1.12 + w + beat);
            m.tri(p, tip, p - forward * 0.08, LEMON, 0.6 + w);
        }
    }
}

#[test]
fn street_trails_leave_with_guidance_off_and_hold_still_when_steady() {
    use crate::flight::guidance::Level;
    let trail = |level, steady, t| {
        let mut m = Mesh::default();
        let mark = Waymark::new(level, steady, t);
        folds(&mut m, t, Vec3::ZERO, AWNING, GLASS, None, mark);
        bytemuck::cast_slice::<_, u8>(&m.vertices).to_vec()
    };
    assert!(trail(Level::Off, false, 0.4).is_empty());
    assert!(!trail(Level::Light, false, 0.4).is_empty());
    assert_ne!(
        trail(Level::Light, false, 0.4),
        trail(Level::Light, false, 1.1)
    );
    assert_eq!(
        trail(Level::Light, true, 0.4),
        trail(Level::Light, true, 1.1)
    );
}

pub(super) fn crossing(m: &mut Mesh, t: f32, n: &Journey, wake: &Wake, mark: Waymark) {
    for i in -1i32..=1 {
        let x = AWNING.x + 1.14 * i as f32;
        let at = wire(x).with_y(AWNING.y + i.abs() as f32 * 0.48);
        tube(m, t, wake, at, StreetChime::Jade, n.street.jade);
    }
    if n.progress.trusted {
        tube(
            m,
            t,
            wake,
            StreetChime::Shell.at(),
            StreetChime::Shell,
            n.street.shell,
        );
    }

    if !n.progress.through {
        return;
    }
    // Jade climbs above the eastern stall. Vermilion skims the puddles
    // toward the folded ox. The middle remains open for a direct crossing.
    let foot = vec3(0., 0.39, 2.);
    let landing = vec3(1.9, 1.05, -23.);
    if n.street.jade.is_none() {
        folds(
            m,
            t,
            foot.with_x(1.95).with_y(1.54),
            AWNING,
            GLASS,
            None,
            mark,
        );
    } else {
        folds(m, t, AWNING, landing, GLASS, n.street.jade, mark);
    }
    if !n.progress.toy {
        folds(m, t, foot.with_x(-2.), TOY.with_y(0.22), POPPY, None, mark);
    } else if n.street.toy.is_some() {
        folds(
            m,
            t,
            TOY.with_y(0.22),
            landing.with_x(-1.9),
            GINGER,
            n.street.toy,
            mark,
        );
    }
    if n.street.shell.is_some() {
        folds(
            m,
            t,
            StreetChime::Shell.at(),
            landing.with_x(0.8),
            PAPER,
            n.street.shell,
            mark,
        );
    }
}
