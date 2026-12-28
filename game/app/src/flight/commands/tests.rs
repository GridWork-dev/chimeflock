mod menu;
mod shortcuts;
use super::*;
#[cfg(feature = "dev-viewer")]
use crate::flight::inspect::Subject;
use crate::flight::sound::Cue;
use cf_gameplay::flight::{HZ, journey::Place};
use gilrs::Axis;

fn tap_launch(s: &mut Session) {
    s.key(Key::ShiftLeft, true);
    s.key(Key::ShiftLeft, false);
}

fn pause(s: &mut Session) {
    s.key(Key::Escape, true);
    s.key(Key::Escape, false);
    assert!(s.menu.is_some());
    s.advance(2., 1.6, |_, _, _| {});
}

#[test]
fn select_restarts_a_paused_trial_but_leaves_its_submenus_alone() {
    let mut s = Session::default();
    s.start_run(Place::Canal);
    tap_launch(&mut s);
    s.advance(0.05, 1.6, |_, _, _| {});
    pause(&mut s);
    s.open(Panel::Settings);
    s.open(Panel::Picture);
    s.menu_button(Button::Select);
    assert_eq!(s.panel, Panel::Picture);
    assert!(s.run.as_ref().is_some_and(|r| r.ticks > 0));
    s.menu_button(Button::East);
    assert_eq!(s.panel, Panel::Settings);
    s.menu_button(Button::East);
    assert_eq!(s.panel, Panel::Trial);
    s.menu_button(Button::Select);
    assert!(s.menu.is_none());
    assert!(
        s.run
            .is_some_and(|r| r.place == Place::Canal && r.ticks == 0)
    );
}

#[test]
fn pausing_does_not_recall_a_launched_flock_on_the_canal() {
    let mut s = Session::default();
    s.start_run(Place::Canal);
    tap_launch(&mut s);
    for _ in 0..64 {
        s.advance(1. / f64::from(HZ), 1.6, |_, _, _| {});
    }
    let pose = s.game.pose;
    assert!(s.game.slipping());
    pause(&mut s);
    assert_eq!(s.game.pose, pose);
    s.key(Key::Escape, true);
    s.advance(1. / f64::from(HZ), 1.6, |cue, _, _| {
        assert!(!matches!(cue, Cue::Split | Cue::Recall), "{cue:?}");
    });
    assert!(s.game.slipping() && s.gesture.flying());
    s.queue(Action::RightMouse(true), 0.);
    s.queue(Action::RightMouse(false), 0.);
    let mut recalled = false;
    s.advance(1. / f64::from(HZ), 1.6, |cue, _, _| {
        recalled |= cue == Cue::Recall
    });
    assert!(recalled);
}

#[test]
fn pause_keeps_only_the_controls_still_held_and_does_not_replay_edges() {
    let mut s = Session::default();
    assert!(s.keys.bind_key(4, Key::KeyG));
    s.key(Key::KeyG, true);
    s.key(Key::KeyW, true);
    s.queue(Action::Analog(Button::RightTrigger2, 0.8), 0.);
    s.queue(Action::Button(Button::South, true), 0.);
    s.queue(Action::Axis(Axis::RightStickX, 0.8), 0.);
    s.advance(0.05, 1.6, |_, _, _| {});
    s.queue(Action::Strike, 0.02);
    s.key_at(Key::KeyQ, true, 0.02);
    pause(&mut s);
    s.key(Key::KeyG, false);
    s.queue(Action::Analog(Button::RightTrigger2, 0.26), 0.);
    s.key(Key::Enter, true);
    let input = s.controls.sample(0.);
    assert!(input.held && !input.launch && !input.jump);
    assert_eq!(input.movement, Vec2::Y);
    assert_eq!(input.lift, 1.);
    assert!(s.controls.orbit().x > 0.);
    s.timeline.apply(&mut s.controls);
    assert!(!s.controls.take_strike() && !s.controls.take_group() && !s.controls.take_recall());
    pause(&mut s);
    s.queue(Action::Analog(Button::RightTrigger2, 0.08), 0.);
    s.queue(Action::Button(Button::South, false), 0.);
    s.queue(Action::Axis(Axis::RightStickX, 0.), 0.);
    s.key(Key::KeyW, false);
    // Using the menu cannot restart flight or send movement into play.
    s.queue(Action::RightMouse(true), 0.);
    s.queue(Action::Analog(Button::RightTrigger2, 0.9), 0.);
    s.queue(Action::Axis(Axis::RightStickX, 0.9), 0.);
    s.key(Key::KeyD, true);
    s.key(Key::Space, true);
    assert!(s.menu.is_none());
    let input = s.controls.sample(0.);
    assert!(!input.held && !input.launch && !input.jump);
    assert_eq!(input.movement, Vec2::ZERO);
    assert_eq!(input.lift, 0.);
    assert_eq!(s.controls.orbit(), Vec2::ZERO);
    assert!(!s.controls.take_recall());
}

#[test]
fn a_carry_release_either_side_of_pause_calls_the_flock_once() {
    for during in [false, true] {
        let mut s = Session::default();
        s.compare(crate::flight::comparison::Style::Carry);
        s.queue(Action::RightMouse(true), 0.);
        for _ in 0..5 {
            s.advance(0.1, 1.6, |_, _, _| {});
        }
        assert!(s.game.slipping());
        if !during {
            s.queue(Action::RightMouse(false), 0.018);
        }
        pause(&mut s);
        if during {
            s.queue(Action::RightMouse(false), 0.);
        }
        s.key(Key::Escape, true);
        let mut recalls = 0;
        s.advance(0.1, 1.6, |cue, _, _| {
            recalls += usize::from(cue == Cue::Recall);
        });
        assert_eq!(recalls, 1);
    }
}

#[test]
fn a_paused_or_interrupted_draw_requires_a_fresh_launch() {
    for lost_focus in [false, true] {
        for during in [false, true] {
            let mut s = Session::default();
            s.key(Key::ShiftLeft, true);
            s.advance(0.08, 1.6, |_, _, _| {});
            assert!(s.gesture.charging());
            if !during {
                s.key_at(Key::ShiftLeft, false, 0.02);
            }
            if lost_focus {
                s.suspend();
            } else {
                pause(&mut s);
            }
            if during {
                s.key(Key::ShiftLeft, false);
            }
            assert!(!s.gesture.charging() && s.gesture.wind == 0.);
            s.pause(false);
            s.advance(0.08, 1.6, |cue, _, _| {
                assert!(!matches!(cue, Cue::Split | Cue::Recall | Cue::LaunchReady));
            });
            assert!(s.game.grounded());
            tap_launch(&mut s);
            s.advance(0.08, 1.6, |_, _, _| {});
            assert!(s.game.slipping());
        }
    }
}

#[test]
fn switching_activities_while_paused_drops_the_grip() {
    for activity in [
        #[cfg(feature = "dev-viewer")]
        Choice::Inspect,
        #[cfg(feature = "dev-viewer")]
        Choice::Listen,
        Choice::Controls,
        Choice::Bell,
    ] {
        let mut s = Session::default();
        s.key(Key::ShiftLeft, true);
        s.advance(0.05, 1.6, |_, _, _| {});
        assert!(s.gesture.charging());
        pause(&mut s);
        let choose = |s: &mut Session, item| {
            s.menu = s.panel.rows().iter().position(|&row| row == item);
            assert!(s.menu.is_some());
            s.choose(1, true);
        };
        match activity {
            Choice::Bell => choose(&mut s, Choice::Practice),
            #[cfg(feature = "dev-viewer")]
            Choice::Listen => choose(&mut s, Choice::Settings),
            Choice::Controls => choose(&mut s, Choice::Settings),
            _ => {}
        }
        choose(&mut s, activity);
        if activity == Choice::Controls {
            choose(&mut s, Choice::Keys);
            choose(&mut s, Choice::Bind(4));
            s.key(Key::KeyG, true);
            assert_eq!(s.keys.key(Key::KeyG), Some(Key::ShiftLeft));
        }
        assert!(!s.gesture.charging(), "{activity:?}");
        assert!(!s.controls.sample(0.).held, "{activity:?}");
    }
}

#[test]
fn a_new_exercise_never_inherits_walking_or_a_draw_from_the_old_one() {
    for key in [Key::Digit2, Key::Digit1] {
        let mut s = Session::default();
        s.key(Key::KeyW, true);
        s.key(Key::ShiftLeft, true);
        s.advance(0.05, 1.6, |_, _, _| {});
        s.key(key, true);
        s.advance(0.06, 1.6, |_, _, _| {});
        assert!(s.game.grounded() && s.game.pose.horizontal_speed() == 0.);
        assert!(!s.controls.sample(0.).held && !s.gesture.charging());
    }
}

#[test]
fn the_title_offers_three_flights_and_retry_never_starts_a_story() {
    let mut s = Session::welcome(Default::default(), None);
    let before = s.profile();
    // Practice groups the flight styles with the two focused exercises.
    s.move_selection(1);
    s.key(Key::Enter, true);
    assert_eq!(s.panel, Panel::Practice);
    s.move_selection(2);
    s.key(Key::Enter, true);
    assert_eq!(s.panel.heading(), "Compare flight");
    for pick in [Key::Digit1, Key::Digit2, Key::Digit3] {
        s.key(pick, true);
        assert!(s.menu.is_none());
        assert!(s.night.as_ref().is_some_and(|n| n.ox.is_some()));
        let start = s.game.pose;
        s.key(Key::KeyW, true);
        s.advance(0.09, 1.6, |_, _, _| {});
        assert_ne!(s.game.pose, start);
        s.key(Key::KeyR, true);
        assert_eq!(s.game.pose, start);
        assert_eq!(s.profile(), before);
    }
}

#[test]
fn campaign_launch_winds_before_takeoff_and_aims_after_release() {
    let mut s = Session::welcome(Default::default(), None);
    s.key(Key::Enter, true);
    s.key(Key::ShiftLeft, true);
    let mut heard = vec![];
    for _ in 0..64 {
        s.advance(1. / 120., 1.6, |cue, _, _| heard.push(cue));
    }
    assert!(s.game.grounded() && s.game.home() == 3);
    assert_eq!(heard.iter().filter(|&&c| c == Cue::LaunchReady).count(), 1);
    let at = s.game.pose.feet;
    s.key(Key::ShiftLeft, false);
    s.mouse_look(Vec2::new(0., -0.66), 0.);
    for _ in 0..48 {
        s.advance(1. / 120., 1.6, |cue, _, _| heard.push(cue));
    }
    assert!(s.game.slipping() && s.game.pose.feet.y > at.y + 1.5);
    assert_eq!(heard.iter().filter(|&&c| c == Cue::Split).count(), 1);
    assert!(!heard.contains(&Cue::Recall));
    s.queue(Action::RightMouse(true), 0.);
    s.queue(Action::RightMouse(false), 0.);
    for _ in 0..80 {
        s.advance(1. / 120., 1.6, |cue, _, _| heard.push(cue));
    }
    assert_eq!(heard.iter().filter(|&&c| c == Cue::Recall).count(), 1);
    assert_eq!(s.game.home(), 3);
}

#[test]
fn a_cancelled_charge_relaxes_the_cloak_but_carries_no_launch_power() {
    let mut s = Session::default();
    let dt = 1. / f64::from(HZ);
    s.key(Key::ShiftLeft, true);
    for _ in 0..56 {
        s.advance(dt, 1.6, |_, _, _| {});
    }
    assert_eq!(s.world().wind, 1.);
    s.queue(Action::Recall, 0.);
    let mut last = 1.;
    for step in 0..24 {
        s.advance(dt, 1.6, |c, _, _| {
            assert!(!matches!(c, Cue::Split | Cue::LaunchReady | Cue::Recall));
        });
        let now = s.world().wind;
        assert!(!s.gesture.charging() && s.gesture.wind == 0.);
        assert!(
            last >= now && last - now < 0.11,
            "stance jumped at step {step}: {last} to {now}"
        );
        last = now;
    }
    assert_eq!(last, 0.);
    assert!(s.game.grounded());
    s.key(Key::ShiftLeft, false);
    s.advance(dt, 1.6, |_, _, _| {});
    tap_launch(&mut s);
    let mut split = None;
    s.advance(dt, 1.6, |cue, intensity, _| {
        if cue == Cue::Split {
            split = Some(intensity);
        }
    });
    assert_eq!(split, Some(0.));
}

#[test]
fn the_sound_of_takeoff_uses_the_power_that_actually_launched_the_mask() -> Result<(), &'static str>
{
    for held in [0, 1, 17, 49, 90] {
        let mut s = Session::default();
        let dt = 1. / f64::from(HZ);
        s.key(Key::ShiftLeft, true);
        for _ in 0..held {
            s.advance(dt, 1.6, |_, _, _| {});
        }
        s.key(Key::ShiftLeft, false);
        let mut attacks = Vec::new();
        s.advance(dt, 1.6, |cue, pressure, _| {
            if cue == Cue::Split {
                attacks.push(pressure);
            }
        });
        let Some((cf_gameplay::flight::Impulse::Launch(power), _)) = s.game.pulse() else {
            return Err("missing launch");
        };
        assert_eq!(attacks, [power]);
    }
    Ok(())
}

#[test]
fn only_a_continuous_brake_survives_an_overlay() {
    use cf_gameplay::flight::{ceremony::Lesson, journey::Progress};
    for key in [
        #[cfg(feature = "dev-viewer")]
        Key::KeyI,
        #[cfg(feature = "dev-viewer")]
        Key::KeyO,
        Key::Escape,
        Key::Enter,
    ] {
        for pad in [false, true] {
            for release in [false, true] {
                let mut s = Session::default();
                s.resume_journey(Progress {
                    place: Place::Canal,
                    fitted: true,
                    through: true,
                    wins: 1,
                    lesson: Lesson::Final,
                    ..Default::default()
                });
                tap_launch(&mut s);
                s.mouse_look(Vec2::Y * -0.42, 0.);
                let step = |s: &mut Session, ticks| {
                    for _ in 0..ticks {
                        s.advance(1. / f64::from(HZ), 1.6, |_, _, _| {});
                    }
                };
                step(&mut s, 46);
                let brake = |s: &mut Session, down| {
                    if pad {
                        s.queue(Action::Button(Button::LeftThumb, down), 0.);
                    } else {
                        s.key(Key::AltLeft, down);
                    }
                };
                brake(&mut s, true);
                step(&mut s, 120);
                let held = s.game.pose;
                assert!(s.game.slipping() && held.velocity.length() < 0.002);
                s.queue(Action::Recall, 0.001);
                s.key(key, true);
                s.advance(0.6, 1.6, |_, _, _| {});
                assert_eq!(s.game.pose, held);
                if release {
                    brake(&mut s, false);
                    // A new press belongs to the overlay.
                    brake(&mut s, true);
                }
                s.key(if key == Key::KeyO { key } else { Key::Escape }, true);
                assert!(s.menu.is_none() && !s.viewing());
                step(&mut s, 60);
                let distance = s.game.pose.feet.distance(held.feet);
                assert!(s.game.slipping());
                assert_eq!(
                    distance < 0.001,
                    !release,
                    "{key:?}, pad {pad}, released {release}, moved {distance}m"
                );
                assert_eq!(s.controls.slow(), !release);
            }
        }
    }
}

#[cfg(feature = "dev-viewer")]
#[test]
fn viewer_releases_remapped_hover_and_never_restores_it_after_focus_loss() {
    for suspend in [false, true] {
        let mut s = Session::default();
        assert!(s.keys.bind_key(4, Key::AltLeft));
        let walk = s.keys.pace_key().0;
        s.key(walk, true);
        s.advance(0.02, 1.6, |_, _, _| {});
        s.key(Key::KeyI, true);
        s.key(Key::KeyO, true);
        s.key(Key::KeyO, true);
        assert!(s.controls.slow());
        if suspend {
            s.suspend();
        } else {
            s.key(walk, false);
            s.key(walk, true);
        }
        s.key(Key::KeyI, true);
        assert!(!s.controls.slow());
    }
}

#[cfg(feature = "dev-viewer")]
#[test]
fn opening_a_study_between_ticks_keeps_only_brakes_still_pressed() {
    let mut s = Session::default();
    s.key_at(Key::AltLeft, true, 0.001);
    s.queue(Action::Button(Button::LeftThumb, true), 0.002);
    s.key_at(Key::AltLeft, false, 0.003);
    s.key_at(Key::Space, true, 0.004);
    s.key(Key::KeyI, true);
    assert!(s.controls.slow());
    s.queue(Action::Button(Button::LeftThumb, false), 0.);
    s.key(Key::KeyI, true);
    assert!(!s.controls.slow());
    assert!(!s.controls.sample(0.).jump);
}

#[cfg(feature = "dev-viewer")]
#[test]
fn the_viewer_keeps_the_host_interface_setting_separate() {
    for hidden in [false, true] {
        let mut s = Session::default();
        s.hidden = hidden;
        s.key(Key::KeyI, true);
        assert!(!s.hidden);
        s.key(Key::KeyH, true);
        s.key(Key::Escape, true);
        assert_eq!(s.hidden, hidden);
    }
}

#[cfg(feature = "dev-viewer")]
#[test]
fn watching_a_move_from_a_paused_book_preserves_the_hover_and_menu_row() {
    let mut s = Session::default();
    s.resume_journey(Default::default());
    s.queue(Action::Button(Button::LeftThumb, true), 0.);
    s.advance(0.02, 1.6, |_, _, _| {});
    pause(&mut s);
    let row = s
        .panel
        .rows()
        .iter()
        .position(|item| *item == Choice::Journal);
    assert!(row.is_some());
    s.menu = row;
    s.choose(1, true);
    s.key(Key::Digit5, true);
    let held = (s.game.pose, s.game.ticks, s.profile(), s.records);
    s.watch_move(Subject::Sleeve);
    assert!(!s.gallery.open && s.inspect.as_ref().is_some_and(|i| i.playing));
    s.advance(0.075, 1.6, |_, _, _| {});
    s.key(Key::KeyO, true);
    s.back();
    s.gallery_pad(Button::East);
    assert!(s.journal_open());
    s.back();
    assert_eq!((s.panel, s.menu), (Panel::Journey, row));
    s.back();
    assert!(s.menu.is_none() && s.controls.slow());
    assert_eq!((s.game.pose, s.game.ticks, s.profile(), s.records), held);
}

#[test]
fn back_without_a_parent_keeps_the_selected_row() {
    for panel in [Panel::Title, Panel::First, Panel::Broken, Panel::Finish] {
        let mut s = Session::default();
        s.title = matches!(panel, Panel::Title | Panel::First);
        s.panel = panel;
        s.fracture_age = 2.;
        s.menu = Some(1);
        s.menu_button(Button::East);
        assert_eq!((s.panel, s.menu), (panel, Some(1)));
    }
}

#[test]
fn controller_retry_relinquishes_mouse_look_until_a_fresh_click() {
    let mut s = Session::default();
    s.resume_journey(Default::default());
    s.want_mouse = true;
    s.pause(true);
    s.pad = true;
    s.menu_button(Button::Select);
    assert!(s.menu.is_none());
    s.key(Key::KeyW, true);
    assert!(!s.want_mouse);
}
