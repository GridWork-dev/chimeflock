//! A single gilt reed bows away from the actual fin, then the actual wing.
//! The leaf-shaped wakes sit on the water, clear of the player's sight line.
use super::{FIN, GOLD, JADE, Material, Mesh, PI, Pose, RED, SHELL, TAU, Vec3};
use crate::flight::guidance::Waymark;
use cf_gameplay::flight::{
    Flight,
    journey::{Journey, lesson},
};

pub(super) fn draw(
    m: &mut Mesh,
    n: &Journey,
    g: &Flight,
    p: Pose,
    fish: Vec3,
    quiet: bool,
    mark: Waymark,
) {
    let reed = lesson::reed(n);
    let gate = n.carp.gates()[1];
    let along = (reed - gate).with_y(0.).normalize_or_zero();
    let right = along.cross(Vec3::Y);
    let t = if quiet { 0. } else { p.time };
    let gust = |at: Vec3| {
        let d = reed - at;
        let turn = d.dot(right);
        let strength = (1. - d.length() / 4.95).max(0.);
        strength * turn.clamp(-1., 1.)
    };
    let bird = g.feint_group().map_or(0., |i| gust(p.flock[i]));
    let bend = 0.14 * (t * 2.68).sin() + 0.58 * gust(fish) + 0.62 * bird + 0.38 * gust(p.center());
    let learned = n.progress.outing.curve;
    let color = if learned { JADE } else { GOLD };
    let light = if learned { 0.82 } else { 1.21 + bird.abs() };
    let bottom = reed.with_y(0.06);
    let stalk = |u: f32| {
        bottom + Vec3::Y * (2.33 * u) + right * (bend * u * u) + along * (0.18 * u * (1. - u))
    };
    m.material = Material::Silk;
    // Use two folded strips rather than a round pole. Each facet catches
    // light on a different part of the bend, including from the quay.
    for j in 0..6 {
        let u = j as f32 / 6.;
        let (a, b) = (stalk(u), stalk(u + 1. / 6.));
        for (dir, c) in [(right, FIN), (along, GOLD)] {
            let width = dir * (0.065 - 0.041 * u);
            m.quad(a - width, a + width, b + width, b - width, c, 0.67);
        }
    }
    // Each alternating blade is folded around an independent midrib.
    // An approaching scout lays the blades back in the same direction.
    for j in 0..6 {
        let i = j as f32;
        let s = if j % 2 == 0 { 1. } else { -1. };
        let base = stalk(0.027 + i * 0.091);
        let ray = (right * s + along * 0.71 * (i * 2.4).sin()).normalize_or(right);
        let sweep = ray.cross(Vec3::Y);
        let leaf = |u: f32| {
            let a = (u * PI).sin().max(0.);
            let ridge = base
                + ray * (u * (0.84 + 0.27 * (i * 1.7).sin()))
                + right * (bend * u * u * 0.4)
                + Vec3::Y * (u * (1.56 - i * 0.16) + a * 0.22);
            let spread = (sweep + Vec3::Y * 0.36) * (0.126 * a);
            [
                ridge - spread,
                ridge + Vec3::Y * (a * 0.048),
                ridge + spread,
            ]
        };
        for k in 0..4 {
            let [a, b, c] = leaf(k as f32 * 0.25);
            let [d, e, f] = leaf((k + 1) as f32 * 0.25);
            m.quad(a, b, e, d, FIN, 0.52);
            m.quad(b, c, f, e, if k == 3 { color } else { JADE }, light * 0.74);
        }
    }
    let axis = (stalk(1.) - stalk(0.73)).normalize_or(Vec3::Y);
    let base = stalk(0.94);
    let tuft = base + axis * 0.74;
    m.material = Material::Chime;
    m.band(base, tuft, 0.159, 0.112, 7, color, light, b")/(");
    m.tube(base - axis * 0.045, base, 0.121, 0.173, 6, RED, 0.8);
    m.tube(tuft, tuft + axis * 0.29, 0.117, 0.015, 6, SHELL, light);
    for j in 0..10 {
        let (s, c) = (j as f32 * TAU / 10.).sin_cos();
        let dir = right * s + along * c;
        let center = base + dir * 0.139 + axis * (0.19 + 0.13 * s);
        let spike = center + axis * (0.41 + 0.19 * c) + dir * (0.21 + 0.065 * (t * 3. + c).sin());
        let x = dir.cross(axis) * 0.068;
        m.tri(
            center - x,
            center + x,
            spike,
            if j % 2 == 0 { SHELL } else { color },
            light,
        );
        m.tri(center + x, center + dir * 0.056, spike, color, light * 0.82);
    }
    if n.carp.teaching() && g.feint_group().is_none() {
        lesson(m, gate, bottom, right, along, fish, mark);
    }
}

// While the carp teaches, gold flecks trace the curved path a sent scout
// should fly from the second gate to the reed. They show where to send,
// so they are guidance: hidden with guidance off. The teacher turns towards
// the middle of the canal. The nearest flecks catch its reflected light.
// Neither arm becomes a target.
fn lesson(
    m: &mut Mesh,
    gate: Vec3,
    bottom: Vec3,
    right: Vec3,
    along: Vec3,
    fish: Vec3,
    mark: Waymark,
) {
    if !mark.shown() {
        return;
    }
    let gate = gate.with_y(0.071);
    let point = |u: f32| {
        let turn = ((u - 0.51) / 0.49).clamp(0., 1.);
        gate.lerp(bottom, u) + right * (2. * turn * turn)
    };
    for i in 2..17 {
        let u = i as f32 / 17.;
        let a = point(u);
        let fwd = (point(u + 0.04) - a).normalize_or(along);
        let glow = (1. - (fish - a).with_y(0.).length() / 2.25).clamp(0., 1.);
        let w = fwd.cross(Vec3::Y) * (0.069 + 0.071 * glow);
        m.quad(
            a - w,
            a + fwd * 0.27,
            a + w,
            a - fwd * 0.13,
            GOLD,
            0.69 + glow * 1.43,
        );
    }
}

#[test]
fn the_teaching_trail_leaves_with_guidance_off() {
    use crate::flight::guidance::Level;
    for level in Level::ALL {
        let mut m = Mesh::default();
        let (z, x) = (Vec3::NEG_Z * 6., Vec3::X);
        lesson(
            &mut m,
            Vec3::ZERO,
            z,
            x,
            Vec3::NEG_Z,
            z,
            Waymark::new(level, false, 0.),
        );
        assert_eq!(m.vertices.is_empty(), level == Level::Off, "{level:?}");
    }
}
