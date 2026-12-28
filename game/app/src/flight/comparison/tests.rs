use super::*;
use crate::flight::{input::Action, sound::Cue};
use cf_gameplay::flight::{HZ, Impulse, ceremony::Phase};
use winit::keyboard::KeyCode as Key;

fn ticks(s: &mut Session, count: usize) -> Vec<Cue> {
    let mut heard = vec![];
    for _ in 0..count {
        s.advance(1. / f64::from(HZ), 16. / 9., |cue, _, _| heard.push(cue));
    }
    heard
}

fn key(s: &mut Session, k: Key) {
    s.key(k, true);
    s.key(k, false);
}

fn tap(s: &mut Session) {
    key(s, Key::ShiftLeft);
}

fn call(s: &mut Session, style: Style) {
    if style.separate() {
        s.queue(Action::RightMouse(true), 0.);
        s.queue(Action::RightMouse(false), 0.);
    } else {
        s.key(Key::ShiftLeft, false);
    }
}

fn launch(s: &mut Session, style: Style, wind: usize) {
    s.key(Key::ShiftLeft, true);
    if style.separate() {
        if style == Style::Launch {
            ticks(s, wind);
        }
        s.key(Key::ShiftLeft, false);
    }
}

#[test]
fn opening_and_winding_allow_a_look_without_burning_the_charge() {
    let mut s = Session::default();
    for style in Style::ALL {
        s.compare(style);
        let p = s.game.pose;
        s.mouse_look(glam::vec2(0.3, -0.3), 0.);
        ticks(&mut s, 240);
        assert!(s.camera.yaw < -0.28);
        assert_eq!(p, s.game.pose);
        assert_eq!(s.game.ticks, 0);
        key(&mut s, Key::Tab);
        ticks(&mut s, 72);
        launch(&mut s, style, 72);
        let sounds = ticks(&mut s, 1);
        assert_eq!(s.game.ticks, 1);
        assert!(s.game.slipping() && sounds.contains(&Cue::Split));
        if style == Style::Launch {
            assert_eq!(s.game.pulse(), Some((Impulse::Launch(1.), 0.)));
        }
    }
}

#[test]
fn separate_recall_is_one_edge_and_a_downstroke_never_recalls() {
    for style in [Style::Wingbeat, Style::Launch] {
        let mut s = Session::default();
        s.compare(style);
        tap(&mut s);
        let sounds = ticks(&mut s, 40);
        assert!(s.game.slipping() && !sounds.contains(&Cue::Recall));
        tap(&mut s);
        let next = ticks(&mut s, 1);
        assert_eq!(
            s.game.pulse() == Some((Impulse::Beat, 0.)),
            style == Style::Wingbeat
        );
        assert!(s.game.slipping() && !next.contains(&Cue::Recall));
        call(&mut s, style);
        let recalls = ticks(&mut s, 90)
            .iter()
            .filter(|&&c| c == Cue::Recall)
            .count();
        assert_eq!(recalls, 1);
        assert!(s.game.home() == 3 && !s.game.slipping());
    }
}

#[test]
fn cancelling_a_windup_or_releasing_in_a_menu_never_launches() {
    for cancel in [true, false] {
        let mut s = Session::default();
        s.compare(Style::Launch);
        s.key(Key::ShiftLeft, true);
        ticks(&mut s, 48);
        assert!(s.gesture.charging() && s.gesture.wind > 0.96);
        if cancel {
            call(&mut s, Style::Launch);
        } else {
            key(&mut s, Key::Escape);
        }
        s.key(Key::ShiftLeft, false);
        if !cancel {
            key(&mut s, Key::Escape);
        }
        assert!(!ticks(&mut s, 60).contains(&Cue::Split));
        assert!(!s.game.slipping());
    }
}

#[test]
fn early_landing_cancels_every_variant_and_does_not_restart_a_flight() {
    for style in Style::ALL {
        let mut s = Session::default();
        s.compare(style);
        launch(&mut s, style, 36);
        ticks(&mut s, 48);
        key(&mut s, Key::KeyE);
        let sounds = ticks(&mut s, 72);
        assert!(sounds.contains(&Cue::Recall) && !sounds.contains(&Cue::Split));
        assert!(s.game.grounded() && s.game.home() == 3);
        assert_eq!(s.game.pulse(), None);
    }
}

#[test]
fn a_tap_beside_the_aimed_bell_is_a_movement_and_explains_the_missing_line() {
    let mut s = Session::default();
    s.compare(Style::Carry);
    tap(&mut s);
    let heard = ticks(&mut s, 45);
    assert!(heard.contains(&Cue::Recall) && !heard.contains(&Cue::Answer));
    assert_eq!(s.comparison.as_ref().map(|c| c.answers.short), Some(1));
    assert!(s.notice().is_some_and(|note| note.contains("farther")));
}

fn trial(
    style: Style,
    delay: usize,
    wind: usize,
    beat: bool,
    forward: bool,
    mouse_turn: Option<f32>,
) -> Result<(), String> {
    let mut s = Session::default();
    s.resume_journey(Progress::default());
    s.records.toy = true;
    s.records.best = [810, 947];
    let before = (s.profile(), s.records);
    s.compare(style);
    if forward {
        s.key(Key::KeyW, true);
    }
    launch(&mut s, style, wind);
    let mut release = None;
    let mut turn = None;
    let mut second = None;
    let mut contacts = Vec::new();
    let mut phase = Phase::Tell;
    for tick in 0..1500 {
        if (s.profile(), s.records) != before {
            return Err("comparison changed the saved story".into());
        }
        if s.panel == Panel::Finish {
            assert_eq!(contacts.len(), 2);
            assert!(s.comparison_done());
            assert_eq!(
                s.comparison.as_ref().map(|c| c.visits[style as usize]),
                Some(Visit::Bow)
            );
            key(&mut s, Key::Escape);
            assert_eq!(s.panel, Panel::Finish);
            key(&mut s, Key::KeyR);
            assert!(s.menu.is_none() && s.game.ticks == 0);
            assert_eq!(s.comparison.as_ref().map(|t| t.style), Some(style));
            assert_eq!((s.profile(), s.records), before);
            key(&mut s, Key::Digit3);
            assert_eq!(
                s.comparison.as_ref().map(|c| c.visits[style as usize]),
                Some(Visit::Bow)
            );
            assert_eq!((s.profile(), s.records), before);
            return Ok(());
        }
        let ox = s
            .night
            .as_ref()
            .and_then(|n| n.ox.as_ref())
            .ok_or("lost the Ox")?;
        if ox.phase != phase {
            phase = ox.phase;
            if phase == Phase::Pivot {
                turn = Some(tick + delay);
            } else if phase == Phase::Sweep {
                second = Some(tick + delay);
            } else if phase == Phase::Recover {
                return Err(format!(
                    "failed at {tick}, rings {contacts:?} loose {} crossed {} mask at {:?}",
                    ox.loose, ox.crossed, s.game.pose.feet
                ));
            }
        }
        if ox.release_now() && release.is_none() {
            release = Some(tick + delay);
        }
        if tick == 58 && style == Style::Wingbeat && beat {
            tap(&mut s);
        }
        if let Some(start) = turn
            && (start..start + 60).contains(&tick)
        {
            if let Some(angle) = mouse_turn {
                // A half-second swipe, with no target reading or correction.
                let step = tick - start;
                let ease = |i: usize| {
                    let f = i as f32 / 60.;
                    f * f * (3. - 2. * f)
                };
                let amount = ease(step + 1) - ease(step);
                s.mouse_look(glam::vec2(-angle, 0.06) * amount, 0.);
                assert!(!s.camera.following());
            } else if tick == start {
                key(&mut s, Key::Tab);
            }
        }
        if second == Some(tick) {
            if forward {
                s.key(Key::KeyW, true);
            }
            launch(&mut s, style, wind);
        }
        if release == Some(tick) {
            call(&mut s, style);
            if forward {
                s.key(Key::KeyW, false);
            }
            release = None;
        }
        let cues = ticks(&mut s, 1);
        assert!(!cues.contains(&Cue::RecallOpen));
        if cues.contains(&Cue::Answer) {
            contacts.push(tick);
        }
    }
    Err(format!("stuck in {phase:?} after {contacts:?}"))
}

#[test]
fn each_gesture_can_link_both_bells_on_the_same_prompt_with_a_real_response_delay() {
    let mut problems = Vec::new();
    for style in Style::ALL {
        for delay in [22, 24, 27, 30] {
            for &(wind, beat) in match style {
                Style::Carry => &[(0, false)][..],
                Style::Launch => &[(0, false), (24, false), (52, false)][..],
                Style::Wingbeat => &[(0, false), (0, true)][..],
            } {
                if let Err(why) = trial(style, delay, wind, beat, false, None) {
                    problems.push(format!("{style:?} {delay} {wind} {beat} {why}"));
                }
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn turn_the_whole_pass_with_the_mouse_alone() -> Result<(), String> {
    for (style, degrees) in [
        (Style::Carry, 132_f32),
        (Style::Launch, 98.),
        (Style::Wingbeat, 99.),
    ] {
        trial(style, 24, 52, true, false, Some(degrees.to_radians()))
            .map_err(|why| format!("{style:?} {why}"))?;
    }
    Ok(())
}

#[test]
fn a_second_call_cancels_the_buffered_grip_without_cutting_the_first_return() {
    for style in [Style::Launch, Style::Wingbeat] {
        for first in [2, 54] {
            let mut s = Session::default();
            s.compare(style);
            tap(&mut s);
            ticks(&mut s, first);
            call(&mut s, style);
            let mut cues = ticks(&mut s, 2);
            tap(&mut s);
            cues.extend(ticks(&mut s, 2));
            call(&mut s, style);
            cues.extend(ticks(&mut s, 80));
            assert!(!cues.contains(&Cue::Split), "{style:?} after {first} ticks");
            assert_eq!(cues.iter().filter(|&&c| c == Cue::Recall).count(), 1);
            assert!(!s.gesture.flying() && !s.game.slipping());
            assert_eq!(s.game.home(), 3);
            // The cancellation must not eat the next deliberate launch.
            tap(&mut s);
            assert!(ticks(&mut s, 2).contains(&Cue::Split));
        }
    }
}

#[test]
fn retry_waits_for_a_fresh_carry_press_even_when_the_grip_stays_down() {
    let mut s = Session::default();
    s.compare(Style::Carry);
    s.key(Key::ShiftLeft, true);
    assert!(ticks(&mut s, 30).contains(&Cue::Split));
    key(&mut s, Key::KeyR);
    ticks(&mut s, 100);
    assert!(s.comparison.as_ref().is_some_and(|test| test.waiting));
    s.key(Key::ShiftLeft, false);
    ticks(&mut s, 10);
    assert!(s.comparison.as_ref().is_some_and(|test| test.waiting));
    s.key(Key::ShiftLeft, true);
    assert!(ticks(&mut s, 1).contains(&Cue::Split));
    assert!(s.comparison.as_ref().is_some_and(|test| !test.waiting));
}

#[test]
fn a_new_slip_buffered_before_the_first_call_arrives_stays_open() {
    for style in [Style::Launch, Style::Wingbeat] {
        let mut s = Session::default();
        s.compare(style);
        tap(&mut s);
        ticks(&mut s, 2);
        call(&mut s, style);
        ticks(&mut s, 2);
        tap(&mut s);
        let effects = ticks(&mut s, 50);
        assert_eq!(effects.iter().filter(|&&c| c == Cue::Split).count(), 1);
        assert_eq!(
            effects.iter().filter(|&&c| c == Cue::Recall).count(),
            1,
            "{style:?}"
        );
        assert!(s.game.slipping(), "{style:?}");
    }
}

#[test]
fn a_tap_cannot_borrow_force_from_the_last_fading_launch() {
    let mut s = Session::default();
    s.compare(Style::Launch);
    launch(&mut s, Style::Launch, 55);
    ticks(&mut s, 1);
    call(&mut s, Style::Launch);
    ticks(&mut s, 1);
    tap(&mut s);
    assert!(
        (0..60).any(|_| ticks(&mut s, 1).contains(&Cue::Split)),
        "lost the second takeoff"
    );
    assert_eq!(s.game.pulse(), Some((Impulse::Launch(0.), 0.)));
}

#[cfg(feature = "dev-viewer")]
#[test]
fn trial_shortcuts_inside_the_inspector_and_sound_check_never_enter_the_campaign() {
    for submenu in [Key::KeyI, Key::KeyO, Key::Escape] {
        for (keycode, style) in [Key::Digit1, Key::Digit2, Key::Digit3]
            .into_iter()
            .zip(Style::ALL)
        {
            let mut s = Session::default();
            s.compare(Style::Launch);
            let before = s.profile();
            key(&mut s, submenu);
            key(&mut s, keycode);
            assert_eq!(s.profile(), before, "{submenu:?} {keycode:?}");
            assert_eq!(s.comparison.as_ref().map(|c| c.style), Some(style));
            assert!(s.inspect.is_none() && s.menu.is_none());
        }
    }
}

#[test]
fn resuming_a_keyboard_trial_after_focus_loss_restores_steering_without_a_call() {
    for style in [Style::Launch, Style::Wingbeat] {
        let mut s = Session::default();
        s.compare(style);
        tap(&mut s);
        ticks(&mut s, 18);
        s.suspend();
        s.want_mouse = false;
        let tick = s.game.ticks;
        ticks(&mut s, 6);
        assert_eq!(s.game.ticks, tick);
        key(&mut s, Key::Enter);
        assert!(s.want_mouse && s.menu.is_none());
        let sound = ticks(&mut s, 20);
        assert!(!sound.contains(&Cue::Recall) && s.game.slipping());
    }
}

#[test]
fn a_moving_wind_up_keeps_the_sweep_within_reach() -> Result<(), String> {
    for reaction in [22, 24, 27, 30] {
        for wind in [24, 52, 85] {
            trial(Style::Launch, reaction, wind, false, true, None)?;
        }
    }
    Ok(())
}

#[test]
fn each_gesture_voices_only_an_accepted_motion() {
    let mut s = Session::default();
    s.compare(Style::Launch);
    s.key(Key::ShiftLeft, true);
    let wind = ticks(&mut s, 160);
    assert_eq!(wind.iter().filter(|&&c| c == Cue::LaunchReady).count(), 1);
    // No time in the encounter should be spent reading a stationary charge.
    assert_eq!(s.game.ticks, 0);

    s.compare(Style::Wingbeat);
    tap(&mut s);
    assert!(!ticks(&mut s, 31).contains(&Cue::Wingbeat));
    tap(&mut s);
    assert!(ticks(&mut s, 1).contains(&Cue::Wingbeat));
    tap(&mut s);
    assert!(!ticks(&mut s, 20).contains(&Cue::Wingbeat));

    s.compare(Style::Carry);
    launch(&mut s, Style::Carry, 0);
    assert!(!ticks(&mut s, 31).contains(&Cue::Carry));
    call(&mut s, Style::Carry);
    let sounds = ticks(&mut s, 12);
    assert!(sounds.contains(&Cue::Recall));
    assert_eq!(sounds.iter().filter(|&&c| c == Cue::Carry).count(), 1);
}

#[test]
fn hovering_from_the_first_tick_catches_the_launch_at_the_feet() {
    for style in Style::ALL {
        let mut s = Session::default();
        s.compare(style);
        let start = s.game.pose.feet;
        s.key(Key::AltLeft, true);
        launch(&mut s, style, 52);
        ticks(&mut s, 24);
        let distance = (s.game.pose.feet - start).with_y(0.).length();
        assert!(
            s.game.slipping() && distance < 0.08,
            "{style:?} moved {distance}m"
        );
        s.key(Key::AltLeft, false);
        ticks(&mut s, 35);
        assert!((s.game.pose.feet - start).with_y(0.).length() > 3.);
    }
}

#[test]
fn a_resting_pad_cannot_start_the_clock_or_take_mouse_steering() {
    use gilrs::Axis;
    for value in [0., 0.145, 0.17, 0.18] {
        let mut s = Session::default();
        s.compare(Style::Wingbeat);
        s.mouse_look(glam::vec2(1.5, 0.), 0.);
        ticks(&mut s, 1);
        s.queue(Action::Axis(Axis::LeftStickY, value), 0.);
        s.queue(Action::Axis(Axis::RightStickX, value), 0.);
        key(&mut s, Key::Tab);
        ticks(&mut s, 72);
        assert!(s.camera.yaw.abs() < 0.1, "couldn't turn at {value}");
        assert_eq!(s.game.ticks, 0, "started at {value}");
        let feet = s.game.pose.feet;
        tap(&mut s);
        ticks(&mut s, 120);
        assert!(s.game.pose.feet.distance(feet) > 16., "slowed at {value}");
    }
}

#[test]
fn a_light_stick_nudge_keeps_the_pace_of_mouse_flight() {
    use gilrs::Axis;
    for dir in [Axis::LeftStickX, Axis::LeftStickY] {
        for drift in [-0.2, 0.2] {
            let mut s = Session::default();
            s.compare(Style::Wingbeat);
            s.queue(Action::Axis(dir, drift), 0.);
            let feet = s.game.pose.feet;
            tap(&mut s);
            ticks(&mut s, 68);
            let delta = s.game.pose.feet - feet;
            assert!(
                delta.z < -8. && delta.x.abs() < 0.3,
                "lost forward speed with {drift}: {delta:?}"
            );
        }
    }
}

#[test]
fn double_turn_early_bow_replaces_the_amber_stamp_with_jade() -> Result<(), &'static str> {
    let mut s = Session::default();
    s.double_turn();
    key(&mut s, Key::KeyJ);
    ticks(&mut s, 120);
    s.key(Key::KeyW, true);
    tap(&mut s);
    s.mouse_look(glam::vec2(0., -0.68), 0.);
    ticks(&mut s, 16);
    s.mouse_look(glam::vec2(0., 0.68), 0.);
    ticks(&mut s, 57);
    call(&mut s, Style::Launch);
    ticks(&mut s, 5);
    let stamp = s.world().accent(s.game.pose.time);
    assert!(stamp.tint[0] > stamp.tint[1]);
    assert_eq!(stamp.foil, [0.; 4]);

    assert!(ticks(&mut s, 18).contains(&Cue::SoloBell));
    let ox = s
        .night
        .as_ref()
        .and_then(|n| n.ox.as_ref())
        .ok_or("Missing Ox")?;
    assert_eq!(ox.phase, Phase::Bow);
    assert!(ox.double_plant_age().is_some_and(|age| age < 0.25));
    let jade = s.world().accent(s.game.pose.time);
    assert!(jade.tint[1] > jade.tint[0] && jade.foil[1] > jade.foil[0]);
    Ok(())
}

#[test]
fn double_turn_low_launch_from_practice() -> Result<(), &'static str> {
    let mut s = Session::default();
    s.double_turn();
    s.key(Key::KeyA, true);
    ticks(&mut s, 10);
    s.key(Key::KeyA, false);
    ticks(&mut s, 120);
    s.key(Key::KeyW, true);
    for _ in 0..250 {
        ticks(&mut s, 1);
        if let Some(bell) = s
            .night
            .as_ref()
            .and_then(|n| n.ox.as_ref())
            .filter(|o| o.check_open(&s.game))
            .map(|o| o.target())
        {
            // The marker stays with the raised bell on the run to the hoof.
            let goal = s.goal(s.game.pose).at.ok_or("Missing marker")?;
            assert!(goal.distance(bell) < 1.5, "{goal}");
            key(&mut s, Key::KeyJ);
            let mut sounds = ticks(&mut s, 4);
            assert!(sounds.contains(&Cue::LowCheck));
            tap(&mut s);
            for _ in 0..60 {
                sounds.extend(ticks(&mut s, 1));
                if sounds.contains(&Cue::SoloBell) {
                    break;
                }
            }
            assert!(sounds.contains(&Cue::SoloBell));
            assert!(!sounds.contains(&Cue::RecallOpen));
            ticks(&mut s, 12);
            let jade = s.world().accent(s.game.pose.time);
            assert!(jade.tint[1] > jade.tint[0] && jade.foil[1] > jade.foil[0]);
            assert!(
                s.night
                    .as_ref()
                    .and_then(|n| n.ox.as_ref())
                    .is_some_and(|o| o.low_stop)
            );
            return Ok(());
        }
    }
    Err("The low approach missed the hoof")
}
#[test]
fn double_turn_is_optional_and_practice_keeps_the_story() {
    use cf_gameplay::flight::journey::{DOUBLE_MARK, REPLAY};
    for wins in [1, 2] {
        let progress = Progress {
            wins,
            place: Place::Square,
            fitted: true,
            through: true,
            lesson: Lesson::Final,
            ..Progress::default()
        };
        for (point, double) in [(DOUBLE_MARK, true), (REPLAY, false)] {
            let (mut n, mut g) = Journey::resume(progress);
            g.pose.feet = point.with_y(0.);
            n.step(&mut g, Input::default(), true);
            assert_eq!(
                n.ox.as_ref().map(|o| o.double_turn),
                if double && wins == 1 {
                    None
                } else {
                    Some(double)
                }
            );
        }
        let mut s = Session::default();
        s.resume_journey(progress);
        let prior = s.checkpoint;
        s.double_turn();
        ticks(&mut s, 30);
        assert!(s.comparison.as_ref().is_some_and(|c| c.waiting));
        key(&mut s, Key::KeyJ);
        ticks(&mut s, 230);
        assert!(
            s.night
                .as_ref()
                .and_then(|n| n.ox.as_ref())
                .is_some_and(|o| o.planted())
        );
        s.restart();
        assert!(
            s.comparison
                .as_ref()
                .is_some_and(|c| c.double_turn && c.waiting)
        );
        assert_eq!(s.checkpoint, prior);
    }
}
