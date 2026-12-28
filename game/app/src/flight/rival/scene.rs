//! The robe, its bird and the light on the scout's spot. Big, flat shapes in
//! two colours, so the moment to call survives a small screen without sound.
use super::{Act, Pose, Vec3, since};
use crate::flight::{
    camera::View,
    dancer,
    guidance::Waymark,
    ink::{Material, mix},
    mesh::Mesh,
    scene::World,
};
use cf_gameplay::flight::{Court, DT, rival::Rival};
use std::f32::consts::TAU;

const GOLD: u32 = 0xffc255;
pub(super) const JADE: u32 = 0x5dffd8;
const CORAL: u32 = 0xff5a3c;
const PALE: u32 = 0xfff4df;

/// How far the drawn pose is into the present step.
fn fraction(world: World<'_>, p: Pose) -> f32 {
    (1. - (world.game.pose.time - p.time) / DT).clamp(0., 1.)
}

/// Everything solid enough to throw a shadow and a reflection.
pub(in crate::flight) fn bodies(m: &mut Mesh, world: World<'_>, p: Pose) {
    let Some(bout) = world.rival else { return };
    let r = &bout.rival;
    let t = fraction(world, p);
    let robe = r.interpolated(t);
    let kneel = match r.act {
        Act::Open => {
            let age = r.since();
            (age / 0.6).min(1.) * (1. - ((age - 5.4) / 0.6).clamp(0., 1.)) * 0.62
        }
        Act::Caught => (1. - (r.since() - 1.6).clamp(0., 1.)) * (r.since() / 0.8).min(1.) * 0.5,
        _ => r.bow(),
    };
    let costume = dancer::Pose {
        stance: Default::default(),
        response: Default::default(),
        bow: kneel,
        // Nothing lives in this cloak, so no group fills a seam.
        groups: [cf_gameplay::flight::Species::Spider; 3],
        settled: [false; 3],
        bats: [false; 3],
        swapped: 0.,
        feet: robe.feet,
        yaw: robe.yaw,
        bank: robe.bank,
        pitch: robe.pitch,
        stride: robe.stride,
        speed: robe.gait_speed,
        airborne: robe.airborne,
        landing: robe.landing,
        time: p.time,
        // Keep the gown whole in flight. The Saint folds away to a mask.
        scatter: robe.scatter * 0.12,
        home: 0,
    };
    let draw = if r.act == Act::Steps {
        (r.since() / 2.).min(1.)
    } else {
        0.
    };
    let caught = since(p.time, bout.seen.caught.map(|c| c.0), 1.1).map_or(0., |a| 1. - a / 1.1);
    m.material = Material::Feather;
    dancer::draw_robe(m, &costume, draw, r.lights, caught);
    if let Some(b) = r.bird {
        let at = b.previous.lerp(b.at, t);
        let way = if b.homing {
            robe.center() - at
        } else {
            robe.forward()
        };
        let ink = if b.waiting() || b.homing { CORAL } else { PALE };
        bird(m, at, way.normalize_or(Vec3::NEG_Z), p.time, ink);
    }
}

/// Everything that only says something. Drawn after the shadows are cut.
pub(in crate::flight) fn signs(m: &mut Mesh, world: World<'_>, p: Pose, view: View) {
    let Some(bout) = world.rival else { return };
    let r = &bout.rival;
    let court = &world.game.court;
    let robe = r.interpolated(fraction(world, p)).center();
    let mask = p.center();
    let old = m.material;
    m.material = Material::Chime;
    course(m, r, court);
    warning(m, view, r, court);
    lane(m, r, court);
    if let Some(gate) = r.gate {
        // Gold is wait, jade is call now and white is a bird on its way.
        let ink = match (gate.ready, gate.called) {
            (true, _) => JADE,
            (_, true) => PALE,
            _ => GOLD,
        };
        light(m, view, gate.at, court, ink);
        thread(m, view, p.flock[gate.group], mask, ink, gate.ready);
        let mark = world.waymark(p.time);
        let age = bout.seen.ready.map(|t| (p.time - t).max(0.));
        ring(m, view, mask, r.opening(world.game), age, mark);
    }
    if let Some((at, age)) = bout
        .seen
        .caught
        .and_then(|(t, at)| Some((at, since(p.time, Some(t), 0.75)?)))
    {
        burst(m, view, at.lerp(robe, 0.6), age / 0.75, GOLD);
    }
    if let Some((at, age)) = bout
        .seen
        .hit
        .and_then(|(t, at)| Some((at, since(p.time, Some(t), 0.55)?)))
    {
        burst(m, view, at, age / 0.55, CORAL);
    }
    m.material = old;
}

/// A flat ring of `[radius, width]` in the plane of two axes.
fn hoop(m: &mut Mesh, at: Vec3, [u, v]: [Vec3; 2], [r, w]: [f32; 2], color: u32, glow: f32) {
    const STEPS: usize = 32;
    if r <= 0. || w <= 0.002 {
        return;
    }
    let ray = |i: usize| {
        let (s, c) = (i as f32 * TAU / STEPS as f32).sin_cos();
        u * c + v * s
    };
    for i in 0..STEPS {
        let (a, b) = (ray(i), ray(i + 1));
        m.quad(
            at + a * r,
            at + b * r,
            at + b * (r + w),
            at + a * (r + w),
            color,
            glow,
        );
    }
}

fn facing(view: View, at: Vec3) -> [Vec3; 2] {
    let sight = (at - view.eye).normalize_or(Vec3::NEG_Z);
    let right = sight.cross(Vec3::Y).normalize_or(Vec3::X);
    [right, right.cross(sight)]
}

// A lamp post of light where a bird waits.
fn light(m: &mut Mesh, view: View, at: Vec3, court: &Court, ink: u32) {
    let floor = at.with_y(court.floor(at, 0.05, 0.) + 0.04);
    let [right, _] = facing(view, at);
    let half = right * 0.09;
    let top = at + Vec3::Y * 1.5;
    m.quad(
        floor - half,
        floor + half,
        top + half * 0.3,
        top - half * 0.3,
        ink,
        2.,
    );
    hoop(m, floor, [Vec3::X, Vec3::Z], [0.95, 0.2], ink, 1.9);
    hoop(m, at, facing(view, at), [0.52, 0.14], ink, 2.4);
}

// The scout's way home. The robe is caught where it crosses this line.
fn thread(m: &mut Mesh, view: View, from: Vec3, to: Vec3, ink: u32, lit: bool) {
    let gap = to - from;
    let length = gap.length();
    if length < 1.6 {
        return;
    }
    let along = gap / length;
    let wide = (view.eye - from).cross(along).normalize_or(Vec3::Y) * if lit { 0.05 } else { 0.03 };
    let count = (length / 0.9) as usize;
    for i in 0..count {
        let a = from + along * (0.6 + i as f32 * 0.9);
        let b = a + along * if lit { 0.82 } else { 0.42 };
        if (b - from).dot(along) < length - 0.7 {
            m.quad(
                a - wide,
                a + wide,
                b + wide,
                b - wide,
                ink,
                if lit { 2.6 } else { 1.3 },
            );
        }
    }
}

// The one signal to answer, always round the mask and about the same size on
// the screen however far the lens is. It closes as the opening nears, then
// shuts into a thick jade band for as long as a call would catch.
pub(super) fn ring(
    m: &mut Mesh,
    view: View,
    mask: Vec3,
    left: Option<f32>,
    lit: Option<f32>,
    mark: Waymark,
) {
    if !mark.shown() {
        return;
    }
    let plane = facing(view, mask);
    let size = (view.eye.distance(mask) * 0.085).max(0.9);
    if let Some(age) = lit {
        // One quick snap, and then it holds still.
        let snap = if !mark.still() {
            (1. - age / 0.16).max(0.)
        } else {
            0.
        };
        let band = size * (0.24 + 0.3 * snap);
        hoop(m, mask, plane, [size, band], JADE, 3.2 + 2. * snap);
        hoop(m, mask, plane, [size * 0.82, size * 0.05], PALE, 2.6);
    } else if let Some(left) = left {
        hoop(
            m,
            mask,
            plane,
            [size * (1.12 + 1.5 * left), size * 0.085],
            GOLD,
            2.1,
        );
    }
}

// Beside the Saint's line, on the paving, is where it will fly next.
fn lane(m: &mut Mesh, r: &Rival, court: &Court) {
    const DASHES: usize = 9;
    for i in 0..DASHES {
        let at = |u: f32| r.lane((i as f32 + u) / DASHES as f32);
        let (Some(a), Some(b)) = (at(0.1), at(0.75)) else {
            return;
        };
        let way = (b - a).with_y(0.);
        // Skip the turn on the spot before a takeoff.
        if !(0.1..1.8).contains(&way.length()) {
            continue;
        }
        let side = way.normalize().cross(Vec3::Y) * 0.13;
        let [a, b] = [a, b].map(|p| p.with_y(court.floor(p, 0.05, 0.) + 0.035));
        m.quad(a - side, a + side, b + side, b - side, PALE, 1.3);
    }
}

// Chevrons along the robe's own next line, one after another as it leaves.
fn course(m: &mut Mesh, r: &Rival, court: &Court) {
    const MARKS: usize = 11;
    let danger = r.danger();
    let grow = match r.act {
        Act::Ready => 0.25,
        Act::Steps => (r.since() / 2.).min(1.),
        Act::Fly => 1.,
        _ => return,
    };
    let done = if r.act == Act::Fly {
        r.since() / 4.
    } else {
        0.
    };
    for i in 1..=MARKS {
        let t = i as f32 / (MARKS + 1) as f32;
        if t < done || t > grow || danger.is_some_and(|[a, b]| (a..=b).contains(&t)) {
            continue;
        }
        let (Some(at), Some(next)) = (r.line(t), r.line(t + 0.02)) else {
            return;
        };
        let way = (next - at).with_y(0.).normalize_or(Vec3::NEG_Z);
        chevron(m, at, way, court, PALE, 1.6);
    }
}

// Its bird waits on its own light and comes home along the marked line, which
// turns coral from the bird to the robe. Get off this stretch.
fn warning(m: &mut Mesh, view: View, r: &Rival, court: &Court) {
    let (Some([from, to]), Some(bird)) = (r.danger(), r.bird) else {
        return;
    };
    light(m, view, bird.at, court, CORAL);
    const PARTS: usize = 9;
    let point = |i: usize| r.line(from + (to - from) * i as f32 / PARTS as f32);
    for i in 0..PARTS {
        let (Some(a), Some(b)) = (point(i), point(i + 1)) else {
            return;
        };
        let gap = b - a;
        let way = gap.with_y(0.).normalize_or_zero();
        if gap.length() < 0.3 {
            continue;
        }
        let lift = Vec3::Y * 1.1;
        let wide = (view.eye - a).cross(way).normalize_or(Vec3::Y) * 0.05;
        let [near, far] = [a + lift, a + lift + gap * 0.8];
        m.quad(near - wide, near + wide, far + wide, far - wide, CORAL, 2.6);
        chevron(m, b, way, court, CORAL, 2.2);
    }
}

// One arrow painted on the paving.
fn chevron(m: &mut Mesh, at: Vec3, way: Vec3, court: &Court, ink: u32, glow: f32) {
    let side = way.cross(Vec3::Y);
    let tip = at.with_y(court.floor(at, 0.05, 0.) + 0.04);
    for s in [-1., 1.] {
        let wing = tip - way * 0.8 + side * (0.85 * s);
        m.quad(tip, wing, wing - way * 0.4, tip - way * 0.55, ink, glow);
    }
}

fn burst(m: &mut Mesh, view: View, at: Vec3, age: f32, ink: u32) {
    let fade = 1. - age;
    let plane = facing(view, at);
    let spread = 1. - fade * fade * fade;
    hoop(
        m,
        at,
        plane,
        [0.5 + 1.1 * spread, 0.26 * fade],
        ink,
        3.2 * fade,
    );
    let [u, v] = plane;
    for i in 0..12 {
        let (s, c) = (i as f32 * TAU / 12. + 0.2).sin_cos();
        let ray = u * c + v * s;
        let across = u * -s + v * c;
        let near = at + ray * (0.6 + 1.2 * spread);
        m.tri(
            near + across * (0.12 * fade),
            near - across * (0.12 * fade),
            near + ray * (0.7 * fade),
            mix(ink, PALE, 0.4),
            3. * fade,
        );
    }
}

// One large bird, paler than the Saint's and alone.
fn bird(m: &mut Mesh, at: Vec3, way: Vec3, time: f32, ink: u32) {
    const SPAN: f32 = 0.62;
    let side = way.cross(Vec3::Y).normalize_or(Vec3::X);
    let up = side.cross(way);
    let beat = (time * 23.).sin();
    let head = at + way * 0.3;
    let tail = at - way * 0.42;
    for s in [-1., 1.] {
        let root = at + way * 0.12;
        let elbow = at + side * (0.42 * SPAN * s) + up * (0.12 + 0.16 * beat) + way * 0.1;
        let tip = at + side * (SPAN * s) + up * (0.3 * beat) - way * 0.18;
        m.quad(root, elbow, elbow - way * 0.26, tail + way * 0.2, PALE, 1.1);
        m.tri(elbow, tip, elbow - way * 0.26, ink, 2.2);
        m.tri(head, at + side * (0.09 * s), tail, PALE, 0.9);
        m.tri(
            tail,
            tail - way * 0.24 + side * (0.12 * s),
            tail + up * 0.05,
            ink,
            1.8,
        );
    }
}
