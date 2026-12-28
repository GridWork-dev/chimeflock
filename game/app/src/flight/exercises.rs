//! Exercise the same input, fixed-step and cue paths as the native window.
#[cfg(feature = "dev-viewer")]
use super::inspect::Subject;
use super::{input::Action, panel::Panel, session::Session, sound::Cue};
use cf_gameplay::flight::{
    HZ, Impulse, Pose,
    drill::{Answer, RESCUE},
};
use glam::vec2;
use winit::keyboard::KeyCode as Key;

fn tap(s: &mut Session, key: Key) {
    s.key(key, true);
    s.key(key, false);
}

fn recall(s: &mut Session) {
    s.queue(Action::RightMouse(true), 0.);
    s.queue(Action::RightMouse(false), 0.);
}

fn ticks(s: &mut Session, count: u32) -> Vec<Cue> {
    let mut heard = Vec::new();
    for _ in 0..count {
        s.advance(1. / f64::from(HZ), 1.6, |cue, _, _| heard.push(cue));
    }
    heard
}

#[test]
fn winding_in_an_exercise_gives_one_launch_and_a_separate_call() {
    for key in [Key::Digit1, Key::Digit2] {
        let mut s = Session::default();
        tap(&mut s, key);
        s.key(Key::ShiftLeft, true);
        let charge = ticks(&mut s, 60);
        assert!(!s.game.slipping() && !charge.contains(&Cue::Split));
        assert_eq!(charge.iter().filter(|&&c| c == Cue::LaunchReady).count(), 1);

        s.key(Key::ShiftLeft, false);
        let mut flight = ticks(&mut s, 1);
        assert_eq!(s.game.pulse(), Some((Impulse::Launch(1.), 0.)));
        flight.extend(ticks(&mut s, 71));
        assert!(s.game.slipping() && !flight.contains(&Cue::Recall));
        assert_eq!(flight.iter().filter(|&&c| c == Cue::Split).count(), 1);

        recall(&mut s);
        let returning = ticks(&mut s, 90);
        assert_eq!(returning.iter().filter(|&&c| c == Cue::Recall).count(), 1);
        assert!(s.game.grounded() && s.game.home() == 3);
    }
}

#[test]
fn mouse_moves_between_redraws_steer_the_same_slip_at_two_rates() {
    let fly = |batch: u32| {
        let mut s = Session::default();
        let mut heard = Vec::new();
        let mut listen = |cue, _, _| heard.push(cue);
        let dt = 1. / f64::from(HZ);
        s.key(Key::KeyW, true);
        tap(&mut s, Key::ShiftLeft);
        // A half-tick redraw shows new aim without advancing the player.
        s.mouse_look(vec2(0.12, 0.), 0.25 * dt);
        let (_, view) = s.advance(0.5 * dt, 1.6, &mut listen);
        assert_eq!(s.game.ticks, 0);
        assert!((view.aim - view.eye).x > 0.08);
        // Send two packets per tick, straddling the simulation boundary.
        for _ in 0..48 / batch {
            for tick in 0..batch {
                s.mouse_look(vec2(0.024, 0.003), (f64::from(tick) + 0.17) * dt);
                s.mouse_look(vec2(-0.008, -0.002), (f64::from(tick) + 0.91) * dt);
            }
            s.advance(f64::from(batch) * dt, 1.6, &mut listen);
        }
        assert!(s.game.slipping() && s.camera.yaw < -0.7);
        recall(&mut s);
        s.advance(dt, 1.6, &mut listen);
        assert!(!s.game.slipping());
        assert_eq!(heard, [Cue::Split, Cue::Recall]);
        (s.game.pose, s.camera.yaw, s.camera.elevation)
    };
    assert_eq!(fly(4), fly(1));
}

fn approach(airborne: u32) -> Session {
    let mut s = Session::default();
    tap(&mut s, Key::Digit2);
    s.key(Key::KeyW, true);
    tap(&mut s, Key::ShiftLeft);
    let heard = ticks(&mut s, airborne);
    assert!(heard.contains(&Cue::Hoof) && heard.contains(&Cue::Split));
    recall(&mut s);
    s
}

fn score(s: &Session) -> Option<(Answer, u32, u32)> {
    s.practice
        .as_ref()
        .map(|p| (p.drill.answer, p.rings, p.interrupts))
}

#[test]
fn only_a_full_return_interrupts_and_one_restores_the_chimes() {
    let mut full = approach(90);
    let mut heard = ticks(&mut full, 12);
    assert!(
        full.practice
            .as_ref()
            .is_some_and(|b| b.drill.can_interrupt())
    );
    heard.extend(ticks(&mut full, 78));
    assert!(
        !full
            .practice
            .as_ref()
            .is_some_and(|b| b.drill.can_interrupt())
    );
    assert_eq!(score(&full), Some((Answer::Interrupt, 1, 1)));
    assert!(heard.contains(&Cue::Interrupt) && heard.contains(&Cue::Land));
    assert!(!heard.contains(&Cue::LightLand));

    let mut early = approach(80);
    tap(&mut early, Key::KeyE);
    let heard = ticks(&mut early, 90);
    assert_eq!(score(&early), Some((Answer::Ring, 1, 0)));
    assert!(
        !early
            .practice
            .as_ref()
            .is_some_and(|b| b.drill.can_interrupt())
    );
    let bell: Vec<_> = heard
        .into_iter()
        .filter(|cue| {
            matches!(
                cue,
                Cue::LightLand | Cue::Land | Cue::Answer | Cue::Interrupt | Cue::Ring
            )
        })
        .collect();
    assert_eq!(bell, [Cue::LightLand, Cue::Answer]);

    tap(&mut early, Key::Digit1);
    assert!(early.practice.is_none());
    assert_eq!(early.game.pose, Pose::default());
    early.key(Key::KeyW, true);
    tap(&mut early, Key::ShiftLeft);
    let heard = ticks(&mut early, 84);
    assert!(heard.contains(&Cue::Ring) && !heard.contains(&Cue::Hoof));
}

fn loose_bell() -> Session {
    let mut s = approach(80);
    s.key(Key::KeyW, false);
    tap(&mut s, Key::KeyE);
    for _ in 0..60 {
        if ticks(&mut s, 1).contains(&Cue::Graze) {
            break;
        }
    }
    assert_eq!(score(&s), Some((Answer::Loose, 0, 0)));
    s
}

#[test]
fn the_last_rescue_tick_accepts_one_click_and_the_next_is_too_late() {
    let limit = (RESCUE * HZ).round() as u32;
    let mut last = loose_bell();
    ticks(&mut last, limit - 1);
    last.controls.strike();
    assert_eq!(ticks(&mut last, 2), [Cue::Strike, Cue::Answer]);
    assert_eq!(score(&last), Some((Answer::Rescue, 1, 0)));

    let mut late = loose_bell();
    ticks(&mut late, limit);
    late.controls.strike();
    assert!(ticks(&mut late, 2).is_empty());
    assert_eq!(score(&late), Some((Answer::None, 0, 0)));
}

// Replay one second of device events. Each timestamp is in simulation ticks,
// but the window reports only the time elapsed since its most recent redraw.
fn replay(s: &mut Session, fps: u32, actions: impl IntoIterator<Item = (f64, Action)>) -> Vec<Cue> {
    let mut pending = actions.into_iter().peekable();
    let mut heard = Vec::new();
    let step = f64::from(HZ) / f64::from(fps);
    for frame in 0..fps {
        let start = f64::from(frame) * step;
        let end = f64::from(frame + 1) * step;
        while let Some((at, action)) = pending.next_if(|(at, _)| *at <= end) {
            s.queue(action, (at - start) / f64::from(HZ));
        }
        s.advance(1. / f64::from(fps), 1.6, |cue, _, _| heard.push(cue));
    }
    assert!(pending.next().is_none());
    heard
}

#[test]
fn a_late_click_cannot_rescue_a_bell_on_an_earlier_catch_up_tick() {
    let limit = (RESCUE * HZ).round() as u32;
    for fps in [30, 60, 120, 144] {
        for delay in [1.99, 2., 2.01, 3.5] {
            let mut s = loose_bell();
            ticks(&mut s, limit - 2);
            let heard = replay(&mut s, fps, [(delay, Action::Strike)]);
            if delay <= 2. {
                assert_eq!(heard, [Cue::Strike, Cue::Answer]);
                assert_eq!(score(&s), Some((Answer::Rescue, 1, 0)));
            } else {
                assert!(
                    heard.is_empty(),
                    "{fps} Hz, click at {delay} ticks: {heard:?}"
                );
                assert_eq!(score(&s), Some((Answer::None, 0, 0)));
            }
        }
    }
}

#[test]
fn fractional_launch_recall_and_short_landing_tap_survive_redraw_batching() {
    let fly = |fps, early| {
        let mut s = Session::default();
        tap(&mut s, Key::Digit2);
        let mut actions = vec![
            (0.1, Action::Key(Key::KeyW, true)),
            (0.2, Action::Key(Key::ShiftLeft, true)),
            (0.6, Action::Key(Key::ShiftLeft, false)),
            (95.5, Action::RightMouse(true)),
            (95.8, Action::RightMouse(false)),
        ];
        if early {
            actions.push((98.2, Action::Key(Key::KeyE, true)));
            actions.push((98.7, Action::Key(Key::KeyE, false)));
        }
        let heard = replay(&mut s, fps, actions);
        assert!(heard.contains(&Cue::Recall));
        assert_eq!(heard.contains(&Cue::LightLand), early);
        assert_eq!(score(&s), Some((Answer::Ring, 1, 0)));
        (s.game.pose, score(&s), heard)
    };
    for early in [false, true] {
        let reference = fly(120, early);
        for fps in [30, 60, 144] {
            assert_eq!(fly(fps, early), reference, "{fps} Hz, early {early}");
        }
    }
}

#[test]
fn switching_out_of_play_discards_unconsumed_device_events() {
    for key in [
        Key::Escape,
        #[cfg(feature = "dev-viewer")]
        Key::KeyI,
        Key::KeyR,
    ] {
        let mut s = loose_bell();
        s.queue(Action::Strike, 1.5 / f64::from(HZ));
        s.queue(Action::Key(Key::ShiftLeft, true), 3.2 / f64::from(HZ));
        s.queue(Action::Key(Key::ShiftLeft, false), 3.5 / f64::from(HZ));
        tap(&mut s, key);
        if key != Key::KeyR {
            tap(&mut s, Key::Escape);
        }
        assert!(s.menu.is_none() && !s.viewing());
        let start = s.game.ticks;
        let heard = ticks(&mut s, 4);
        assert_eq!(s.game.ticks, start + 4);
        assert!(
            !heard.contains(&Cue::Strike) && !heard.contains(&Cue::Split),
            "{key:?}"
        );
    }
}

#[cfg(feature = "dev-viewer")]
#[test]
fn opening_sound_check_before_the_first_redraw_keeps_practice_silent() {
    let mut s = Session::default();
    tap(&mut s, Key::Digit2);
    tap(&mut s, Key::KeyO);
    assert!(s.listening());
    assert!(ticks(&mut s, 1).is_empty());
    assert_eq!(s.game.ticks, 0);
    tap(&mut s, Key::KeyO);
    assert!(ticks(&mut s, 1).contains(&Cue::Hoof));
}

#[cfg(feature = "dev-viewer")]
#[test]
fn inspecting_and_listening_resume_the_same_open_rescue_without_input_leaks() {
    let mut live = loose_bell();
    let mut s = loose_bell();
    let half = 0.5 / f64::from(HZ);
    let (visible, _) = live.advance(half, 1.6, |_, _, _| {});
    s.advance(half, 1.6, |_, _, _| {});
    s.mouse_look(vec2(0.4, 0.), 0.01);
    tap(&mut s, Key::KeyI);
    assert_eq!(s.inspect.as_ref().map(|i| i.subject), Some(Subject::Moment));
    let (frozen, _) = s.advance(0.1, 1.6, |_, _, _| {});
    assert_eq!(frozen, visible);
    tap(&mut s, Key::KeyD);
    assert_eq!(s.inspect.as_ref().map(|i| i.subject), Some(Subject::Saint));
    tap(&mut s, Key::Period);
    assert_eq!(
        s.inspect.as_ref().map(|i| (i.subject, i.tick, i.playing)),
        Some((Subject::Saint, 1, false))
    );
    tap(&mut s, Key::Space);
    assert_eq!(s.inspect.as_ref().map(|i| i.subject), Some(Subject::Saint));
    // The Saint has its own timeline. Choose the slip explicitly.
    tap(&mut s, Key::KeyD);
    tap(&mut s, Key::KeyD);
    assert_eq!(s.inspect.as_ref().map(|i| i.subject), Some(Subject::Motion));
    assert!(s.world().practice.is_none());
    assert!(ticks(&mut s, 24).is_empty());

    tap(&mut s, Key::KeyO);
    assert!(s.listening() && s.audio.solo && !s.audio.play);
    tap(&mut s, Key::Space);
    assert!(s.audio.play && s.audio.cue() == Cue::Hoof);
    tap(&mut s, Key::ArrowRight);
    assert_eq!(s.audio.cue(), Cue::Graze);
    tap(&mut s, Key::Escape);
    assert!(!s.audio.play && s.panel == Panel::Square);
    assert!(s.menu.is_none() && s.inspect.as_ref().map(|i| i.subject) == Some(Subject::Motion));
    s.key(Key::KeyW, true);
    tap(&mut s, Key::KeyJ);
    tap(&mut s, Key::Escape);
    assert!(s.inspect.is_none() && s.world().practice.is_some());

    // Only the live game's sound desk may lead into its pause menu.
    tap(&mut s, Key::KeyO);
    tap(&mut s, Key::Escape);
    assert_eq!(s.panel, Panel::Settings);
    assert_eq!(s.menu, Some(Panel::Settings.home_row(Panel::Listen)));
    for page in [Panel::Sound, Panel::Picture, Panel::Controls] {
        tap(&mut s, Key::ArrowUp);
        tap(&mut s, Key::Enter);
        assert_eq!(s.panel, page);
        assert!(ticks(&mut s, 4).is_empty());
        tap(&mut s, Key::Escape);
    }
    tap(&mut s, Key::Escape);
    assert_eq!(s.panel, Panel::Square);
    tap(&mut s, Key::Escape);
    assert!(s.menu.is_none() && s.inspect.is_none() && s.world().practice.is_some());
    assert_eq!(s.game.ticks, live.game.ticks);
    assert_eq!(ticks(&mut s, 4), ticks(&mut live, 4));
    assert_eq!(s.game.pose, live.game.pose);
    assert_eq!(s.camera.yaw, live.camera.yaw);
    assert_eq!(score(&s), Some((Answer::Loose, 0, 0)));
}

#[test]
fn reserved_key_has_a_way_out_and_valid_changes_reach_the_hints() {
    let mut s = Session::default();
    s.panel = Panel::Keys;
    s.menu = Some(0);
    s.choose(1, true);
    tap(&mut s, Key::KeyR);
    assert!(s.reserved && s.binding == Some(0) && s.keys.key_name(0) == "W");
    tap(&mut s, Key::KeyT);
    assert!(s.binding.is_none() && !s.reserved);
    assert_eq!(s.keys.movement_label(), "T A S D");
    s.menu = Some(4);
    s.choose(1, true);
    tap(&mut s, Key::KeyM);
    assert!(!s.options.muted && s.reserved);
    tap(&mut s, Key::Escape);
    assert!(s.binding.is_none() && !s.reserved);
    s.choose(1, true);
    tap(&mut s, Key::AltRight);
    assert_eq!(s.keys.key_name(4), "Option");
    // Leave bindings, Controls and Settings before switching exercises.
    tap(&mut s, Key::Escape);
    tap(&mut s, Key::Escape);
    tap(&mut s, Key::Escape);
    assert_eq!(s.panel, Panel::Square);
    tap(&mut s, Key::Digit1);
    tap(&mut s, Key::AltRight);
    assert!(ticks(&mut s, 1).contains(&Cue::Split));
    assert_eq!(s.game.pulse(), Some((Impulse::Launch(0.), 0.)));
    recall(&mut s);
    assert!(ticks(&mut s, 30).contains(&Cue::Recall));
}

#[test]
fn a_requested_turn_in_either_exercise_faces_its_visible_goal() {
    for (key, reverse) in [
        (Key::Digit1, false),
        (Key::Digit2, false),
        (Key::Digit2, true),
    ] {
        let mut s = Session::default();
        tap(&mut s, key);
        s.options.steady = reverse;
        s.key(Key::KeyA, true);
        ticks(&mut s, 110);
        s.key(Key::KeyA, false);
        // In bell practice this pins the Saint against a bridge post.
        // A half-turn takes longer than the moving target follow window.
        if reverse {
            s.turn(vec2(std::f32::consts::PI, 0.));
        }
        ticks(&mut s, 16);
        let start = s.game.pose.feet;
        tap(&mut s, Key::Tab);
        ticks(&mut s, 92);
        let live = s.presented.map(|v| v.matrix());
        let (pose, view) = s.advance(0., 1.6, |_, _, _| {});
        assert_eq!(live, Some(view.matrix()));
        let marker = match &s.practice {
            None => cf_gameplay::flight::CHIMES[0].center,
            Some(p) => p.drill.target(pose.time),
        };
        let screen = view.project(marker);
        assert!(
            screen.is_some_and(|uv| (uv.x - 0.5).abs() < 0.05 && (0.15..0.85).contains(&uv.y)),
            "{key:?} left the goal at {screen:?} after turning, reverse {reverse}"
        );
        super::camera::assert_framed(view, pose, &s.game.court);
        assert!(
            s.game.pose.feet.distance(start) < 0.25,
            "{key:?} centering shifted the Saint from {start} to {}",
            s.game.pose.feet
        );
    }
}

#[test]
fn free_flight_skips_rung_chimes_and_stops_targeting_when_done() {
    let mut s = Session::default();
    s.game.chimes = 0b110101;
    assert_eq!(s.focus_point(), Some(cf_gameplay::flight::CHIMES[1].center));
    s.game.chimes = 0b111111;
    assert_eq!(s.focus_point(), None);
}
