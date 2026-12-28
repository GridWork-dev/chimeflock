//! Test the actual selection paths, including the activity the player returns to.
use super::*;

fn pick(s: &mut Session, item: Choice) {
    let row = s.panel.rows().iter().position(|&c| c == item);
    assert!(row.is_some(), "Missing {item:?} in {:?}", s.panel);
    s.menu = row;
    s.menu_button(Button::South);
}

#[cfg(feature = "dev-viewer")]
#[test]
fn inspecting_a_paused_race_keeps_its_clock_frozen_until_resume() {
    let mut s = Session::default();
    s.start_run(Place::Canal);
    tap_launch(&mut s);
    s.advance(0.08, 1.6, |_, _, _| {});
    pause(&mut s);
    let clock = s.game.ticks;
    assert!(clock > 0);
    let row = s.panel.rows().iter().position(|&c| c == Choice::Inspect);
    pick(&mut s, Choice::Inspect);
    assert!(s.inspect.is_some() && s.menu.is_none());
    s.key(Key::KeyO, true);
    assert!(s.listening());
    s.back();
    s.key(Key::KeyI, true);
    assert_eq!((s.panel, s.menu), (Panel::Trial, row));
    s.advance(0.1, 1.6, |_, _, _| {});
    assert_eq!(s.game.ticks, clock);
    s.back();
    s.key(Key::KeyI, true);
    s.key(Key::KeyI, true);
    assert!(s.menu.is_none());
    s.advance(0.08, 1.6, |_, _, _| {});
    assert!(s.game.ticks > clock);
}

#[test]
fn a_first_visit_leads_with_the_journey_and_both_exercises_can_return_to_title() {
    let mut s = Session::welcome(Default::default(), None);
    assert_eq!(s.panel.rows()[0], Choice::New);
    assert!(s.panel.rows().len() <= 6);
    for key in [Key::Digit1, Key::Digit2] {
        s.key(key, true);
        assert!(!s.title && s.menu.is_none());
        pause(&mut s);
        pick(&mut s, Choice::Title);
        assert_eq!((s.panel, s.menu), (Panel::First, Some(0)));
        assert!(s.checkpoint.is_none());
    }
}

#[test]
fn every_nested_page_returns_to_the_option_that_opened_it() {
    for saved in [false, true] {
        let mut s = Session::default();
        if saved {
            s.resume_journey(Default::default());
        }
        s.front();
        let saved_at = s.profile();
        for (group, child) in [
            (Choice::Settings, Choice::Controls),
            (Choice::Settings, Choice::Picture),
            (Choice::Settings, Choice::Sound),
            #[cfg(feature = "dev-viewer")]
            (Choice::Settings, Choice::Listen),
            (Choice::Practice, Choice::Compare),
            (Choice::Practice, Choice::Runs),
        ] {
            let title = s.panel;
            pick(&mut s, group);
            let page = s.panel;
            pick(&mut s, child);
            assert_ne!(s.panel, page);
            s.menu_button(Button::East);
            assert_eq!(s.panel, page);
            assert_eq!(s.menu.and_then(|i| s.panel.rows().get(i)), Some(&child));
            s.key(Key::Escape, true);
            assert_eq!(s.panel, title);
            assert_eq!(s.menu.and_then(|i| s.panel.rows().get(i)), Some(&group));
            assert_eq!(s.profile(), saved_at);
        }
    }
}

#[cfg(feature = "dev-viewer")]
#[test]
fn sound_check_can_jump_between_families_without_changing_the_mix() {
    let mut s = Session::default();
    s.key(Key::KeyO, true);
    let old = (s.audio.pan, s.audio.solo, s.options.muted);
    let first = s.audio.index;
    s.key(Key::ArrowDown, true);
    s.key(Key::ArrowRight, true);
    assert!(
        s.audio.index > first + 1,
        "a long cue list needs a section jump"
    );
    s.key(Key::ArrowLeft, true);
    assert_eq!(s.audio.index, first);
    assert_eq!((s.audio.pan, s.audio.solo, s.options.muted), old);
}

#[cfg(feature = "dev-viewer")]
#[test]
fn a_nested_sound_check_remembers_the_paused_race_row() {
    for leave in [Key::KeyO, Key::Escape] {
        let mut s = Session::default();
        s.start_run(Place::Canal);
        tap_launch(&mut s);
        s.advance(0.08, 1.6, |_, _, _| {});
        pause(&mut s);
        let ticks = s.game.ticks;
        assert!(ticks > 0);
        s.menu = Some(3);
        for key in [
            Key::KeyO,
            Key::KeyI,
            Key::KeyO,
            Key::Escape,
            Key::Escape,
            leave,
        ] {
            s.key(key, true);
            s.key(key, false);
            s.advance(0.05, 1.6, |_, _, _| {});
        }
        assert_eq!((s.panel, s.menu), (Panel::Trial, Some(3)));
        assert_eq!(s.game.ticks, ticks);
    }
}

#[test]
fn suspending_a_submenu_preserves_its_owner_and_cancels_rebinding() {
    let mut s = Session::default();
    s.start_run(Place::Canal);
    pause(&mut s);
    pick(&mut s, Choice::Settings);
    pick(&mut s, Choice::Controls);
    pick(&mut s, Choice::Keys);
    pick(&mut s, Choice::Bind(2));
    assert_eq!(s.binding, Some(2));
    s.suspend();
    assert_eq!(s.binding, None);
    assert_eq!((s.panel, s.menu), (Panel::Keys, Some(2)));
    #[cfg(feature = "dev-viewer")]
    {
        s.key(Key::KeyO, true);
        s.menu = Some(3);
        s.suspend();
        assert!(s.listening() && s.menu == Some(3));
        s.back();
        assert_eq!((s.panel, s.menu), (Panel::Keys, Some(2)));
    }
}

#[test]
fn a_controller_choice_does_not_recapture_a_previous_mouse() {
    for item in [Choice::Flight, Choice::Bell, Choice::Runs] {
        let mut s = Session::default();
        s.resume_journey(Default::default());
        s.want_mouse = true;
        pause(&mut s);
        s.pad = true;
        pick(&mut s, Choice::Practice);
        pick(&mut s, item);
        if item == Choice::Runs {
            pick(&mut s, Choice::River);
        }
        assert!(s.menu.is_none() && s.pad && !s.want_mouse, "{item:?}");
    }
}

#[test]
fn a_binding_visit_only_drops_a_brake_that_was_released_or_reassigned() {
    for key in [None, Some(Key::KeyG), Some(Key::AltLeft)] {
        for released in [false, true] {
            let mut s = Session::default();
            s.key(Key::AltLeft, true);
            s.advance(0.02, 1.6, |_, _, _| {});
            pause(&mut s);
            s.panel = Panel::Keys;
            pick(&mut s, Choice::Bind(4));
            if released {
                s.key(Key::AltLeft, false);
            }
            s.key(key.unwrap_or(Key::Escape), true);
            assert!(s.binding.is_none());
            for _ in 0..4 {
                s.back();
            }
            assert!(s.menu.is_none());
            assert_eq!(s.controls.slow(), !released && key != Some(Key::AltLeft));
            assert!(!s.controls.sample(0.).launch);
        }
    }
}

#[test]
fn keys_a_controller_and_a_choice_set_each_level_and_mute_keeps_them() {
    use crate::flight::levels::{Levels, Volume::*};
    let mut s = Session::welcome(Default::default(), None);
    pick(&mut s, Choice::Settings);
    pick(&mut s, Choice::Sound);
    assert_eq!((s.panel, s.menu), (Panel::Sound, Some(0)));
    s.key(Key::ArrowDown, true);
    s.key(Key::ArrowLeft, true);
    assert_eq!(s.levels, Levels([Medium, Full, Full]));
    s.menu_button(Button::DPadDown);
    s.menu_button(Button::DPadLeft);
    s.menu_button(Button::DPadLeft);
    s.menu_button(Button::DPadRight);
    assert_eq!(s.levels, Levels([Medium, Medium, Full]));
    s.menu_button(Button::DPadDown);
    s.menu_button(Button::South);
    assert_eq!(s.levels, Levels([Medium, Medium, Off]));
    s.key(Key::Enter, true);
    let set = Levels([Medium, Medium, Low]);
    assert_eq!(s.levels, set);
    // M works on this page as everywhere else and touches no level.
    for muted in [true, false] {
        s.key(Key::KeyM, true);
        assert_eq!((s.options.muted, s.levels), (muted, set));
    }
    // A level can be set while the sound is off.
    s.key(Key::KeyM, true);
    s.key(Key::KeyD, true);
    s.key(Key::KeyM, true);
    assert_eq!(s.levels, Levels([Medium, Medium, Medium]));
}
