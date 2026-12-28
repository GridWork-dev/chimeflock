//! Each favor uses a different piece of the ordinary movement chain.
use cf_gameplay::flight::{
    Flight, Input,
    ceremony::Lesson,
    journey::{Favor, Journey, KITE, Place, Progress, lotus},
};
use glam::{Vec2, Vec3, vec2};

fn visit(place: Place, upstream: bool) -> (Journey, Flight) {
    let p = Progress {
        place,
        upstream,
        fitted: true,
        through: place != Place::Aviary,
        wins: u16::from(place != Place::Aviary),
        lesson: if place == Place::Aviary {
            Lesson::Charge
        } else {
            Lesson::Final
        },
        ..Progress::default()
    };
    assert!(p.valid());
    Journey::resume(p)
}

fn going(delta: Vec3, held: bool) -> Input {
    Input {
        movement: vec2(delta.x, -delta.z).normalize_or_zero(),
        held,
        ..Input::default()
    }
}

#[test]
fn free_the_kite_by_climbing_through_its_tail() {
    for high in [false, true] {
        let (mut n, mut g) = visit(Place::Aviary, false);
        let mut earned = 0;
        let mut passed = false;
        for tick in 0..260 {
            let d = KITE - g.pose.center();
            let input = Input {
                lift: if high { (d.y * 0.4).clamp(-1., 1.) } else { 0. },
                launch: tick == 0,
                ..going(d.with_z(d.z.min(-1.)), true)
            };
            let t = n.step(&mut g, input, false);
            if t.favor == Some(Favor::Kite) {
                earned += 1;
                assert!(g.slipping() && g.pose.center().distance(KITE) < 1.5);
            }
            passed |= g.pose.feet.z < KITE.z - 3.;
        }
        assert!(passed);
        assert_eq!(earned, u8::from(high));
        assert_eq!(n.favors.kite.is_some(), high);
        assert!(!n.progress.opened());
    }
}

#[test]
fn light_the_canal_with_real_returning_wings_in_either_direction() {
    for upstream in [false, true] {
        for release in [false, true] {
            let (mut n, mut g) = visit(Place::Canal, upstream);
            let original = n.progress;
            let at = lotus(upstream);
            let mut earned = 0;
            for tick in 0..240 {
                let held = !release || g.pose.feet.z * at.z.signum() < 4.5;
                let input = Input {
                    launch: tick == 0,
                    ..going(at, held)
                };
                let t = n.step(&mut g, input, false);
                if t.favor == Some(Favor::Lotus) {
                    assert!(n.river_echo && !held);
                    assert!((0..3).any(|i| g.homing(i)));
                    earned += 1;
                }
            }
            assert!(g.pose.feet.z * at.z.signum() > 9.);
            assert_eq!(earned, u8::from(release));
            assert_eq!(n.favors.lotus.is_some(), release);
            assert_eq!(n.progress, original);
        }
    }
}

#[test]
fn three_footfalls_beside_the_procession_earn_a_single_salute() {
    let (mut n, mut g) = visit(Place::Square, false);
    // Approach the procession from the east after re-entering by the arch.
    let mut steps = Vec::new();
    let mut close = false;
    for _ in 0..1100 {
        let delta = n.parade() + 4.4 * Vec3::X - g.pose.feet;
        let t = n.step(&mut g, going(delta, false), false);
        if let Some(Favor::Pace(index)) = t.favor {
            assert!(t.flight.step && g.grounded());
            assert!(g.pose.feet.distance(n.parade()) < 7.);
            steps.push(index);
        }
        close |= g.pose.feet.distance(n.parade()) < 7.;
    }
    assert!(close);
    assert_eq!(steps, [1, 2, 3]);
    assert!(n.favors.salute.is_some());
    let p = n.progress;
    let (mut again, mut g) = Journey::resume(p);
    assert_eq!(again.favors.steps, 0);
    for _ in 0..3200 {
        let t = again.step(
            &mut g,
            Input {
                movement: Vec2::ZERO,
                ..Input::default()
            },
            false,
        );
        assert_eq!(t.favor, None);
    }
    assert_eq!(again.progress, p);
}
