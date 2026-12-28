use super::*;

fn start(lead: f32, distance: f32) -> Attempt {
    let mut a = Attempt::new(Lesson::Sweep, lead);
    let point = a.ox.sweep_point(0.);
    a.game = Flight::at(point.with_y(0.) - Vec3::Z * distance, 0., a.game.court);
    for _ in 0..crate::flight::seconds(a.ox.duration()) {
        a.step(Input::default(), false);
    }
    assert_eq!(a.ox.phase, Phase::Sweep);
    a
}

#[test]
fn banking_around_the_opening_can_cross_from_the_other_side() {
    for lead in [1., -1.] {
        // Launch north of the bell, circle the long way around the
        // outside, then fly north through it without another split.
        let mut a = start(lead, 4.);
        let mut closest = f32::INFINITY;
        let mut passed = false;
        let mut rang = false;
        for t in 0..245 {
            let movement = match t {
                0..=35 => -Vec2::X * lead,
                36..=101 => -Vec2::Y,
                102..=126 => Vec2::X * lead,
                _ => Vec2::Y,
            };
            let e = a.step(
                Input {
                    launch: t == 0,
                    held: t < 166,
                    movement,
                    ..Default::default()
                },
                false,
            );
            if t < 152 {
                assert!(!e.crossed);
            }
            passed |= e.crossed;
            rang |= e.ring;
            closest = closest.min(a.game.pose.center().distance(a.ox.target()));
            if e.learned {
                break;
            }
        }
        assert!(
            closest < CLEAN && rang,
            "lead={lead} d={closest} rang={rang}"
        );
        assert!(passed && a.ox.lesson == Lesson::Final, "lead={lead}");
    }
}

#[test]
fn circling_just_outside_the_bronze_cannot_earn_a_crossing() {
    for lead in [1., -1.] {
        // A half-stick orbit cuts the old 2.1 m sphere while staying
        // outside the actual danger band on the ground.
        let mut a = start(lead, 7.);
        let mut crossed = false;
        let mut closest = f32::INFINITY;
        for t in 0..205 {
            let r = (a.game.pose.center() - a.ox.target()).with_y(0.);
            let tangent = Vec3::Y.cross(r.normalize_or_zero()) * lead;
            let radial = (r.length() - 2.05) * 2. + 0.24;
            let dir = (tangent - r.normalize_or_zero() * radial).normalize_or_zero();
            let movement = Vec2::new(dir.x, -dir.z) * 0.5;
            let e = a.step(
                Input {
                    launch: t == 0,
                    held: true,
                    movement,
                    ..Default::default()
                },
                false,
            );
            closest = closest.min(r.length());
            crossed |= e.crossed;
        }
        assert!(
            (SWEEP_RADIUS..2.1).contains(&closest),
            "lead={lead}, closest={closest}"
        );
        assert!(!crossed, "lead={lead}, closest={closest}");
    }
}

#[test]
fn turning_along_the_waist_is_different_from_carrying_the_mask_through_it() {
    for lead in [1., -1.] {
        // Both routes pass within half a metre of the waist. Bank five
        // ticks earlier and the mask is already travelling along the rim
        // when it would otherwise clear the plane.
        for cut in [42, 47] {
            let mut a = start(lead, 7.);
            let mut closest = f32::INFINITY;
            for t in 0..85 {
                let movement = if t < cut { -Vec2::Y } else { -Vec2::X * lead };
                a.step(
                    Input {
                        launch: t == 0,
                        held: true,
                        movement,
                        ..Default::default()
                    },
                    false,
                );
                closest = closest.min(a.game.pose.center().distance(a.ox.target()));
            }
            assert!(closest < 0.5);
            assert_eq!(a.ox.crossed, cut == 47, "lead={lead}, cut={cut}");
        }
    }
}

#[test]
fn even_a_fast_split_must_outlast_the_short_tap_before_inviting_recall() {
    use crate::flight::{Impulse, OPEN_TIME, seconds};
    let mut a = Attempt::new(Lesson::Charge, 1.);
    a.game = Flight::at(vec3(3., 0., START + 7.), 0., a.game.court);
    a.game.pose.velocity = Vec3::NEG_Z * 23.;
    for t in 0..seconds(OPEN_TIME) {
        a.step(
            Input {
                impulse: Impulse::Launch(1.),
                ..slip(usize::from(t), usize::MAX)
            },
            false,
        );
    }
    assert!(a.ox.is_set_up(a.game.pose));
    assert!(a.clone().step(Input::default(), false).short_call);
    assert!(!a.ox.release_now());
    a.step(slip(1, usize::MAX), false);
    assert!(a.ox.release_now());
}
