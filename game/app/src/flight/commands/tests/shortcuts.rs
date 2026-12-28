//! An exercise shortcut should never undo a real answer or a crossing.
use super::*;
use cf_gameplay::flight::{
    ceremony::Lesson,
    journey::{Progress, rehearsal::Tour},
};

const DIGITS: [Key; 3] = [Key::Digit1, Key::Digit2, Key::Digit3];

fn no_jump(s: &mut Session) {
    let menu = (s.panel, s.menu, s.viewing());
    let before = s.game.pose;
    let slot = s.profile();
    for digit in DIGITS {
        s.key(digit, true);
        s.key(digit, false);
        assert_eq!(menu, (s.panel, s.menu, s.viewing()), "{digit:?}");
        assert_eq!(before, s.game.pose);
        assert_eq!(slot, s.profile());
    }
}

#[test]
fn a_live_night_an_inspection_and_a_timed_run_keep_their_place() {
    let mut s = Session::default();
    s.resume_journey(Progress {
        fitted: true,
        through: true,
        place: Place::Square,
        ..Progress::default()
    });
    tap_launch(&mut s);
    s.advance(0.06, 1.6, |_, _, _| {});
    no_jump(&mut s);
    assert!(s.game.slipping() && s.night.as_ref().is_some_and(|n| n.ox.is_some()));
    pause(&mut s);
    no_jump(&mut s);
    s.key(Key::KeyI, true);
    no_jump(&mut s);
    s.key(Key::KeyI, true);
    s.start_run(Place::Canal);
    tap_launch(&mut s);
    s.advance(0.07, 1.6, |_, _, _| {});
    no_jump(&mut s);
    assert!(s.run.as_ref().is_some_and(|r| r.ticks > 0));
    pause(&mut s);
    s.key(Key::Digit3, true);
    assert!(s.run.is_none() && s.night.as_ref().is_some_and(|n| n.ox.is_some()));
}

#[test]
fn a_number_cannot_begin_a_new_night_or_dismiss_an_unanswered_dialog() {
    let mut s = Session::welcome(Default::default(), None);
    s.key(Key::Digit3, true);
    assert!(s.title && s.checkpoint.is_none());
    s.key(Key::Enter, true);
    s.front();
    s.move_selection(1);
    s.key(Key::Enter, true);
    assert_eq!(s.panel, Panel::Replace);
    no_jump(&mut s);
    s.key(Key::KeyO, true);
    assert_eq!(s.panel, Panel::Replace);
    s.key(Key::Escape, true);
    s.key(Key::Digit3, true);
    assert!(!s.title && s.checkpoint.is_some());
    if let Some(n) = &mut s.night {
        n.mask = 0;
    }
    pause(&mut s);
    no_jump(&mut s);
    assert_eq!(s.panel, Panel::Broken);
}

#[test]
fn the_title_and_exercise_shortcuts_still_switch_studies() {
    for key in [Key::Digit1, Key::Digit2] {
        let mut s = Session::welcome(Default::default(), None);
        s.audio_available = false;
        s.key(key, true);
        assert!(!s.audio_available);
        assert!(!s.title && s.menu.is_none());
        assert_eq!(s.practice.is_some(), key == Key::Digit2);
        #[cfg(feature = "dev-viewer")]
        {
            s.key(Key::KeyI, true);
            no_jump(&mut s);
            s.key(Key::KeyI, true);
        }
        s.key(Key::Digit2, true);
        assert!(s.practice.is_some());
        s.key(Key::Digit1, true);
        assert!(s.practice.is_none() && s.night.is_none());
        s.key(Key::Digit3, true);
        assert!(s.night.is_some() && s.checkpoint.is_some());
        assert!(!s.audio_available);
    }
}

fn stop_at_transition(place: Place) -> Result<Session, &'static str> {
    let mut s = Session::default();
    s.resume_journey(Progress {
        fitted: true,
        through: place == Place::Square,
        place,
        lesson: if place == Place::Square {
            Lesson::Final
        } else {
            Lesson::Charge
        },
        ..Progress::default()
    });
    let mut tour = Tour::default();
    for _ in 0..3600 {
        let n = s.night.as_ref().ok_or("Lost the night")?;
        if n.in_bow() || n.in_passage() {
            return Ok(s);
        }
        let (input, hit) = tour.input(n, &s.game);
        s.travel(input, hit, false, &mut |_, _, _| {});
    }
    Err("Never started a bow or crossed the arch")
}

#[test]
fn retry_cannot_erase_an_earned_bow_or_a_live_passage() -> Result<(), &'static str> {
    for place in [Place::Square, Place::Aviary] {
        let mut s = stop_at_transition(place)?;
        let old = s.game.pose;
        s.key(Key::KeyR, true);
        s.reset(); // Live controller Select
        assert_eq!(old, s.game.pose);
        pause(&mut s);
        s.key(Key::KeyR, true);
        s.menu_button(Button::Select);
        for choice in [Choice::Reset, Choice::Home, Choice::Title, Choice::Practice] {
            s.menu = s.panel.rows().iter().position(|item| *item == choice);
            s.menu_button(Button::South);
            assert!(s.menu.is_some() && s.panel == Panel::Journey);
            assert_eq!(s.game.pose, old);
        }
        s.back();
        for _ in 0..410 {
            s.advance(1. / f64::from(HZ), 1.6, |_, _, _| {});
        }
        let progress = s.checkpoint.ok_or("Missing checkpoint")?;
        if place == Place::Square {
            assert_eq!(progress.wins, 1);
        } else {
            assert_eq!(progress.place, Place::Street);
        }
        pause(&mut s);
        s.menu = s.panel.rows().iter().position(|item| *item == Choice::Home);
        s.choose(1, true);
        assert!(s.menu.is_none());
        assert!(
            s.checkpoint
                .is_some_and(|p| p.place == Place::Aviary && p.wins == progress.wins)
        );
    }
    Ok(())
}

#[test]
fn select_retries_the_same_root_menus_as_r() {
    for panel in [Panel::Square, Panel::Journey, Panel::Broken] {
        let mut s = Session::default();
        if panel != Panel::Square {
            s.resume_journey(Progress::default());
        }
        s.advance(0.05, 1.6, |_, _, _| {});
        if panel == Panel::Broken
            && let Some(n) = &mut s.night
        {
            n.mask = 0;
        }
        pause(&mut s);
        assert_eq!(s.panel, panel);
        s.menu_button(Button::Select);
        assert!(s.menu.is_none() && s.game.ticks == 0);
        assert!(s.night.as_ref().is_none_or(|n| !n.broken()));
    }
}

#[cfg(feature = "dev-viewer")]
#[test]
fn sound_check_returns_to_the_original_paused_row_on_shortcut_or_back() {
    let mut title = Session::welcome(Default::default(), None);
    title.menu = title
        .panel
        .rows()
        .iter()
        .position(|item| *item == Choice::Settings);
    title.menu_button(Button::South);
    title.menu = title
        .panel
        .rows()
        .iter()
        .position(|item| *item == Choice::Listen);
    let row = title.menu;
    title.menu_button(Button::South);
    assert!(title.listening());
    title.key(Key::KeyO, true);
    assert_eq!((title.panel, title.menu), (Panel::Settings, row));
    title.key(Key::Escape, true);
    assert_eq!(title.panel, Panel::First);
    for key in [Key::KeyO, Key::Escape] {
        let mut s = Session::default();
        pause(&mut s);
        for panel in [Panel::Square, Panel::Controls, Panel::Picture] {
            s.panel = panel;
            s.menu = Some(2);
            s.key(Key::KeyO, true);
            assert!(s.listening());
            s.key(Key::Space, true);
            s.key(key, true);
            assert_eq!((s.panel, s.menu), (panel, Some(2)));
            assert!(!s.audio.play);
        }
    }
}

#[cfg(feature = "dev-viewer")]
#[test]
fn unavailable_audio_never_overwrites_mute_and_unmuting_previews_the_sample() {
    for key in [Key::KeyM, Key::Enter] {
        for available in [false, true] {
            let mut s = Session::default();
            s.audio_available = available;
            s.options.muted = true;
            s.key(Key::KeyO, true);
            s.menu = s
                .panel
                .rows()
                .iter()
                .position(|item| *item == Choice::Audio);
            s.key(key, true);
            assert_eq!(s.options.muted, !available);
            assert_eq!(s.audio.play, available);
            s.key(key, true);
            assert!(s.options.muted && !s.audio.play);
        }
    }
}

#[cfg(feature = "dev-viewer")]
#[test]
fn inspection_drag_uses_the_same_sensitivity_and_inversion_as_play() -> Result<(), &'static str> {
    for flip in [false, true] {
        let mut s = Session::default();
        s.options.invert = flip;
        s.options.sensitivity = 1.5;
        s.key(Key::KeyI, true);
        let i = s.inspect.as_mut().ok_or("No inspection")?;
        i.held = true;
        let start = Vec2::new(i.yaw, i.elevation);
        s.mouse_drag(Vec2::new(0.1, 0.2));
        let i = s.inspect.as_ref().ok_or("Lost inspection")?;
        let end = Vec2::new(i.yaw, i.elevation);
        let delta = Vec2::new(-0.15, if flip { -0.3 } else { 0.3 });
        assert!((end - start - delta).length() < 1e-4);
    }
    Ok(())
}

#[test]
fn holding_shift_during_the_bow_leaves_the_pose_and_music_alone() -> Result<(), &'static str> {
    let mut s = stop_at_transition(Place::Square)?;
    s.key(Key::ShiftLeft, true);
    let mut cues = Vec::new();
    for _ in 0..90 {
        s.advance(1. / f64::from(HZ), 1.6, |cue, _, _| cues.push(cue));
    }
    assert!(s.night.as_ref().is_some_and(|n| n.in_bow()));
    assert!(!cues.contains(&Cue::LaunchReady));
    assert!(!s.gesture.charging());
    assert_eq!(s.gesture.stance(1.), 0.);
    for _ in 0..320 {
        s.advance(1. / f64::from(HZ), 1.6, |_, _, _| {});
    }
    s.key(Key::ShiftLeft, false);
    s.advance(0.05, 1.6, |_, _, _| {});
    assert!(s.game.grounded() && !s.game.slipping());
    Ok(())
}

#[test]
fn a_tap_during_the_bow_cannot_launch_the_parade() -> Result<(), &'static str> {
    let mut s = stop_at_transition(Place::Square)?;
    for t in 0..410 {
        if t == 124 {
            tap_launch(&mut s);
        }
        s.advance(1. / f64::from(HZ), 1.6, |_, _, _| {});
    }
    assert!(s.checkpoint.is_some_and(|p| p.opened()));
    assert!(!s.gesture.flying() && !s.game.slipping() && s.game.grounded());
    tap_launch(&mut s);
    s.advance(0.04, 1.6, |_, _, _| {});
    assert!(s.game.slipping());
    Ok(())
}

#[test]
fn a_retry_keeps_the_held_direction_but_drops_the_first_launch() {
    for district in [None, Some(Place::Street), Some(Place::Canal)] {
        let mut s = Session::default();
        if let Some(place) = district {
            s.start_run(place);
        }
        s.key(Key::KeyW, true);
        s.queue(Action::Analog(Button::RightTrigger2, 0.8), 0.);
        s.advance(0.04, 1.6, |_, _, _| {});
        assert!(s.gesture.charging());
        s.key(Key::KeyR, true);
        s.queue(Action::Analog(Button::RightTrigger2, 0.79), 0.);
        s.advance(0.06, 1.6, |_, _, _| {});
        assert!(!s.gesture.charging(), "{district:?} charged from jitter");
        assert!(s.game.pose.horizontal_speed() > 1., "{district:?} lost W");
        s.queue(Action::Analog(Button::RightTrigger2, 0.0), 0.);
        s.advance(0.03, 1.6, |_, _, _| {});
        assert!(!s.game.slipping());
        tap_launch(&mut s);
        s.advance(0.06, 1.6, |_, _, _| {});
        assert!(s.game.slipping());
    }
}

#[test]
fn a_held_fresh_draw_can_overlap_a_recall_without_skipping_the_call() {
    for early in [0, 1, 8] {
        let mut s = Session::default();
        tap_launch(&mut s);
        for _ in 0..9 {
            s.advance(0.05, 1.6, |_, _, _| {});
        }
        s.key(Key::ShiftLeft, true);
        for _ in 0..early {
            s.advance(1. / 120., 1.6, |_, _, _| {});
        }
        s.queue(Action::Recall, 0.);
        let mut calls = 0;
        for _ in 0..14 {
            s.advance(0.05, 1.6, |cue, _, _| {
                calls += usize::from(cue == Cue::Recall)
            });
        }
        assert_eq!(calls, 1);
        assert!(s.gesture.charging() && s.gesture.wind >= 1.);
        s.key(Key::ShiftLeft, false);
        s.advance(0.06, 1.6, |_, _, _| {});
        assert!(s.game.slipping());
    }
}
