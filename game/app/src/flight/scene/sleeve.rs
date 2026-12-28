//! The sleeve makes a short jade crescent on the wet stone. Its centre
//! stays at the actual impact while the dancer and hoof both move away.
use super::{Material, Mesh, Pose, Vec3, View, World, vec3};
use crate::flight::guidance::Waymark;
use cf_gameplay::flight::{DT, ceremony::Ceremony};

const JADE: u32 = 0x6ff0db;
const SILK: u32 = 0xfff2ca;

pub(super) fn draw(m: &mut Mesh, world: World<'_>, p: Pose, view: View) {
    let Some(ox) = world.night.and_then(|n| n.ox.as_ref()) else {
        return;
    };
    let quiet = world.steady || !world.effects.particles;
    let lag = (world.game.pose.time - p.time).clamp(0., DT);
    let material = m.material;
    m.material = Material::Chime;
    if let Some(at) = ox.checked_hoof() {
        let seconds = (ox.check_age() - lag).max(0.);
        if seconds < 0.42 {
            brush(m, ox, at, seconds, quiet);
        }
    }
    // A pair of notches points into the *usable* plant. Read the real
    // input pose here, as the close prompt does. No predictive hit flash.
    if ox.check_open(world.game)
        && let Some(at) = ox.check_point()
    {
        notches(m, p, view, at, world.waymark(p.time));
    }
    m.material = material;
}

// The notches time the Meet step press, so they are guidance.
fn notches(m: &mut Mesh, p: Pose, view: View, at: Vec3, mark: Waymark) {
    if !mark.shown() {
        return;
    }
    let axis = (p.feet - at).with_y(0.).normalize_or(Vec3::X);
    let across = axis.cross(Vec3::Y);
    let right = (view.aim - view.eye).cross(Vec3::Y).normalize_or(Vec3::X);
    for hand in [-1., 1.] {
        let to = at + Vec3::Y * 0.06 + axis * 0.63 + across * (hand * 0.14);
        let back = to + axis * 0.36 + across * (hand * 0.17);
        m.tri(to, back, back - axis * 0.21, JADE, 1.87);
        let dot = to + Vec3::Y * 0.18;
        m.quad(
            dot + Vec3::Y * 0.105,
            dot + right * 0.035,
            dot - Vec3::Y * 0.105,
            dot - right * 0.035,
            SILK,
            1.55,
        );
    }
}

fn brush(m: &mut Mesh, ox: &Ceremony, at: Vec3, age: f32, quiet: bool) {
    let u = age / 0.42;
    let side = ox.check_side();
    let wash = (1. - u).powi(2);
    let radius = if quiet {
        0.78
    } else {
        0.48 + 1.25 * (1. - wash)
    };
    let dir = |a: f32| vec3(side * a.cos(), 0., a.sin());
    let up = Vec3::Y * 0.062;
    for i in 0..22 {
        let point = |t: f32| {
            let a = (t - 0.5) * 3.4 - if quiet { 0. } else { 0.94 * u };
            let delta = dir(a);
            let w = (std::f32::consts::PI * t).sin().max(0.05) * 0.16 * (1. - u);
            let outer = at + delta * radius + up;
            [outer, outer - delta * w + Vec3::Y * w * 0.3]
        };
        let [a, b] = point(i as f32 / 22.);
        let [c, d] = point((i + 1) as f32 / 22.);
        m.quad(
            a,
            c,
            d,
            b,
            if i < 6 { SILK } else { JADE },
            1. + wash * 1.45,
        );
    }
    if quiet {
        return;
    }
    // Staggered teardrops rise from the contact, then fall under gravity.
    for i in 0..14 {
        let f = (i as f32 * 0.618_034).fract();
        let t = age - 0.044 * f;
        if t <= 0. {
            continue;
        }
        let speed = 1.6 + 2.8 * f;
        let ray = dir(i as f32 * 2.40);
        let v = ray * speed + Vec3::Y * (2. + 3.6 * (1. - f));
        let here = at + up + Vec3::Y * 0.18 + ray * 0.22 + v * t - Vec3::Y * (9.2 * t * t);
        if here.y < at.y + 0.07 {
            continue;
        }
        let tangent = (v - Vec3::Y * (18.4 * t)).normalize_or(ray) * (1. - u);
        let across = ray.cross(Vec3::Y) * (0.044 * (1. - u));
        m.quad(
            here + tangent * 0.10,
            here - across,
            here - tangent * 0.34,
            here + across,
            if i % 3 == 0 { SILK } else { JADE },
            1.25 + wash,
        );
    }
}
