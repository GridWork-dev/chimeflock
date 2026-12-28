//! The two bell exchanges share a broken gold echo at the scored contact.
//! Practice also shows the invitation, the stopped step and the live crest.
use super::{camera::View, dancer, guidance::Waymark, ink::Material, mesh::Mesh, scene::World};
use cf_gameplay::flight::{
    DT, HALF_DEPTH, HALF_WIDTH, Impulse, OX, Pose, RADIUS,
    drill::{Answer, CREST, Drill, Feedback, Phase, RESCUE, ReturnCue, WINDUP},
    journey::Journey,
};
use glam::{Vec3, vec3};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Debug, Default)]
pub(super) struct Resonance {
    pub(super) return_cue: ReturnCue,
    time: f32,
    ring: Option<f32>,
    sleeve: Option<Vec3>,
}

impl Resonance {
    pub(super) fn ring_time(&self) -> Option<f32> {
        self.ring
    }
    pub(super) fn step(&mut self, p: Pose, drill: &Drill, feedback: Feedback) {
        if feedback.ready {
            *self = Self::default();
        }
        self.time = p.time;
        if feedback.ring {
            self.ring = Some(p.time);
            self.sleeve = feedback.rescue.then(|| {
                let side = p.forward().cross(Vec3::Y);
                let sign = side.dot(drill.target(p.time) - p.center()).signum();
                p.center() + side * sign * 0.24 - Vec3::Y * 0.07
            });
        }
    }

    /// `steady` stills the Ox's telegraphs. `mark` carries the level for
    /// the stop echo, the cuffs and the jade recall opening.
    pub(super) fn draw(
        &self,
        m: &mut Mesh,
        p: Pose,
        drill: &Drill,
        view: View,
        steady: bool,
        mark: Waymark,
    ) {
        let old = m.material;
        let sight = (view.aim - view.eye).normalize_or(Vec3::NEG_Z);
        let x = sight.cross(Vec3::Y).normalize_or(Vec3::X);
        let y = x.cross(sight);
        // Only fade marks between the lens and the Saint when the Saint is
        // actually in frame. A close orbit of the bell must keep its petals.
        let actor = (p.center() - view.eye).normalize_or_zero();
        m.material = if actor.dot(sight) > (view.fov * 0.5).cos() {
            Material::Chime
        } else {
            Material::Silk
        };
        let lag = (self.time - p.time).clamp(0., DT);
        let elapsed = (drill.time - lag).max(0.);
        match drill.phase {
            Phase::Windup if elapsed > WINDUP - 1. => {
                warning(m, elapsed - (WINDUP - 1.));
            }
            Phase::Pulse => {
                // Linear travel, sampled at the same instant as the feet.
                let fraction = if drill.time > 0. {
                    elapsed / drill.time
                } else {
                    1.
                };
                wave(m, drill.radius * fraction, steady);
            }
            Phase::Recover if drill.answer == Answer::Interrupt => {
                stopped(m, elapsed, mark);
                // The camera can already be past the Ox when the third
                // group arrives. Carry the same cool edge back to the coat.
                cuffs(m, p.center(), view, elapsed, mark);
            }
            _ => {}
        }

        let bell = drill.target(p.time);
        if (bell - view.eye).dot(sight) > 0.68
            && ((drill.phase == Phase::Windup && drill.answer == Answer::None)
                || drill.answer == Answer::Loose)
        {
            let loose = (drill.answer == Answer::Loose).then_some(RESCUE - drill.loose);
            invitation(
                m,
                bell,
                [x, y],
                p.time,
                loose,
                self.return_cue,
                steady,
                mark,
            );
        }
        if let Some(born) = self.ring
            && (0.0..0.46).contains(&(p.time - born))
        {
            let age = p.time - born;
            let at = drill.target(born);
            if (at - view.eye).dot(sight) > 0.68 {
                m.material = Material::Silk;
                m.guardian(|m| {
                    if let Some(from) = self.sleeve {
                        swipe(m, from, at, sight, age);
                    }
                    answer(m, at, [x, y], age, self.sleeve.is_some(), steady);
                });
            }
        }
        m.material = old;
    }
}

const INK: u32 = 0x21172c;
const GOLD: u32 = 0xffb337;
const PEARL: u32 = 0xffefb7;
const SILK: u32 = 0xeb3022;
const MINT: u32 = 0x86ffe7;

// A brush cut in four strips. A broad dark edge holds the silhouette on
// lanterns while the fine highlight catches the same curve in shadow.
fn brush(m: &mut Mesh, cuts: usize, fill: u32, glint: u32, stroke: impl Fn(f32) -> (Vec3, Vec3)) {
    let (mut a, mut u) = stroke(0.);
    for i in 1..=cuts {
        let (b, v) = stroke(i as f32 / cuts as f32);
        for (l, r, color, glow) in [
            (-1., -0.61, INK, 0.15),
            (-0.61, 0.32, fill, 1.22),
            (0.32, 0.71, glint, 1.72),
            (0.71, 1., INK, 0.15),
        ] {
            m.quad(a + u * l, a + u * r, b + v * r, b + v * l, color, glow);
        }
        (a, u) = (b, v);
    }
}

fn petal(m: &mut Mesh, root: Vec3, end: Vec3, wing: Vec3, color: u32) {
    let crease = root.lerp(end, 0.37);
    m.tri(root, crease - wing, end, color, 1.18);
    m.tri(root, end, crease + wing, PEARL, 1.41);
}

// The red knot of a loose bell is the bell's own state. The narrow gold
// wind-up and the jade opening time the return, so they are guidance:
// with guidance off the leaves stay gold and closed.
fn leaves(loose: bool, cue: ReturnCue, mark: Waymark) -> (u32, f32, f32) {
    match (loose, cue) {
        (true, _) => (SILK, 1., 1.),
        _ if !mark.shown() => (GOLD, 1., 1.),
        (_, ReturnCue::Prepare(_)) => (GOLD, 0.83, 0.66),
        (_, ReturnCue::Recall) => (MINT, 1.19, 1.15),
        _ => (GOLD, 1., 1.),
    }
}

// Two open pairs of leaves leave the moving bronze visible. A loose bell
// shakes the brackets out of line and drops its red knot into reach.
#[allow(clippy::too_many_arguments)]
fn invitation(
    m: &mut Mesh,
    bell: Vec3,
    [x, y]: [Vec3; 2],
    t: f32,
    loose: Option<f32>,
    cue: ReturnCue,
    steady: bool,
    mark: Waymark,
) {
    let (fill, span, lift) = leaves(loose.is_some(), cue, mark);
    let swing = loose.map_or(0., |age| {
        if steady {
            0.12
        } else {
            0.18 + 0.19 * (age * 18.).sin()
        }
    });
    let (s, c) = swing.sin_cos();
    let (x, y) = (x * c + y * s, y * c - x * s);
    // Narrow gold leaves are a wind-up, never an early call. On the
    // active frame they open out and show jade even with particles off.
    for lr in [-1., 1.] {
        let outward = x * lr * span;
        for ud in [-1., 1.] {
            let up = y * ud * lift;
            brush(m, 9, fill, PEARL, |u| {
                let center = bell
                    + outward * (0.93 + 0.095 * (u * PI).sin() - 0.36 * u * u)
                    + up * (0.055 + 0.78 * u);
                let w = 0.017 + 0.123 * (u * PI).sin() * (1.35 - u);
                (center, (outward * (1. - u * 0.71) + up * u) * w)
            });
        }
        petal(
            m,
            bell + outward * 1.15,
            bell + outward * 0.76,
            y * 0.095,
            fill,
        );
    }
    let tip = if loose.is_some() { -y } else { y };
    let knot = bell + tip * 0.92 + x.cross(y) * 0.014;
    petal(m, knot + tip * 0.32, knot - tip * 0.08, x * 0.122, fill);
    // The silk runs out of the knot in a single tapered stroke. On a
    // graze it unspools below the bell instead of stretching across the top.
    brush(m, 14, SILK, GOLD, |u| {
        let flutter = if steady {
            0.
        } else {
            0.086 * (u * 7. - t * 4.).sin() * u
        };
        let reach = if steady { 0.85 } else { 1.42 };
        let over = if loose.is_some() {
            u * 0.41
        } else {
            -u * u * 0.64
        };
        let along = if loose.is_some() { -x } else { x };
        let at = knot + along * (reach * u) + tip * (0.15 * (u * TAU).sin() + flutter + over);
        (at, tip * (0.108 * (1. - u) * (1. + 0.57 * (u * PI).sin())))
    });
}

fn swipe(m: &mut Mesh, from: Vec3, bell: Vec3, sight: Vec3, age: f32) {
    let f = age / 0.24;
    if f >= 1. {
        return;
    }
    // The leading edge is already at the bell on the strike tick. The
    // trailing ink then tears free of the cuff and runs to that edge.
    let lift = (bell - from).cross(sight).normalize_or(Vec3::Y);
    let start = ((f - 0.26) / 0.74).max(0.);
    brush(m, 16, SILK, PEARL, |t| {
        let u = start + (1. - start) * t;
        let arc = (u * PI).sin();
        let at = from.lerp(bell, u) + lift * (arc * (0.18 + f * 0.34));
        let width = (0.048 + arc * 0.17) * (1. - f);
        (at, lift * width)
    });
}

// A clean answer opens two gilt crescents. A short stroke leaves a single
// curling sweep of lacquer. The gap between them keeps the new line visible.
pub(super) fn answer(
    m: &mut Mesh,
    at: Vec3,
    [x, y]: [Vec3; 2],
    seconds: f32,
    rescue: bool,
    quiet: bool,
) {
    let age = seconds / 0.46;
    if !(0.0..1.0).contains(&age) {
        return;
    }
    let open = 1. - (1. - age).powi(3);
    let fade = (1. - age).powi(2);
    let fill = if rescue { SILK } else { GOLD };
    let radius = 0.72 + open * if quiet { 0.48 } else { 1.13 };
    let angle = |a: f32| x * a.cos() + y * a.sin();
    let turn = if quiet { 0. } else { open * 0.41 };
    for arm in 0..if rescue { 1 } else { 2 } {
        let start = arm as f32 * PI + turn;
        brush(m, if rescue { 17 } else { 11 }, fill, PEARL, |u| {
            let span = if rescue { 3.98 } else { 2.28 };
            let dir = angle(start + u * span);
            let edge = dir * (0.12 * fade * (PI * u).sin());
            let r = radius - (1. - u) * if rescue { 0.35 } else { 0.13 };
            (at + dir * r, edge)
        });
    }
    if quiet {
        return;
    }
    // The small outer folds separate from the lip first. Keep them paired
    // across the centre, even when the camera orbits during a ring.
    for i in 0..12 {
        let a = TAU * (i as f32 + 0.32) / 12.;
        let dir = angle(a);
        let across = angle(a + PI * 0.5);
        let reach = [0.52, 0.13, 0.31][i % 3];
        let root = at + dir * (radius + reach * open);
        let end = root + (dir * (reach + 0.25) + across * 0.11) * (1. - age);
        petal(m, root, end, across * (0.083 * (1. - age)), fill);
    }
}

fn radial(theta: f32) -> Vec3 {
    let (s, c) = theta.sin_cos();
    vec3(c, 0., s)
}

// The cancelled step comes apart in short, cool upright strokes. It
// never produces the continuous red floor edge of a travelling wave. It
// echoes an earned stop, so it is guidance, like the cuffs.
fn stopped(m: &mut Mesh, age: f32, mark: Waymark) {
    let t = age / 0.63;
    if t >= 1. || !mark.shown() {
        return;
    }
    let n = if mark.still() { 8 } else { 20 };
    for i in 0..n {
        let out = radial(TAU * i as f32 / n as f32);
        let side = out.cross(Vec3::Y);
        let a = OX + out * (3.29 - t * 0.84) + Vec3::Y * (0.06 + t * t * 0.51);
        let height = if i % 2 == 0 { 1.06 } else { 0.62 };
        let b = a + (Vec3::Y * height - out * 0.57) * (1. - t);
        petal(m, a, b, side * (0.11 * (1. - t)), MINT);
    }
}

/// Capture the last returning group on the step that closes the crack.
/// The middle lamp has no side of its own, so follow the struck shoulder.
pub(super) fn mend_from(night: &Journey) -> Option<(usize, f32)> {
    let ox = night.ox.as_ref()?;
    let (slot, _) = ox
        .arrivals
        .iter()
        .enumerate()
        .filter_map(|(i, tick)| tick.map(|at| (i, at)))
        .max_by_key(|&(_, at)| at)?;
    let side = match slot {
        0 => -1.,
        1 => ox.last?.side,
        _ => 1.,
    };
    Some((slot, side))
}

/// Two chips drawn back to the crown, with a fine gold joint. Leave the
/// ivory mask and current target clear even when the camera is close.
pub(super) fn mend(
    m: &mut Mesh,
    mask: Vec3,
    view: View,
    world: World<'_>,
    costume: &dancer::Pose,
    stroke: Option<(Impulse, f32)>,
) {
    let Some(night) = world.night else { return };
    let Some((_, when)) = night.repair() else {
        return;
    };
    let lag = (world.game.pose.time - costume.time).clamp(0., DT);
    let age = (when - lag).max(0.);
    let gaze = (view.aim - view.eye).normalize_or(Vec3::NEG_Z);
    let t = age / 0.72;
    if !(0.0..1.).contains(&t) || (mask - view.eye).dot(gaze) <= 1.35 {
        return;
    }
    let Some((slot, side)) = world.wake.imprints.mend_from else {
        return;
    };
    let seam = dancer::mend_seam(costume, world.wind, stroke, slot, side);
    let quiet = world.steady || !world.effects.particles;
    let across = gaze.cross(Vec3::Y).normalize_or(Vec3::X);
    let up = across.cross(gaze);
    let before = std::mem::replace(&mut m.material, Material::Silk);
    // Lay a fine seam around the temple, leaving the face clear. With
    // reduced motion the thread and the two chips are already joined.
    let reach = if quiet {
        1.
    } else {
        (age / 0.14).clamp(0.12, 1.)
    };
    let fade = ((1. - t) * 3.5).min(1.);
    brush(m, 9, GOLD, PEARL, |u| {
        let (at, width) = seam(u * reach);
        (at, width * fade)
    });
    let gather = if quiet {
        0.
    } else {
        (1. - t * 1.88).max(0.).powi(2)
    };
    let size = if quiet {
        fade
    } else {
        (t * 11.).min(1.) * fade
    };
    let lift = if quiet { 0. } else { 0.12 * t };
    let at = mask + up * (0.47 + lift) - gaze * 0.03;
    for sign in [-1., 1.] {
        let out = across * sign;
        let pivot = at + out * (gather * 0.78) - up * gather * 0.33;
        let tip = pivot + up * 0.13 * size;
        let foot = pivot - up * 0.13 * size;
        let edge = pivot + out * 0.11 * size;
        let joint = pivot + out * 0.022 * size;
        m.tri(edge, joint, tip, PEARL, 1.);
        m.tri(edge, foot, joint, 0xe7ffff, 1.);
        m.tri(foot, tip, joint, GOLD, 2.4);
        if gather > 0.005 {
            petal(
                m,
                edge,
                edge + out * (0.45 * gather) + up * 0.1 * gather,
                up * (0.04 * gather.sqrt() * size),
                GOLD,
            );
        }
    }
    m.material = before;
}

/// The stop echo at the sleeves. Guidance: hidden at Off.
pub(super) fn cuffs(m: &mut Mesh, at: Vec3, view: View, age: f32, mark: Waymark) {
    let t = age / 0.49;
    let sight = (view.aim - view.eye).normalize_or(Vec3::NEG_Z);
    if t >= 1. || (at - view.eye).dot(sight) <= 1.2 || !mark.shown() {
        return;
    }
    let steady = mark.still();
    let x = sight.cross(Vec3::Y).normalize_or(Vec3::X);
    let y = x.cross(sight);
    let before = std::mem::replace(&mut m.material, Material::Silk);
    let rise = t * (2. - t);
    for side in [-x, x] {
        let root = at + side * (0.41 + rise * 0.23) + y * (0.58 * rise - 0.37);
        let spread = (1. - t) * (if steady { 0.54 } else { 0.91 });
        brush(m, 7, MINT, PEARL, |u| {
            let center = root + side * (u * spread) + y * (u * u * 0.55 * spread);
            let width = (y - side * u) * (0.11 * (u * PI).sin() * spread);
            (center, width)
        });
        if !steady {
            let start = root + side * 0.11 - y * 0.09;
            petal(
                m,
                start,
                start + side * spread * 0.63,
                y * 0.045 * spread,
                MINT,
            );
        }
    }
    m.material = before;
}

// Twelve broken, inward-pointing marks gather at the hooves during the
// last second. Keep them flat to distinguish the tell from the live crest.
fn warning(m: &mut Mesh, t: f32) {
    let radius = 6.2 - 3.27 * t * t;
    let weight = (t * 6.).min(1.);
    for i in 0..12 {
        let out = radial(TAU * i as f32 / 12.);
        let side = out.cross(Vec3::Y);
        let center = OX + out * radius + Vec3::Y * 0.034;
        brush(m, 6, SILK, GOLD, |u| {
            let v = 2. * u - 1.;
            let at = center + side * (v * 1.12) + out * (v.abs() * 0.29);
            (at, out * (0.16 * weight * (1. - v * v)))
        });
    }
}

fn wave(m: &mut Mesh, radius: f32, steady: bool) {
    if radius <= 0. {
        return;
    }
    // Fold the printed band over the collision radius. Both slopes stay
    // inside the player's radial tolerance, even at the first small step.
    const N: usize = 144;
    let width = RADIUS.min(radius * 0.98);
    let rim = |i: usize| {
        let dir = radial(TAU * (i % N) as f32 / N as f32);
        let top = OX + dir * radius;
        let foot = if i.is_multiple_of(2) { 0.028 } else { 0.135 };
        [
            (top + dir * width).with_y(foot),
            (top + dir * width * 0.29).with_y(CREST - 0.081),
            top.with_y(CREST),
            (top - dir * width * 0.32).with_y(CREST - 0.087),
            (top - dir * width).with_y(foot),
        ]
    };
    let inside = |p: Vec3| p.x.abs() <= HALF_WIDTH && p.z.abs() <= HALF_DEPTH;
    let mut a = rim(0);
    for i in 1..=N {
        let b = rim(i);
        if inside(a[0]) && inside(b[0]) {
            let letter = b"Vv^/"[i % 4];
            m.letter([a[1], b[1], b[0], a[0]], SILK, 0.85, letter, [0, 255]);
            m.quad(a[1], b[1], b[2], a[2], PEARL, 1.51);
            m.quad(a[2], b[2], b[3], a[3], GOLD, 1.36);
            m.letter([a[3], b[3], b[4], a[4]], 0xc62821, 0.91, letter, [0, 255]);
            if !steady && i.is_multiple_of(3) {
                m.quad(
                    a[0].with_y(0.016),
                    b[0].with_y(0.016),
                    b[4].with_y(0.016),
                    a[4].with_y(0.016),
                    INK,
                    0.22,
                );
            }
        }
        a = b;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn practice_echoes_and_the_recall_opening_leave_with_guidance_off() {
        use crate::flight::guidance::Level;
        let at = |level| Waymark::new(level, false, 0.);
        // Off keeps the gold leaves closed. The loose knot is the bell's own.
        assert_eq!(
            leaves(false, ReturnCue::Recall, at(Level::Light)),
            (MINT, 1.19, 1.15)
        );
        assert_eq!(
            leaves(false, ReturnCue::Recall, at(Level::Off)),
            (GOLD, 1., 1.)
        );
        assert_eq!(leaves(true, ReturnCue::Recall, at(Level::Off)).0, SILK);
        let view = View {
            eye: OX + vec3(0., 2., 9.),
            aim: OX,
            fov: 1.,
            aspect: 1.6,
        };
        for level in Level::ALL {
            let mut m = Mesh::default();
            stopped(&mut m, 0.2, at(level));
            assert_eq!(m.vertices.is_empty(), level == Level::Off, "stop {level:?}");
            cuffs(&mut m, OX + Vec3::Y, view, 0.2, at(level));
            assert_eq!(
                m.vertices.is_empty(),
                level == Level::Off,
                "cuffs {level:?}"
            );
        }
    }

    fn draw(r: &Resonance, drill: &Drill, p: Pose, eye: Vec3, steady: bool) -> Mesh {
        let mut m = Mesh::default();
        let view = View {
            eye,
            aim: drill.target(p.time),
            fov: 1.,
            aspect: 1.6,
        };
        r.draw(
            &mut m,
            p,
            drill,
            view,
            steady,
            Waymark::default().stilled(steady),
        );
        assert!(m.material == Material::Timber && !m.player);
        assert!(
            m.vertices.len() < 6000,
            "{} triangles",
            m.vertices.len() / 3
        );
        assert!(
            m.vertices
                .iter()
                .all(|v| Vec3::from(v.position).is_finite())
        );
        m
    }

    fn costume(game: &cf_gameplay::flight::Flight) -> dancer::Pose {
        let p = game.pose;
        dancer::Pose {
            stance: Default::default(),
            response: Default::default(),
            feet: p.feet,
            yaw: p.yaw,
            pitch: p.pitch,
            bank: p.bank,
            stride: p.stride,
            speed: p.gait_speed,
            airborne: p.airborne,
            landing: p.landing,
            time: p.time,
            scatter: p.scatter,
            home: game.home(),
            bow: 0.,
            groups: game.groups,
            bats: game.bats(),
            settled: p.home,
            swapped: 0.,
        }
    }

    #[test]
    fn a_relaunch_and_an_orbit_cannot_move_the_mend_to_another_temple() -> Result<(), &'static str>
    {
        use crate::flight::session::Session;
        use cf_gameplay::flight::{Input, journey::rehearsal::outing::OutingReel};
        let reel = OutingReel::Mend;
        let (mut night, mut game) = reel.start();
        let mut session = Session::default();
        for t in 0..reel.ticks() {
            let (input, strike) = reel.input(t, &night, &game);
            let step = night.step(&mut game, input, strike);
            session.wake.imprints.observe(&night, step, game.pose);
            if night.repair().is_some() {
                break;
            }
        }
        let (slot, _) = session.wake.imprints.mend_from.ok_or("Missing mend")?;
        let mut split = false;
        let mut recalled = false;
        for t in 0..63 {
            let input = Input {
                launch: t == 0,
                held: t < 35,
                movement: glam::Vec2::Y,
                ..Default::default()
            };
            let step = night.step(&mut game, input, false);
            split |= step.flight.split;
            recalled |= step.flight.recall;
            session.wake.imprints.observe(&night, step, game.pose);
        }
        assert!(split && recalled);
        assert!(night.repair().is_some_and(|(_, age)| age < 0.72));
        let costume = costume(&game);
        let lamp = dancer::collar_lamp(&costume, 0., game.pulse(), slot);
        let mask = dancer::draw_prepared(&mut Mesh::default(), &costume, 0., game.pulse());
        // Move the eye just across the projected centre of the lamp.
        let radial = (lamp - mask).with_y(0.).normalize_or(Vec3::X);
        let draw = |n: &Journey, offset: f32, bearing: Vec3| {
            let view = View {
                eye: mask + bearing * 5. + radial.cross(Vec3::Y) * offset,
                aim: mask,
                fov: 1.,
                aspect: 1.6,
            };
            let world = World {
                night: Some(n),
                game: &game,
                ..session.world()
            };
            let mut m = Mesh::default();
            mend(&mut m, mask, view, world, &costume, game.pulse());
            assert!(
                m.vertices
                    .iter()
                    .any(|v| Vec3::from(v.position).distance(lamp) < 0.015)
            );
            m.vertices
                .into_iter()
                .map(|v| Vec3::from(v.position))
                .collect::<Vec<_>>()
        };
        let a = draw(&night, -0.01, radial);
        let b = draw(&night, 0.01, radial);
        // Only the two crown chips face the viewer. The stitch itself
        // must stay on the same piece of porcelain throughout an orbit.
        for bearing in [-radial, radial.cross(Vec3::Y), Vec3::Y.cross(radial)] {
            let other = draw(&night, 0., bearing);
            let seam = 9 * 4 * 6;
            assert!(a.len() > seam);
            assert!(a[..seam] == other[..seam], "the stitch followed the eye");
        }
        assert!(a.iter().zip(&b).all(|(a, b)| a.distance(*b) < 0.01));
        // Even if a subsequent call clears the scorecard, it has no
        // authority over the light already travelling from the collar.
        night
            .ox
            .as_mut()
            .ok_or("Missing guardian")?
            .arrivals
            .fill(None);
        assert_eq!(draw(&night, 0.01, radial), b);
        Ok(())
    }

    #[test]
    fn only_the_earned_mend_stitches_the_last_arrival_to_the_mask() -> Result<(), &'static str> {
        use crate::flight::session::Session;
        use cf_gameplay::flight::journey::rehearsal::outing::OutingReel;
        let reel = OutingReel::Mend;
        let (mut n, mut game) = reel.start();
        let mut session = Session::default();
        let mut checks = Vec::new();
        let mut stops = 0;
        for t in 0..reel.ticks() {
            let (input, strike) = reel.input(t, &n, &game);
            let step = n.step(&mut game, input, strike);
            session.wake.imprints.observe(&n, step, game.pose);
            stops += usize::from(step.bell.interrupt);
            let Some(ox) = &n.ox else { continue };
            let age = ox.interrupt_age();
            if (age - 0.15).abs() > DT * 0.5 && (age - 0.80).abs() > DT * 0.5 {
                continue;
            }
            let costume = costume(&game);
            let mask = dancer::draw_prepared(&mut Mesh::default(), &costume, 0., None);
            let view = View {
                eye: mask + Vec3::Z * 5.,
                aim: mask,
                fov: 1.,
                aspect: 1.6,
            };
            let repaired = stops == 1 && age < 0.72;
            checks.push(repaired);
            for (steady, particles) in [(true, true), (false, false), (false, true)] {
                let mut m = Mesh::default();
                let mut world = World {
                    night: Some(&n),
                    game: &game,
                    steady,
                    ..session.world()
                };
                world.effects.particles = particles;
                mend(&mut m, mask, view, world, &costume, None);
                assert_eq!(!m.vertices.is_empty(), repaired);
                assert!(m.material == Material::Timber);
                if repaired {
                    let slot = ox
                        .arrivals
                        .iter()
                        .position(|a| *a == Some(ox.ticks - 18))
                        .ok_or("Missing last arrival")?;
                    let lamp = dancer::collar_lamp(&costume, 0., None, slot);
                    assert!(
                        m.vertices
                            .iter()
                            .any(|v| Vec3::from(v.position).distance(lamp) < 0.015)
                    );
                    assert!(
                        m.vertices
                            .iter()
                            .any(|v| (Vec3::from(v.position) - mask).length() < 0.17)
                    );
                }
            }
        }
        assert_eq!(checks, [true, false, false, false]);
        Ok(())
    }

    #[test]
    fn the_practice_invitation_folds_then_opens_in_silhouette() {
        let drill = Drill::default();
        let p = Pose::default();
        let bell = drill.target(p.time);
        for steady in [false, true] {
            let width = |return_cue| {
                let marks = Resonance {
                    return_cue,
                    ..Resonance::default()
                };
                let m = draw(&marks, &drill, p, bell + Vec3::Z * 8., steady);
                m.vertices
                    .iter()
                    .map(|v| Vec3::from(v.position) - bell)
                    .filter(|v| v.y.abs() < 0.15)
                    .map(|v| v.x.abs())
                    .fold(0., f32::max)
            };
            let aim = width(ReturnCue::LineUp);
            assert!(width(ReturnCue::Prepare(10)) < aim - 0.10);
            assert!(width(ReturnCue::Recall) > aim + 0.10);
        }
    }

    #[test]
    fn petals_face_the_orbit_and_the_warning_stays_on_the_floor() {
        let mut d = Drill::default();
        let p = Pose::default();
        let r = Resonance::default();
        for side in [-1., 1.] {
            d.side = side;
            let bell = d.target(p.time);
            for axis in [Vec3::Y, Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z] {
                let m = draw(&r, &d, p, bell + axis * 9., false);
                assert!(!m.vertices.is_empty());
                assert!(
                    m.vertices
                        .iter()
                        .all(|v| Vec3::from(v.position).distance(bell) < 2.)
                );
            }
        }
        d.time = WINDUP - 0.4;
        let warning = draw(&r, &d, p, p.center(), true);
        assert!(warning.vertices.iter().any(|v| v.position[1] < 0.1));
    }

    #[test]
    fn the_crest_matches_the_hit_at_any_radius() {
        let mut d = Drill::default();
        d.phase = Phase::Pulse;
        let p = Pose::default();
        for radius in [0., 0.12, 4.5, 15., 18.85] {
            d.radius = radius;
            let m = draw(&Resonance::default(), &d, p, p.center(), false);
            let mut top = 0_f32;
            for v in &m.vertices {
                let pos = Vec3::from(v.position);
                let delta = (pos - OX).with_y(0.).length() - radius;
                assert!(delta.abs() <= RADIUS + 0.001);
                if pos.y == CREST {
                    assert!(delta.abs() < 0.001);
                }
                top = top.max(pos.y);
            }
            assert_eq!(top, if radius > 0. { CREST } else { 0. });
        }
    }

    #[test]
    fn interpolation_keeps_the_crest_on_the_same_tick_as_the_feet() {
        use cf_gameplay::flight::{HZ, Input, drill::practice_flight};
        let mut game = practice_flight();
        let mut drill = Drill::default();
        let mut marks = Resonance::default();
        for _ in 0..(WINDUP * HZ) as u16 {
            let before = game.pose;
            let e = game.step(Input::default());
            let f = drill.step(before, game.pose, e, false);
            marks.step(game.pose, &drill, f);
        }
        assert_eq!(drill.phase, Phase::Pulse);
        let before = game.pose;
        let e = game.step(Input::default());
        let f = drill.step(before, game.pose, e, false);
        marks.step(game.pose, &drill, f);
        let p = game.interpolated(0.5);
        let m = draw(&marks, &drill, p, p.center(), false);
        let mut tips = 0;
        for v in &m.vertices {
            let point = Vec3::from(v.position);
            if point.y == CREST {
                let r = (point - OX).with_y(0.).length();
                assert!((r - drill.radius * 0.5).abs() < 0.001);
                tips += 1;
            }
        }
        assert!(tips > 0);
    }

    #[test]
    fn an_answer_radiates_from_contact_even_while_the_bell_swings() {
        let mut d = Drill::default();
        d.answer = Answer::Ring;
        let mut p = Pose {
            time: 0.98,
            ..Pose::default()
        };
        let source = d.target(p.time);
        let mut r = Resonance::default();
        r.step(
            p,
            &d,
            Feedback {
                ring: true,
                ..Feedback::default()
            },
        );
        p.time += 0.24;
        let eye = d.target(p.time) + Vec3::Z * 8.;
        let m = draw(&r, &d, p, eye, false);
        let mut left = f32::INFINITY;
        let mut right = f32::NEG_INFINITY;
        for v in &m.vertices {
            left = left.min(v.position[0]);
            right = right.max(v.position[0]);
        }
        assert!((left + right - 2. * source.x).abs() < 0.05);
    }

    #[test]
    fn a_rescue_and_interrupt_are_repeatable_and_expire() {
        let mut d = Drill::default();
        let mut p = Pose {
            feet: OX + vec3(3.8, 0., 1.),
            time: 5.,
            ..Pose::default()
        };
        let eye = p.center() + vec3(0., 2., 6.);
        let mut r = Resonance::default();
        d.phase = Phase::Pulse;
        d.radius = 9.;
        d.answer = Answer::Loose;
        d.loose = RESCUE;
        let loose = draw(&r, &d, p, eye, false);
        d.answer = Answer::Rescue;
        d.loose = 0.;
        r.step(
            p,
            &d,
            Feedback {
                ring: true,
                rescue: true,
                ..Feedback::default()
            },
        );
        p.time += 0.05;
        let m = draw(&r, &d, p, eye, false);
        assert!(loose.vertices.iter().any(|v| v.position[1] > CREST));
        assert!(
            m.vertices
                .iter()
                .any(|v| Vec3::from(v.position).distance(p.center()) < 0.45)
        );
        let same = draw(&r, &d, p, eye, false);
        assert_eq!(
            bytemuck::cast_slice::<_, u8>(&m.vertices),
            bytemuck::cast_slice::<_, u8>(&same.vertices)
        );
        d.phase = Phase::Recover;
        d.answer = Answer::Interrupt;
        d.time = 0.14;
        p.time += 0.45;
        let full = draw(&r, &d, p, eye, false);
        let steady = draw(&r, &d, p, eye, true);
        assert!(full.vertices.len() > steady.vertices.len() && !steady.vertices.is_empty());
        d.time = 1.59;
        p.time += 1.45;
        assert!(draw(&r, &d, p, eye, false).vertices.is_empty());
    }
}
