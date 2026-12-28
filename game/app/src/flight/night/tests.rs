use super::{Panel, Phase, Place, Progress, Session};
use crate::flight::{input::Action, sound::Cue};
use cf_gameplay::flight::Species;
use cf_gameplay::flight::{HZ, journey::GATE};
use glam::{Vec3, vec2};
use winit::keyboard::KeyCode as Key;

fn step(s: &mut Session) {
    s.advance(1. / f64::from(HZ), 16. / 9., |_, _, _| {});
}

#[test]
fn the_childrens_call_follows_their_sleeves_and_stays_on_the_street() {
    let hear = |wins, yaw, z| {
        let mut s = Session::default();
        s.resume_journey(Progress {
            fitted: true,
            through: true,
            place: Place::Street,
            wins,
            ..Progress::default()
        });
        s.game.pose.feet = Vec3::new(0., 0., z);
        let mut call = None;
        for _ in 0..140 {
            s.travel(
                super::Input {
                    yaw,
                    ..Default::default()
                },
                false,
                false,
                &mut |c, w, pan| {
                    if c == Cue::Lead {
                        call = Some((w, pan));
                    }
                },
            );
        }
        call
    };
    let turn = std::f32::consts::PI;
    assert!(hear(0, 0., 19.).is_some_and(|(_, side)| side > 0.25));
    assert!(hear(1, 0., 19.).is_some_and(|(_, side)| side < -0.25));
    assert!(hear(1, turn, 19.).is_some_and(|(_, side)| side > 0.25));
    assert!(hear(2, turn, 19.).is_some_and(|(_, side)| side < -0.25));
    assert!(hear(0, 0., -12.).is_none());
}

#[test]
fn a_single_launch_keeps_the_mask_airborne_through_each_arch() {
    for place in [Place::Aviary, Place::Street, Place::Garden, Place::Canal] {
        let mut s = Session::default();
        s.resume_journey(Progress {
            fitted: true,
            through: true,
            place,
            wins: 1,
            lesson: super::Lesson::Final,
            ..Progress::default()
        });
        launch(&mut s);
        for _ in 0..800 {
            if s.checkpoint.is_some_and(|p| p.place != place) {
                break;
            }
            let feet = s.game.pose.feet;
            let target = if place == Place::Aviary && feet.z > -4. {
                Vec3::new(-4., 0., -6.)
            } else if place == Place::Street && feet.z > -1. {
                Vec3::new(8., 0., -3.)
            } else {
                GATE - Vec3::Z * 2.
            };
            let d = target - feet;
            let yaw = cf_gameplay::flight::wrap(s.camera.yaw - (-d.x).atan2(-d.z));
            s.mouse_look(vec2(yaw.clamp(-0.05, 0.05), 0.), 0.);
            step(&mut s);
        }
        assert!(
            s.checkpoint.is_some_and(|p| p.place != place),
            "failed to cross {place:?}"
        );
        advance(&mut s, 40);
        assert!(
            s.game.slipping() && !s.game.grounded(),
            "lost the launch from {place:?}"
        );
        recall(&mut s);
        advance(&mut s, 100);
        assert!(
            !s.game.slipping() && s.game.home() == 3,
            "missed recall after {place:?}"
        );
    }
}

#[test]
fn the_far_bell_can_be_reacquired_after_a_straight_mouse_pass() -> Result<(), &'static str> {
    let mut s = Session::default();
    s.resume_journey(Progress {
        place: Place::Square,
        fitted: true,
        through: true,
        ..Progress::default()
    });
    s.key(Key::KeyW, true);
    launch(&mut s);
    for _ in 0..210 {
        step(&mut s);
    }
    recall(&mut s);
    for _ in 0..54 {
        step(&mut s);
    }
    s.key(Key::KeyW, false);
    let o = s
        .night
        .as_ref()
        .and_then(|n| n.ox.as_ref())
        .ok_or("No Ox")?;
    assert_eq!(o.phase, Phase::Pivot);
    let far = o.sweep_point(0.);
    assert!(
        s.presented
            .and_then(|v| v.project(far))
            .is_none_or(|uv| (uv.x - 0.5).abs() > 0.5)
    );
    s.key(Key::Tab, true);
    for _ in 0..70 {
        step(&mut s);
    }
    let uv = s.presented.and_then(|v| v.project(far));
    assert!(
        uv.is_some_and(|u| (u.x - 0.5).abs() < 0.16 && (0.08..0.91).contains(&u.y)),
        "missed far bell {uv:?}"
    );
    Ok(())
}

#[test]
fn a_menu_cannot_clear_a_broken_mask_or_consume_a_recovery() {
    let mut s = Session::default();
    s.resume_journey(Progress::default());
    let initial = s.checkpoint;
    if let Some(n) = s.night.as_mut() {
        n.mask = 0;
    }
    s.pause(true);
    for key in [Key::Escape, Key::KeyI, Key::KeyO, Key::Escape] {
        s.key(key, true);
        s.advance(0.1, 1.6, |cue, _, _| assert_ne!(cue, Cue::Reset));
        assert!(s.menu.is_some());
        assert_eq!(s.game.ticks, 0);
    }
    assert_eq!(s.panel, Panel::Broken);
    s.key(Key::Enter, true);
    assert_eq!(
        s.menu,
        Some(0),
        "first confirm reveals the recovery choices"
    );
    s.key(Key::Enter, true);
    assert_eq!(s.checkpoint, initial);
    assert!(s.night.as_ref().is_some_and(|n| n.mask == 3));
}

#[test]
fn the_camera_runs_through_both_paper_walls_without_a_cut() {
    let mut s = Session::default();
    for place in [Place::Street, Place::Square] {
        s.resume_journey(Progress {
            place,
            fitted: true,
            through: true,
            ..Progress::default()
        });
        s.key(Key::KeyW, true);
        launch(&mut s);
        let mut eye = None;
        let mut largest = 0f32;
        for _ in 0..168 {
            let (_, v) = s.advance(1. / f64::from(HZ), 1.6, |_, _, _| {});
            if let Some(last) = eye {
                largest = largest.max(v.eye.distance(last));
            }
            eye = Some(v.eye);
        }
        assert!(largest < 0.34, "{place:?} shifted {largest}m in one tick");
    }
}

#[test]
fn focus_finds_the_perch_without_changing_the_heading_of_a_still_player() {
    use cf_gameplay::flight::journey::PERCH;
    let mut s = back_with_beetles();
    let original = s.game.pose.feet;
    s.camera.yaw = -2.4;
    s.key(Key::Tab, true);
    for _ in 0..90 {
        step(&mut s);
    }
    let uv = s.presented.and_then(|v| v.project(PERCH));
    assert!(
        uv.is_some_and(|u| (u.x - 0.5).abs() < 0.1 && (0.05..0.95).contains(&u.y)),
        "missed the perch {uv:?}"
    );
    assert_eq!(s.game.pose.feet, original);
}

#[test]
fn from_the_bank_a_player_can_follow_the_entire_bend_with_only_forward_and_focus() {
    let mut s = Session::default();
    s.resume_journey(Progress {
        place: Place::Garden,
        fitted: true,
        through: true,
        lesson: super::Lesson::Final,
        wins: 1,
        ..Progress::default()
    });
    s.key(Key::KeyW, true);
    for tick in 0..1200 {
        if tick % 60 == 0 {
            s.key(Key::Tab, true);
            s.key(Key::Tab, false);
        }
        step(&mut s);
        if s.checkpoint.is_some_and(|p| p.trusted) {
            return;
        }
    }
    assert!(
        s.checkpoint.is_some_and(|p| p.trusted),
        "lost the beetle at {:?}",
        s.game.pose.feet
    );
}

#[test]
fn a_requested_half_turn_eases_in_and_still_leaves_time_for_the_sweep() {
    use cf_gameplay::flight::wrap;
    let mut s = Session::default();
    s.camera.yaw = std::f32::consts::PI;
    s.camera.elevation = 1.28;
    s.camera.center(s.game.pose, None, false);
    for tick in 0..75 {
        let yaw = s.camera.yaw;
        let pitch = s.camera.elevation;
        step(&mut s);
        let d = wrap(s.camera.yaw - yaw).abs().to_degrees();
        assert!(d <= 3.81, "yaw jumped {d} degrees in one step");
        if tick == 0 {
            assert!(d < 2.);
        }
        assert!((s.camera.elevation - pitch).abs().to_degrees() < 2.3);
    }
    assert!(s.camera.yaw.abs().to_degrees() < 3.6);
    s.turn(vec2(-0.3, 0.01));
    let after = s.camera.yaw;
    for _ in 0..25 {
        step(&mut s);
    }
    assert_eq!(s.camera.yaw, after, "manual look was overridden");
}

fn back_with_beetles() -> Session {
    let mut s = Session::default();
    s.resume_journey(Progress {
        fitted: true,
        through: true,
        lesson: super::Lesson::Final,
        wins: 1,
        trusted: true,
        ..Progress::default()
    });
    s
}

fn advance(s: &mut Session, ticks: usize) {
    for _ in 0..ticks {
        step(s);
    }
}

fn launch(s: &mut Session) {
    tap(s, Key::ShiftLeft);
}

fn recall(s: &mut Session) {
    s.queue(Action::RightMouse(true), 0.);
    s.queue(Action::RightMouse(false), 0.);
}

fn tap(s: &mut Session, key: Key) {
    s.key(key, true);
    s.key(key, false);
}

#[test]
fn choosing_groups_in_a_hover_does_not_recall_or_redirect_a_pending_trade() {
    use gilrs::Button;
    let mut s = back_with_beetles();
    tap(&mut s, Key::Tab);
    advance(&mut s, 72);
    launch(&mut s);
    for _ in 0..300 {
        step(&mut s);
        if s.night.as_ref().is_some_and(|n| n.at_perch(s.game.pose)) {
            break;
        }
    }
    s.key(Key::AltLeft, true);
    advance(&mut s, 100);
    assert!(s.night.as_ref().is_some_and(|n| n.at_perch(s.game.pose)));
    assert!(s.game.slipping() && s.game.pose.horizontal_speed() < 0.01);
    tap(&mut s, Key::KeyQ);
    tap(&mut s, Key::KeyJ);
    step(&mut s);
    s.queue(Action::Button(Button::RightTrigger, true), 0.);
    s.queue(Action::Button(Button::RightTrigger, false), 0.);
    step(&mut s);
    assert!(
        s.night
            .as_ref()
            .is_some_and(|n| n.group == 1 && n.pending_group() == Some(0))
    );
    assert!(s.game.slipping() && s.game.home() < 3);
    assert!(!s.checkpoint.is_some_and(|p| p.mixed()));
    tap(&mut s, Key::KeyK);
    advance(&mut s, 100);
    assert!(s.game.grounded() && s.game.home() == 3);
    assert!(
        s.night
            .as_ref()
            .is_some_and(|n| n.group == 1 && n.pending_group().is_none())
    );
    assert!(
        s.checkpoint
            .is_some_and(|p| p.groups == [Species::Beetle, Species::Starling, Species::Starling])
    );
}

#[test]
fn a_turn_from_a_running_exchange_still_passes_the_ribbon() {
    use crate::flight::guidance::objective;
    for delay in [0, 24, 42] {
        let mut s = back_with_beetles();
        tap(&mut s, Key::Tab);
        advance(&mut s, 72);
        s.key(Key::KeyW, true);
        for _ in 0..400 {
            step(&mut s);
            if s.night.as_ref().is_some_and(|n| n.at_perch(s.game.pose)) {
                break;
            }
        }
        advance(&mut s, 24);
        tap(&mut s, Key::KeyJ);
        advance(&mut s, 20);
        assert!(s.checkpoint.is_some_and(|p| p.mixed()));
        assert!(s.game.pose.horizontal_speed() > 5.);
        // Keep W held. The requested turn and slip begin on the same step.
        tap(&mut s, Key::Tab);
        launch(&mut s);
        assert!((0..160).any(|_| {
            step(&mut s);
            s.night
                .as_ref()
                .is_some_and(|n| objective(&s, n, s.game.pose).action == "Recall by the ribbon")
        }));
        advance(&mut s, delay);
        recall(&mut s);
        advance(&mut s, 120);
        assert!(
            s.checkpoint.is_some_and(|p| p.finished),
            "missed after {delay} ticks"
        );
        assert!(s.game.pose.feet.z < -5., "the turn followed the paper back");
    }
}

#[test]
fn a_slip_straight_at_the_post_never_cues_a_ribbon_on_the_left() {
    use crate::flight::guidance::objective;
    let mut s = back_with_beetles();
    s.resume_journey(Progress {
        groups: [Species::Starling, Species::Starling, Species::Beetle],
        ..s.checkpoint.unwrap_or_default()
    });
    s.key(Key::KeyW, true);
    launch(&mut s);
    for _ in 0..200 {
        step(&mut s);
        if let Some(n) = &s.night {
            assert_ne!(objective(&s, n, s.game.pose).action, "Recall by the ribbon");
        }
    }
    assert!(s.game.pose.feet.z < 1.3);
}

#[test]
fn mouse_pilot_flies_where_the_mask_points_then_flattens_without_a_key() {
    // After a single Shift tap, the mouse should control the entire flight without W.
    for rate in [30, 60, 120, 144] {
        let mut s = Session::default();
        launch(&mut s);
        s.mouse_look(vec2(0.65, -0.59), 0.);
        for _ in 0..rate / 2 {
            s.advance(1. / rate as f64, 1.6, |_, _, _| {});
        }
        let p = s.game.pose;
        assert!(
            p.feet.x > 4. && p.feet.y > 3. && p.horizontal_speed() > 16.,
            "mouse flight stalled at {rate} fps: {p:?}"
        );
        s.mouse_look(vec2(-0.65, 0.59), 0.);
        for _ in 0..rate / 2 {
            s.advance(1. / rate as f64, 1.6, |_, _, _| {});
        }
        let flat = s.game.pose;
        assert!(flat.velocity.y.abs() < 0.03 && flat.velocity.z < -18.);
        s.mouse_look(vec2(0., 0.5), 0.);
        advance(&mut s, 18);
        assert!(s.game.pose.velocity.y < -7.);
        s.key(Key::Space, true);
        advance(&mut s, 24);
        assert!(
            s.game.pose.velocity.y < -7.,
            "jump key overrode an aimed dive"
        );
        recall(&mut s);
        s.key(Key::Space, false);
        advance(&mut s, 120);
        assert!(s.game.grounded() && s.game.home() == 3);
    }
}

#[test]
fn focus_leads_the_moving_float_only_during_the_requested_pan() {
    let mut s = Session::default();
    s.resume_journey(Progress {
        place: Place::Street,
        fitted: true,
        ..Progress::default()
    });
    advance(&mut s, 155);
    s.camera.yaw = -1.35;
    s.key(Key::Tab, true);
    advance(&mut s, 62);
    let at = cf_gameplay::flight::journey::cart(s.game.pose.time);
    let delta = (at - s.game.pose.feet).with_y(0.);
    let aim = s.camera.yaw;
    let desired = (-delta.x).atan2(-delta.z);
    assert!((aim - desired).abs() < 0.041, "aim={aim}, wanted={desired}");
    advance(&mut s, 80);
    let done = s.camera.yaw;
    advance(&mut s, 120);
    assert_eq!(done, s.camera.yaw, "continued to track without request");
}

#[test]
fn free_look_keeps_the_same_hover_on_keyboard_or_pad_with_the_lens_tilted() {
    let mut a = Session::default();
    a.pause(true);
    a.panel = Panel::Controls;
    a.menu = a
        .panel
        .rows()
        .iter()
        .position(|c| *c == crate::flight::panel::Choice::Pilot);
    a.choose(-1, false);
    a.pause(false);
    a.queue(Action::Analog(gilrs::Button::RightTrigger2, 1.), 0.);
    a.queue(Action::Analog(gilrs::Button::RightTrigger2, 0.), 0.);
    let mut b = Session::default();
    b.records.free_look = true;
    launch(&mut b);
    for s in [&mut a, &mut b] {
        s.mouse_look(vec2(0.28, -0.87), 0.);
        advance(s, 100);
        assert!(
            s.game.slipping() && s.game.pose.feet.y < 0.75 && s.game.pose.horizontal_speed() < 0.1
        );
    }
    assert_eq!(a.game.pose, b.game.pose);
    a.resume_journey(Progress::default());
    assert!(a.records.free_look);
}

#[test]
fn a_quick_retry_and_a_steady_break_never_wait_for_the_menu_animation() {
    for steady in [true, false] {
        let mut s = Session::default();
        s.resume_journey(Progress::default());
        s.options.steady = steady;
        if let Some(n) = &mut s.night {
            n.mask = 0;
        }
        s.pause(true);
        step(&mut s);
        assert_eq!(s.recovering(), !steady);
        if !steady {
            s.move_selection(1);
            assert_eq!(s.menu, Some(0));
        }
        s.key(if steady { Key::Enter } else { Key::KeyR }, true);
        assert!(s.menu.is_none() && s.night.is_some_and(|n| n.mask == 3));
    }
}

mod aim;
mod canal_controls;
mod ceremony;
mod counterplay;
mod lens;
mod pilot;

#[test]
fn incidental_mouse_motion_does_not_cancel_a_turn_or_accumulate_on_redraws() {
    for sensitivity in [0.2, 1., 2.5] {
        let mut s = Session::default();
        s.options.sensitivity = sensitivity;
        s.camera.yaw = 1.57;
        s.key(Key::Tab, true);
        advance(&mut s, 6);
        for _ in 0..2 {
            s.mouse_look(vec2(0.00255, 0.), 0.);
            for _ in 0..4 {
                s.advance(0.25 / f64::from(HZ), 1.6, |_, _, _| {});
            }
        }
        advance(&mut s, 82);
        assert!(
            s.camera.yaw.abs() < 0.004,
            "lost a pan to a click at {sensitivity}"
        );
        s.camera.yaw = 1.57;
        s.key(Key::Tab, true);
        advance(&mut s, 3);
        for _ in 0..4 {
            s.mouse_look(vec2(0.00255, 0.), 0.);
            step(&mut s);
        }
        let overruled = s.camera.yaw;
        advance(&mut s, 40);
        assert_eq!(s.camera.yaw, overruled);
        assert!(overruled > 1., "manual turn swallowed");
    }
}

#[test]
fn replacing_a_legacy_night_keeps_the_paper_ox_before_continue() {
    let mut s = Session::welcome(
        crate::flight::archive::Profile {
            journey: Some(Progress {
                place: Place::Street,
                fitted: true,
                toy: true,
                ..Progress::default()
            }),
            ..Default::default()
        },
        None,
    );
    assert_eq!(s.panel, Panel::Title);
    for key in [Key::ArrowDown, Key::Enter, Key::ArrowDown, Key::Enter] {
        tap(&mut s, key);
    }
    assert_eq!(s.checkpoint, Some(Progress::default()));
    assert!(s.records.toy && !s.records.kite && !s.records.parade);

    let mut book = s.records;
    book.lotus = true;
    book.best = [0, 876];
    let next = Session::welcome_with_records(s.profile(), book, None);
    assert_eq!(next.records, book);
}

#[test]
fn turning_back_after_a_missed_charge_names_the_bell_from_the_players_side()
-> Result<(), &'static str> {
    use crate::flight::guidance::objective;
    let mut s = Session::default();
    s.resume_journey(Progress {
        place: Place::Square,
        through: true,
        fitted: true,
        ..Progress::default()
    });
    launch(&mut s);
    advance(&mut s, 270);
    recall(&mut s);
    advance(&mut s, 76);
    tap(&mut s, Key::Tab);
    advance(&mut s, 90);
    let n = s.night.as_ref().ok_or("No night")?;
    let o = n.ox.as_ref().ok_or("No Ox")?;
    let v = s.presented.ok_or("No view")?;
    let marked = v.project(o.target());
    let dark = v.project(o.bell(-o.side()));
    assert!(marked.zip(dark).is_some_and(|(a, b)| a.x + 0.05 < b.x));
    let goal = objective(&s, n, s.game.pose);
    assert_eq!(goal.target, Some(o.target()));
    assert_eq!(goal.action, "Answer the left bell");
    s.presented = Some(super::View {
        eye: v.aim,
        aim: v.eye,
        ..v
    });
    assert_eq!(objective(&s, n, s.game.pose).action, "Answer the lit bell");
    Ok(())
}

#[test]
fn the_opera_theme_keeps_the_recovered_score_on_continue() {
    use super::Theme;
    use cf_gameplay::flight::{Flight, Input, journey::rehearsal::outing::OutingReel};

    let (n, game) = OutingReel::Opera.start();
    let mut s = Session::default();
    s.enter_scene(n, Flight::at(Vec3::new(-11., 0., 20.), 0., game.court));
    assert_eq!(s.theme(), Theme::Opera);
    for t in 0..200 {
        let Some(n) = &s.night else { break };
        let lift = if n.hall.split.is_some() {
            (3.15 - s.game.pose.center().y) * 0.8
        } else {
            0.
        };
        let call = n.hall.lift.is_some_and(|start| n.age - start > 0.115);
        s.travel(
            Input {
                launch: t == 0,
                held: !call,
                movement: vec2(0., 1.),
                lift,
                ..Input::default()
            },
            false,
            false,
            &mut |_, _, _| {},
        );
        if s.checkpoint.is_some_and(|p| p.outing.score) {
            break;
        }
        assert_eq!(s.theme(), Theme::Opera);
    }
    assert!(s.checkpoint.is_some_and(|p| p.outing.score));
    assert_eq!(s.theme(), Theme::OperaScore);
    let mut continued = Session::welcome(s.profile(), None);
    continued.key(Key::Enter, true);
    assert_eq!(continued.theme(), Theme::OperaScore);
}
