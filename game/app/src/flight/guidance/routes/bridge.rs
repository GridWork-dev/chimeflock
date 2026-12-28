use super::{CarpReel, Chapter, Flight, HZ, Key, Lead, Session, Vec3, tap};
use cf_gameplay::flight::{Kind, RADIUS, journey::waters::PAPER};

mod quay;

#[test]
fn stepping_away_from_the_pier_keeps_the_paper_within_reach() {
    let (n, g) = CarpReel::start();
    let mut pose = g.pose;
    pose.feet = Vec3::new(-4.5, 0., 0.1);
    assert!(super::super::approach(&n, pose, PAPER).is_none());
}

#[test]
fn a_low_approach_clears_both_piers_even_on_oblique_bearings() {
    use cf_gameplay::flight::journey::{DOCK, FERRY, GATE, waters::FISH};
    let (n, g) = CarpReel::start();
    let mut pose = g.pose;
    let post = n.waters.weaver.loose_post();
    let foot = n.waters.weaver.foot();
    for x in [7.4, 8.2, 12., 16., 19.] {
        for side in [-1., 1.] {
            for z in [-3.2, -2.4, -0.1, 0., 0.1, 2.4, 3.2] {
                pose.feet = Vec3::new(side * x, 0., z);
                for goal in [PAPER, DOCK, FERRY, GATE, FISH, foot, post] {
                    let to = super::super::approach(&n, pose, goal)
                        .and_then(|turn| turn.target)
                        .unwrap_or(goal);
                    for wall in &n.scenery.solids {
                        if wall.kind == Kind::Pier && wall.min.z < 0. && wall.max.z > 0. {
                            assert!(
                                wall.clearance(pose.center(), to, RADIUS) == 1.,
                                "from {:?} to {goal:?} via {to:?}",
                                pose.feet
                            );
                        }
                    }
                }
            }
        }
    }
}

fn from_quay(start: Vec3, fly: bool) -> Session {
    approach(start, fly, Lead::Song, Chapter::Start)
}

fn positioned(start: Vec3, pin: Lead, chapter: Chapter) -> Session {
    let mut p = CarpReel::start().0.progress;
    p.finished = true;
    p.outing.pin = pin;
    p.outing.chapter = chapter;
    assert!(p.valid());
    let mut s = Session::default();
    s.resume_journey(p);
    s.game = Flight::at(start, 0., s.game.court);
    s
}

fn approach(start: Vec3, fly: bool, pin: Lead, chapter: Chapter) -> Session {
    let mut s = positioned(start, pin, chapter);
    tap(&mut s, Key::Tab);
    for _ in 0..150 {
        s.advance(1. / f64::from(HZ), 1.6, |_, _, _| {});
    }
    assert!(!s.camera.following());
    if fly {
        tap(&mut s, Key::ShiftLeft);
    } else {
        s.key(Key::KeyW, true);
    }
    s
}

#[test]
fn the_first_mark_on_either_quay_clears_the_near_pier_without_steering() {
    let mut failures = Vec::new();
    for x in [12., -12.] {
        for z in [0.1, -0.1] {
            let start = Vec3::new(x, 0., z);
            for fly in [true, false] {
                let mut s = from_quay(start, fly);
                let first = s.focus_point().unwrap_or_default();
                let mut clear = true;
                let mut reached = false;
                for _ in 0..256 {
                    s.advance(1. / f64::from(HZ), 1.6, |_, _, _| {});
                    let feet = s.game.pose.feet;
                    clear &= s.game.court.solids.iter().all(|solid| {
                        solid.kind != Kind::Pier
                            || !solid.over(feet, RADIUS + 0.10)
                            || solid.min.y > 0.
                    });
                    if (feet - first).with_y(0.).length() < 0.3 {
                        reached = true;
                        break;
                    }
                }
                let intact = s.night.as_ref().is_some_and(|n| n.mask == 3);
                if !clear || !reached || !intact {
                    failures.push((start, fly, first, clear, reached, intact));
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "start, flying, mark, clear, reached, intact: {failures:?}"
    );
}

#[test]
fn following_the_marks_to_the_paper_does_not_repeat_a_turn() {
    for x in [12., -12.] {
        for z in [0.1, -0.1] {
            for fly in [true, false] {
                let start = Vec3::new(x, 0., z);
                let mut s = from_quay(start, fly);
                let mut marks = vec![s.focus_point().unwrap_or_default()];
                for _ in 0..420 {
                    if s.game.pose.center().distance(PAPER) < 2.1 {
                        break;
                    }
                    if let Some(to) = s.focus_point()
                        && marks.last() != Some(&to)
                    {
                        assert!(
                            !marks.contains(&to),
                            "oscillating from {start:?}: {marks:?} -> {to:?}"
                        );
                        marks.push(to);
                        tap(&mut s, Key::Tab);
                    }
                    s.advance(1. / f64::from(HZ), 1.6, |_, _, _| {});
                }
                assert!(s.night.as_ref().is_some_and(|n| n.mask == 3));
                assert!(
                    marks.last() == Some(&PAPER) && s.game.pose.center().distance(PAPER) < 2.1,
                    "from {start:?}, flying={fly}, {:?} via {marks:?}",
                    s.game.pose.feet
                );
            }
        }
    }
}

#[test]
fn west_quay_focus_clears_the_side_pier_for_the_seat_and_boat() {
    let from = Vec3::new(-15.94, 0., 2.84);
    for chapter in [Chapter::Ticket, Chapter::Landing] {
        for fly in [false, true] {
            let mut s = approach(from, fly, Lead::Story, chapter);
            let mark = s.focus_point().unwrap_or_default();
            assert_eq!(
                s.game
                    .court
                    .camera_limit(s.game.pose.center(), mark, RADIUS),
                1.,
                "{chapter:?}: {mark:?}"
            );
            let reached = (0..650).any(|_| {
                s.advance(1. / f64::from(HZ), 1.6, |_, _, _| {});
                s.night.as_ref().is_some_and(|n| {
                    n.mask == 3
                        && if chapter == Chapter::Ticket {
                            n.progress.outing.chapter == Chapter::Landing
                        } else {
                            n.at_boat(s.game.pose)
                        }
                })
            });
            assert!(
                reached,
                "{chapter:?}, flying={fly}, ended at {:?}",
                s.game.pose.feet
            );
        }
    }
}

#[test]
fn fast_boat_marks_advance_once_even_with_a_quarter_second_to_bank() {
    for (x, z, lag) in [(-12., -2.4, 30), (-9., -3.8, 30), (12., -2.4, 0)] {
        let from = Vec3::new(x, 0., z);
        let mut s = approach(from, true, Lead::Story, Chapter::Landing);
        let mut marks = vec![s.focus_point()];
        let mut delay = 0;
        let reached = (0..480).any(|_| {
            if marks.last() != Some(&s.focus_point()) {
                delay += 1;
                if delay > lag {
                    marks.push(s.focus_point());
                    tap(&mut s, Key::Tab);
                    delay = 0;
                }
            } else {
                delay = 0;
            }
            s.advance(1. / f64::from(HZ), 1.6, |_, _, _| {});
            assert!(
                s.night.as_ref().is_some_and(|n| n.mask == 3),
                "from {from:?} via {marks:?}"
            );
            s.night.as_ref().is_some_and(|n| n.at_boat(s.game.pose))
        });
        assert!(reached, "from {from:?} via {marks:?}");
        assert!(
            marks
                .iter()
                .enumerate()
                .all(|(i, m)| !marks[..i].contains(m)),
            "from {from:?} via {marks:?}"
        );
    }
}

#[test]
fn steering_or_looking_away_cancels_the_requested_bank() {
    for aim in [true, false] {
        let mut s = approach(
            Vec3::new(-15.94, 0., 2.84),
            false,
            Lead::Story,
            Chapter::Landing,
        );
        if aim {
            s.turn(glam::vec2(-0.035, 0.));
        } else {
            s.key(Key::KeyA, true);
            for _ in 0..5 {
                s.advance(1. / f64::from(HZ), 1.6, |_, _, _| {});
            }
            s.key(Key::KeyA, false);
        }
        let yaw = s.camera.yaw;
        for _ in 0..130 {
            s.advance(1. / f64::from(HZ), 1.6, |_, _, _| {});
        }
        assert_eq!(s.focus_point(), Some(super::DOCK));
        assert_eq!(
            s.camera.yaw, yaw,
            "a cancelled turn resumed, manual aim={aim}"
        );
    }
}

#[test]
fn focus_as_the_first_pad_input_keeps_the_bend_to_the_ferry() {
    use crate::flight::input::Action;
    let mut s = positioned(Vec3::new(-15.94, 0., 2.84), Lead::Story, Chapter::Landing);
    s.pad = true;
    s.queue(Action::Recenter, 0.);
    for _ in 0..150 {
        s.advance(1. / f64::from(HZ), 1.6, |_, _, _| {});
    }
    s.queue(Action::Axis(gilrs::Axis::LeftStickY, 1.), 0.);
    assert!(
        (0..650).any(|_| {
            s.advance(1. / f64::from(HZ), 1.6, |_, _, _| {});
            s.night
                .as_ref()
                .is_some_and(|n| n.mask == 3 && n.at_boat(s.game.pose))
        }),
        "ended at {:?}",
        s.game.pose.feet
    );
}
