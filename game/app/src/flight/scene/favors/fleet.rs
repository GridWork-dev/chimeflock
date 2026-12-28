//! A paper flower held shut by a gold band. The folded sides hinge out
//! first. Then the flame carries the cup and smaller lights up each bank.
use super::*;

const ROSE: u32 = 0xed4161;
const PEACH: u32 = 0xff9654;

fn radial(a: f32) -> Vec3 {
    vec3(a.cos(), 0., a.sin())
}

pub(super) fn draw(m: &mut Mesh, at: Vec3, t: f32, age: f32, quiet: bool) {
    let side = at.z.signum();
    let bob = (t * 2.9).sin() * 0.061;
    let opening = ease(age / 0.53);
    let air = ease((age - 0.26) / 2.42);
    let bank = ease((age - 0.57) / 2.85);
    let current = 0.46 * t;
    let risen = vec3(
        side * (5.65 + 1.7 * current.cos()),
        10.6 + 0.93 * (current * 1.49).sin(),
        side * (2.9 + 3.4 * current.sin()),
    );
    let keel = at.with_y(at.y - 0.55 + bob);
    let p = keel
        .lerp(risen, bank)
        .with_y(keel.y + (risen.y - keel.y) * air);
    let spin = t * 0.23 + opening * 0.8 + air * 1.49;
    m.material = Material::Bronze;
    cup(m, p, spin, opening);
    let ignition = ease((age - 0.075) / 0.31);
    flame(m, p + Vec3::Y * 0.55, t, 0.38 * ignition);
    if !quiet && age < 1.6 {
        petals(m, at, age);
    }
    // No lamp starts under the bridge. Both lines rise into clear air
    // on the outside of the central stones, then curl over the parapet.
    for i in 0..10 {
        // Fire in pairs ahead of the runner. The second bank catches
        // the first bank's light a fraction of a beat later.
        let age = age - 0.055 - 0.118 * (i / 2) as f32 - 0.029 * (i % 2) as f32;
        if age > 0. {
            drift(m, i, side, age, t);
        }
    }
}

fn cup(m: &mut Mesh, keel: Vec3, spin: f32, unfurl: f32) {
    let base = keel + Vec3::Y * 0.13;
    m.tube(keel, base - Vec3::Y * 0.026, 0.145, 0.299, 10, TEAL, 0.53);
    m.tube(base - Vec3::Y * 0.032, base, 0.31, 0.31, 10, GOLD, 1.15);
    // The inner vessel is a pleated decagon, visible through the petals.
    let lip = base + Vec3::Y * 0.42;
    m.band(
        base - Vec3::Y * 0.006,
        lip + Vec3::Y * 0.006,
        0.28,
        0.206,
        10,
        LACQUER,
        0.56 + 0.63 * unfurl,
        b"<>",
    );
    m.tube(lip, lip + Vec3::Y * 0.037, 0.216, 0.213, 10, GOLD, 1.28);
    for inner in [false, true] {
        for i in 0..10 {
            let a = spin + TAU * (i as f32 + if inner { 0.5 } else { 0. }) / 10.;
            let dir = radial(a);
            let tangent = dir.cross(Vec3::Y);
            let (reach, rise, width) = if inner {
                (0.33 + 0.41 * unfurl, 1.04 - 0.25 * unfurl, 0.19)
            } else {
                (0.79 + 0.38 * unfurl, 0.75 - 0.41 * unfurl, 0.27)
            };
            let start = base + dir * 0.17;
            let belly = base + dir * (0.31 + 0.43 * reach) + Vec3::Y * (rise * 0.32);
            let middle = base + dir * (0.31 + 0.45 * reach) + Vec3::Y * (rise * 0.56);
            let tip = base + dir * reach + Vec3::Y * rise;
            // Pinched keel and pointed petal. Each fold has a gold edge
            // and a second line of flecked colour at the painted tip.
            for s in [-1., 1.] {
                let rim = belly + tangent * (s * width);
                let tip_side = rim.lerp(tip, 0.59) + tangent * (0.03 * s);
                let fold = middle - dir * 0.071 + Vec3::Y * 0.047;
                let lamp = 0.68 + 0.37 * unfurl - 0.07 * s;
                m.tri(start, rim, fold, if inner { RED } else { TEAL }, lamp);
                m.tri(fold, rim, tip_side, if inner { PEACH } else { ROSE }, lamp);
                let mark = fold.lerp(tip, 0.49);
                m.tri(
                    fold,
                    mark,
                    tip_side,
                    if inner { IVORY } else { PEACH },
                    lamp,
                );
                m.tri(tip_side, mark, tip, if inner { GOLD } else { IVORY }, 1.24);
                let edge = tangent * (0.027 * s);
                m.quad(rim, tip_side, tip_side + edge, rim + edge, GOLD, 1.08);
                m.tri(tip_side, tip, tip_side + edge, GOLD, 1.15);
            }
        }
    }
    // A red thread attaches the hanging wax seal to the cup.
    let end = keel - Vec3::Y * 0.41 + radial(spin * 3.) * 0.068;
    m.tube(keel, end, 0.018, 0.021, 5, RED, 0.9);
    m.oval(end, vec3(0.095, 0.134, 0.095), 6, 4, GOLD, 1.24);
    for i in 0u8..5 {
        let tip = end + radial(spin + TAU * i as f32 / 5.) * 0.083 - Vec3::Y * 0.38;
        m.tube(
            end,
            tip,
            0.015,
            0.031,
            3,
            if i.is_multiple_of(2) { RED } else { GOLD },
            0.91,
        );
    }
}

fn flame(m: &mut Mesh, at: Vec3, t: f32, size: f32) {
    if size <= 0. {
        return;
    }
    let tip = at + vec3(0.24 * (4. * t).sin(), 1.9 + 0.17 * (5.9 * t).sin(), 0.12) * size;
    let heart = at + Vec3::Y * size * 0.71;
    for i in 0..6 {
        let a = heart + radial(i as f32 * TAU / 6.) * 0.47 * size;
        let b = heart + radial((i + 1) as f32 * TAU / 6.) * 0.47 * size;
        m.tri(at, a, b, PEACH, 2.1);
        m.tri(a, b, tip, IVORY, 2.6);
    }
}

fn drift(m: &mut Mesh, i: usize, side: f32, age: f32, time: f32) {
    let k = i as f32;
    let lane = if i.is_multiple_of(2) { side } else { -side };
    let order = (i / 2) as f32;
    let t = time * (0.52 - k * 0.015) + 2.67 * k;
    let lift = ease(age / (2.45 + 0.071 * k));
    let across = ease((age - 1.72) / 3.4);
    let ring = radial(t);
    let r = 0.37 + lift;
    let from = 8.65 + 2.49 * order;
    let start_x = 3.54 + 0.43 * (order * 2.1).sin();
    let end_x = 4.42 + 1.02 * order;
    let to = -3.25 - 0.19 * order;
    let drift = vec3(
        lane * (start_x + (end_x - start_x) * lift + ring.x * r),
        0.27 + (8.65 + 0.86 * order + 0.56 * (t * 1.7).sin()) * lift,
        side * (from + (to - from) * across + ring.z * r),
    );
    let size = (0.88 + k * 0.019) * ease(age / 0.32) * (1. - 0.3 * lift);
    let down = drift - Vec3::Y * size * 0.21;
    let line = if i.is_multiple_of(3) { ROSE } else { PEACH };
    let light = 1.17 - 0.037 * k;
    m.tube(down, drift, 0.103 * size, 0.24 * size, 5, GOLD, light);
    for j in 0..6 {
        let direction = radial(TAU * j as f32 / 6. + t);
        let span = direction.cross(Vec3::Y) * size * 0.29;
        let waist = drift + (direction * 0.59 + Vec3::Y * 0.13) * size;
        let fold = waist + Vec3::Y * size * 0.165;
        let point = drift + (direction * 0.71 + Vec3::Y * 0.77) * size;
        for sign in [-1., 1.] {
            let lip = waist + span * sign;
            m.tri(drift, lip, fold, line, light);
            m.tri(
                fold,
                lip,
                point,
                if sign > 0. { GOLD } else { IVORY },
                light,
            );
        }
    }
    flame(m, drift, t, size * 0.55);
}

fn petals(m: &mut Mesh, at: Vec3, age: f32) {
    let f = age / 1.6;
    if f <= 0. {
        return;
    }
    for j in 0..19 {
        let a = j as f32 * 2.39 + 1.72 * f;
        let d = radial(a);
        let center = at
            + d * (0.41 + f * (1.91 + a.cos() * 0.51))
            + Vec3::Y * (f * (3.71 + (4. * a).cos()) - 2.3 * f * f);
        let stem = (d + Vec3::Y) * 0.11 * (PI * f).sin();
        let width = d.cross(Vec3::Y) * 0.38 * stem.length();
        m.quad(
            center + stem,
            center + width,
            center - stem,
            center - width,
            if j % 3 == 0 { JADE } else { IVORY },
            1.69,
        );
    }
}
