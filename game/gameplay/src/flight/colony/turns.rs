use super::*;
use crate::flight::Species;
use crate::flight::journey::Place;
use glam::Vec2;

fn pilot(t: u16, release: u16, recall: u16) -> Input {
    Input {
        held: t < recall,
        launch: t == 0,
        feint: t == 0,
        feint_held: t < release,
        movement: Vec2::X * 0.22 * f32::from(t == 8),
        hover: true,
        ..Input::default()
    }
}

fn ready(tight: bool) -> Flight {
    let mut g = Flight::at(Vec3::ZERO, 0., Court { solids: Vec::new() });
    g.allow_bend(true, tight);
    g
}

#[test]
fn a_tap_or_an_existing_strafe_still_sends_straight_immediately() {
    for (release, strafe) in [(0, false), (6, false), (60, false), (60, true)] {
        let mut g = ready(true);
        for t in 0..105 {
            let old = g.pose.flock[SCOUT];
            let e = g.step(Input {
                movement: Vec2::X * f32::from(strafe),
                ..pilot(t, release, 120)
            });
            assert_eq!(e.feint, t == 0);
            assert_eq!(g.feint_wing(), None);
            assert!(!g.feint_bent());
            if t == 0 {
                assert!(g.pose.flock[SCOUT].distance(old) > 0.23);
            }
        }
        assert!((g.pose.flock[SCOUT].z + 10.).abs() < 0.01);
    }
}

#[test]
fn a_fresh_wing_selects_one_arc_on_the_original_bearing_and_pitch() {
    for (tight, release, short) in [(false, 65, false), (true, 25, false), (true, 65, true)] {
        for side in [-1., 1.] {
            let mut g = ready(tight);
            let mut normal = g.clone();
            let mut arrivals = 0;
            let yaw = 1.6;
            let aim = Quat::from_rotation_y(yaw);
            let (reach, across) = if short { (6.6, 3.1) } else { (8., 2.) };
            let mut target = Vec3::ZERO;
            for t in 0..245 {
                let input = Input {
                    yaw: if t == 0 { yaw } else { -1.1 },
                    lift: if t == 0 { 0.3 } else { 0. },
                    movement: Vec2::X
                        * side
                        * match t {
                            8 => 0.22,
                            80..=92 => -0.22,
                            _ => 0.,
                        },
                    ..pilot(t, release, 115)
                };
                let last = g.pose.flock[SCOUT];
                let e = g.step(input);
                normal.step(Input {
                    feint: false,
                    ..input
                });
                assert_eq!(g.pose.feet, normal.pose.feet);
                assert_eq!(e.feint, t == 0);
                assert_eq!(e.recall, t == 115);
                arrivals += e.wings;
                assert_eq!(g.feint_bent(), (release..115).contains(&t));
                assert_eq!(
                    g.feint_wing(),
                    (8..release)
                        .contains(&t)
                        .then_some((side, tight && t >= 48))
                );
                if t == 0 {
                    target = aim * vec3(side * across, 2. + 1.2 * reach / 10., -reach);
                }
                if t < 115 {
                    let at = g.pose.flock[SCOUT];
                    assert!(at.distance(last) <= 29. * DT + 0.0001);
                    assert!(!g.homing(SCOUT));
                    if t < release {
                        assert!((aim.inverse() * at).x.abs() < 0.001);
                    } else {
                        assert!(
                            g.feint_target()
                                .is_some_and(|goal| goal.distance(target) < 0.001)
                        );
                    }
                    if t > release + 30 {
                        assert!(at.distance(target) < 0.001);
                    }
                }
            }
            assert_eq!((g.home(), arrivals), (3, 3));
        }
    }
}

#[test]
fn one_call_retracts_the_scout_before_release_mid_arc_or_at_the_endpoint() {
    for recall in [18, 36, 80] {
        let mut g = ready(true);
        g.groups[SCOUT] = Species::Beetle;
        let mut home = 0;
        for t in 0..200 {
            let before = g.pose;
            let e = g.step(pilot(t, 25, recall));
            if t == recall {
                assert!(e.recall && !g.feint_bent());
                assert_eq!(g.recalled_bend(before).is_some(), recall == 80);
            }
            if t >= recall {
                assert!(g.feint_group().is_none() && g.feint_wing().is_none());
            }
            home += e.wings;
        }
        assert_eq!((g.home(), home), (3, 3));
    }
}

#[test]
fn the_same_post_can_be_rounded_or_block_a_directed_turn() {
    for (x, blocked) in [(0., false), (-2., true)] {
        let mut g = Flight::at(vec3(x, 0., 8.4), 0., Place::Aviary.court());
        g.allow_bend(true, false);
        let mut end = Vec3::ZERO;
        for t in 0..240 {
            let before = g.pose;
            let e = g.step(pilot(t, 24, 98));
            let at = g.pose.flock[SCOUT];
            assert!(
                g.routes
                    .post
                    .is_some_and(|post| post.clearance(before.flock[SCOUT], at, 0.) == 1.)
            );
            if t == 65 {
                end = at;
                assert_eq!(g.feint_bent(), !blocked);
                assert_eq!(g.feint_visible(), !blocked);
                let goal = vec3(x + 2., 2., 0.4);
                assert_eq!(at.distance(goal) < 0.01, !blocked);
            }
            if (65..98).contains(&t) {
                assert_eq!(at, end);
            }
            if e.recall {
                assert_eq!(g.recalled_bend(before).is_some(), !blocked);
            }
        }
        assert_eq!(g.home(), 3);
    }
}
