//! Fixed-step checks for the handoff from a sleeve to open flight and
//! from open flight to a running stride on the current landing surface.
use super::*;
use crate::flight::journey::{CANOPY, Place};

#[test]
fn the_sleeve_keeps_its_speed_through_a_level_or_climbing_launch() {
    for lift in [0., 0.54] {
        let mut g = Flight::at(vec3(2.45, 0., 0.), 0., Court { solids: vec![] });
        g.shoulder = ceremony::Shoulder::around(Vec3::ZERO, 1.);
        g.pose.velocity = Vec3::NEG_Z * 12.;
        let mut prior = 0.;
        for t in 0..38 {
            let rounding = g.rounding_shoulder();
            g.step(Input {
                launch: t == 0,
                impulse: if t == 0 {
                    Impulse::Launch(0.)
                } else {
                    Impulse::None
                },
                held: true,
                coast: true,
                lift,
                movement: if rounding { Vec2::ZERO } else { Vec2::Y },
                yaw: 1.15,
                ..Input::default()
            });
            let speed = g.pose.horizontal_speed();
            assert!(
                t < 12 || speed > 17.,
                "lift {lift}, tick {t}, speed {speed}"
            );
            assert!(
                speed >= prior - 0.5,
                "braked from {prior} to {speed} on tick {t}"
            );
            prior = speed;
        }
        assert!(!g.rounding_shoulder());
        assert!(g.pose.horizontal_speed() > FLY - 0.5);
        assert_eq!(g.pose.velocity.y > 1., lift > 0.);
    }
}

#[test]
fn a_short_reaction_after_a_diving_touchdown_preserves_the_runout() {
    let mut g = Flight::at(vec3(0., 0., 16.), 0., Court { solids: vec![] });
    for t in 0..60 {
        g.step(Input {
            movement: Vec2::Y,
            lift: if t > 49 { -1. } else { 0. },
            held: true,
            launch: t == 0,
            ..Input::default()
        });
    }
    let release = Input {
        coast: true,
        ..Input::default()
    };
    assert!(g.step(release).recall);
    for _ in 0..10 {
        if g.grounded() {
            break;
        }
        g.step(release);
    }
    assert!(g.grounded() && g.pose.horizontal_speed() > 14.);
    let mut stop = g.clone();
    let mut brake = g.clone();
    for t in 0..100 {
        g.step(Input {
            movement: if t < 10 { Vec2::ZERO } else { Vec2::Y },
            ..release
        });
        stop.step(release);
        brake.step(Input::default());
        if t == 10 {
            assert!(
                g.pose.horizontal_speed() > 6.,
                "late stride started at {}",
                g.pose.horizontal_speed()
            );
            assert!(brake.pose.horizontal_speed() < 3.);
        }
    }
    assert!(stop.pose.horizontal_speed() < 0.02);
    assert!((g.pose.horizontal_speed() - RUN).abs() < 0.01);
}

#[test]
fn the_first_landing_turn_is_continuous_across_a_right_angle_and_run_speed() {
    let turn = |speed: f32, forward: f32| {
        let mut game = Flight::at(Vec3::ZERO, 0., Court { solids: vec![] });
        game.pose.velocity = Vec3::NEG_Z * speed;
        game.step(Input {
            movement: Vec2::new(1., forward).normalize(),
            ..Input::default()
        });
        game.pose.velocity
    };
    for (a, b) in [
        (turn(15., -0.001), turn(15., 0.001)),
        (turn(RUN - 0.001, 0.6), turn(RUN + 0.001, 0.6)),
    ] {
        assert!(
            a.distance(b) < 0.08,
            "landing response jumped from {a} to {b}"
        );
    }
}

#[test]
fn a_light_stick_correction_cannot_stop_the_first_stride() {
    let mut game = Flight::at(vec3(0., 0.01, 0.), 0., Court { solids: vec![] });
    game.form = Form::Slip(90);
    game.pose.velocity = vec3(0., -1.8, -15.);
    let release = Input {
        coast: true,
        ..Input::default()
    };
    assert!(game.step(release).impact > 0. && game.grounded());
    for direction in [Vec2::X, Vec2::Y, Vec2::NEG_Y] {
        let mut previous = None;
        for count in 0..=100 {
            let mut held = game.clone();
            held.step(Input {
                movement: direction * count as f32 * 0.002,
                ..release
            });
            let v = held.pose.velocity;
            if let Some(last) = previous {
                assert!(
                    v.distance(last) < 0.08,
                    "stick count {count} changed {last} to {v}"
                );
            }
            previous = Some(v);
        }
    }
}

#[test]
fn a_recall_leaving_the_canopy_or_bridge_takes_up_the_drop_smoothly() {
    for (district, edge) in [
        (Place::Street, vec3(6., CANOPY.max.y, CANOPY.min.z)),
        (Place::Canal, vec3(0., 4.1, -1.9)),
    ] {
        let mut g = Flight::at(edge + vec3(0., 0.3, 0.48), 0., district.court());
        g.form = Form::Slip(90);
        g.pose.velocity = Vec3::NEG_Z * FLY;
        let mut last = 6.;
        for t in 0..46 {
            let before = g.pose.velocity.y;
            let e = g.step(Input {
                movement: Vec2::Y,
                ..Input::default()
            });
            assert_eq!(e.recall, t == 0);
            let gravity = (before - g.pose.velocity.y) * HZ;
            assert!(
                (gravity - last).abs() < 4.5,
                "{district:?} step {t}: {last} to {gravity}"
            );
            if t == 20 {
                assert!(gravity > 24., "{district:?} still falling at {gravity}");
            }
            last = gravity;
        }
        assert!((last - 29.).abs() < 0.1);
        assert!(g.pose.feet.y < edge.y - 0.8);
    }
}

#[test]
fn a_recall_approaching_a_roof_can_soften_without_changing_the_flat_route() {
    let start = vec3(6., CANOPY.max.y + 0.40, CANOPY.max.z + 0.5);
    let mut over = Flight::at(start, 0., Place::Street.court());
    over.form = Form::Slip(90);
    over.pose.velocity = Vec3::NEG_Z * FLY;
    let mut clear = over.clone();
    clear.court.solids.clear();
    for t in 0..12 {
        let before = over.pose.velocity.y;
        let input = Input {
            movement: Vec2::Y,
            ..Input::default()
        };
        over.step(input);
        clear.step(input);
        if t == 11 {
            assert!(!over.grounded() && over.pose.feet.y > clear.pose.feet.y + 0.04);
            assert!((before - over.pose.velocity.y) * HZ < 18.);
            assert!((clear.pose.velocity.y + 39. * 12. * DT).abs() < 0.001);
        }
    }
}

#[test]
fn an_early_cross_step_turns_before_running_past_the_landing() {
    let mut approach = Flight::default();
    for t in 0..54 {
        approach.step(Input {
            movement: Vec2::Y,
            held: true,
            launch: t == 0,
            impulse: if t == 0 {
                Impulse::Launch(0.)
            } else {
                Impulse::None
            },
            ..Input::default()
        });
    }
    for early in [false, true] {
        let mut line = approach.clone();
        let touchdown = if early { 6 } else { 51 };
        for t in 1..touchdown {
            let e = line.step(Input {
                land: early && t == 1,
                movement: Vec2::Y,
                ..Input::default()
            });
            assert_eq!(e.recall, t == 1);
            assert!(!line.grounded());
        }
        let at = line.pose.feet;
        if early {
            // With no cross-step, the original straight run and full
            // reversal should retain both their reach and their timing.
            for (movement, expected) in [(Vec2::Y, 12.2..12.7), (Vec2::NEG_Y, -7.2..-6.8)] {
                let mut game = line.clone();
                for _ in 0..=12 {
                    game.step(Input {
                        movement,
                        ..Input::default()
                    });
                }
                let speed = -game.pose.velocity.z;
                assert!(
                    expected.contains(&speed),
                    "exit {movement:?} reached {speed}"
                );
            }
        }
        for side in [-1., 1.] {
            let mut game = line.clone();
            let mut turn = None;
            for tick in 0..=12 {
                let e = game.step(Input {
                    movement: Vec2::X * side,
                    ..Input::default()
                });
                assert_eq!(e.impact > 0., tick == 0);
                let v = game.pose.velocity;
                if side * v.x >= -v.z {
                    turn.get_or_insert(tick + 1);
                }
            }
            let carry = at.z - game.pose.feet.z;
            let expected = if early { 0.54..0.83 } else { 0.45..0.50 };
            assert!(
                expected.contains(&carry),
                "early {early}, carry {carry} m, turn {turn:?}"
            );
            assert!(turn.is_some_and(|t| t <= 9));
            assert!(game.pose.velocity.x * side > 7.);
            assert_eq!(game.home() < 3, early);
        }
    }
}
