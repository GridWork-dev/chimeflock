use super::*;
use crate::flight::{
    Flight, Input,
    ceremony::Lesson,
    journey::waters::{BALCONY, CROWN, LOOM, Roof},
};
use glam::Vec2;

fn canal(feet: Vec3) -> (Journey, Flight) {
    let progress = Progress {
        place: Place::Canal,
        lesson: Lesson::Final,
        fitted: true,
        through: true,
        trusted: true,
        finished: true,
        wins: 1,
        ..Progress::default()
    };
    let (n, g) = Journey::resume(progress);
    (n, Flight::at(feet, 0., g.court))
}

#[test]
fn the_south_exit_returns_a_ferry_passenger_to_the_gardens() {
    let (mut n, mut g) = canal(Place::Canal.spawn(false).0);
    for _ in 0..160 {
        n.step(
            &mut g,
            Input {
                movement: Vec2::NEG_Y,
                ..Input::default()
            },
            false,
        );
        if n.progress.place == Place::Garden {
            break;
        }
    }
    assert_eq!(n.progress.place, Place::Garden);
    assert!(n.progress.valid());
}

#[test]
fn the_unlocked_crossing_keeps_the_tailwind_without_new_misses_or_prizes() {
    let (mut n, mut g) = canal(CROWN);
    n.progress.outing.roof = true;
    for t in 0..95 {
        let tick = n.step(
            &mut g,
            Input {
                launch: t == 0,
                held: true,
                movement: Vec2::X,
                lift: 1.,
                ..Input::default()
            },
            false,
        );
        assert_eq!(n.waters.roof, Roof::Idle);
        assert!(!matches!(
            tick.outing,
            Some(OutingCue::Miss | OutingCue::Roof)
        ));
    }
    let tiles = Place::Canal
        .court()
        .floor(BALCONY.with_y(15.), crate::flight::RADIUS, 0.);
    let (mut n, mut g) = canal(BALCONY.with_y(tiles));
    assert!(g.grounded());
    n.progress.outing.roof = true;
    let mut speed = 0_f32;
    for t in 0..80 {
        n.step(
            &mut g,
            Input {
                launch: t == 0,
                held: true,
                movement: Vec2::NEG_X,
                ..Input::default()
            },
            false,
        );
        speed = speed.max(g.pose.horizontal_speed());
    }
    assert!(speed > 22., "wind reached {speed}");
}

#[test]
fn a_roof_timeout_does_not_swallow_the_call_that_ends_a_low_flight() {
    let (mut n, mut g) = canal(LOOM.with_y(0.) - Vec3::Z * 3.8);
    let mut spills = 0;
    let mut calls = 0;
    for t in 0..180 {
        // End the optional roof timer on the same tick as a low crossing.
        n.waters.roof = Roof::Sign(205);
        let tick = n.step(
            &mut g,
            Input {
                launch: t == 0,
                held: spills == 0,
                movement: if t < 50 { -Vec2::Y } else { Vec2::ZERO },
                ..Input::default()
            },
            false,
        );
        assert_eq!(tick.spilled, tick.outing == Some(OutingCue::Spill));
        if tick.spilled {
            spills += 1;
        }
        calls += usize::from(tick.flight.recall);
    }
    assert_eq!((spills, calls), (1, 1));
    assert!(!g.slipping() && g.home() == 3);
}

#[test]
fn a_weaver_spill_is_not_a_late_roof_miss_or_a_lost_reward() {
    use crate::flight::journey::waters::BREACH;
    for fish in [false, true] {
        let (mut n, mut g) = canal(LOOM.with_y(0.) - Vec3::Z * 3.8);
        let mut spilled = false;
        for t in 0..90 {
            if t == 1 {
                n.waters.roof = Roof::Sign(0);
            }
            let input = Input {
                launch: t == 0,
                held: !spilled,
                movement: if t < 50 { -Vec2::Y } else { Vec2::ZERO },
                ..Input::default()
            };
            // Arrange for the timer to finish on the exact collision tick.
            if fish && !spilled && n.clone().step(&mut g.clone(), input, false).spilled {
                n.waters.chase = Some(BREACH);
            }
            let tick = n.step(&mut g, input, false);
            if tick.spilled {
                spilled = true;
                assert_eq!(n.progress.outing.fish, fish);
                let event = if fish {
                    OutingCue::Fish
                } else {
                    OutingCue::Spill
                };
                assert_eq!(tick.outing, Some(event));
            } else if spilled {
                assert_ne!(tick.outing, Some(OutingCue::Miss));
                assert_eq!(n.waters.roof, Roof::Idle);
            }
        }
        assert!(spilled);
    }
}
