//! Compare the exact same instant and costume with and without a live response.
//! Loading a completed quest alone must not restart the gesture.
use super::*;
use crate::flight::wake::Wake;
use cf_gameplay::flight::Species;
use cf_gameplay::flight::{
    Events,
    ceremony::{Ceremony, Lesson},
    journey::{Chapter, Outfit, Outing, OutingCue, Progress, Tick, waters::FISH},
};

fn stage(place: Place) -> (Journey, Flight) {
    let progress = Progress {
        place,
        fitted: true,
        through: true,
        lesson: Lesson::Final,
        wins: 1,
        trusted: true,
        finished: true,
        groups: [Species::Starling, Species::Beetle, Species::Starling],
        outing: Outing {
            chapter: Chapter::Moon,
            score: true,
            fish: true,
            outfit: Outfit {
                sash: 2,
                ..Default::default()
            },
            ..Default::default()
        },
        ..Default::default()
    };
    assert!(progress.valid());
    let (mut n, mut g) = Journey::resume(progress);
    if place == Place::Square {
        n.ox = Some(Ceremony::new(Lesson::Final, 1.));
    }
    g.pose.feet = match place {
        Place::Canal => FISH.with_y(0.),
        Place::Street => vec3(0., 0., 17.),
        Place::Garden => vec3(0., 1., 3.),
        _ => g.pose.feet,
    };
    (n, g)
}

fn shape(n: &Journey, g: &Flight, wake: &Wake, motion: Motion) -> Vec<[f32; 3]> {
    let mut m = Mesh::moving();
    moving(
        &mut m,
        n,
        g,
        g.pose,
        motion,
        wake,
        Route::Journey(Waymark::default()),
    );
    assert!(m.vertices.len() * size_of::<crate::flight::mesh::Vertex>() <= Mesh::MOVING_BYTES);
    m.vertices
        .into_iter()
        .map(|v| {
            assert!(Vec3::from_array(v.position).is_finite());
            v.position
        })
        .collect()
}

fn reunion(n: &Journey, g: &Flight) -> Wake {
    let mut w = Wake::default();
    let mut p = g.pose;
    p.home[1] = false;
    w.imprints.observe(n, Tick::default(), p);
    w.imprints.observe(
        n,
        Tick {
            flight: Events {
                wings: 1,
                ..Default::default()
            },
            shells: 1,
            outing: match n.progress.place {
                Place::Square => Some(OutingCue::Mend),
                _ => None,
            },
            ..Default::default()
        },
        g.pose,
    );
    w
}

#[test]
fn live_replies_keep_a_pose_in_reduced_motion_and_never_replay_on_resume() {
    for (place, delay) in [
        (Place::Aviary, 0.09),
        (Place::Street, 0.36),
        (Place::Square, 0.2),
        (Place::Garden, 0.21),
        (Place::Canal, 0.32),
    ] {
        let (mut n, mut g) = stage(place);
        let saved = n.progress;
        let w = reunion(&n, &g);
        n.age = delay;
        g.pose.time = delay;
        for (steady, particles) in [(false, true), (false, false), (true, true), (true, false)] {
            let motion = Motion::for_scene(steady, particles);
            let with = shape(&n, &g, &w, motion);
            assert!(
                with != shape(&n, &g, &Wake::default(), motion),
                "missing {place:?} response, steady={steady}, particles={particles}"
            );
            assert!(with == shape(&n, &g, &w, motion), "redraw moved {place:?}");
        }
        n.age = 1.1;
        g.pose.time = n.age;
        for motion in [Motion::Full, Motion::NoParticles, Motion::Reduced] {
            assert!(
                shape(&n, &g, &w, motion) == shape(&n, &g, &Wake::default(), motion),
                "stale {place:?} response"
            );
        }
        assert_eq!(n.progress, saved);
    }
}

#[test]
fn cups_react_to_the_actual_order_and_not_the_species_or_selection() {
    use cf_gameplay::flight::Input;
    for slot in 0..3 {
        let (mut n, mut g) = stage(Place::Aviary);
        g.groups.rotate_left(slot);
        n.progress.groups = g.groups;
        let mut w = Wake::default();
        let mut joined = [false; 3];
        for i in 0..300 {
            let before = g.pose.home;
            let tick = n.step(
                &mut g,
                Input {
                    launch: i == 0,
                    held: i < 65,
                    hover: true,
                    ..Default::default()
                },
                false,
            );
            w.imprints.observe(&n, tick, g.pose);
            let rising = w.imprints.visits.sample(n.age + DT, false).cups;
            for k in 0..3 {
                if !joined[k] {
                    let arrived = !before[k] && g.pose.home[k];
                    assert_eq!(rising[k] > 0., arrived, "{slot} {i} {k}");
                    joined[k] = arrived;
                }
            }
        }
        assert_eq!(joined, [true; 3]);
        assert_eq!(w.imprints.visits.sample(n.age, false).cups, [0.; 3]);
    }
}

#[test]
fn recognition_requires_the_cord_and_waits_for_the_chase_to_end() {
    let (mut n, mut g) = stage(Place::Canal);
    let mut w = Wake::default();
    for (time, sash, chase, distance, tug) in [
        (0., 0, None, 0., false),
        (1., 2, Some(2.), 0., false),
        (2., 2, None, 0., true),
        (3., 2, None, 7.2, false),
        (4., 2, None, 0., false),
        (5., 2, None, 13., false),
        (6., 2, None, 0., true),
    ] {
        n.age = time;
        n.progress.outing.outfit.sash = sash;
        n.waters.chase = chase;
        g.pose.feet = FISH.with_y(0.) + Vec3::Z * distance;
        w.imprints.observe(&n, Tick::default(), g.pose);
        for (delay, peak) in [
            (0., false),
            (0.32, true),
            (0.57, false),
            (0.70, true),
            (0.95, false),
        ] {
            let pull = w.imprints.visits.sample(time + delay, false).tug;
            assert_eq!(pull > 0.99, tug && peak, "{time} + {delay}: {pull}");
        }
    }
}

#[test]
fn a_beetle_arriving_away_from_the_basin_does_not_change_the_lesson() {
    let (mut n, mut g) = stage(Place::Garden);
    for (distance, trusted, open) in [(0., false, false), (15., true, false), (3., true, true)] {
        g.pose.feet = Vec3::Z * distance;
        n.progress.trusted = trusted;
        let w = reunion(&n, &g);
        assert_eq!(w.imprints.visits.guide(0.21, false) > 0.99, open);
    }
}

#[test]
fn a_reduced_canal_greeting_is_one_held_lift_instead_of_two_tugs() {
    let (n, g) = stage(Place::Canal);
    let w = reunion(&n, &g);
    let lift = |time| w.imprints.visits.sample(time, true).tug;
    assert_eq!(lift(0.2), 0.);
    assert!(lift(0.46) > 0. && lift(0.46) < 0.7);
    assert_eq!(lift(0.46), lift(0.57));
    assert_eq!(lift(0.57), lift(0.71));
    assert_eq!(lift(1.), 0.);
}
