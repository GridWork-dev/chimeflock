//! A single horizon behind six local sets. Bake once when creating the
//! renderer so passing beneath an arch never has to upload the whole city.
use super::{aviary, court, garden, guidance::Waymark, ink::Material, mesh::Mesh, pageant};
use cf_gameplay::flight::{
    Court, DT, Flight, Pose,
    journey::{GATE, Journey, Place, REPLAY, SIDE_GATE, TOY, Trust, cart},
    layout,
};
use glam::{Vec3, vec3};
use std::ops::Range;

use super::{
    aviary::{home, street},
    garden::{basin as garden_set, canal},
    opera::bake_in as opera_set,
    sound::Theme,
};
type Pieces = Vec<Vec<Range<usize>>>;
fn square_set(m: &mut Mesh, l: &layout::Layout) -> Pieces {
    court::props(m, &Place::Square.court_in(l))
}
macro_rules! scenes {
    ($($name:ident $file:ident $constant:ident $code:literal $scene:ident $theme:ident,)*) => {
        pub(super) const SETS: [Option<Place>; layout::FILES.len()] = {
            let mut sets = [None; layout::FILES.len()];
            $(sets[$code] = Some(Place::$name);)*
            sets
        };

        pub(super) fn theme(place: Place) -> Theme {
            match place { $(Place::$name => Theme::$theme,)* }
        }

        fn draw(place: Place, m: &mut Mesh, l: &layout::Layout) -> Pieces {
            match place { $(Place::$name => $scene(m, l),)* }
        }
    };
}
cf_gameplay::districts!(scenes);
pub(super) fn index(place: Option<Place>) -> usize {
    place.map_or(0, |p| usize::from(p.code()))
}

pub(super) fn bake(place: Option<Place>) -> Mesh {
    bake_in(place, &layout::EMBEDDED)
}

/// Sets whose scenery is drawn piece by piece from the run's court, so a
/// layout reload can re-bake them when a run starts with a new layout.
pub(super) const FROM_THE_COURT: [Option<Place>; SETS.len()] = SETS;

/// Bake one set. Every set is in [`FROM_THE_COURT`] and follows the given
/// layout.
pub(super) fn bake_in(place: Option<Place>, l: &layout::Layout) -> Mesh {
    bake_pieces(place, l).0
}

/// The court a set's scenery stands for: the whole square in free flight,
/// otherwise the district's.
pub(super) fn court_of(place: Option<Place>, l: &layout::Layout) -> Court {
    place.map_or_else(|| Court::square(&l.square), |p| p.court_in(l))
}

/// Bake one set, with the vertex ranges drawn for each solid of its court
/// ([`court_of`]), in order. Every set is drawn piece by piece; a court
/// whose count changed returns no ranges.
pub(super) fn bake_pieces(
    place: Option<Place>,
    l: &layout::Layout,
) -> (Mesh, Vec<Vec<Range<usize>>>) {
    let mut m = Mesh::default();
    let pieces = match place {
        None => court::props(&mut m, &court_of(None, l)),
        Some(p) => draw(p, &mut m, l),
    };
    (m, pieces)
}

// Gold leaf on the sill shows the direction of travel. Each fold catches
// the light in order, including from a low angle in the reflected pass.
// It is guidance: hidden at Off and still under Steady camera.
fn sill(m: &mut Mesh, gate: Vec3, phase: f32, width: f32, mark: Waymark) {
    if !mark.shown() {
        return;
    }
    let t = mark.clock() + phase;
    let d = if gate.z > 0. { 1. } else { -1. };
    let center = gate.with_y(0.046);
    m.material = Material::Bronze;
    for i in 0..3 {
        let w = width * (0.47 + i as f32 * 0.13);
        let v = center - Vec3::Z * d * (i as f32 * 0.56);
        let glow = 0.58 + 1.65 * (t * 4.1 + i as f32 * 1.4).cos().max(0.);
        for side in [-1., 1.] {
            let end = v + vec3(w * side, 0., -0.48 * d);
            m.quad(
                v,
                end,
                end - Vec3::Z * (d * 0.036),
                v - Vec3::Z * (d * 0.13),
                0xffc466,
                glow,
            );
        }
    }
    for i in -6..=6 {
        let v = center + Vec3::X * width * i as f32 / 6.;
        let glow = 0.96 + 0.7 * (t * 3.1 - i as f32 * 0.65).cos();
        let w = Vec3::X * 0.102;
        let h = Vec3::Y * (0.18 + glow * 0.21);
        m.quad(v - w, v + h, v + w, v + Vec3::Y * 0.06, 0xffdf8c, glow);
    }
}

fn invitation(m: &mut Mesh, t: f32, center: Vec3, ink: u32) {
    m.material = Material::Bronze;
    for i in 0..48 {
        let a = i as f32 * std::f32::consts::TAU / 48.;
        let x = vec3(a.cos(), 0., a.sin());
        let y = x.cross(Vec3::Y);
        let root = center.with_y(0.024) + x * 2.73;
        let w = y * if i % 6 == 0 { 0.17 } else { 0.058 };
        let h = x * if i % 6 == 0 { 0.43 } else { 0.16 };
        m.quad(
            root - w,
            root + h,
            root + w,
            root - h,
            ink,
            1.2 + 0.68 * (a * 3. + t * 2.).cos(),
        );
    }
}

/// A quiet particle layer must not silence the cast. Reduced motion
/// keeps a readable pose while suppressing brief repeated gestures.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Motion {
    Full,
    NoParticles,
    Reduced,
}

impl Motion {
    pub fn for_scene(steady: bool, particles: bool) -> Self {
        if steady {
            Self::Reduced
        } else if particles {
            Self::Full
        } else {
            Self::NoParticles
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum Route {
    /// A lantern run. Each carries the guidance marks of the scene.
    Timed(Waymark),
    Journey(Waymark),
}

// The luminous trail leads *around* the basin, even with ambient particles
// disabled. It contracts as each bend is learned. It is guidance, so it
// obeys the level and Steady camera.
fn basin(m: &mut Mesh, angle: f32, mark: Waymark) {
    if !mark.shown() {
        return;
    }
    let lit = mark.clock();
    for i in 1..=16 {
        let a = angle + 0.065 * i as f32;
        if a > std::f32::consts::FRAC_PI_2 * 3. {
            break;
        }
        let q = Trust::at(a).with_y(0.14);
        let out = q.with_y(0.).normalize_or_zero();
        let tip = Vec3::Y.cross(out);
        let pulse = 0.52 + 0.48 * (lit * 6. - i as f32 * 0.76).cos();
        let w = out * (0.07 + pulse * 0.12);
        m.quad(
            q + w,
            q + tip * 0.31,
            q - w,
            q - tip * 0.11,
            0x83fff3,
            0.7 + 1.8 * pulse,
        );
    }
}

pub(super) fn moving(
    m: &mut Mesh,
    n: &Journey,
    g: &Flight,
    p: Pose,
    motion: Motion,
    wake: &super::wake::Wake,
    route: Route,
) {
    let (timed, mark) = match route {
        Route::Timed(mark) => (true, mark),
        Route::Journey(mark) => (false, mark),
    };
    let quiet = motion != Motion::Full;
    let lag = (g.pose.time - p.time).clamp(0., DT);
    let t = (n.age - lag).max(0.);
    // Guidance in the world obeys the level and holds still under Steady
    // camera. Telegraphs and state below always draw.
    let mark = mark.timed(t).stilled(motion == Motion::Reduced);
    let gate_sill = |m: &mut Mesh, gate: Vec3, phase: f32, width: f32| {
        sill(m, gate, phase, width, mark);
    };
    let progress = n.progress;
    let visitor = aviary::Visitor {
        mask: p.center(),
        wake,
        reply: wake.imprints.visits.sample(t, motion == Motion::Reduced),
    };
    match progress.place {
        Place::Aviary => {
            aviary::fitting(
                m,
                t,
                n.collar,
                progress.opened(),
                progress.trusted.then_some(g.groups),
                n.flick,
                visitor,
            );
            aviary::homecoming(m, t, n, g, p, visitor);
            aviary::streamers(m, t, wake);
            if n.collar >= 1. {
                gate_sill(m, GATE, 0., 4.);
            }
            if progress.opened() {
                gate_sill(m, SIDE_GATE, 0.4, 2.6);
            }
        }
        Place::Street => {
            aviary::children(m, t, progress.wins, visitor);
            aviary::lanterns(m, t, wake);
            let center = g.float_center().map_or_else(
                || cart(t),
                |center| center.lerp(cart((n.age - DT).max(0.)), lag / DT),
            );
            pageant::float(m, center, t);
            if !timed {
                aviary::crossing(m, t, n, wake, mark);
                if progress.toy {
                    aviary::mascot(m, center, t, wake);
                } else {
                    aviary::toy(m, TOY, t, wake);
                }
                if progress.through {
                    gate_sill(m, GATE, 0., 4.);
                }
            }
        }
        Place::Square => {
            if let Some(o) = &n.ox {
                let o = o.sampled(1. - lag / DT);
                let ring = o.last.map(|c| (c.at, o.ring_age()));
                aviary::crowd(m, t, 0., visitor, ring, None, None);
                pageant::encounter(m, &o, t, quiet, mark);
                if progress.toy {
                    aviary::mascot(m, o.float(), t, wake);
                }
            } else {
                let parade = n.sampled_parade(1. - lag / DT);
                let dance = pageant::Dance::of(n, lag, motion == Motion::Reduced);
                let opened = n.opened_for - lag;
                aviary::crowd(m, t, opened, visitor, None, Some(parade), dance.as_ref());
                if let Some(dance) = &dance {
                    pageant::gathering(m, dance, parade, t, p.time, quiet, visitor);
                } else {
                    pageant::parade(m, parade.ox, parade.yaw, t, parade.metres, parade.speed);
                }
                pageant::float(m, parade.cart, t);
                if progress.toy {
                    aviary::mascot(m, parade.cart, t, wake);
                }
                // Both circles rest while the square waits for the dance.
                if n.ox_invites() {
                    invitation(m, t, REPLAY, 0xffce76);
                    if progress.wins >= 2 {
                        invitation(m, t, cf_gameplay::flight::journey::DOUBLE_MARK, 0x47ffbc);
                    }
                }
                gate_sill(m, GATE, 0., 4.2);
            }
        }
        Place::Garden => {
            garden::living(
                m,
                t,
                n.beetle(p),
                n.trust.closed,
                progress.trusted,
                wake,
                motion,
            );
            if !progress.trusted {
                basin(m, n.trust.angle, mark);
            }
            gate_sill(m, GATE, 0., 4.2);
        }
        Place::Opera => {
            let Route::Journey(_) = route else { return };
            super::opera::moving(m, n, g, p, motion, mark)
        }
        Place::Canal => {
            garden::water(m, t, wake, quiet);
            if timed {
                return;
            }
            if progress.finished {
                let Route::Journey(_) = route else { return };
                super::waters::moving(m, n, g, p, quiet, visitor.reply.tug, mark);
            }
            let gate = if progress.upstream {
                GATE.with_z(25.)
            } else {
                GATE
            };
            gate_sill(m, gate, 0., 4.2);
            if progress.upstream {
                gate_sill(m, GATE, 0., 4.2);
            }
        }
    }
}

#[cfg(test)]
mod procession;
#[cfg(test)]
mod replies;

#[cfg(test)]
mod tests {
    use super::super::{guidance::Level, wake::Wake};
    use super::*;
    use cf_gameplay::flight::{
        Events,
        journey::{AWNING, CANOPY, Progress},
    };

    // The world's guidance geometry is what a route strength of 1 adds to
    // a strength of 0, as a multiset of vertices.
    fn guidance(n: &Journey, g: &Flight, motion: Motion) -> Vec<Vec<u8>> {
        let wake = Wake::default();
        let draw = |help| {
            let mut m = Mesh::moving();
            let level = if help > 0. { Level::Full } else { Level::Off };
            let mark = Waymark::new(level, false, 0.).at_route(help);
            moving(&mut m, n, g, g.pose, motion, &wake, Route::Journey(mark));
            let mut v: Vec<Vec<u8>> = m
                .vertices
                .iter()
                .map(|v| bytemuck::bytes_of(v).to_vec())
                .collect();
            v.sort();
            v
        };
        let (on, off) = (draw(1.), draw(0.));
        let mut extra = vec![];
        let mut rest = off.iter().peekable();
        for v in on {
            if rest.peek() == Some(&&v) {
                rest.next();
            } else {
                extra.push(v);
            }
        }
        // Nothing drawn at Off may be missing at Light.
        assert!(rest.next().is_none());
        extra
    }

    #[test]
    fn sills_and_the_basin_trail_leave_with_guidance_off_and_hold_still_when_steady() {
        use cf_gameplay::flight::ceremony::Lesson;
        let progress = |place, trusted| Progress {
            place,
            fitted: true,
            through: true,
            lesson: Lesson::Final,
            wins: 1,
            trusted,
            ..Progress::default()
        };
        let mut sill_only = 0;
        for (place, trusted) in [
            (Place::Aviary, true),
            (Place::Square, false),
            (Place::Garden, true),
            (Place::Garden, false),
        ] {
            let (mut n, g) = Journey::resume(progress(place, trusted));
            n.age = 1.3;
            let lit = guidance(&n, &g, Motion::Full);
            assert!(!lit.is_empty(), "{place:?}");
            if place == Place::Garden {
                if trusted {
                    sill_only = lit.len();
                } else {
                    // The trail adds to the sill while trust is earned.
                    assert!(lit.len() > sill_only);
                }
            }
            // Steady camera freezes the guidance, but not at Full motion.
            let still = guidance(&n, &g, Motion::Reduced);
            n.age = 2.1;
            assert_eq!(guidance(&n, &g, Motion::Reduced), still, "{place:?}");
            assert_ne!(guidance(&n, &g, Motion::Full), lit, "{place:?}");
        }
    }

    #[test]
    fn the_rendered_awning_matches_the_solid_and_chimes_react_without_particles() {
        let (mut n, game) = Journey::resume(Progress {
            place: Place::Street,
            fitted: true,
            through: true,
            ..Progress::default()
        });
        let set = bake(Some(Place::Street));
        let mut m = Mesh::default();
        n.age = 2.8;
        let mut frame = |n: &Journey| {
            m.vertices.clear();
            moving(
                &mut m,
                n,
                &game,
                game.pose,
                Motion::NoParticles,
                &Wake::default(),
                Route::Journey(Waymark::default()),
            );
            let count = m.vertices.len() / 3;
            assert!(count <= 20_000, "moving market {count} triangles");
            m.vertices
                .iter()
                .map(|v| Vec3::from_array(v.position))
                .collect::<Vec<_>>()
        };
        let rest = frame(&n);
        for x in [CANOPY.min.x, CANOPY.max.x] {
            for z in [CANOPY.min.z, CANOPY.max.z] {
                let point = vec3(x, CANOPY.max.y, z);
                assert!(
                    set.vertices
                        .iter()
                        .any(|v| Vec3::from_array(v.position).distance(point) < 0.001),
                    "missing roof corner {point}"
                );
            }
        }
        n.street.jade = Some(2.68);
        let chiming = frame(&n);
        assert!(rest != chiming);
        assert!(chiming == frame(&n));
    }

    #[test]
    fn the_tailor_children_and_crowd_make_room_for_a_close_pass() {
        for (district, at) in [
            (Place::Aviary, vec3(-2.9, 1.16, 17.)),
            (Place::Street, vec3(-3., 1.16, 17.)),
            (Place::Street, vec3(2.86, 1.16, 16.74)),
            (Place::Square, vec3(-21.44, 1.16, -22.8)),
        ] {
            let (mut n, game) = Journey::resume(Progress {
                place: district,
                fitted: true,
                ..Progress::default()
            });
            let mut nearby = |pose: Pose, t: f32| {
                n.age = t;
                let mut m = Mesh::default();
                moving(
                    &mut m,
                    &n,
                    &game,
                    pose,
                    Motion::NoParticles,
                    &Wake::default(),
                    Route::Journey(Waymark::default()),
                );
                m.vertices
                    .iter()
                    .filter(|v| Vec3::from_array(v.position).distance(at) < 0.34)
                    .count()
            };
            assert!(nearby(game.pose, 0.) > 12, "no one at {district:?}");
            for time in [0., 0.55, 1.35, 2.92] {
                assert_eq!(
                    nearby(
                        Pose {
                            feet: at.with_y(0.),
                            ..game.pose
                        },
                        time
                    ),
                    0,
                    "still inside {district:?} at {time}"
                );
            }
        }
    }

    #[test]
    fn a_late_group_stirs_the_nearest_silk_and_leaves_everyone_planted() {
        for (district, at) in [
            (Place::Square, vec3(-21.44, 1.65, -22.8)),
            (Place::Street, vec3(-3., 1.08, 17.)),
            (Place::Aviary, vec3(-2.9, 1.16, 17.)),
        ] {
            let (mut n, game) = Journey::resume(Progress {
                place: district,
                fitted: true,
                ..Progress::default()
            });
            n.age = 1.75;
            let frame = |wake: &Wake| {
                let mut m = Mesh::default();
                moving(
                    &mut m,
                    &n,
                    &game,
                    game.pose,
                    Motion::NoParticles,
                    wake,
                    Route::Journey(Waymark::default()),
                );
                m.vertices
                    .into_iter()
                    .map(|v| Vec3::from_array(v.position))
                    .collect::<Vec<_>>()
            };
            let mut wake = Wake::default();
            let calm = frame(&wake);
            // The mask is across the court. Only a returning group grazes the silk.
            for tick in 0..=10 {
                wake.step(
                    Pose {
                        time: tick as f32 * DT,
                        feet: Vec3::ZERO,
                        home: [true, true, tick > 2],
                        flock: [Vec3::ZERO, Vec3::ZERO, at],
                        ..Pose::default()
                    },
                    Events::default(),
                );
            }
            let gust = frame(&wake);
            assert_eq!(calm.len(), gust.len());
            let mut moved = 0;
            for (&a, b) in calm.iter().zip(gust) {
                let delta = a.distance(b);
                if delta > 0.001 {
                    assert!(a.y > 0.1 && a.distance(at) < 4., "{district:?} moved {a:?}");
                    moved += usize::from(delta > 0.05);
                }
            }
            assert!(moved > 12, "no local reaction in {district:?}");
            wake.step(
                Pose {
                    time: 0.65,
                    ..Pose::default()
                },
                Events::default(),
            );
            assert!(calm == frame(&wake));
        }
    }

    #[test]
    fn a_flying_pass_deflects_only_nearby_props_with_particles_off() {
        for (district, focus) in [
            (Place::Aviary, vec3(-6.92, 3.8, 13.4)),
            (Place::Street, vec3(-8.3, 1.6, -12.)),
            (Place::Street, vec3(2.47, 7., 19.)),
            (Place::Street, AWNING),
            (Place::Garden, vec3(2.72, 1.03, 4.13)),
            (Place::Canal, vec3(4., 1.03, 21.1)),
        ] {
            let (mut n, game) = Journey::resume(Progress {
                place: district,
                ..Progress::default()
            });
            n.age = 2.31;
            let mut trace = Wake::default();
            let pose = Pose {
                feet: focus - Vec3::Y * 1.02,
                velocity: Vec3::NEG_Z * 18.,
                scatter: 1.,
                ..Pose::default()
            };
            for i in 0..20 {
                let time = i as f32 * DT;
                trace.step(
                    Pose {
                        time,
                        feet: pose.feet + pose.velocity * (time - 0.07),
                        ..pose
                    },
                    Events::default(),
                );
            }
            let draw = |wake: &Wake| {
                let mut m = Mesh::default();
                moving(
                    &mut m,
                    &n,
                    &game,
                    pose,
                    Motion::NoParticles,
                    wake,
                    Route::Journey(Waymark::default()),
                );
                assert!(m.vertices.len() / 3 <= 20_000);
                m.vertices
                    .into_iter()
                    .map(|v| Vec3::from_array(v.position))
                    .collect::<Vec<_>>()
            };
            let calm = draw(&Wake::default());
            let passing = draw(&trace);
            assert_eq!(calm.len(), passing.len());
            let mut deflected = 0;
            for (a, b) in calm.into_iter().zip(passing) {
                assert!(b.is_finite());
                if a.distance(b) > 0.01 {
                    assert!(a.distance(focus) < 6., "{district:?}: {a:?}");
                    deflected += 1;
                }
            }
            assert!(deflected > 20, "no reaction near {focus:?}");
        }
    }
}
