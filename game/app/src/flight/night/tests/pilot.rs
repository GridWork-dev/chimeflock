//! Drive the native input timeline with presses on either side of a tick.
use super::{Cue, HZ, Key, Progress, Session, advance, launch, recall, step, vec2};

#[test]
fn one_mouse_count_past_level_keeps_the_mask_off_the_floor() {
    let mut last = None;
    for count in (60..=128).chain([156, 230, 290]) {
        let mut s = Session::default();
        s.mouse_look(vec2(0., count as f32 * 0.00255), 0.);
        advance(&mut s, 24);
        launch(&mut s);
        advance(&mut s, 120);
        let h = s.game.pose.feet.y;
        if count <= 128 {
            if let Some(prior) = last {
                let difference: f32 = h - prior;
                assert!(
                    difference.abs() < 0.013,
                    "discontinuous skim at count {count}: {prior} to {h}"
                );
            }
            if count <= 80 {
                assert!(h > 0.65, "unexpected dive at count {count}: {h}");
            }
        }
        last = Some(h);
        recall(&mut s);
        step(&mut s);
        if count <= 80 {
            assert!(!s.game.grounded());
        }
        if count >= 230 {
            assert!(h < 0.01 && s.game.grounded());
        }
    }
}

#[test]
fn one_count_of_dive_cannot_skip_a_running_landing() {
    use cf_gameplay::flight::journey::Place;

    let landing = |counts: i32| {
        let mut s = Session::default();
        s.start_run(Place::Canal);
        launch(&mut s);
        // Advance the level approach in groups of fixed steps. The dip
        // and first footfall are then sampled one tick at a time.
        for _ in 0..7 {
            s.advance(10. / f64::from(HZ), 1.6, |_, _, _| {});
        }
        advance(&mut s, 5);
        s.mouse_look(vec2(0., counts as f32 * 0.00255), 0.);
        advance(&mut s, 8);
        recall(&mut s);
        s.key(Key::KeyW, true);
        let mut ticks = 0_i32;
        while !s.game.grounded() && ticks < 60 {
            step(&mut s);
            ticks += 1;
        }
        assert!(s.game.grounded() && s.game.pose.horizontal_speed() > 8.);
        ticks
    };
    let mut previous = landing(120);
    assert!(previous >= 36);
    for counts in 121..=175 {
        let ticks = landing(counts);
        assert!(
            (ticks - previous).abs() <= 2,
            "count {counts} changed touchdown from {previous} to {ticks} ticks"
        );
        previous = ticks;
    }
    assert!(previous <= 19);
}

#[test]
fn a_call_on_the_launch_tick_cancels_the_windup_without_a_delayed_split() {
    for held in [0, 12, 52] {
        let mut s = Session::default();
        s.resume_journey(Progress::default());
        s.key(Key::ShiftLeft, true);
        advance(&mut s, held);
        s.key(Key::ShiftLeft, false);
        recall(&mut s);
        for _ in 0..36 {
            s.advance(1. / f64::from(HZ), 1.6, |cue, _, _| {
                assert!(!matches!(cue, Cue::Split | Cue::Recall));
            });
        }
        assert!(s.game.grounded() && s.game.home() == 3);
        assert!(!s.gesture.charging() && !s.gesture.flying());
        launch(&mut s);
        step(&mut s);
        assert!(s.game.slipping());
    }
}

#[test]
fn a_short_launch_and_immediate_recall_keep_the_aimed_arc_until_the_wings_open() {
    for pitch in [-0.49, 0., 0.34] {
        let mut reference = None;
        for ticks in 1..=14 {
            let mut s = Session::default();
            s.resume_journey(Progress::default());
            let start = s.game.pose.feet;
            s.mouse_look(vec2(0.18, pitch), 0.);
            launch(&mut s);
            advance(&mut s, ticks);
            recall(&mut s);
            advance(&mut s, 140 - ticks);
            let delta = s.game.pose.feet - start;
            assert!(
                delta.length() > 3. && delta.x > 0.48,
                "lost launch {ticks} at pitch {pitch}: {delta:?}"
            );
            assert_eq!(
                delta,
                *reference.get_or_insert(delta),
                "called after {ticks} ticks"
            );
            assert!(s.game.grounded() && s.game.home() == 3);
        }
    }
}

#[test]
fn a_charged_launch_can_brake_to_a_deliberate_hover() {
    let mut s = Session::default();
    s.key(Key::ShiftLeft, true);
    advance(&mut s, 52);
    s.key(Key::ShiftLeft, false);
    advance(&mut s, 4);
    s.key(Key::AltLeft, true);
    advance(&mut s, 95);
    assert!(s.game.slipping() && s.game.pose.horizontal_speed() < 0.01);
    recall(&mut s);
    advance(&mut s, 100);
    assert!(s.game.grounded() && s.game.home() == 3);
}

#[test]
fn the_first_home_note_belongs_to_the_last_wing() {
    let mut s = Session::default();
    s.resume_journey(Progress::default());
    launch(&mut s);
    advance(&mut s, 56);
    recall(&mut s);
    let mut heard = Vec::new();
    for _ in 0..120 {
        let mut home = 0;
        s.advance(1. / f64::from(HZ), 1.6, |cue, _, _| {
            home += usize::from(cue == Cue::WingHome)
        });
        for _ in 0..home {
            heard.push(s.game.home());
        }
    }
    assert!(s.night.is_some_and(|n| n.progress.fitted));
    assert_eq!(heard, [3]);
}

#[test]
fn both_lantern_runs_accept_mouse_aim_until_the_running_finish() -> Result<(), &'static str> {
    use cf_gameplay::flight::{DT, journey::Place, wrap};
    for place in [Place::Street, Place::Canal] {
        let mut s = Session::default();
        s.start_run(place);
        let mut gate = 0;
        let mut wait = 0u8;
        let mut recalled = false;
        let mut notes = (0, 0, 0);
        for tick in 0..1440 {
            let run = s.run.as_ref().ok_or("Lost the route")?;
            if run.complete() {
                break;
            }
            if gate != run.next {
                gate = run.next;
                // Keep the previous aim for 200 ms before each new turn.
                wait = if run.landing() { 0 } else { 24 };
            }
            let landing = run.landing();
            let line = run.target() - s.game.pose.center();
            let horizontal = line.with_y(0.).length();
            if wait == 0 && horizontal > 1.4 {
                let yaw = wrap(s.camera.yaw - (-line.x).atan2(-line.z));
                let tilt = (-line.y).atan2(horizontal) - s.camera.elevation;
                let limit = vec2(5., 3.75) * DT;
                s.mouse_look((vec2(yaw, tilt) * 0.14).clamp(-limit, limit), 0.);
            }
            wait = wait.saturating_sub(1);
            if tick == 30 {
                launch(&mut s);
            }
            if landing && !recalled {
                recall(&mut s);
                s.key(Key::KeyW, true);
                recalled = true;
            }
            let (pose, view) = s.advance(1. / f64::from(HZ), 16. / 9., |cue, _, _| match cue {
                Cue::Split => notes.0 += 1,
                Cue::Recall => notes.1 += 1,
                Cue::Complete => notes.2 += 1,
                _ => {}
            });
            if recalled {
                // Both seals are in the open. Looking level after a dive
                // should leave room to see the mantle close and feet plant.
                let distance = view.eye.distance(pose.center());
                assert!(
                    distance > 3.9,
                    "{place:?} pulled in to {distance:.2} m on tick {tick}"
                );
            }
        }
        assert_eq!(notes, (1, 1, 1), "{place:?} stalled at gate {gate}");
        assert!(s.game.grounded() && s.game.home() == 3);
    }
    Ok(())
}

#[test]
fn a_hover_strafe_slows_into_a_walk_without_a_surge_on_recall() {
    use super::Action;
    use gilrs::{Axis, Button};

    for pad in [false, true] {
        for early in [false, true] {
            let mut s = Session::default();
            launch(&mut s);
            s.mouse_look(vec2(0., -0.55), 0.);
            advance(&mut s, 60);
            let brake = |s: &mut Session, down| {
                if pad {
                    s.queue(Action::Button(Button::LeftThumb, down), 0.);
                } else {
                    s.key(Key::AltLeft, down);
                }
            };
            brake(&mut s, true);
            if pad {
                s.queue(Action::Axis(Axis::LeftStickX, 1.), 0.);
            } else {
                s.key(Key::KeyD, true);
            }
            advance(&mut s, 90);
            let start = s.game.pose;
            assert!(start.feet.y > 4. && (4.2..4.4).contains(&start.velocity.x));
            if early {
                super::tap(&mut s, Key::KeyE);
            } else {
                recall(&mut s);
            }
            let mut peak = 0_f32;
            for _ in 0..120 {
                step(&mut s);
                peak = peak.max(s.game.pose.horizontal_speed());
            }
            assert!(s.game.grounded() && s.game.home() == 3);
            assert!(
                peak <= start.horizontal_speed() + 0.01,
                "held brake accelerated the return to {peak} m/s, pad {pad}, early {early}"
            );
            assert!((1.55..1.65).contains(&s.game.pose.velocity.x));
            brake(&mut s, false);
            advance(&mut s, 24);
            assert!(s.game.pose.velocity.x > 8.);
        }
    }
}

#[test]
fn a_walking_jump_keeps_the_same_pace_until_the_brake_is_released() {
    let mut s = Session::default();
    s.key(Key::AltLeft, true);
    s.key(Key::KeyW, true);
    advance(&mut s, 40);
    super::tap(&mut s, Key::Space);
    let mut peak = 0_f32;
    let mut high = 0_f32;
    for _ in 0..92 {
        step(&mut s);
        peak = peak.max(s.game.pose.horizontal_speed());
        high = high.max(s.game.pose.feet.y);
    }
    assert!(high > 1. && s.game.grounded());
    assert!(
        (1.55..1.65).contains(&peak),
        "walk became a {peak} m/s jump"
    );
}

#[test]
fn easing_the_stick_back_through_neutral_never_fires_a_forward_launch() {
    use super::Action;
    use crate::flight::input::stick_deflection;
    use gilrs::Axis;

    for pitch in [0., -0.14, 0.3] {
        let mut previous = None;
        for count in 330..=390 {
            let mut s = Session::default();
            let y = -stick_deflection(count as f32 * 0.001);
            s.queue(Action::Axis(Axis::LeftStickY, y), 0.);
            s.mouse_look(vec2(0., pitch), 0.);
            launch(&mut s);
            let z = s.game.pose.feet.z;
            advance(&mut s, 18);
            let travel = z - s.game.pose.feet.z;
            if let Some(before) = previous {
                let delta: f32 = travel - before;
                assert!(
                    delta.abs() < 0.03,
                    "pullback {count}, pitch {pitch}: launch travel changed from {before} to {travel} m"
                );
            }
            if count == 330 {
                assert!(travel > 0.12);
            }
            previous = Some(travel);
        }
        assert!(previous.is_some_and(|last| last < -0.12));
    }
}

#[test]
fn turning_to_a_marker_on_the_launch_tick_preserves_the_drawn_climb() {
    use super::tap;

    for wind in [0, 54] {
        for turn in [0, 1] {
            let mut s = Session::default();
            s.mouse_look(vec2(-0.54, -0.58), 0.);
            step(&mut s);
            let aim = s.camera.elevation;
            s.key(Key::ShiftLeft, true);
            for t in 0..wind + 60 {
                if t == turn {
                    tap(&mut s, Key::Tab);
                }
                if t == wind {
                    s.key(Key::ShiftLeft, false);
                }
                step(&mut s);
            }
            let p = s.game.pose;
            assert!(s.game.slipping() && s.camera.yaw.abs() < 0.3);
            assert!(
                (s.camera.elevation - aim).abs() < 0.001 && p.feet.y > 4.,
                "wind {wind}, turn {turn}: pitch {aim} became {} and reached {} m",
                s.camera.elevation,
                p.feet.y
            );
        }
    }
}
