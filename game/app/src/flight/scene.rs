//! Moving elements are rebuilt from an interpolated pose. They never feed
//! animation timing, cosmetic flock offsets or particles back into gameplay.
mod breath;
mod carp;
/// The wind carp away from its canal, for the last dance.
pub(super) use carp::glide as carp;
mod exchange;
mod favors;
mod flock;
mod lantern;
mod light;
#[cfg(test)]
mod off;
mod response;
mod screen;
mod sleeve;
mod weather;
use super::guidance::Waymark;
use super::ink::Material;
use super::{
    camera::View, dancer, districts, garden, gpu::Effects, guardian, mesh::Mesh,
    practice::Practice, procession, wake::Wake,
};
use cf_gameplay::flight::{
    CHIMES, Flight, HOOP_RADIUS, OX, Pose, SPAWN,
    journey::{Journey, KITE, Place, lotus},
};
use glam::{Quat, Vec3, vec3};
pub(super) use light::Accent;
pub(super) use response::{Imprints, Reply};
use std::f32::consts::TAU;

const INK: u32 = 0x131729;
const BRASS: u32 = 0xc0823d;
const LIGHT: u32 = 0xffcf74;
const RED: u32 = 0xc5231a;

#[derive(Clone, Copy)]
pub(super) struct World<'a> {
    pub study: super::study::Study,
    pub game: &'a Flight,
    pub fitting: Option<cf_gameplay::flight::journey::Outfit>,
    pub title: bool,
    pub night: Option<&'a Journey>,
    pub wake: &'a Wake,
    pub run: Option<&'a cf_gameplay::flight::lantern::Run>,
    pub practice: Option<&'a Practice>,
    #[cfg(feature = "dev-viewer")]
    pub rival: Option<&'a super::rival::Bout>,
    pub effects: Effects,
    pub steady: bool,
    pub wind: f32,
    pub route_help: f32,
    /// Added world cues obey the same level as the interface.
    pub guidance: super::guidance::Level,
    pub stage: Stage,
}

/// What a frame leaves out. Play leaves out nothing; the Dev viewer thins the
/// air around its isolated studies.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Stage {
    pub no_chimes: bool,
    pub no_loose_type: bool,
    pub no_rain: bool,
    pub no_accent: bool,
}

impl World<'_> {
    fn stroke(self, time: f32) -> Option<(cf_gameplay::flight::Impulse, f32)> {
        self.wake.stroke(time).or_else(|| {
            let (push, age) = self.game.pulse()?;
            Some((push, (age - (self.game.pose.time - time).max(0.)).max(0.)))
        })
    }
    /// The robe's trial clears the square of chimes.
    fn duel(self) -> bool {
        #[cfg(feature = "dev-viewer")]
        return self.rival.is_some();
        #[cfg(not(feature = "dev-viewer"))]
        false
    }
    fn fraction(self, time: f32) -> f32 {
        (1. - (self.game.pose.time - time) / cf_gameplay::flight::DT).clamp(0., 1.)
    }
    pub fn place(self) -> Option<Place> {
        if self.fitting.is_some() {
            return Some(Place::Square);
        }
        self.night.map(|n| n.progress.place)
    }
    pub fn ox(self, time: f32) -> Vec3 {
        if self.fitting.is_some() {
            return Vec3::splat(1000.);
        }
        match self.night {
            None => OX,
            Some(n) if n.progress.place == Place::Square => n.ox.as_ref().map_or_else(
                || n.sampled_parade(self.fraction(time)).ox,
                |o| o.sampled(self.fraction(time)).origin(),
            ),
            Some(_) => Vec3::splat(1000.),
        }
    }
}

pub(super) fn animate(m: &mut Mesh, world: World<'_>, p: Pose, view: View) {
    let g = world.game;
    let quiet = !world.effects.particles;
    m.vertices.clear();
    m.marks.clear();
    if let Some(outfit) = world.fitting {
        m.player = true;
        m.material = Material::Feather;
        let costume = dancer::Pose {
            stance: Default::default(),
            response: Default::default(),
            bow: 0.,
            groups: g.groups,
            bats: g.bats(),
            settled: [true; 3],
            swapped: 0.,
            feet: p.feet,
            yaw: p.yaw,
            bank: p.bank,
            pitch: p.pitch,
            stride: p.stride,
            speed: p.gait_speed,
            airborne: p.airborne,
            landing: 0.,
            time: p.time,
            scatter: p.scatter,
            home: 3,
        };
        dancer::draw_outfit(
            m,
            &costume,
            0.16,
            None,
            outfit,
            world.study.tuning.cut(world.steady),
        );
        m.player = false;
        m.finish_casters();
        screen::draw(m, view.eye, view.aim, p.airborne > 0.);
        return;
    }
    m.material = Material::Bronze;
    if let Some(n) = world.night {
        let quiet = quiet || world.steady;
        let motion = districts::Motion::for_scene(world.steady, world.effects.particles);
        let mark = world.waymark(p.time);
        let route = if world.run.is_some() {
            districts::Route::Timed(mark)
        } else {
            districts::Route::Journey(mark)
        };
        districts::moving(m, n, g, p, motion, world.wake, route);
        if world.run.is_none() && !world.title {
            world.wake.imprints.draw(m, n, p, quiet);
        }
        if let Some(run) = world.run {
            lantern::draw(m, run, quiet, mark.timed(run.age).stilled(quiet));
        } else if !n.kite_out() && n.progress.place == Place::Canal {
            carp::draw(m, world, p);
            canal_lotus(m, n, quiet);
        } else {
            journey_favors(m, n, quiet);
        }
    } else if let Some(trial) = world.practice {
        let quiet = quiet || world.steady;
        guardian::practice(m, p.time, &trial.drill, trial.effects.ring_time(), quiet);
        let mark = world.waymark(p.time).stilled(quiet);
        trial.effects.draw(m, p, &trial.drill, view, quiet, mark);
    } else {
        guardian::draw(m, OX, p.time);
    }
    if !matches!(
        world.place(),
        Some(Place::Garden | Place::Canal | Place::Opera)
    ) {
        procession::draw(m, p.time);
    }
    // Both exercises take place on the same stones. Only the current targets
    // are illuminated, so a hoop never competes with the swinging bell.
    if world.night.is_none() && world.practice.is_none() && !world.duel() && !world.stage.no_chimes
    {
        m.material = Material::Chime;
        let active = super::guidance::next_chime(g.chimes);
        let next = next_chime(g.chimes, active);
        // With guidance off the live chime stays lit but stops pulsing.
        let mark = world.waymark(p.time);
        if let Some(chime) = CHIMES.get(active) {
            let last = g
                .last_chime
                .map_or(SPAWN + Vec3::Y * 1.16, |i| CHIMES[i].center);
            super::wayfinding::trail(m, last, chime.center, chime.center - last, mark);
        }
        m.hoop(|m| {
            for (i, chime) in CHIMES.into_iter().enumerate() {
                let rung = g.chimes & (1 << i) != 0;
                let ringing = if g.last_chime == Some(i) {
                    g.resonance
                } else {
                    0.
                };
                let primary = i == active;
                if primary && let Some(destination) = next {
                    let normal = if (chime.center - p.center()).dot(chime.normal) < 0. {
                        -chime.normal
                    } else {
                        chime.normal
                    };
                    super::wayfinding::vane(
                        m,
                        chime.center,
                        normal,
                        HOOP_RADIUS,
                        destination,
                        mark,
                    );
                }
                hoop(m, chime.center, chime.normal, mark, rung, primary, ringing);
            }
        });
    }
    m.material = Material::Feather;
    // Keep the shadow and reflection even when the near view fades out.
    m.player = true;
    #[cfg(feature = "dev-viewer")]
    let bow = world.rival.map_or(0., |bout| bout.rival.bow());
    #[cfg(not(feature = "dev-viewer"))]
    let bow = 0.;
    let costume = dancer::Pose {
        stance: world.wake.stance,
        response: dancer::Response::from_journey(world.night),
        bow: world
            .night
            .and_then(|n| n.ox.as_ref())
            .map_or(bow, |o| o.sampled(world.fraction(p.time)).bow()),
        groups: g.groups,
        bats: g.bats(),
        settled: p.home,
        swapped: world.night.map_or(0., |n| n.swapped),
        feet: p.feet,
        yaw: p.yaw,
        bank: p.bank,
        pitch: p.pitch,
        stride: p.stride,
        speed: p.gait_speed,
        airborne: p.airborne,
        landing: p.landing,
        time: p.time,
        scatter: p.scatter,
        home: p.home.iter().filter(|&&h| h).count(),
    };
    let mask = if world.title {
        dancer::portrait(m, &costume);
        p.center()
    } else {
        let outfit = world
            .night
            .map(|n| n.progress.outing.outfit)
            .unwrap_or_default();
        let mask = dancer::draw_outfit(
            m,
            &costume,
            world.wind,
            world.stroke(p.time),
            outfit,
            world.study.tuning.cut(world.steady),
        );
        if !quiet && !world.steady {
            breath::draw(m, p, world.wind, world.stroke(p.time));
        }
        mask
    };
    m.player = false;
    if let Some(n) = world.night
        && n.swapped > 0.
    {
        exchange::draw(
            m,
            p,
            view,
            n.swapped,
            [n.previous_group, g.groups[n.exchanged]],
            quiet || world.steady,
        );
    }
    flock::draw(m, g, p, view, mask, quiet || world.steady);
    let mark = world.waymark(p.time).stilled(quiet);
    flock::feint(m, g, p, view, mask, mark);
    #[cfg(feature = "dev-viewer")]
    super::rival::scene::bodies(m, world, p);
    m.finish_casters();
    #[cfg(feature = "dev-viewer")]
    super::rival::scene::signs(m, world, p, view);
    sleeve::draw(m, world, p, view);
    if let Some(age) = stop_echo(world, p) {
        super::resonance::cuffs(m, p.center(), view, age, mark);
    }
    super::resonance::mend(m, mask, view, world, &costume, world.stroke(p.time));
    if !quiet {
        world.wake.draw(m, p, view);
        #[cfg(feature = "dev-viewer")]
        if !world.steady
            && g.bats().contains(&true)
            && !world
                .rival
                .is_some_and(|b| b.rival.gate.is_some_and(|gate| gate.ready))
        {
            // A tapered plum stroke follows each dive. Leave windows over the eyes,
            // the swinging bronze and the scout's lamp.
            let target = world
                .practice
                .map(|trial| (trial.drill.target(p.time), 0.57))
                .or_else(|| {
                    world
                        .rival
                        .and_then(|b| b.rival.gate.map(|gate| (gate.at, 0.72)))
                });
            let gap = |at: Vec3, center: Vec3, radius: f32| {
                let line = center - view.eye;
                let ray = at - view.eye;
                let axis = line.normalize_or_zero();
                let depth = ray.dot(axis);
                if depth <= 0. {
                    return f32::INFINITY;
                }
                ray.cross(axis).length() - radius * depth / line.length().max(0.1)
            };
            // Only the mask defines the near limit. The bell or gate may
            // be beside the camera or already behind it on a straight pass.
            let forward = (mask - view.eye).normalize_or_zero();
            let visible = |at: Vec3| {
                let eyes = gap(at, mask, 0.32).min((at - view.eye).dot(forward) - 0.95);
                target.map_or(eyes, |(spot, r)| eyes.min(gap(at, spot, r)))
            };
            m.material = Material::Feather;
            for (a, b, tail, nose) in world.wake.dive_strokes(p) {
                let side = (b - a).cross(a - view.eye).normalize_or_zero();
                let reach = visible(a).min(visible(b)).min(visible(a.lerp(b, 0.5)));
                if reach < 0.065 {
                    continue;
                }
                let base = side * (0.148 * tail).min(reach * 0.72);
                let tip = side * (0.148 * nose).min(reach * 0.72);
                let strength = (tail + nose) * 0.5;
                m.quad(
                    a - base,
                    a + base * 0.62,
                    b + tip * 0.62,
                    b - tip,
                    0x972273,
                    0.72 * strength,
                );
                m.quad(
                    a + base * 0.62,
                    a + base,
                    b + tip,
                    b + tip * 0.62,
                    0xff9bc9,
                    1.8 * strength,
                );
            }
        }
    }
    m.material = Material::Chime;
    let ground = g.court.floor(p.feet, 0.03, 0.);
    let h = p.feet.y - ground;
    if h > 0.38 {
        let center = p.feet.with_y(ground + 0.021);
        for j in 0..8 {
            let a = j as f32 * TAU / 8.;
            let d = vec3(a.cos(), 0., a.sin());
            let side = d.cross(Vec3::Y);
            let v = center + d * (0.33 + 0.022 * h);
            m.tri(
                v - d * 0.13,
                v + side * 0.052,
                v - side * 0.052,
                0xffcf73,
                0.94,
            );
        }
    }
    weather::draw(m, world, p, view, mask);
    m.material = Material::Timber;
}

/// The canal's lotus favour.
fn canal_lotus(m: &mut Mesh, n: &Journey, quiet: bool) {
    favors::lotus(m, lotus(n.progress.upstream), n.age, n.favors.lotus, quiet);
}

/// The canal's carp, its lamp gates and reed, and the lotus, as the scene
/// draws them outside a timed run, at a fixed step, with the camera not
/// held steady and particles on: the reload guard samples this.
#[cfg(test)]
pub(super) fn canal_favors(m: &mut Mesh, n: &Journey, game: &Flight) {
    let look = carp::Look {
        fraction: 1.,
        steady: false,
        particles: true,
        mark: Waymark::default(),
    };
    carp::swim(m, n, game, game.pose, &Wake::default(), look);
    canal_lotus(m, n, false);
}

/// The lanterns of a timed run, as the scene draws them: the reload guard
/// samples this.
#[cfg(test)]
pub(super) fn run_lanterns(m: &mut Mesh, run: &cf_gameplay::flight::lantern::Run) {
    lantern::draw(m, run, false, Waymark::default().timed(run.age));
}

/// The favours a journey draws every frame outside a timed run, but for
/// the canal's carp and lotus: the caught kite once it is out, or the
/// square's salute. The reload guard samples this too.
pub(super) fn journey_favors(m: &mut Mesh, n: &Journey, quiet: bool) {
    if n.kite_out() {
        favors::kite(m, KITE, n.age, n.favors.kite, quiet);
    } else if n.progress.place == Place::Square && n.ox.is_none() {
        favors::salute::draw(m, n, quiet);
    }
}

// A fast pass can leave the shoulder behind the camera. Echo an earned
// stop at the sleeves at Full and Light. With guidance off the Ox's own
// halt is the only confirmation, as on the lens.
fn stop_echo(world: World<'_>, p: Pose) -> Option<f32> {
    let o = world.night?.ox.as_ref()?;
    let lag = (world.game.pose.time - p.time).clamp(0., cf_gameplay::flight::DT);
    (o.interrupt_age() < 0.5 && world.guidance.marks()).then(|| (o.interrupt_age() - lag).max(0.))
}

fn next_chime(rung: u8, active: usize) -> Option<Vec3> {
    (active + 1..CHIMES.len())
        .find(|i| rung & (1 << i) == 0)
        .map(|i| CHIMES[i].center)
}

#[test]
fn the_stop_echo_at_the_sleeves_obeys_the_guidance_level() {
    use super::{guidance::Level, session::Session};
    let mut s = Session::default();
    s.options.steady = true;
    let mut echoed = false;
    for t in 0..900 {
        super::rehearsal::return_line(&mut s, t, true);
        let (p, _) = s.advance(1. / f64::from(cf_gameplay::flight::HZ), 1.6, |_, _, _| {});
        let stopped = s
            .night
            .as_ref()
            .and_then(|n| n.ox.as_ref())
            .is_some_and(|o| o.interrupt_age() < 0.5);
        if !stopped {
            continue;
        }
        for level in Level::ALL {
            s.options.guidance = level;
            assert_eq!(stop_echo(s.world(), p).is_some(), level.marks());
        }
        s.options.guidance = Level::Full;
        echoed = true;
    }
    assert!(echoed);
}

#[test]
fn a_turn_vane_skips_chimes_already_rung_out_of_order() {
    for bits in 0_u8..(1 << CHIMES.len()) {
        let active = bits.trailing_ones() as usize;
        let expected = CHIMES
            .iter()
            .enumerate()
            .filter(|(i, _)| bits & (1 << i) == 0)
            .nth(1)
            .map(|(_, c)| c.center);
        assert_eq!(next_chime(bits, active), expected, "{bits:06b}");
    }
}

// A double rim gives the opening a readable edge from both directions.
fn hoop(
    m: &mut Mesh,
    center: Vec3,
    normal: Vec3,
    mark: Waymark,
    rung: bool,
    primary: bool,
    ringing: f32,
) {
    let t = mark.clock();
    let u = Vec3::Y.cross(normal);
    let radial = |a: f32| u * a.cos() + Vec3::Y * a.sin();
    let r = HOOP_RADIUS;
    let glow = if rung {
        0.44 + ringing * 2.
    } else if primary {
        2.55 + 0.36 * (t * 3.9).sin()
    } else {
        0.32
    };
    let color = if rung {
        0x75ffe3
    } else if primary {
        0xffcb60
    } else {
        0xb47562
    };
    let edge = if rung {
        0x367d80
    } else if primary {
        RED
    } else {
        INK
    };
    for j in 0..80 {
        let a = j as f32 * TAU / 80.;
        let b = (j + 1) as f32 * TAU / 80.;
        let d = radial(a);
        let e = radial(b);
        let arc = |m: &mut Mesh, radius: f32, w: f32, z: f32, c: u32, g: f32| {
            let base = center + normal * z;
            m.quad(
                base + d * radius,
                base + e * radius,
                base + e * (radius + w),
                base + d * (radius + w),
                c,
                g,
            );
        };
        m.quad(
            center + d * r - normal * 0.06,
            center + d * r + normal * 0.06,
            center + e * r + normal * 0.06,
            center + e * r - normal * 0.06,
            color,
            glow,
        );
        for z in [-0.06, 0.06] {
            arc(m, r, 0.045, z, color, glow);
            arc(m, r + 0.045, 0.058, z, edge, 0.73);
            arc(
                m,
                r + 0.103,
                0.022,
                z,
                if primary { LIGHT } else { color },
                glow * 0.89,
            );
        }
        if j % 10 < 7 {
            arc(m, r + 0.19, 0.012, 0., color, glow * 0.92);
        }
        if j % 10 == 0 {
            let b = center + d * (r + 0.105);
            let side = d.cross(normal) * 0.126;
            let delta = d * if j % 20 == 0 { 0.245 } else { 0.161 };
            m.quad(b + side, b + delta, b - side, b - delta, BRASS, 0.54);
            for s in [-1., 1.] {
                let p = b + normal * s * 0.019;
                m.quad(
                    p + side * 0.63,
                    p + delta * 0.79,
                    p - side * 0.63,
                    p - delta * 0.79,
                    color,
                    glow,
                );
            }
        }
        if ringing > 0. {
            let wave = r + (1. - ringing) * 2.93;
            arc(m, wave, 0.056 * ringing, 0., LIGHT, ringing * 3.1);
            if j % 2 == 0 {
                let point = center
                    + d * (wave + 0.46 * (a * 56.).cos())
                    + normal * (1. - ringing) * 1.2 * (a * 9.).sin();
                let width = d.cross(normal) * 0.05 * ringing;
                m.tri(
                    point + width,
                    point - width,
                    point + d * 0.27 * ringing,
                    LIGHT,
                    2.2,
                );
            }
        }
    }
    let cap = center + Vec3::Y * (r + 0.09);
    let tilt = Quat::from_axis_angle(
        normal,
        (t * 12.).sin() * ringing * 0.66 + (t * 2.2 + center.x).sin() * 0.06,
    );
    let down = tilt * Vec3::NEG_Y;
    for (h, b, ra, rb, c) in [
        (0., 0.21, 0.095, 0.15, BRASS),
        (0.21, 0.32, 0.15, 0.21, INK),
        (0.32, 0.38, 0.23, 0.23, LIGHT),
        (0.39, 0.46, 0.056, 0.055, BRASS),
    ] {
        m.tube(
            cap + down * h,
            cap + down * b,
            ra,
            rb,
            10,
            c,
            if c == LIGHT { glow } else { 0.26 },
        );
    }
    m.oval(cap + down * 0.48, Vec3::splat(0.07), 8, 5, color, glow);
    for side in [-1., 1.] {
        let root = center + u * side * (r + 0.13);
        m.oval(root, vec3(0.13, 0.15, 0.13), 7, 4, color, glow);
        let mut p = root;
        for j in 1..=9 {
            let f = j as f32 / 9.;
            let next = root
                + vec3(0., -f * 0.97, 0.)
                + f * (u * (side * 0.2 + 0.21 * (f * 5. + t * 3. + center.z).cos())
                    + normal * 0.26 * (t * 2. + side).sin());
            let w = u * (0.038 + f * 0.036);
            m.quad(
                p - w,
                p + w,
                next + w,
                next - w,
                if j == 8 { LIGHT } else { edge },
                0.69,
            );
            p = next;
        }
    }
}
