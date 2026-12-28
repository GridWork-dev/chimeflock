use super::super::{continuous, viewer_repeat};
use super::*;
use crate::flight::{folio::Page as Leaf, input::Action};
use gilrs::Button;

use winit::keyboard::KeyCode as Key;

fn journey() -> Session {
    let mut s = Session::default();
    s.resume_journey(Default::default());
    s
}

#[test]
fn a_trigger_pressed_in_pause_cannot_launch_or_dive_on_resume() {
    for button in [Button::RightTrigger2, Button::LeftTrigger2] {
        let mut s = journey();
        let mut nav = Navigation::default();
        s.pause(true);
        for v in [0.9, 0.68, 0.12, 0.] {
            if !nav.trigger(&mut s, button, v) {
                s.queue(Action::Analog(button, v), 0.);
            }
            if v == 0.9 {
                s.pause(false);
            }
            frame(&mut s);
            let input = s.controls.sample(0.);
            assert!(
                !input.held && !input.launch && input.lift == 0.,
                "{button:?} at {v}"
            );
            assert!(!s.gesture.charging() && !s.game.slipping());
        }
        assert!(!nav.trigger(&mut s, button, 0.9));
        s.queue(Action::Analog(button, 0.9), 0.);
        frame(&mut s);
        if button == Button::RightTrigger2 {
            assert!(s.gesture.charging());
            s.queue(Action::Analog(button, 0.), 0.);
            frame(&mut s);
            assert!(s.game.slipping());
        } else {
            assert!(s.controls.sample(0.).lift < -0.8);
        }
    }
}

#[test]
fn sticks_started_in_pause_belong_to_that_page_until_radially_neutral() {
    for (x, y) in [
        (Axis::LeftStickX, Axis::LeftStickY),
        (Axis::RightStickX, Axis::RightStickY),
    ] {
        for initial in [0.92, 0.4, 0.15] {
            let mut nav = Navigation::default();
            let mut s = journey();
            s.pause(true);
            nav.axis(&mut s, x, initial);
            nav.axis(&mut s, y, 0.15);
            s.pause(false);
            for (axis, value) in [(x, 0.27), (x, 0.15), (y, 0.14), (x, 0.)] {
                if !nav.axis(&mut s, axis, value) {
                    s.queue(Action::Axis(axis, value), 0.);
                }
                frame(&mut s);
                assert_eq!(s.controls.move_stick, Vec2::ZERO, "{axis:?} at {value}");
                assert_eq!(s.controls.orbit(), Vec2::ZERO, "{axis:?} at {value}");
            }
            assert!(!nav.axis(&mut s, x, 0.75));
        }
    }
}

#[test]
fn a_release_after_focus_loss_must_not_start_a_flight() {
    let mut nav = Navigation::default();
    let mut s = journey();
    let x = Axis::LeftStickX;
    let rt = Button::RightTrigger2;
    assert!(!nav.axis(&mut s, x, 0.87));
    assert!(!nav.trigger(&mut s, rt, 0.84));
    s.suspend();
    nav.observe(&s, false);
    nav.observe(&s, true);
    s.pause(false);
    for v in [0.71, 0.55, 0.] {
        assert!(nav.axis(&mut s, x, v));
        assert_eq!(nav.trigger(&mut s, rt, v), v != 0.);
    }
    assert!(!nav.axis(&mut s, x, 0.88));
    assert!(!nav.trigger(&mut s, rt, 0.88));
}

#[test]
fn a_carry_grip_released_after_resume_reaches_its_own_tick() {
    use crate::flight::comparison::Style;
    let mut s = journey();
    s.compare(Style::Carry);
    let mut nav = Navigation::default();
    let rt = Button::RightTrigger2;
    assert!(!nav.trigger(&mut s, rt, 0.9));
    s.queue(Action::Analog(rt, 0.9), 0.);
    for _ in 0..5 {
        s.advance(0.1, 1.6, |_, _, _| {});
    }
    assert!(s.game.slipping());
    s.pause(true);
    assert!(nav.trigger(&mut s, rt, 0.72));
    s.pause(false);
    if !nav.trigger(&mut s, rt, 0.12) {
        s.queue(Action::Analog(rt, 0.12), 0.022);
    }
    s.advance(0.017, 1.6, |_, _, _| {});
    assert!(s.game.slipping());
    s.advance(0.01, 1.6, |_, _, _| {});
    assert!(!s.game.slipping());
}

fn frame(s: &mut Session) -> (f32, f32) {
    let (p, v) = s.advance(1. / 30., 1.6, |_, _, _| {});
    (p.yaw, v.fov)
}

#[test]
fn released_controls_relax_but_mouse_and_held_movement_survive_both_entry_points() {
    for from_pause in [false, true] {
        for released in [false, true] {
            let mut s = journey();
            s.want_mouse = true;
            s.key(Key::KeyW, true);
            s.key(Key::AltLeft, true);
            frame(&mut s);
            s.queue(Action::Strike, 0.016);
            if from_pause {
                s.pause(true);
            }
            s.open_journal();
            assert!(s.journal_open());
            if released {
                s.key(Key::KeyW, false);
                s.key(Key::AltLeft, false);
            }
            s.key(Key::KeyD, true);
            s.close_journal();
            if from_pause {
                s.pause(false);
            }
            assert!(s.want_mouse);
            assert_eq!(s.controls.slow(), !released);
            assert_eq!(
                s.controls.sample(0.).movement,
                if released { Vec2::ZERO } else { Vec2::Y }
            );
            s.timeline.apply(&mut s.controls);
            assert!(!s.controls.take_strike());
        }
    }
}

#[test]
fn looking_at_a_map_while_hovering_does_not_drop_the_brake_or_queue_a_launch() {
    for suspend in [false, true] {
        let mut s = journey();
        s.queue(Action::Button(Button::LeftThumb, true), 0.);
        s.queue(Action::Axis(Axis::LeftStickX, -0.84), 0.);
        s.key(Key::ShiftLeft, true);
        s.key(Key::ShiftLeft, false);
        frame(&mut s);
        assert!(s.game.slipping() && s.controls.slow());
        s.open_journal();
        s.queue(Action::Analog(Button::RightTrigger2, 0.8), 0.);
        s.queue(Action::Axis(Axis::LeftStickX, -0.5), 0.);
        if suspend {
            s.suspend();
        }
        s.close_journal();
        assert_eq!(s.controls.slow(), !suspend);
        assert_eq!(s.controls.move_stick.x, if suspend { 0. } else { -0.5 });
        assert!(!s.controls.sample(0.).launch);
        frame(&mut s);
        assert!(s.gesture.flying() && !s.gesture.charging());
    }
}

#[test]
fn controller_resume_does_not_recapture_a_mouse_used_before_the_journal() {
    for open_with_pad in [false, true] {
        let mut s = journey();
        s.want_mouse = true;
        if open_with_pad {
            s.pad = true;
            s.open_journal();
        } else {
            s.key(Key::Enter, true);
            assert!(Navigation::default().axis(&mut s, Axis::LeftStickY, -0.9));
        }
        s.mouse_look(Vec2::X, 0.);
        assert!(s.journal_open() && s.pad);
        s.menu_button(Button::East);
        assert!(s.menu.is_none() && s.pad && !s.want_mouse);
    }
}

#[test]
fn journal_browsing_does_not_steer_the_saint_while_the_stick_recenters() {
    let mut nav = Navigation::default();
    let mut s = journey();
    let (x, y) = (Axis::LeftStickX, Axis::LeftStickY);
    s.open_journal();
    assert!(nav.axis(&mut s, y, -0.9));
    assert_eq!(s.folio.row, 1);
    nav.axis(&mut s, x, 0.15);
    s.menu_button(Button::East);
    for (axis, value) in [(y, -0.73), (y, -0.22), (y, -0.15), (x, 0.)] {
        if !nav.axis(&mut s, axis, value) {
            s.queue(Action::Axis(axis, value), 0.);
        }
        frame(&mut s);
        assert_eq!(s.controls.move_stick, Vec2::ZERO);
    }
    assert!(!nav.axis(&mut s, x, 0.77));
}

#[test]
fn a_row_change_takes_both_axes_from_a_half_held_run() {
    let mut s = journey();
    let mut nav = Navigation::default();
    assert!(!nav.axis(&mut s, Axis::LeftStickX, 0.44));
    s.queue(Action::Axis(Axis::LeftStickX, 0.44), 0.);
    frame(&mut s);
    s.open_journal();
    assert!(nav.axis(&mut s, Axis::LeftStickY, -0.75));
    s.menu_button(Button::East);
    assert_eq!(s.controls.sample(0.).movement, Vec2::ZERO);
}

#[test]
fn held_movement_from_before_a_pause_or_journal_remains_live_on_resume() {
    for book in [false, true] {
        let mut nav = Navigation::default();
        let mut s = journey();
        let axis = Axis::LeftStickX;
        s.pad = true;
        assert!(!nav.axis(&mut s, axis, 0.94));
        s.queue(Action::Axis(axis, 0.94), 0.);
        frame(&mut s);
        if book {
            s.open_journal();
        } else {
            s.pause(true);
        }
        s.queue(Action::Axis(axis, 0.89), 0.);
        assert!(!nav.axis(&mut s, axis, 0.89));
        s.menu_button(Button::East);
        assert!(s.menu.is_none());
        assert_eq!(s.controls.move_stick.x, 0.89);
        assert!(!nav.axis(&mut s, axis, 0.7));
    }
}

#[test]
fn scroll_stops_at_the_edge_and_loses_its_fraction_on_every_tab() {
    let mut s = journey();
    let mut nav = Navigation::default();
    s.open_journal();
    nav.observe(&s, true);
    assert!(!nav.wheel(&mut s, 6.));
    assert_eq!(s.folio.row, 0);
    for _ in 0..8 {
        nav.wheel(&mut s, -3.);
    }
    assert_eq!(s.folio.row, 5);
    nav.wheel(&mut s, 0.8);
    s.key(Key::Digit5, true);
    nav.observe(&s, true);
    s.book_step(2);
    assert!(!nav.wheel(&mut s, 0.3));
    assert_eq!(s.folio.row, 2);
    s.key(Key::Digit3, true);
    nav.observe(&s, true);
    s.pad = true;
    let before = frame(&mut s);
    assert!(nav.wheel(&mut s, -0.88));
    assert!(!s.pad);
    assert!(frame(&mut s).1 > before.1);
    s.key(Key::Digit1, true);
    nav.observe(&s, true);
    assert!(!nav.wheel(&mut s, -0.32));
    assert_eq!(s.folio.row, 0);
}

#[test]
fn wardrobe_turn_and_zoom_obey_the_stick_even_in_steady_mode() {
    let mut s = journey();
    s.options.steady = true;
    let mut nav = Navigation::default();
    s.open_journal();
    s.key(Key::Digit3, true);
    assert_eq!(s.folio.page, Leaf::Wardrobe);
    assert!(!continuous(&s));
    let before = frame(&mut s);
    let host = (s.camera.yaw, s.camera.distance, s.game.pose);
    assert!(!nav.axis(&mut s, Axis::RightStickX, 0.03));
    assert!(!nav.axis(&mut s, Axis::RightStickY, f32::NAN));
    assert!(nav.axis(&mut s, Axis::RightStickX, 0.77));
    assert!(nav.axis(&mut s, Axis::RightStickY, 0.55));
    assert!(s.pad && continuous(&s));
    let first = frame(&mut s);
    let second = frame(&mut s);
    assert!(second.0 > first.0 && first.0 > before.0);
    assert!(second.1 < first.1 && first.1 < before.1);
    assert_eq!(host, (s.camera.yaw, s.camera.distance, s.game.pose));
    nav.axis(&mut s, Axis::RightStickX, 0.);
    nav.axis(&mut s, Axis::RightStickY, 0.);
    assert!(!continuous(&s));
    assert_eq!(frame(&mut s), second);
    s.menu_button(Button::LeftTrigger2);
    assert!(frame(&mut s).0 < second.0);
}

#[test]
fn held_view_input_must_recenter_across_a_tab_change_or_suspend() {
    let mut s = journey();
    let mut nav = Navigation::default();
    let x = Axis::RightStickX;
    assert!(!nav.axis(&mut s, x, 0.81));
    s.open_journal();
    s.key(Key::Digit3, true);
    let initial = frame(&mut s);
    assert!(!nav.axis(&mut s, x, 0.77));
    assert_eq!(frame(&mut s), initial);
    nav.axis(&mut s, x, 0.);
    assert!(nav.axis(&mut s, x, 0.9));
    let turned = frame(&mut s);
    assert_ne!(turned, initial);
    s.key(Key::Digit2, true);
    s.key(Key::Digit3, true);
    nav.axis(&mut s, x, 0.85);
    assert_eq!(frame(&mut s), turned);
    nav.axis(&mut s, x, 0.);
    assert!(nav.axis(&mut s, x, -0.97));
    let last = frame(&mut s);
    s.suspend();
    assert_eq!(frame(&mut s), last);
    assert!(!continuous(&s));
    assert_eq!(s.controls.orbit(), Vec2::ZERO);
}

#[test]
fn journal_numeric_zoom_repeats_without_repeating_toggles() {
    let mut s = journey();
    s.open_journal();
    for key in [Key::NumpadAdd, Key::NumpadSubtract, Key::Equal, Key::Minus] {
        assert!(viewer_repeat(&s, key));
    }
    for key in [Key::KeyV, Key::Enter, Key::KeyQ, Key::Escape] {
        assert!(!viewer_repeat(&s, key));
    }
}

#[test]
fn held_wardrobe_controls_must_release_before_they_can_fly_or_steer() {
    let mut s = journey();
    let mut nav = Navigation::default();
    s.open_journal();
    s.key(Key::Digit3, true);
    assert!(nav.axis(&mut s, Axis::RightStickY, 0.8));
    for button in [Button::RightTrigger2, Button::LeftTrigger2] {
        assert!(nav.trigger(&mut s, button, 0.7));
    }
    s.close_journal();
    for v in [0.87, 0.54, 0.33, 0.] {
        assert!(nav.axis(&mut s, Axis::RightStickY, v));
        for button in [Button::RightTrigger2, Button::LeftTrigger2] {
            assert_eq!(nav.trigger(&mut s, button, v), v != 0.);
        }
        let input = s.controls.sample(0.);
        assert!(!input.held && !input.launch && input.lift == 0.);
        assert_eq!(s.controls.orbit(), Vec2::ZERO);
    }
    assert!(!nav.axis(&mut s, Axis::RightStickY, 0.9));
    assert!(!nav.trigger(&mut s, Button::RightTrigger2, 1.));
    assert!(!nav.trigger(&mut s, Button::LeftTrigger2, 1.));
}

#[test]
fn a_clamped_zoom_does_not_request_frames_forever() {
    let mut s = journey();
    let mut nav = Navigation::default();
    s.options.steady = true;
    s.open_journal();
    s.key(Key::Digit3, true);
    assert!(nav.axis(&mut s, Axis::RightStickY, 1.));
    for _ in 0..40 {
        frame(&mut s);
    }
    assert!(!continuous(&s));
    assert!(nav.axis(&mut s, Axis::RightStickY, 0.));
    assert!(nav.axis(&mut s, Axis::RightStickY, -0.9));
    assert!(continuous(&s));
}

#[test]
fn the_mouse_can_take_over_a_turn_and_preview_an_unchanged_look() {
    use crate::flight::folio::{Hit, Layout};
    use glam::vec2;
    let mut s = journey();
    let initial = s.profile();
    let mut nav = Navigation::default();
    s.want_mouse = true;
    s.open_journal();
    s.key(Key::Digit3, true);
    assert!(nav.axis(&mut s, Axis::RightStickX, 0.8));
    frame(&mut s);
    assert!(nav.wheel(&mut s, 1.));
    assert!(!continuous(&s) && !s.pad);
    let size = vec2(1280., 720.);
    let b = Layout::new(size);
    let click = Some(vec2(b.x + 42., b.y + 574.) / size);
    for flying in [true, false] {
        s.journal_click(click, size, true);
        s.journal_click(click, size, false);
        assert_eq!(s.folio.flying, flying);
        assert_eq!(s.folio.over, Some(Hit::Apply));
        assert_eq!(s.profile(), initial);
    }
    assert!(!nav.axis(&mut s, Axis::RightStickX, 0.72));
    s.journal_click(Some(vec2(b.x + b.w - 32., b.y + 44.) / size), size, true);
    assert!(!s.journal_open() && s.want_mouse && !s.controls.take_strike());
}

#[test]
fn a_dive_held_before_pause_can_relax_partway_on_its_own_tick() {
    let mut s = journey();
    let mut nav = Navigation::default();
    let lt = Button::LeftTrigger2;
    assert!(!nav.trigger(&mut s, lt, 0.95));
    s.queue(Action::Analog(lt, 0.95), 0.);
    frame(&mut s);
    s.pause(true);
    assert!(nav.trigger(&mut s, lt, 0.85));
    s.pause(false);
    if !nav.trigger(&mut s, lt, 0.20) {
        s.queue(Action::Analog(lt, 0.20), 0.022);
    }
    s.advance(0.017, 1.6, |_, _, _| {});
    assert!(s.controls.sample(0.).lift < -0.8);
    s.advance(0.01, 1.6, |_, _, _| {});
    let lift = s.controls.sample(0.).lift;
    assert!((-0.15..-0.13).contains(&lift), "lift was {lift}");
}

#[cfg(feature = "dev-viewer")]
#[test]
fn inspection_accepts_orbit_but_its_sticks_must_recenter_before_play() {
    let mut s = journey();
    let mut nav = Navigation::default();
    s.key(Key::KeyI, true);
    for axis in [Axis::LeftStickX, Axis::RightStickX] {
        nav.stick_input(&mut s, axis, 0.9, 0.);
    }
    assert!(s.controls.orbit().x > 0.);
    s.gallery_pad(Button::East);
    assert!(s.inspect.is_none() && s.menu.is_none());
    for value in [0.65, 0.22, 0.] {
        for axis in [Axis::LeftStickX, Axis::RightStickX] {
            nav.stick_input(&mut s, axis, value, 0.);
        }
        frame(&mut s);
        assert_eq!(s.controls.orbit(), Vec2::ZERO);
        assert_eq!(s.controls.move_stick, Vec2::ZERO);
    }
    nav.stick_input(&mut s, Axis::RightStickX, 0.9, 0.);
    frame(&mut s);
    assert!(s.controls.orbit().x > 0.);
}

#[test]
fn a_menu_stick_clears_any_residual_input_on_both_axes() {
    let mut s = journey();
    let mut nav = Navigation::default();
    for axis in [Axis::RightStickX, Axis::LeftStickX] {
        nav.stick_input(&mut s, axis, 0.17, 0.);
    }
    frame(&mut s);
    assert_eq!(s.controls.orbit(), Vec2::ZERO);
    s.pause(true);
    for axis in [Axis::RightStickY, Axis::LeftStickY] {
        nav.stick_input(&mut s, axis, 0.45, 0.);
    }
    s.pause(false);
    for axis in [
        Axis::RightStickX,
        Axis::LeftStickX,
        Axis::RightStickY,
        Axis::LeftStickY,
    ] {
        nav.stick_input(&mut s, axis, 0., 0.);
    }
    for axis in [Axis::RightStickY, Axis::LeftStickY] {
        nav.stick_input(&mut s, axis, 0.1, 0.);
    }
    frame(&mut s);
    assert_eq!(s.controls.orbit(), Vec2::ZERO);
    assert_eq!(s.controls.sample(0.).movement, Vec2::ZERO);
}

#[cfg(feature = "dev-viewer")]
#[test]
fn a_grip_held_unchanged_through_a_study_needs_a_fresh_squeeze() {
    for shortcut in [Key::KeyI, Key::KeyO] {
        for button in [Button::RightTrigger2, Button::LeftTrigger2] {
            let mut s = journey();
            let mut nav = Navigation::default();
            assert!(!nav.trigger(&mut s, button, 0.92));
            s.queue(Action::Analog(button, 0.92), 0.);
            frame(&mut s);
            for _ in 0..2 {
                s.key(shortcut, true);
                s.key(shortcut, false);
                nav.observe(&s, true);
            }
            assert!(s.menu.is_none() && s.inspect.is_none());
            for value in [0.65, 0.28, 0.] {
                if !nav.trigger(&mut s, button, value) {
                    s.queue(Action::Analog(button, value), 0.);
                }
                frame(&mut s);
                assert!(
                    !s.gesture.charging() && !s.game.slipping(),
                    "{shortcut:?}, {value}"
                );
                assert_eq!(s.controls.sample(0.).lift, 0.);
            }
            assert!(!nav.trigger(&mut s, button, 0.9));
        }
    }
}

#[cfg(feature = "dev-viewer")]
#[test]
fn sticks_held_still_through_the_viewer_cannot_bank_on_exit() {
    for axis in [Axis::LeftStickY, Axis::RightStickX] {
        let mut s = journey();
        let mut nav = Navigation::default();
        nav.stick_input(&mut s, axis, 0.9, 0.);
        frame(&mut s);
        for _ in 0..2 {
            s.key(Key::KeyI, true);
            s.key(Key::KeyI, false);
            nav.observe(&s, true);
        }
        for value in [0.55, 0.3, 0.] {
            nav.stick_input(&mut s, axis, value, 0.);
            frame(&mut s);
            assert_eq!(s.controls.sample(0.).movement, Vec2::ZERO);
            assert_eq!(s.controls.orbit(), Vec2::ZERO);
        }
        assert!(nav.stick_input(&mut s, axis, 0.75, 0.));
    }
}

fn squeeze(nav: &mut Navigation, s: &mut Session, value: f32) {
    let rt = Button::RightTrigger2;
    if !nav.trigger(s, rt, value) {
        s.queue(Action::Analog(rt, value), 0.);
    }
    frame(s);
}

#[test]
fn fresh_activities_wait_for_old_triggers_but_accept_the_first_new_squeeze() {
    use crate::flight::{comparison::Style, panel::Choice};
    for choice in [Choice::Rooftops, Choice::River]
        .into_iter()
        .chain(Style::ALL.map(Choice::Fly))
    {
        let mut s = journey();
        let mut nav = Navigation::default();
        nav.observe(&s, true);
        squeeze(&mut nav, &mut s, 0.91);
        assert!(s.gesture.charging());
        s.pause(true);
        s.panel = if matches!(choice, Choice::Fly(_)) {
            Panel::Styles
        } else {
            Panel::Runs
        };
        s.menu = s.panel.rows().iter().position(|&item| item == choice);
        nav.observe(&s, true);
        s.menu_button(Button::South);
        nav.handoff(&s, true);
        assert!(s.run.is_some() || s.comparison.is_some());
        let start = s.game.pose.feet;
        for value in [0.44, 0.] {
            squeeze(&mut nav, &mut s, value);
        }
        frame(&mut s);
        assert!(!s.gesture.charging() && !s.game.slipping(), "{choice:?}");
        assert_eq!(start, s.game.pose.feet);
        assert!(s.run.as_ref().is_none_or(|r| r.ticks == 0));
        assert!(s.comparison.as_ref().is_none_or(|trial| trial.waiting));
        squeeze(&mut nav, &mut s, 0.91);
        squeeze(&mut nav, &mut s, 0.);
        assert!(s.run.as_ref().is_none_or(|r| r.ticks > 0));
        assert!(s.comparison.as_ref().is_none_or(|trial| !trial.waiting));
    }
}

#[test]
fn fresh_activities_rearm_each_stick_independently_at_radial_neutral() {
    use cf_gameplay::flight::journey::Place;
    let mut nav = Navigation::default();
    let mut s = journey();
    nav.observe(&s, true);
    let axes = [Axis::LeftStickY, Axis::RightStickX];
    for axis in axes {
        nav.stick_input(&mut s, axis, 0.89, 0.);
    }
    frame(&mut s);
    s.pause(true);
    nav.observe(&s, true);
    s.start_run(Place::Canal);
    nav.observe(&s, true);
    let initial = (s.game.pose.feet, s.camera.yaw);
    for value in [0.72, 0.48, 0.25] {
        for axis in axes {
            nav.stick_input(&mut s, axis, value, 0.);
        }
        frame(&mut s);
        assert_eq!(initial, (s.game.pose.feet, s.camera.yaw));
        assert!(s.run.as_ref().is_some_and(|r| r.ticks == 0));
    }
    nav.stick_input(&mut s, axes[1], 0., 0.);
    nav.stick_input(&mut s, axes[1], 0.91, 0.);
    frame(&mut s);
    assert_ne!(initial.1, s.camera.yaw);
    assert_eq!(initial.0, s.game.pose.feet);
    nav.stick_input(&mut s, axes[0], 0., 0.);
    nav.stick_input(&mut s, axes[0], 0.89, 0.);
    frame(&mut s);
    assert!(s.run.as_ref().is_some_and(|r| r.ticks > 0));
}

#[test]
fn retry_keeps_a_held_direction_without_replaying_a_trigger_or_turn() {
    for draw_first in [false, true] {
        let mut nav = Navigation::default();
        let mut s = journey();
        nav.observe(&s, true);
        nav.stick_input(&mut s, Axis::LeftStickY, 0.91, 0.);
        frame(&mut s);
        nav.stick_input(&mut s, Axis::RightStickX, 0.9, 0.);
        for button in [Button::RightTrigger2, Button::LeftTrigger2] {
            assert!(!nav.trigger(&mut s, button, 0.91));
            s.queue(Action::Analog(button, 0.91), 0.);
        }
        if draw_first {
            frame(&mut s);
        }
        s.reset();
        nav.handoff(&s, true);
        let yaw = s.camera.yaw;
        for v in [0.44, 0.] {
            nav.stick_input(&mut s, Axis::RightStickX, v, 0.);
            for button in [Button::RightTrigger2, Button::LeftTrigger2] {
                if !nav.trigger(&mut s, button, v) {
                    s.queue(Action::Analog(button, v), 0.);
                }
            }
            frame(&mut s);
            assert!(!s.gesture.charging() && !s.game.slipping());
            assert_eq!(yaw, s.camera.yaw);
            let input = s.controls.sample(0.);
            assert_eq!(input.lift, 0.);
            assert!(input.movement.y > 0.8);
        }
        nav.stick_input(&mut s, Axis::LeftStickY, 0., 0.);
        squeeze(&mut nav, &mut s, 0.9);
        assert!(s.gesture.charging());
        assert_eq!(s.controls.sample(0.).movement, Vec2::ZERO);
    }
}

#[test]
fn resting_pad_packets_keep_the_current_menu_row_and_keyboard_labels() {
    for title in [false, true] {
        let mut nav = Navigation::default();
        let mut s = if title {
            Session::welcome(Default::default(), None)
        } else {
            journey()
        };
        s.pause(true);
        s.key(Key::ArrowDown, true);
        nav.observe(&s, true);
        let selected = (s.panel, s.menu);
        for value in [0.03, 0.14, 0.09, 0.] {
            for axis in [
                Axis::LeftStickY,
                Axis::LeftStickX,
                Axis::RightStickX,
                Axis::RightStickY,
            ] {
                assert!(!nav.stick_input(&mut s, axis, value, 0.));
            }
            for trigger in [Button::LeftTrigger2, Button::RightTrigger2] {
                assert!(nav.trigger(&mut s, trigger, value));
            }
            assert_eq!(nav.observe(&s, true), None);
            assert!(!s.pad);
            assert_eq!((s.panel, s.menu), selected);
        }
        assert!(nav.stick_input(&mut s, Axis::LeftStickY, -0.9, 0.));
        assert!(s.pad && s.menu != selected.1);
    }
}

#[test]
fn restoring_defaults_rearms_both_sticks_and_triggers_before_resume() {
    use crate::flight::panel::Choice;
    for page in [Panel::Pad, Panel::Keys] {
        let mut s = journey();
        let mut nav = Navigation::default();
        nav.observe(&s, true);
        let axes = [Axis::LeftStickY, Axis::RightStickX];
        let buttons = [Button::RightTrigger2, Button::LeftTrigger2];
        for axis in axes {
            nav.stick_input(&mut s, axis, 0.91, 0.);
        }
        for button in buttons {
            assert!(!nav.trigger(&mut s, button, 0.91));
            s.queue(Action::Analog(button, 0.91), 0.);
        }
        frame(&mut s);
        s.pause(true);
        s.panel = page;
        s.menu = page
            .rows()
            .iter()
            .position(|&item| item == Choice::Defaults);
        nav.observe(&s, true);
        s.menu_button(Button::South);
        nav.handoff(&s, true);
        s.pause(false);
        for v in [0.44, 0.] {
            for button in buttons {
                if !nav.trigger(&mut s, button, v) {
                    s.queue(Action::Analog(button, v), 0.);
                }
            }
            for axis in axes {
                nav.stick_input(&mut s, axis, v, 0.);
            }
            frame(&mut s);
            assert!(!s.gesture.charging() && !s.game.slipping());
            assert_eq!(s.controls.sample(0.).lift, 0.);
            assert_eq!(s.controls.move_stick, Vec2::ZERO);
            assert_eq!(s.controls.orbit(), Vec2::ZERO);
        }
        squeeze(&mut nav, &mut s, 0.91);
        assert!(s.gesture.charging());
    }
}
