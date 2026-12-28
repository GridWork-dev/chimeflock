use super::*;
use crate::flight::{
    folio::{Hit, Layout, Page},
    input::Action,
    sound::Cue,
};
#[cfg(feature = "dev-viewer")]
use gilrs::Axis;
use gilrs::Button;
use glam::vec2;
use winit::keyboard::KeyCode as Key;

const SIZE: PhysicalSize<u32> = PhysicalSize::new(1280, 720);

#[test]
fn focus_occlusion_and_zero_size_each_suspend_until_every_gate_is_open() {
    use Change::*;
    let now = Instant::now();
    assert!(!Display::new(false, SIZE).active());
    for (stop, resume) in [
        (Focus(false), Focus(true)),
        (Occlusion(true), Occlusion(false)),
        (Size(PhysicalSize::new(1280, 0)), Size(SIZE)),
        (Size(PhysicalSize::new(0, 720)), Size(SIZE)),
        (SurfaceHidden, Acquired),
    ] {
        let mut d = Display::new(true, SIZE);
        let mut s = Session::default();
        s.want_mouse = true;
        s.key(Key::ShiftLeft, true);
        let mut last = now;
        d.change(stop, &mut s, &mut last, now);
        assert!(!d.active() && !s.want_mouse && s.menu.is_some());
        assert!(!d.schedule(&s, last, now).1);
        d.change(Focus(false), &mut s, &mut last, now);
        d.change(Occlusion(true), &mut s, &mut last, now);
        d.change(resume, &mut s, &mut last, now);
        assert!(!d.active());
        let later = now + Duration::from_secs(5);
        d.change(Focus(true), &mut s, &mut last, later);
        d.change(Occlusion(false), &mut s, &mut last, later);
        assert!(d.active() && s.menu.is_some() && !s.want_mouse);
        assert_eq!(last, later);
        assert_eq!(s.game.ticks, 0);
        s.pause(false);
        s.advance(1. / 120., 1.6, |_, _, _| {});
        assert!(!s.gesture.charging());
    }
}

#[test]
fn missed_frames_retry_without_spinning_or_losing_a_static_redraw() {
    let now = Instant::now();
    for paused in [false, true] {
        let mut d = Display::new(true, SIZE);
        let mut s = Session::default();
        s.pause(paused);
        let mut last = now;
        assert_eq!(d.schedule(&s, last, now).1, !paused);
        d.change(Change::Timeout, &mut s, &mut last, now);
        assert!(!d.can_draw(now));
        assert_eq!(
            d.schedule(&s, last, now),
            (ControlFlow::WaitUntil(now + IDLE), false)
        );
        let due = now + IDLE;
        assert!(d.can_draw(due) && d.schedule(&s, last, due).1);
        d.change(Change::Acquired, &mut s, &mut last, due);
        assert_eq!(d.schedule(&s, last, due).1, !paused);
        assert_eq!(last, now, "a timeout does not discard game time");
        d.change(Change::SurfaceHidden, &mut s, &mut last, due);
        assert!(!d.schedule(&s, last, due + IDLE).1);
        assert!(d.schedule(&s, last, due + BACKGROUND).1);
        d.change(Change::Occlusion(true), &mut s, &mut last, due);
        assert!(!d.can_draw(due + BACKGROUND));
        assert!(!d.schedule(&s, last, due + BACKGROUND).1);
    }
}

#[test]
fn title_and_steady_mode_do_not_force_a_continuous_poll() {
    let now = Instant::now();
    let d = Display::new(true, SIZE);
    let mut s = Session::welcome(Default::default(), None);
    assert_eq!(
        d.schedule(&s, now, now),
        (ControlFlow::WaitUntil(now + IDLE), false)
    );
    assert!(d.schedule(&s, now, now + IDLE).1);
    s.options.steady = true;
    assert!(!d.schedule(&s, now, now + IDLE).1);
}

#[cfg(feature = "dev-viewer")]
#[test]
fn the_first_arrow_or_stick_turn_after_idle_only_uses_the_time_since_input() {
    for pad in [false, true] {
        let mut d = Display::new(true, SIZE);
        let mut s = Session::default();
        s.key(Key::KeyI, true);
        s.key(Key::KeyH, true);
        let mut last = Instant::now();
        let now = last + Duration::from_secs(10);
        if pad {
            s.controls.axis(Axis::RightStickX, 1.);
        } else {
            s.key(Key::ArrowRight, true);
        }
        assert!(s.controls.orbit().x > 0.);
        d.orbit(&s, &mut last, now);
        let next = now + Duration::from_millis(8);
        d.orbit(&s, &mut last, next);
        assert_eq!(next.duration_since(last), Duration::from_millis(8));
        let (p, _) = s.advance(next.duration_since(last).as_secs_f64(), 1.6, |_, _, _| {});
        assert_eq!(p, s.game.pose);
        assert_eq!(s.game.ticks, 0);
    }
}

#[test]
fn journal_hover_invalidates_on_new_targets_prompt_changes_and_visible_drag_only() {
    let mut s = Session::default();
    s.resume_journey(Default::default());
    s.open_journal();
    let size = vec2(1280., 720.);
    let layout = Layout::new(size);
    let mut mouse = None;
    let first = vec2(layout.x + 32., layout.row(Page::Map, 0) + 18.) / size;
    assert!(journal_move(&mut s, &mut mouse, first, size));
    assert_eq!(s.folio.over, Some(Hit::Row(0)));
    assert!(!journal_move(
        &mut s,
        &mut mouse,
        first + Vec2::X * 0.01,
        size
    ));
    s.pad = true;
    assert!(journal_move(&mut s, &mut mouse, first, size));
    assert!(!s.pad);
    assert!(journal_move(&mut s, &mut mouse, Vec2::ZERO, size));
    assert!(!journal_move(&mut s, &mut mouse, Vec2::ZERO, size));
    s.key(Key::Digit3, true);
    let preview = (layout.art + 0.5 * layout.span) / size;
    assert!(journal_move(&mut s, &mut mouse, preview, size));
    s.journal_click(mouse, size, true);
    assert!(s.folio.dragging());
    assert!(!journal_move(
        &mut s,
        &mut mouse,
        preview + Vec2::Y * 0.01,
        size
    ));
    assert!(journal_move(
        &mut s,
        &mut mouse,
        preview + Vec2::X * 0.01,
        size
    ));
    assert_eq!(s.game.ticks, 0);
}

#[test]
fn a_device_failure_invalidates_once_and_cannot_change_the_saved_setting() {
    let mut s = Session::default();
    let before = s.profile();
    #[cfg(feature = "dev-viewer")]
    {
        s.audio.play = true;
    }
    assert!(audio_status(&mut s, false));
    assert!(!s.audio_available);
    #[cfg(feature = "dev-viewer")]
    assert!(!s.audio.play);
    assert!(!audio_status(&mut s, false));
    s.key(Key::KeyM, true);
    assert_eq!(s.profile(), before);
    assert!(audio_status(&mut s, true));
    assert!(s.audio_available);
}

const CALL: [Cue; 6] = [
    Cue::Split,
    Cue::Recall,
    Cue::WingFirst,
    Cue::WingSecond,
    Cue::WingHome,
    Cue::Land,
];

fn inputs(pad: bool) -> [(u64, Action); 3] {
    let launch = |down| {
        if pad {
            Action::Analog(Button::RightTrigger2, if down { 0.9 } else { 0.1 })
        } else {
            Action::Key(Key::ShiftLeft, down)
        }
    };
    let recall = if pad {
        Action::Button(Button::LeftTrigger, true)
    } else {
        Action::Key(Key::KeyK, true)
    };
    [(121, launch(true)), (166, launch(false)), (230, recall)]
}

#[test]
fn a_blocked_draw_recovers_timed_inputs_without_one_long_catch_up() {
    let fly = |pad: bool, first: f64, intervals: &[f64]| {
        let mut s = Session::default();
        let mut cues = Vec::new();
        let mut inputs = inputs(pad)
            .map(|(ms, action)| (ms as f64 / 1000., action))
            .into_iter()
            .peekable();
        let mut time = 0.;
        for dt in std::iter::once(first).chain(intervals.iter().copied().cycle()) {
            let end = (time + dt).min(1.);
            while let Some((t, action)) = inputs.next_if(|&(t, _)| t <= end) {
                s.queue(action, t - time);
            }
            let before = s.game.ticks;
            let aspect = if end < 0.4 { 1.6 } else { 4. / 3. };
            s.advance(end - time, aspect, |c, w, p| cues.push((c, w, p)));
            assert!(s.game.ticks - before <= 12);
            time = end;
            if time >= 1. {
                break;
            }
        }
        assert_eq!(cues.iter().map(|c| c.0).collect::<Vec<_>>(), CALL);
        assert_eq!(s.game.ticks, 120);
        (s.game.pose, cues)
    };
    let baseline = fly(false, 0., &[1. / 120.]);
    for pad in [false, true] {
        for fps in [30, 60, 90, 120, 144] {
            assert_eq!(baseline, fly(pad, 0., &[1. / f64::from(fps)]));
        }
        for gap in [0.25, 0., 0.149, 0.199, 0.5] {
            assert_eq!(baseline, fly(pad, gap, &[0.003, 0.031, 0.067, 0.008]));
        }
    }
}

#[test]
fn active_surface_retries_deliver_each_input_and_cue_once() {
    for pad in [false, true] {
        let mut d = Display::new(true, SIZE);
        let mut s = Session::default();
        let start = Instant::now();
        let mut last = start;
        let mut cues = Vec::new();
        let mut inputs = inputs(pad).into_iter().peekable();
        for ms in [16, 49, 82, 115, 148, 181, 214, 250] {
            let now = start + Duration::from_millis(ms);
            assert!(d.can_draw(now));
            while let Some((at, action)) = inputs.next_if(|&(at, _)| at <= ms) {
                let offset = (start + Duration::from_millis(at)).duration_since(last);
                s.queue(action, offset.as_secs_f64());
            }
            if ms == 250 {
                assert_eq!(s.game.ticks, 25);
                assert_eq!(cues, [Cue::Split]);
                d.change(Change::Acquired, &mut s, &mut last, now);
                s.advance(now.duration_since(last).as_secs_f64(), 1.6, |cue, _, _| {
                    cues.push(cue)
                });
            } else {
                d.timeout(&mut s, &mut last, now, |cue, _, _| cues.push(cue));
                assert!(!d.can_draw(now));
            }
        }
        for _ in 0..45 {
            s.advance(1. / 60., 1.6, |cue, _, _| cues.push(cue));
        }
        assert_eq!(s.game.ticks, 120);
        assert_eq!(cues, CALL);
    }
}

#[test]
fn suspending_during_recovery_clears_actions_and_unspent_time() {
    for (stop, resume) in [
        (Change::Focus(false), Change::Focus(true)),
        (Change::Occlusion(true), Change::Occlusion(false)),
        (Change::Size(PhysicalSize::new(0, 0)), Change::Size(SIZE)),
        (Change::SurfaceHidden, Change::Acquired),
    ] {
        let mut d = Display::new(true, SIZE);
        let mut s = Session::default();
        let mut last = Instant::now();
        let mut cues = Vec::new();
        let mut collect = |cue, _, _| cues.push(cue);
        s.key_at(Key::ShiftLeft, true, 0.121);
        s.key_at(Key::ShiftLeft, false, 0.166);
        s.key_at(Key::KeyK, true, 0.230);
        s.advance(0.25, 1.6, &mut collect);
        assert_eq!(s.game.ticks, 12);
        let start = last;
        d.change(stop, &mut s, &mut last, start);
        d.timeout(&mut s, &mut last, start + IDLE, &mut collect);
        assert_eq!(s.game.ticks, 12);
        let later = start + Duration::from_secs(3);
        d.change(resume, &mut s, &mut last, later);
        assert!(d.active() && s.menu.is_some());
        s.pause(false);
        s.advance(1. / 60., 1.6, collect);
        assert_eq!(s.game.ticks, 14);
        assert!(cues.is_empty() && s.game.grounded() && !s.gesture.charging());
    }
}
