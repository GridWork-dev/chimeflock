use super::{Chapter, HZ, Key, Lead, Session, Vec3, positioned, tap};
use crate::flight::input::Action;
use cf_gameplay::flight::journey::{FERRY, Place};
use gilrs::Axis;

fn step(s: &mut Session) {
    s.advance_live(1. / f64::from(HZ), |_, _, _| {});
}

fn focus(s: &mut Session) {
    tap(s, Key::Tab);
    for _ in 0..150 {
        step(s);
    }
}

fn west() -> Session {
    positioned(Vec3::new(-15.94, 0., 2.84), Lead::Story, Chapter::Landing)
}

fn boat(s: &mut Session) -> bool {
    (0..2900).any(|_| {
        step(s);
        s.night
            .as_ref()
            .is_some_and(|n| n.mask == 3 && n.at_boat(s.game.pose))
    })
}

#[test]
fn focus_while_already_hovering_keeps_the_bend_until_takeoff() {
    let mut s = west();
    s.key(Key::AltLeft, true);
    tap(&mut s, Key::ShiftLeft);
    for _ in 0..90 {
        step(&mut s);
    }
    assert!(s.game.slipping() && s.game.pose.horizontal_speed() < 0.1);
    focus(&mut s);
    // The initial hold can last longer than the idle timeout.
    for _ in 0..480 {
        step(&mut s);
    }
    s.key(Key::AltLeft, false);
    assert!(boat(&mut s), "ended at {:?}", s.game.pose.feet);
}

#[test]
fn a_walk_or_a_nearly_forward_stick_keeps_the_bend() {
    let mut missed = vec![];
    for degrees in [-3_f32, 0., 3.] {
        let mut s = west();
        focus(&mut s);
        if degrees == 0. {
            s.key(Key::AltLeft, true);
            s.key(Key::KeyW, true);
        } else {
            let (x, y) = degrees.to_radians().sin_cos();
            s.queue(Action::Axis(Axis::LeftStickX, x), 0.);
            s.queue(Action::Axis(Axis::LeftStickY, y), 0.);
        }
        if !boat(&mut s) {
            missed.push((degrees, s.game.pose.feet));
        }
    }
    assert!(missed.is_empty(), "{missed:?}");
}

#[test]
fn braking_after_departure_cancels_the_second_pan() {
    let mut s = west();
    focus(&mut s);
    tap(&mut s, Key::ShiftLeft);
    for _ in 0..8 {
        step(&mut s);
    }
    s.key(Key::AltLeft, true);
    step(&mut s);
    let yaw = s.camera.yaw;
    s.key(Key::AltLeft, false);
    for _ in 0..80 {
        step(&mut s);
    }
    assert_eq!(s.camera.yaw, yaw);
}

#[test]
fn a_second_obstacle_does_not_hide_the_first_turn() {
    let mut failed = Vec::new();
    for (x, z, pin) in [
        (11.8, 14., Lead::Ox),
        (-11.8, 11., Lead::Ox),
        (-15.7, -18.5, Lead::Story),
        (14., -26., Lead::Ox),
        (12.5, -24.5, Lead::Ox),
    ] {
        let mut s = positioned(Vec3::new(x, 0., z), pin, Chapter::Landing);
        let mark = s.focus_point().unwrap_or_default();
        let mut marks = vec![mark];
        let clear = s
            .game
            .court
            .camera_limit(s.game.pose.center(), mark, super::RADIUS)
            == 1.;
        focus(&mut s);
        s.key(Key::KeyW, true);
        let reached = (0..1120).any(|_| {
            step(&mut s);
            if s.night.as_ref().is_some_and(|n| {
                n.mask == 3
                    && if pin == Lead::Ox {
                        n.progress.place == Place::Aviary
                    } else {
                        n.at_boat(s.game.pose)
                    }
            }) {
                return true;
            }
            if let Some(next) = s.focus_point()
                && marks.last() != Some(&next)
            {
                tap(&mut s, Key::Tab);
                assert!(
                    !marks.contains(&next),
                    "from {x},{z} through {marks:?} back to {next:?}"
                );
                marks.push(next);
            }
            false
        });
        if !clear || !reached {
            failed.push((x, z, clear, reached, s.game.pose.feet));
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
}

#[test]
fn a_single_focus_can_round_both_corners_to_the_north_ferryman() {
    for fly in [false, true] {
        let mut s = positioned(Vec3::new(-18., 0., -13.), Lead::Story, Chapter::Start);
        focus(&mut s);
        assert_ne!(s.focus_point(), Some(FERRY));
        if fly {
            tap(&mut s, Key::ShiftLeft);
        } else {
            s.key(Key::KeyW, true);
        }
        assert!(boat(&mut s), "flying={fly} ended at {:?}", s.game.pose.feet);
    }
}
