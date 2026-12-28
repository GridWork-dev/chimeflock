//! A tap is still a slip and a recall. Compare the same controls at the
//! swinging practice bell and the opening of the story charge.
use cf_gameplay::flight::{
    Court, Flight, Input, OX,
    ceremony::{Ceremony, Lesson},
    drill::Drill,
    journey::Place,
};
use glam::{Vec2, Vec3, vec3};

#[derive(Clone, Copy, Debug)]
enum Stage {
    Practice,
    Charge,
}

#[derive(Default, Debug)]
struct Trace {
    launches: usize,
    recalls: usize,
    short: usize,
    rings: usize,
    grazes: usize,
    stops: usize,
    close: bool,
}

fn replay(
    stage: Stage,
    side: f32,
    offset: Vec3,
    velocity: Vec3,
    input: impl Fn(usize) -> Input,
) -> Trace {
    let mut practice = Drill::default();
    practice.side = side;
    let mut ox = Ceremony::new(Lesson::Charge, side);
    let (origin, court) = match stage {
        Stage::Practice => (OX, Court::default()),
        Stage::Charge => (ox.origin(), Place::Square.court()),
    };
    let mut game = Flight::at(origin + offset, 0., court);
    game.pose.velocity = velocity;
    let mut trace = Trace::default();
    for t in 0..140 {
        if matches!(stage, Stage::Charge) {
            ox.prepare(&mut game);
        }
        let before = game.pose;
        let e = game.step(input(t));
        let (short, ring, graze, stop, target) = match stage {
            Stage::Practice => {
                let f = practice.step(before, game.pose, e, false);
                (
                    f.short_call,
                    f.ring,
                    f.graze,
                    f.interrupt,
                    practice.target(game.pose.time),
                )
            }
            Stage::Charge => {
                let f = ox.step(&mut game, before, e, false);
                (f.short_call, f.ring, f.graze, f.interrupt, ox.target())
            }
        };
        assert!(!short || e.recall);
        // Count a real returning group near the bronze. Merely flying
        // through it with the mask would not exercise the scoring guard.
        trace.close |= (0..3).any(|i| game.homing(i) && game.pose.flock[i].distance(target) < 1.4);
        trace.launches += usize::from(e.split);
        trace.recalls += usize::from(e.recall);
        trace.short += usize::from(short);
        trace.rings += usize::from(ring);
        trace.grazes += usize::from(graze);
        trace.stops += usize::from(stop);
    }
    assert_eq!(game.home(), 3);
    trace
}

#[test]
fn a_tap_and_a_fast_regrip_leave_nothing_to_rescue() {
    for stage in [Stage::Charge, Stage::Practice] {
        for side in [-1., 1.] {
            for speed in [0., 8.9] {
                for repeat in [false, true] {
                    // The second tap starts with momentum from the first
                    // return and two groups still outside the cloak.
                    let gap = if repeat { 6. } else { 2.5 };
                    let trace = replay(
                        stage,
                        side,
                        vec3(3.5 * side, 0., gap),
                        Vec3::NEG_Z * speed,
                        |t| {
                            let tap = t == 0 || (repeat && t == 25);
                            Input {
                                movement: Vec2::Y,
                                launch: tap,
                                held: tap,
                                ..Input::default()
                            }
                        },
                    );
                    assert!(trace.close, "{stage:?} {side} {speed} {repeat} {trace:?}");
                    assert_eq!(trace.launches, 1 + usize::from(repeat));
                    assert_eq!(trace.launches, trace.recalls);
                    assert_eq!(trace.short, trace.recalls);
                    assert_eq!(
                        (trace.rings, trace.grazes, trace.stops),
                        (0, 0, 0),
                        "{stage:?} {side} {speed} {repeat} {trace:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn the_automatic_opening_cannot_buy_a_bell_by_diving_diagonally() {
    for stage in [Stage::Charge, Stage::Practice] {
        for velocity in [vec3(0., -25., -13.), vec3(0., -17., -29.)] {
            let trace = replay(stage, 1., vec3(3.5, 4.3, 3.5), velocity, |t| Input {
                movement: Vec2::Y,
                lift: -1.,
                launch: t == 0,
                held: t == 0,
                ..Input::default()
            });
            assert!(trace.close);
            assert_eq!((trace.launches, trace.recalls), (1, 1));
            assert_eq!(
                (trace.rings, trace.grazes, trace.short),
                (0, 0, 1),
                "{stage:?} {velocity:?} {trace:?}"
            );
        }
    }
}

#[test]
fn hovering_at_the_bell_does_not_substitute_for_a_return_line() {
    for stage in [Stage::Charge, Stage::Practice] {
        for side in [-1., 1.] {
            let trace = replay(stage, side, vec3(3.5 * side, 0., 3.7), Vec3::ZERO, |t| {
                Input {
                    launch: t == 0,
                    held: t < 90,
                    ..Input::default()
                }
            });
            assert!(trace.close);
            assert_eq!((trace.launches, trace.recalls, trace.short), (1, 1, 1));
            assert_eq!(
                (trace.rings, trace.grazes, trace.stops),
                (0, 0, 0),
                "{stage:?} {side} {trace:?}"
            );
        }
    }
}

#[test]
fn leaving_the_rim_can_only_graze_a_bell_after_the_closest_point() {
    for stage in [Stage::Charge, Stage::Practice] {
        let trace = replay(stage, 1., vec3(3.5, 0., 0.5), Vec3::ZERO, |t| Input {
            movement: Vec2::Y,
            launch: t == 0,
            held: t < 21,
            ..Input::default()
        });
        assert!(trace.close);
        assert_eq!((trace.launches, trace.recalls, trace.short), (1, 1, 0));
        assert_eq!((trace.rings, trace.grazes), (0, 1), "{stage:?} {trace:?}");
    }
}

#[test]
fn a_short_committed_pass_can_still_check_the_ox() {
    for stage in [Stage::Charge, Stage::Practice] {
        for side in [-1., 1.] {
            let trace = replay(stage, side, vec3(3.5 * side, 0., 3.5), Vec3::ZERO, |t| {
                Input {
                    movement: Vec2::Y,
                    launch: t == 0,
                    held: t < 26,
                    ..Input::default()
                }
            });
            assert!(trace.close);
            assert_eq!((trace.launches, trace.recalls, trace.short), (1, 1, 0));
            assert_eq!(
                (trace.rings, trace.grazes, trace.stops),
                (1, 0, 1),
                "{stage:?} {side} {trace:?}"
            );
        }
    }
}
