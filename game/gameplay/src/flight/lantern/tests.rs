use super::super::{
    HOOP_RADIUS,
    journey::{Journey, Progress},
};
use super::*;
use glam::Vec2;

fn exercise(place: Place) -> (Run, Flight) {
    let (_, game) = Journey::resume(Progress {
        place,
        ..Default::default()
    });
    (Run::new(place), game)
}

#[test]
fn both_trips_finish_with_one_slip_and_one_running_landing() {
    for place in [Place::Street, Place::Canal] {
        let (mut run, mut game) = exercise(place);
        let (mut bells, mut splits, mut recalls) = (0, 0, 0);
        let mut pilot = rehearsal::Pilot::default();
        for tick in 0..1440 {
            let input = pilot.input(&run, &game);
            let events = run.step(&mut game, input);
            splits += u8::from(events.split);
            recalls += u8::from(events.recall);
            assert_eq!(events.complete, run.complete());
            assert!(events.wall.is_none(), "{place:?} clipped a solid at {tick}");
            assert_eq!(events.rings & bells, 0);
            bells |= events.rings;
            if events.complete {
                break;
            }
        }
        assert!(
            run.complete(),
            "{place:?} gate {} at {:?}, target {:?}",
            run.next,
            game.pose.center(),
            run.target()
        );
        assert_eq!((splits, recalls), (1, 1));
        assert_eq!(bells.count_ones() as usize, run.count());
        assert_eq!(game.home(), 3);
        assert!(game.grounded());
        assert!(game.pose.horizontal_speed() > 2.);
        let ticks = run.ticks;
        for _ in 0..240 {
            let events = run.step(&mut game, Input::default());
            assert_eq!(events.rings, 0);
            assert!(!events.complete);
        }
        assert_eq!(run.ticks, ticks);
    }
}

#[test]
fn looking_around_does_not_start_the_clock() {
    let (mut run, mut game) = exercise(Place::Street);
    for _ in 0..800 {
        run.step(
            &mut game,
            Input {
                yaw: 1.4,
                ..Default::default()
            },
        );
    }
    assert_eq!(run.ticks, 0);
    run.step(
        &mut game,
        Input {
            movement: Vec2::Y,
            ..Default::default()
        },
    );
    assert_eq!(run.ticks, 1);
    assert_eq!(game.float_center(), Some(cart(run.age)));
    run.step(&mut game, Input::default());
    assert_eq!(run.ticks, 2);
}

#[test]
fn each_opening_fits_its_district() -> Result<(), &'static str> {
    for place in [Place::Street, Place::Canal] {
        let (run, game) = exercise(place);
        assert!(run.count() <= u8::BITS as usize);
        for i in 0..run.count() {
            let g = run.gate(i).ok_or("missing gate")?;
            assert!(g.normal.is_normalized());
            for x in [-1., 0., 1.] {
                for y in [-1., 0., 1.] {
                    let center = g.center
                        + (g.normal.cross(Vec3::Y) * x + Vec3::Y * y).normalize_or_zero()
                            * HOOP_RADIUS;
                    let feet = center - Vec3::Y * 1.02;
                    assert!(
                        game.court.solids.iter().all(|s| !s.blocks(feet, 1.85)),
                        "{place:?} gate {i} at {feet:?}"
                    );
                }
            }
        }
    }
    Ok(())
}

#[test]
fn miss_the_first_gate_skip_the_second_then_return_from_behind() {
    let (mut run, mut game) = exercise(Place::Canal);
    // Drift a few metres right. Pass outside the first ring, correct in time
    // for the bridge and go cleanly through the second before it lights.
    for tick in 0..213 {
        let movement = match tick {
            0..22 => Vec2::X,
            106..128 => Vec2::NEG_X,
            _ => Vec2::Y,
        };
        let e = run.step(
            &mut game,
            Input {
                movement,
                held: true,
                launch: tick == 0,
                ..Default::default()
            },
        );
        assert!(e.wall.is_none());
        assert_eq!(e.rings, 0);
    }
    assert!(game.pose.feet.z < CANAL[1].z && game.pose.feet.x.abs() < 0.2);
    assert_eq!(run.target(), CANAL[0]);
    let mut seen = 0;
    for _ in 0..160 {
        seen |= run
            .step(
                &mut game,
                Input {
                    movement: Vec2::NEG_Y,
                    held: true,
                    ..Default::default()
                },
            )
            .rings;
    }
    assert_eq!(seen, 1);
    assert_eq!(run.next, 1);
    assert_eq!(run.target(), CANAL[1]);
}

#[test]
fn running_alone_cannot_light_the_low_gates() {
    let (mut run, mut game) = exercise(Place::Canal);
    for _ in 0..420 {
        let e = run.step(
            &mut game,
            Input {
                movement: Vec2::Y,
                ..Default::default()
            },
        );
        assert_eq!(e.rings, 0);
        assert!(!e.complete);
    }
    assert!(game.pose.feet.z < CANAL[1].z);
    assert_eq!(run.next, 0);
}

#[test]
fn finish_requires_a_running_stride_with_every_group_home() {
    let (mut run, _) = exercise(Place::Canal);
    run.next = run.count();
    let mut game = Flight::at(
        run.finish().with_y(0.) + Vec3::Z * 3.,
        0.,
        run.place.court(),
    );
    let mut early = false;
    for tick in 0..120 {
        let input = Input {
            movement: if tick < 15 { Vec2::Y } else { Vec2::ZERO },
            launch: tick == 0,
            held: tick < 15,
            land: tick == 15,
            ..Default::default()
        };
        let e = run.step(&mut game, input);
        if game.grounded() && game.home() < 3 && game.pose.horizontal_speed() >= 2. {
            early = true;
        }
        assert!(game.pose.center().distance(run.finish()) < FINISH_RADIUS);
        assert!(!e.complete);
    }
    assert!(early);
    assert!(game.grounded() && game.home() == 3);
    for _ in 0..6 {
        run.step(
            &mut game,
            Input {
                movement: Vec2::Y,
                ..Default::default()
            },
        );
    }
    assert!(run.complete());
}

// Hold W and use only fully pressed arrow, climb and dive keys. Leave
// 22 ticks (183 ms) to respond to each gate before starting the next turn.
#[test]
fn a_late_arrow_turn_can_still_clear_the_boats() {
    use super::super::wrap;
    // Test the current arrow rate and the gentler rate used in the first build.
    for speed in [3., 2.6208] {
        let turn = speed * DT;
        for place in [Place::Street, Place::Canal] {
            let (mut run, mut game) = exercise(place);
            let mut yaw = 0.;
            let mut pilot = rehearsal::Pilot::default();
            let mut response = 0u8;
            let mut gate = 0;
            for tick in 0..1800 {
                if response == 0 {
                    gate = run.next;
                }
                let mut observed = run.clone();
                observed.next = gate;
                let line = observed.target() - game.pose.center();
                if response == 0 && line.with_y(0.).length() > 1.5 {
                    let delta = wrap((-line.x).atan2(-line.z) - yaw);
                    if delta.abs() >= turn * 0.52 {
                        yaw = wrap(yaw + delta.signum() * turn);
                    }
                }
                let mut input = pilot.input(&observed, &game);
                input.yaw = yaw;
                let e = run.step(&mut game, input);
                assert!(
                    e.wall.is_none(),
                    "{place:?} clipped a solid after gate {gate} at tick {tick}"
                );
                if e.complete {
                    break;
                }
                response = response.saturating_sub(1);
                if e.rings > 0 {
                    response = 22;
                }
            }
            assert!(
                run.complete(),
                "{place:?} at {speed} rad/s cleared {} gates without finishing",
                run.next
            );
        }
    }
}
