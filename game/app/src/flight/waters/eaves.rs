//! One rising valance then a turn across a cut-paper swallow. The crown
//! and tile insets lie on the roofs used by the flight and camera solvers.
use super::*;

/// The valance, the sign and the earned record are state. The marks
/// that lead the roof pass are in `marks`.
pub(super) fn route(m: &mut Mesh, n: &Journey, p: Pose, quiet: bool) {
    let roof = n.waters.roof;
    let t = if quiet { 0. } else { p.time };
    let raised = match roof {
        Roof::Edge(_) => ease(roof.age() * 8.),
        Roof::Sign(_) | Roof::Tiles(_) => 1.,
        _ => 0.,
    };
    let arrival = match roof {
        Roof::Sign(_) => ease(roof.age() * 6.),
        Roof::Tiles(_) => 1.,
        _ => 0.,
    };
    m.material = Material::Silk;
    let canopy = |j: usize, u: f32| {
        let z = (j as f32 - 6.) * 0.391;
        let pleat = (j % 2) as f32 * 0.153;
        let flap = ((t * 4.3 + z * 1.24).sin() * 0.078 + 1.61 * raised) * u;
        vec3(EDGE.x + 1.85 * (1. - u), 7.74 - 2.116 * u - pleat + flap, z)
    };
    for j in 0..12 {
        let (a, b) = (canopy(j, 0.), canopy(j + 1, 0.));
        let (c, d) = (canopy(j + 1, 1.), canopy(j, 1.));
        let cloth = if j % 2 == 0 { TEAL } else { DEEP };
        m.letter([a, b, c, d], cloth, 0.46, b'V', [0, 255]);
        let trim = Vec3::Y * 0.095;
        m.quad(
            c,
            d,
            d - trim,
            c - trim,
            if raised > 0. { MINT } else { HONEY },
            0.89 + raised,
        );
        let end = (c + d) * 0.5 - Vec3::Y * (0.21 + 0.11 * (j % 2) as f32);
        m.tri(c - trim, d - trim, end, RED, 0.67);
    }
    let beam = canopy(0, 0.);
    let sign = SIGN + Vec3::Y * 1.94;
    for j in [0, 12] {
        let post = canopy(j, 0.);
        let x = if j == 0 { 1. } else { -1. };
        let near = post.with_y(0.05);
        cord(m, near, post, 0.086, MULBERRY, 0.48);
        cord(m, post, canopy(j, 1.), 0.048, OCHRE, 0.67);
        let socket = vec3(20.75, 6.91, -x * 2.9);
        cord(m, post, socket, 0.031, HONEY, 0.77);
    }
    cord(m, beam, canopy(12, 0.), 0.077, OCHRE, 0.67);
    let tie = vec3(20.64, 6.87, -5.45);
    cord(m, beam, sign, 0.033, YELLOW, 0.75);
    cord(m, tie, sign, 0.042, YELLOW, 0.75);
    let width = Vec3::X * 1.41;
    cord(m, sign - width, sign + width, 0.082, OAK, 0.47);
    let tip = sign - Vec3::Y * (1.57 - arrival * 0.97) + Vec3::Z * (0.18 * (t * 3.65).sin());
    let mid = tip.lerp(sign, 0.42);
    for d in [-1., 1.] {
        let side = width * d;
        let end = tip + side * 0.84 - Vec3::Y * 0.53;
        m.quad(sign, sign + side, end, tip, MULBERRY, 0.47);
        m.tri(
            mid + Vec3::Z * 0.056,
            sign + side * 0.95 + Vec3::Z * 0.058,
            tip + side * 0.55 + Vec3::Z * 0.076,
            IVORY,
            0.93 + arrival,
        );
        m.tri(tip, tip + side * 0.79, end + side * 0.14, RED, 0.78);
        cord(m, sign + side, end, 0.052, YELLOW, 0.84);
        // Long twin tails frame the width of the turn below the sign.
        let edge = sign + side * 1.64;
        cord(m, sign + side, edge, 0.041, OCHRE, 0.61);
        streamer(m, edge, Vec3::NEG_Y * 2.99, Vec3::X, 0.147, t + d, arrival);
    }
    m.material = Material::Silk;
    if matches!(roof, Roof::Missed(_)) {
        tiles(m, LOWER, LILAC, 1.43);
    }
    if n.progress.outing.roof {
        for i in 0..3 {
            let at = BALCONY + vec3(1.71, 0.36, 1.41 * (i as f32 - 1.));
            cord(
                m,
                at - Vec3::Y * 1.31,
                at + Vec3::Y * 0.69,
                0.042,
                YELLOW,
                0.78,
            );
            streamer(
                m,
                at + Vec3::Y * 0.67,
                vec3(-4.28, 0.53, -0.87),
                Vec3::Y,
                0.17,
                t + i as f32,
                1.,
            );
        }
    }
}

fn tiles(m: &mut Mesh, center: Vec3, color: u32, glow: f32) {
    for i in 0..15 {
        let z = (i as f32 - 7.) * 0.324;
        let at = center + vec3(0., 0.1 + 0.211 * (z * 0.41).powi(4), z);
        let x = vec3(0.32, 0.078, 0.);
        let y = Vec3::Z * 0.142;
        diamond(m, at, x, y, color, glow);
    }
}

/// The balcony tiles, the crown chevrons and the roof flecks lead the
/// pass, so they are guidance. With guidance off only an earned balcony
/// keeps its plain tiles. The flecks also recede with the silk arc.
pub(super) fn marks(m: &mut Mesh, n: &Journey, p: Pose, mark: Waymark) {
    let roof = n.waters.roof;
    let active = n.progress.outing.pin == Lead::Roof;
    let approach = active || p.feet.distance(CROWN) < 5.;
    let arrival = match roof {
        Roof::Sign(_) => ease(roof.age() * 6.),
        Roof::Tiles(_) => 1.,
        _ => 0.,
    };
    m.material = Material::Silk;
    // The pattern rises a little at the corners to follow the tile ends.
    let lead = mark.shown() && (matches!(roof, Roof::Tiles(_)) || active);
    if n.progress.outing.roof || lead {
        let here = BALCONY.with_y(n.scenery.floor(BALCONY, 0., 0.));
        let glow = if mark.shown() { 1.22 + arrival } else { 1.22 };
        tiles(m, here, mark.dye(arrival > 0., MINT, HONEY), glow);
    }
    if mark.shown() && (approach || matches!(roof, Roof::Edge(_))) {
        let tip = CROWN + Vec3::Y * 0.025;
        for j in 0..7 {
            let at = tip + Vec3::X * (0.44 * j as f32 - 1.44);
            for s in [-1., 1.] {
                let x = Vec3::X * 0.37;
                let z = Vec3::Z * s * 0.41;
                m.tri(
                    at + x,
                    at + z,
                    at + z + x * 0.46,
                    mark.dye(active, MINT, HONEY),
                    1.04,
                );
            }
        }
    }
    // The trail runs only while a pass is in progress. These are paper
    // flecks with pointed noses, leaving the center of the opening clear.
    let line = match roof {
        Roof::Edge(_) => Some((CROWN + Vec3::Y * 1.44, EDGE)),
        Roof::Sign(_) => Some((EDGE, SIGN)),
        Roof::Tiles(_) => Some((SIGN, BALCONY)),
        Roof::Return(_) => Some((BALCONY, FERRY.with_y(6.17))),
        _ => None,
    };
    let help = mark.route();
    if let Some((a, b)) = line
        && help > 0.
    {
        let t = mark.clock();
        let forward = (b - a).normalize_or_zero();
        let side = forward.cross(Vec3::Y).normalize_or_zero();
        for j in 0..10 {
            let u = j as f32 * 0.1;
            let q = a.lerp(b, u);
            let pulse = 0.89 + 0.49 * (u * 7.32 - t * 7.8).sin();
            for s in [-1., 1.] {
                let at = q + side * (1.07 * s);
                m.tri(
                    at - side * 0.091,
                    at + side * 0.091,
                    at + forward * 0.41,
                    MINT,
                    pulse * help,
                );
            }
        }
    }
}

fn streamer(m: &mut Mesh, start: Vec3, vector: Vec3, axis: Vec3, width: f32, t: f32, light: f32) {
    let corner = |u: f32, s: f32| {
        let a = 6.1 * t - 8.6 * u;
        start
            + vector * u
            + axis * (s * width * (1. - u * 0.51) + 0.23 * u * a.cos())
            + Vec3::Z * 0.2 * u * a.sin()
    };
    for j in 0..10 {
        let u = j as f32 * 0.1;
        m.letter(
            [
                corner(u, -1.),
                corner(u, 1.),
                corner(u + 0.1, 1.),
                corner(u + 0.1, -1.),
            ],
            if j % 5 == 0 { YELLOW } else { LILAC },
            0.74 + light * 0.56,
            b'/',
            [0, 255],
        );
    }
}
