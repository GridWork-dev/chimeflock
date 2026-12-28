//! Press the real bindings and feed mouse packets through the step queue.
use super::{Action, HZ, Key, Progress, Session, advance, launch, recall, step, tap, vec2};
use cf_gameplay::flight::Pose;
use gilrs::{Axis, Button};

fn line(key: Option<Key>, rate: u32, wrong_keys: bool, invert: bool) -> [Pose; 4] {
    let mut s = Session::default();
    s.options.invert = invert;
    match key {
        Some(key) => tap(&mut s, key),
        None => {
            s.queue(Action::Analog(Button::RightTrigger2, 1.), 0.);
            s.queue(Action::Analog(Button::RightTrigger2, 0.), 0.);
        }
    }
    let mut frames = [Pose::default(); 4];
    for (index, tilt) in [-0.57, 0.57, 0.53, 0.].into_iter().enumerate() {
        if wrong_keys {
            s.key(Key::KeyC, index == 0);
            s.key(Key::ControlLeft, index == 1);
            s.key(Key::Space, index == 2);
        }
        if index == 3 {
            if key.is_some() {
                recall(&mut s);
            } else {
                s.queue(Action::Button(Button::LeftTrigger, true), 0.);
                s.queue(Action::Button(Button::LeftTrigger, false), 0.);
            }
            s.key(Key::KeyW, true);
        }
        s.mouse_look(vec2(0.09, if invert { -tilt } else { tilt }), 0.);
        for _ in 0..rate / 2 {
            s.advance(1. / f64::from(rate), 16. / 9., |_, _, _| {});
        }
        frames[index] = s.game.pose;
    }
    frames
}

#[test]
fn a_neutral_call_carries_the_last_heading_briefly_and_hover_can_end_it() {
    let trip = |brake: bool, pan: f32, held: bool| {
        let mut s = Session::default();
        launch(&mut s);
        advance(&mut s, 90);
        let at = s.game.pose;
        if brake {
            s.key(Key::AltLeft, true);
        }
        if held {
            s.key(Key::KeyW, true);
        }
        recall(&mut s);
        s.mouse_look(vec2(pan, 0.), 0.);
        let mut speed = at.horizontal_speed();
        for _ in 0..17 {
            step(&mut s);
            let v = s.game.pose.horizontal_speed();
            assert!(v <= speed + 0.001, "a call added speed {speed} -> {v}");
            speed = v;
        }
        let pass = at.feet - s.game.pose.feet;
        advance(&mut s, 100);
        if !held {
            assert!(s.game.pose.horizontal_speed() < 0.02);
        }
        pass
    };
    let coast = trip(false, 0., false);
    let brake = trip(true, 0., false);
    let forward = trip(false, 0., true);
    assert!(coast.z > brake.z + 0.48, "coast {coast}, brake {brake}");
    assert!(forward.distance(coast) < 0.06);
    assert!(trip(false, 1.35, false).distance(coast) < 0.001);
}

#[test]
fn both_shift_keys_and_the_trigger_keep_mouse_aim_after_takeoff() {
    let expected = line(None, 120, false, false);
    assert!(expected[0].feet.y > 3. && expected[0].velocity.y > 7.);
    assert!(expected[1].velocity.y.abs() < 0.05);
    assert!(expected[2].velocity.y < -6. || expected[2].feet.y < 0.1);
    assert!(expected[3].feet.y < 0.01 && expected[3].horizontal_speed() > 8.);
    for key in [Some(Key::ShiftLeft), Some(Key::ShiftRight), None] {
        for rate in [30, 60, 120, 144] {
            assert_eq!(line(key, rate, false, false), expected, "{key:?} at {rate}");
            assert_eq!(
                line(key, rate, true, true),
                expected,
                "height keys changed aim"
            );
        }
    }
}

#[test]
fn a_charged_trigger_follows_right_stick_pitch_until_left_bumper_recall() {
    let mut s = Session::default();
    s.resume_journey(Progress::default());
    s.queue(Action::Analog(Button::RightTrigger2, 0.9), 0.);
    s.queue(Action::Axis(Axis::RightStickY, 1.), 0.);
    advance(&mut s, 30);
    s.queue(Action::Axis(Axis::RightStickY, 0.), 0.);
    s.queue(Action::Analog(Button::RightTrigger2, 0.23), 0.);
    advance(&mut s, 24);
    assert!(s.gesture.charging() && !s.game.slipping());
    s.queue(Action::Analog(Button::RightTrigger2, 0.1), 0.);
    advance(&mut s, 60);
    let climb = s.game.pose;
    assert!(s.game.slipping() && climb.feet.y > 3. && climb.velocity.y > 7.);
    s.queue(Action::Axis(Axis::RightStickY, -1.), 0.);
    advance(&mut s, 64);
    assert!(s.game.pose.velocity.y < -7.);
    s.queue(Action::Axis(Axis::RightStickY, 0.), 0.);
    s.queue(Action::Button(Button::LeftTrigger, true), 0.);
    s.queue(Action::Button(Button::LeftTrigger, false), 0.);
    advance(&mut s, 160);
    assert!(!s.gesture.flying() && s.game.grounded() && s.game.home() == 3);
}

#[test]
fn a_remapped_launch_requests_look_even_when_the_first_input_was_enter() {
    let mut s = Session::welcome(Default::default(), None);
    s.key(Key::Enter, true);
    assert!(s.keys.bind_key(4, Key::KeyG));
    s.key(Key::ShiftLeft, true);
    step(&mut s);
    assert!(!s.want_mouse && !s.game.slipping());
    s.key_at(Key::KeyG, true, 0.7 / f64::from(HZ));
    assert!(
        s.want_mouse,
        "keyboard slip needs mouse deltas from the launch"
    );
    step(&mut s);
    assert!(s.game.grounded() && !s.game.slipping());
    s.key(Key::KeyG, false);
    s.mouse_look(vec2(0., -0.6), 0.);
    advance(&mut s, 48);
    assert!(s.game.pose.feet.y > 2.5);
    recall(&mut s);
    step(&mut s);
    assert!(!s.game.slipping());
}

#[test]
fn holding_a_second_shift_keeps_the_charge_until_the_last_release() {
    let mut s = Session::default();
    s.key(Key::ShiftLeft, true);
    advance(&mut s, 24);
    s.key(Key::ShiftRight, true);
    s.key(Key::ShiftLeft, false);
    advance(&mut s, 36);
    assert!(s.game.grounded() && !s.game.slipping());
    s.key(Key::ShiftRight, false);
    step(&mut s);
    assert_eq!(
        s.game.pulse(),
        Some((cf_gameplay::flight::Impulse::Launch(1.), 0.))
    );
    s.mouse_look(vec2(0., -0.5), 0.);
    advance(&mut s, 50);
    let p = s.game.pose;
    assert!(s.game.slipping() && p.horizontal_speed() > 19. && p.velocity.y > 7.);
    recall(&mut s);
    step(&mut s);
    assert!(!s.game.slipping());
}

#[test]
fn a_keyboard_player_can_walk_then_run_and_brake_in_the_air() {
    let mut s = Session::default();
    s.key(Key::AltLeft, true);
    s.key(Key::KeyW, true);
    advance(&mut s, 180);
    let walking = s.game.pose;
    assert!((1.55..1.7).contains(&walking.horizontal_speed()));
    s.key(Key::AltLeft, false);
    advance(&mut s, 30);
    assert!(s.game.pose.horizontal_speed() > 8.);
    tap(&mut s, Key::ShiftRight);
    s.mouse_look(vec2(0., -0.5), 0.);
    advance(&mut s, 36);
    s.key(Key::AltRight, true);
    s.key(Key::KeyW, false);
    advance(&mut s, 90);
    assert!(s.game.slipping() && s.game.pose.velocity.length() < 0.05);
    s.key(Key::AltRight, false);
    advance(&mut s, 36);
    assert!(s.game.pose.velocity.y > 7. && s.game.pose.horizontal_speed() > 18.);
}

#[test]
fn free_look_allows_keyboard_and_pad_to_ascend_without_tilting() {
    for pad in [true, false] {
        let mut s = Session::default();
        s.records.free_look = true;
        if pad {
            s.queue(Action::Analog(Button::RightTrigger2, 1.), 0.);
            s.queue(Action::Analog(Button::RightTrigger2, 0.), 0.);
            s.queue(Action::Button(Button::South, true), 0.);
        } else {
            launch(&mut s);
            s.key(Key::Space, true);
        }
        s.mouse_look(vec2(0., 0.65), 0.);
        advance(&mut s, 70);
        let up = s.game.pose;
        assert!(up.feet.y > 6. && up.horizontal_speed() < 0.01);
        if pad {
            s.queue(Action::Button(Button::South, false), 0.);
            s.queue(Action::Analog(Button::LeftTrigger2, 1.), 0.);
        } else {
            s.key(Key::Space, false);
            s.key(Key::KeyC, true);
        }
        advance(&mut s, 26);
        assert!(s.game.pose.velocity.y < -17.);
    }
}

#[test]
fn forward_and_side_stick_sweeps_bank_without_a_cruise_speed_dip() {
    use crate::flight::input::stick_deflection;
    for (axis, sign) in [
        (Axis::LeftStickY, 1.),
        (Axis::LeftStickX, -1.),
        (Axis::LeftStickX, 1.),
    ] {
        for i in 0..=20 {
            let mut s = Session::default();
            launch(&mut s);
            advance(&mut s, 70);
            let raw = stick_deflection(i as f32 / 20.) * sign;
            s.queue(Action::Axis(axis, raw), 0.);
            for t in 0..40 {
                step(&mut s);
                let speed = s.game.pose.horizontal_speed();
                assert!(speed > 19., "{axis:?} at {raw}, tick {t}, speed {speed}");
            }
        }
    }
}

#[test]
fn silk_catches_a_committed_camera_bank_once_and_ignores_small_adjustments() {
    use super::{Cue, Species};
    for side in [-1., 1.] {
        for (key, amount, duration, expected) in [
            (true, 1., 120, 48),
            (false, 1., 120, 48),
            (true, 1., 10, 0),
            (false, 0.6, 120, 0),
        ] {
            let mut s = Session::default();
            s.game.groups = [Species::Spider; 3];
            launch(&mut s);
            advance(&mut s, 65);
            let turn = if side > 0. {
                Key::ArrowRight
            } else {
                Key::ArrowLeft
            };
            let mut pinned = 0;
            let mut replies = 0;
            for t in 0..120 {
                if t == 0 || t == duration {
                    if key {
                        s.key(turn, t == 0);
                    } else {
                        s.pad = true;
                        s.queue(
                            Action::Axis(
                                Axis::RightStickX,
                                if t == 0 { side * amount } else { 0. },
                            ),
                            0.,
                        );
                    }
                }
                s.advance(1. / f64::from(HZ), 16. / 9., |cue, _, _| {
                    replies += usize::from(cue == Cue::Brace)
                });
                if s.game.silk_anchor(2).is_some() {
                    assert!(s.game.silk_anchor(0).is_some() && s.game.silk_anchor(1).is_some());
                    pinned += 1;
                }
            }
            assert_eq!(
                pinned, expected,
                "arrow={key}, side={side}, strength={amount}, ticks={duration}"
            );
            assert_eq!(replies, usize::from(expected != 0));
        }
    }
}
