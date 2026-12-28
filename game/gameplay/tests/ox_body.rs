//! The guardian occupies the same space on the opening beats and on parade.
use cf_gameplay::flight::{
    Flight, Input,
    ceremony::{Ceremony, Lesson, Phase},
    journey::{Journey, Place, Progress},
};
use glam::{Vec2, vec3};

#[test]
fn a_runner_rounds_the_shoulder_but_a_slip_can_pass_through() {
    for side in [-1., 1.] {
        for slip in [false, true] {
            let mut ox = Ceremony::new(Lesson::Charge, side);
            let mut game = Flight::at(vec3(0.3 * side, 0., -6.7), 0., Place::Square.court());
            let mut closest = f32::INFINITY;
            for t in 0..104 {
                ox.prepare(&mut game);
                let before = game.pose;
                let e = game.step(Input {
                    launch: slip && t == 0,
                    held: slip,
                    movement: Vec2::Y,
                    ..Input::default()
                });
                let result = ox.step(&mut game, before, e, false);
                assert!(!result.hit && e.wall.is_none());
                assert_eq!(ox.phase, Phase::Tell);
                let d = (game.pose.feet - ox.origin()).with_y(0.);
                closest = closest.min(d.length());
            }
            if slip {
                assert!(closest < 0.4);
            } else {
                assert!(closest > 1.9, "runner reached {closest} m from the centre");
                assert!(game.pose.feet.x * side > 1.9);
                assert!(game.pose.feet.z < ox.origin().z, "stuck head-on");
                assert_eq!(game.pose.flock, [game.pose.center(); 3]);
            }
        }
    }
}

#[test]
fn gathering_beneath_the_ribs_moves_out_without_a_snap() {
    let mut ox = Ceremony::default();
    let mut game = Flight::at(vec3(0.15, 0., -8.2), 0., Place::Square.court());
    let mut inside = false;
    for t in 0..100 {
        ox.prepare(&mut game);
        let before = game.pose;
        let e = game.step(Input {
            launch: t == 0,
            held: t < 15,
            movement: if t < 17 { Vec2::Y } else { Vec2::ZERO },
            ..Input::default()
        });
        let result = ox.step(&mut game, before, e, false);
        assert!(!result.hit && !result.ring);
        let d = (game.pose.feet - ox.origin()).with_y(0.).length();
        inside |= game.home() < 3 && d < 0.6;
        assert!((game.pose.feet.x - before.feet.x).abs() < 0.12);
    }
    assert!(inside && game.grounded());
    // The Ox is stepping ahead. The rear of its flank curves away as
    // the mask emerges, leaving the runner a little behind the ribs.
    assert!(game.pose.feet.x > 1.9 && game.pose.feet.distance(ox.origin()) > 2.);
}

#[test]
fn following_the_procession_cannot_put_a_runner_inside_the_ox() {
    let (mut n, mut g) = Journey::resume(Progress {
        fitted: true,
        through: true,
        place: Place::Square,
        wins: 1,
        lesson: Lesson::Final,
        ..Progress::default()
    });
    let mut closest = f32::INFINITY;
    for _ in 0..1800 {
        let delta = n.parade() - g.pose.feet;
        let before = g.pose.feet;
        let i = Input {
            movement: Vec2::new(delta.x, -delta.z).clamp_length_max(1.),
            ..Input::default()
        };
        let e = n.step(&mut g, i, false);
        assert!(n.ox.is_none() && e.flight.wall.is_none() && n.mask == 3);
        let d = (n.parade() - g.pose.feet).with_y(0.);
        closest = closest.min(d.length());
        assert!(before.distance(g.pose.feet) < 0.15);
    }
    assert!(
        (1.9..3.2).contains(&closest),
        "runner reached {closest} m from the procession"
    );
    assert_eq!(n.progress.place, Place::Square);
}
