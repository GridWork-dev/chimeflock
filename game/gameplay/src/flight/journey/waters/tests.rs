use super::*;
use crate::flight::{
    Impulse, Input,
    journey::{CarpReel, Progress},
};
use glam::{Vec2, vec2};

fn visit(feet: Vec3) -> (Journey, Flight) {
    let (n, _) = CarpReel::start();
    let (n, g) = Journey::resume(Progress {
        finished: true,
        upstream: true,
        ..n.progress
    });
    assert!(n.progress.valid());
    (n, Flight::at(feet, 0., g.court))
}

fn to(from: Vec3, goal: Vec3) -> Vec2 {
    let d = goal - from;
    vec2(d.x, -d.z).clamp_length_max(1.)
}

#[test]
fn a_sleeve_needs_the_second_tap_and_a_real_flight_back() {
    for (strike, launch, success) in [(90, 140, false), (124, 0, false), (124, 130, true)] {
        let foot = Weaver::default().foot();
        let (mut n, mut g) = visit(foot);
        let mut checks = 0;
        let mut answers = 0;
        let mut through = false;
        let mut call = false;
        for t in 1..=280 {
            let input = Input {
                launch: t == launch,
                impulse: if t == launch {
                    Impulse::Launch(0.)
                } else {
                    Impulse::None
                },
                held: launch > 0 && t >= launch && t < launch + 20,
                ..Input::default()
            };
            let tick = n.step(&mut g, input, t == strike);
            checks += usize::from(tick.outing == Some(OutingCue::Thread));
            answers += usize::from(tick.outing == Some(OutingCue::Weaver));
            through |= n.waters.weaver.through();
            call |= tick.flight.recall;
            if tick.outing == Some(OutingCue::Weaver) {
                assert!(call && through && (0..3).any(|i| g.homing(i)));
            }
        }
        assert_eq!(checks, usize::from(strike == 124));
        assert_eq!(
            (answers, n.progress.outing.weaver),
            (usize::from(success), success),
            "strike {strike} launch {launch} feet {:?} {:?}",
            g.pose.feet,
            n.waters.weaver
        );
        assert_eq!(n.mask, 3);
    }
}

#[test]
fn straight_scout_can_draw_once_and_only_an_open_return_frees_the_light() {
    for (release, fly, success) in [(84, false, false), (210, true, true), (500, false, false)] {
        let start = LOOM.with_y(0.) + vec3(1.65, 0., -8.76);
        let (mut n, mut g) = visit(start);
        let direction = n.waters.weaver.loose_post() - start;
        let mut turns = 0;
        let mut spills = 0;
        let mut answers = 0;
        for t in 1..=500 {
            let travel = fly && (128..release).contains(&t);
            let i = Input {
                launch: t == 1,
                held: t < release,
                feint: t == 10,
                yaw: if t == 10 {
                    (-direction.x).atan2(-direction.z)
                } else {
                    0.
                },
                hover: !travel,
                movement: if travel {
                    to(g.pose.feet, LOOM + Vec3::X * 1.57)
                } else {
                    Vec2::ZERO
                },
                ..Input::default()
            };
            let tick = n.step(&mut g, i, false);
            turns += usize::from(tick.outing == Some(OutingCue::Thread));
            spills += usize::from(tick.outing == Some(OutingCue::Spill));
            if tick.outing == Some(OutingCue::Weaver) {
                assert!(g.homing(2));
                answers += 1;
            }
        }
        assert_eq!(turns, 1, "release {release}");
        assert_eq!(
            (answers, n.progress.outing.weaver),
            (usize::from(success), success),
            "release {release} spills {spills} {:?} {:?}",
            g.pose.feet,
            n.waters.weaver
        );
        if release == 84 {
            assert_eq!(spills, 1);
            assert!(g.grounded() && g.home() == 3);
        }
    }
}

#[test]
fn a_low_collision_spills_once_and_the_high_lane_is_untouched() {
    for high in [false, true] {
        let start = LOOM.with_y(if high { 7. } else { 0. }) - Vec3::Z * 3.8;
        let (mut n, mut g) = visit(start);
        let mut spills = 0;
        let mut calls = 0;
        for t in 0..180 {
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
            spills += usize::from(tick.outing == Some(OutingCue::Spill));
            calls += usize::from(tick.flight.recall);
        }
        assert_eq!((spills, calls), if high { (0, 0) } else { (1, 1) });
        assert_eq!(g.grounded() && g.home() == 3, !high);
        assert!(!n.progress.outing.weaver);
    }
}

#[test]
fn singing_requires_a_low_scout_and_a_return_through_the_paper() {
    for (scout, direction, win) in [(false, 1., false), (true, -1., false), (true, 1., true)] {
        let (mut n, mut g) = visit(PAPER.with_y(0.) - Vec3::Z * 5.55);
        let mut songs = 0;
        for t in 0..210 {
            let position = g.pose.feet;
            let tick = n.step(
                &mut g,
                Input {
                    launch: t == 0,
                    held: t < 88,
                    feint: scout && t == 9,
                    yaw: if t == 9 { std::f32::consts::PI } else { 0. },
                    movement: if (35..88).contains(&t) {
                        to(position, PAPER - Vec3::Z * direction * 1.43)
                    } else {
                        Vec2::ZERO
                    },
                    hover: t < 35,
                    ..Input::default()
                },
                false,
            );
            if tick.outing == Some(OutingCue::Song) {
                assert!(g.homing(2));
                songs += 1;
            }
        }
        assert_eq!(
            (songs, n.progress.outing.song),
            (usize::from(win), win),
            "scout {scout} direction {direction} at {:?}",
            g.pose.feet
        );
    }
}

#[test]
fn only_the_escorted_carp_can_lift_the_fish_and_the_tail_answers_later() {
    for (upstream, escort, finished) in [
        (true, false, true),
        (false, false, true),
        (true, true, true),
        (false, true, true),
        (false, true, false),
    ] {
        let (mut n, mut g) = Journey::resume(Progress {
            upstream,
            finished,
            ..CarpReel::start().0.progress
        });
        let mut reel = CarpReel::default();
        if escort {
            for _ in 0..CarpReel::TICKS {
                let input = reel.input(&n, &g);
                n.step(&mut g, input, false);
            }
            assert_eq!(n.carp.phase(), CarpPhase::Trusted);
        }
        let mut answers = 0;
        for _ in 0..965 {
            // Return under the bridge first. Stop at the child's mark,
            // without running past it to compensate for the trailing carp.
            let destination = if g.pose.feet.z < 2. {
                Vec3::Z * 4.
            } else {
                FISH
            };
            let movement = to(g.pose.feet, destination);
            let tick = n.step(
                &mut g,
                Input {
                    movement,
                    ..Input::default()
                },
                false,
            );
            if n.waters.chase == Some(0.) {
                assert_eq!(n.carp.phase(), CarpPhase::Trusted);
                assert!(n.carp.position().distance(FISH) < 2.35);
                assert!(!n.progress.outing.fish);
            }
            if tick.outing == Some(OutingCue::Fish) {
                assert!(n.waters.chase.is_some_and(|age| age >= BREACH));
                answers += 1;
            }
        }
        assert_eq!(
            (answers, n.progress.outing.fish),
            (usize::from(escort && finished), escort && finished),
            "upstream {upstream}, escort {escort}, finished {finished}, mask {:?}, carp {:?}",
            g.pose.center(),
            n.carp.position()
        );
        assert!(g.pose.feet.distance(FISH.with_y(0.)) < 0.1);
    }
}

#[test]
fn cut_under_the_eave_then_bank_and_land_on_the_actual_tiles() {
    for (start, climb, run, win) in [
        (CROWN, 1., true, false),
        (CROWN.with_y(0.), 0., true, false),
        (CROWN, 0., false, false),
        (CROWN, 0., true, true),
    ] {
        let (mut n, mut g) = visit(start);
        let mut crossed = (false, false);
        let mut answers = 0;
        let mut released = false;
        for t in 0..250 {
            let p = g.pose.feet;
            let roof = n.waters.roof;
            let (aim, lift) = match roof {
                Roof::Sign(_) => (SIGN, 0.33),
                Roof::Tiles(_) => (BALCONY, 0.),
                _ => (EDGE + Vec3::X, climb),
            };
            if matches!(roof, Roof::Tiles(_)) && p.x > 19.7 {
                released = true;
            }
            let input = Input {
                launch: t == 0,
                held: !released,
                lift,
                land: released && run,
                movement: if !released {
                    to(p, aim)
                } else if run {
                    Vec2::X
                } else {
                    Vec2::ZERO
                },
                ..Input::default()
            };
            let tick = n.step(&mut g, input, false);
            crossed.0 |= matches!(n.waters.roof, Roof::Sign(_));
            crossed.1 |= matches!(n.waters.roof, Roof::Tiles(_));
            if tick.outing == Some(OutingCue::Roof) {
                assert!(g.grounded() && tick.flight.impact > 0.);
                assert_eq!(crossed, (true, true));
                answers += 1;
            }
        }
        assert_eq!(
            (answers, n.progress.outing.roof),
            (usize::from(win), win),
            "start {start:?} climb {climb} run {run} crossed {crossed:?} {:?} {:?}",
            g.pose.feet,
            n.waters.roof
        );
    }
}

#[test]
fn waiting_beside_the_paper_is_not_a_crossing() {
    let (mut n, mut g) = visit(PAPER.with_y(0.) - Vec3::Z * 1.88);
    let mut passed = false;
    for t in 0..220 {
        n.step(
            &mut g,
            Input {
                launch: t == 0,
                held: t < 84,
                hover: true,
                feint: t == 9,
                yaw: if t == 9 { std::f32::consts::PI } else { 0. },
                ..Input::default()
            },
            false,
        );
        passed |= n.waters.through_paper();
    }
    assert!(passed);
    assert!(!n.progress.outing.song);
}

#[test]
fn a_long_landing_still_catches_the_lower_awning() {
    let (mut n, mut g) = visit(LOWER + Vec3::Y * 1.95);
    n.waters.roof = Roof::Tiles(58);
    let landed = (0..100).any(|_| n.step(&mut g, Input::default(), false).flight.impact > 0.);
    assert!(landed, "no contact at {:?}", g.pose.feet);
    assert!(!n.progress.outing.roof);
    assert!(g.rounding_shoulder());
    assert!(g.pose.velocity.dot((CROWN - g.pose.feet).normalize()) > 8.);
}

#[test]
fn flying_under_the_hem_without_answering_a_tap_cannot_free_the_knot() {
    let start = LOOM.with_y(0.) + vec3(-1.56, 0., -5.2);
    let (mut n, mut g) = visit(start);
    let mut crossed_open = false;
    let mut launched = false;
    let mut recalling = false;
    for _ in 0..480 {
        let exposed = n.waters.weaver.exposed();
        let launch = exposed && !launched;
        launched |= launch;
        let d = g.pose.center() - LOOM;
        recalling |= crossed_open && d.z > 1.8;
        let held = launched && !recalling;
        let input = Input {
            launch,
            held,
            movement: if held {
                to(g.pose.feet, LOOM + vec3(-1.56, 0., 3.5))
            } else {
                Vec2::ZERO
            },
            ..Input::default()
        };
        let tick = n.step(&mut g, input, false);
        let d = g.pose.center() - LOOM;
        crossed_open |= n.waters.weaver.exposed()
            && d.z.abs() < 1.56
            && d.x * n.waters.weaver.side() < -0.12
            && g.slipping();
        assert!(!n.waters.weaver.through());
        assert_ne!(tick.outing, Some(OutingCue::Weaver));
        if recalling && g.home() == 3 {
            break;
        }
    }
    assert!(crossed_open);
    assert!(!n.progress.outing.weaver);
}
