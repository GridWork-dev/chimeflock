//! Simulate what the player can see, with a human-sized delay between
//! each instruction and its input. No privileged access to bell positions.
use super::{
    Action, Cue, HZ, Key, Phase, Place, Progress, Session, advance, launch, recall, step, tap, vec2,
};
use cf_gameplay::flight::Species;
use cf_gameplay::flight::ceremony::Lesson;

mod response;
mod teaching;

#[test]
fn the_charge_and_final_exchange_still_open_from_the_arch() -> Result<(), &'static str> {
    for lesson in [Lesson::Charge, Lesson::Final] {
        let mut s = Session::default();
        s.resume_journey(Progress {
            place: Place::Square,
            fitted: true,
            through: true,
            lesson,
            ..Progress::default()
        });
        assert_eq!(
            (s.game.pose.feet, s.game.pose.yaw),
            Place::Square.spawn(false)
        );
        assert_eq!((ox(&s)?.phase, ox(&s)?.lesson), (Phase::Tell, lesson));
    }
    Ok(())
}

#[test]
fn continuing_at_the_sweep_can_follow_the_first_pulse() -> Result<(), &'static str> {
    use crate::flight::archive::Profile;
    let saved = Progress {
        place: Place::Square,
        fitted: true,
        through: true,
        lesson: Lesson::Sweep,
        ..Progress::default()
    };
    for draw in [false, true] {
        for lag in [0, 6, 12, 18, 22, 24, 27, 30] {
            let mut s = Session::welcome(
                Profile {
                    journey: Some(saved),
                    ..Profile::default()
                },
                None,
            );
            tap(&mut s, Key::Enter);
            assert_eq!(s.checkpoint, Some(saved));
            reach_cue(&mut s, "Turn to the far bell", 60)?;
            assert_eq!(ox(&s)?.phase, Phase::Pivot);
            advance(&mut s, lag);
            tap(&mut s, Key::Tab);
            if draw {
                s.key(Key::ShiftLeft, true);
            }
            reach_cue(&mut s, "Slip across now", 240)?;
            let view = s.presented.ok_or("Missing sweep view")?;
            let bell = view.project(ox(&s)?.target()).ok_or("Behind the player")?;
            assert!(
                (0.4..0.6).contains(&bell.x) && (0.15..0.75).contains(&bell.y),
                "{bell:?}"
            );
            advance(&mut s, lag);
            if draw {
                s.key(Key::ShiftLeft, false);
            } else {
                launch(&mut s);
            }
            reach_cue(&mut s, "Recall now", 360)?;
            advance(&mut s, lag);
            recall(&mut s);
            // The instant call asks the player to keep moving during the
            // return. At normal response times let the mask coast instead.
            if lag == 0 {
                s.key(Key::KeyW, true);
            }
            advance(&mut s, 96);
            let o = ox(&s)?;
            assert!(
                o.crossed && o.last.is_some_and(|c| c.group.is_some()),
                "draw={draw}, lag={lag}, cross={}, last={:?}",
                o.crossed,
                o.last
            );
            assert_eq!(o.misses, 0);
            assert_eq!(
                s.checkpoint,
                Some(Progress {
                    lesson: Lesson::Final,
                    ..saved
                })
            );
            assert!(s.night.as_ref().is_some_and(|n| n.mask == 3));
        }
    }
    Ok(())
}

#[test]
fn a_turn_onto_the_lit_shoulder_is_not_a_head_on_collision() -> Result<(), &'static str> {
    // Let one tell expire for the opposite lead. Focus, tap Shift, then
    // right click after a human delay. Coast or hold forward to land.
    for left in [false, true] {
        for lag in [22, 24, 27, 30] {
            for (pan, forward) in [
                (0, false),
                (24, false),
                (48, false),
                (0, true),
                (24, true),
                (48, true),
            ] {
                let mut s = Session::default();
                s.resume_journey(Progress {
                    place: Place::Square,
                    fitted: true,
                    through: true,
                    lesson: Lesson::Final,
                    ..Progress::default()
                });
                for _ in 0..1500 {
                    if s.night
                        .as_ref()
                        .and_then(|n| n.ox.as_ref())
                        .is_some_and(|o| (o.lead < 0.) == left)
                    {
                        break;
                    }
                    step(&mut s);
                }
                advance(&mut s, lag);
                s.key(Key::Tab, true);
                advance(&mut s, pan);
                if forward {
                    s.key(Key::KeyW, true);
                }
                launch(&mut s);
                let mut recall_at = None;
                let mut rang = false;
                for t in 0..560 {
                    let o = s
                        .night
                        .as_ref()
                        .and_then(|n| n.ox.as_ref())
                        .ok_or("lost the guardian")?;
                    if o.release_now() && recall_at.is_none() {
                        recall_at = Some(t + lag);
                    }
                    if Some(t) == recall_at {
                        recall(&mut s);
                    }
                    s.advance(1. / f64::from(HZ), 1.6, |c, _, _| rang |= c == Cue::Answer);
                    if rang || ox(&s)?.loose > 0. {
                        break;
                    }
                }
                let n = s.night.as_ref().ok_or("practice replaced the square")?;
                assert_eq!(
                    n.mask, 3,
                    "left={left}, lag={lag}, turn={pan} w={forward} rang={rang}"
                );
                let loose = n.ox.as_ref().is_some_and(|o| o.loose > 0.);
                assert!(
                    rang || loose,
                    "missed left={left}, lag={lag}, turn={pan} w={forward}"
                );
            }
        }
    }
    Ok(())
}

fn ox(s: &Session) -> Result<&cf_gameplay::flight::ceremony::Ceremony, &'static str> {
    s.night
        .as_ref()
        .and_then(|n| n.ox.as_ref())
        .ok_or("The Ox left the square")
}

fn reach_cue(s: &mut Session, action: &str, within: usize) -> Result<(), &'static str> {
    for _ in 0..within {
        let n = s.night.as_ref().ok_or("outside the story")?;
        if crate::flight::guidance::objective(s, n, s.game.pose).action == action {
            return Ok(());
        }
        step(s);
    }
    let n = s.night.as_ref().ok_or("Outside the square")?;
    let goal = crate::flight::guidance::objective(s, n, s.game.pose);
    eprintln!(
        "Wanted {action:?} within {within} ticks, saw {:?} at {:?}",
        goal.action, s.game.pose.feet
    );
    Err("missed an expected instruction")
}

#[test]
fn a_live_call_does_not_instruct_another_split() -> Result<(), &'static str> {
    let mut s = Session::default();
    s.resume_journey(Progress {
        place: Place::Square,
        fitted: true,
        through: true,
        ..Progress::default()
    });
    launch(&mut s);
    reach_cue(&mut s, "Recall now", 360)?;
    // Let the flock travel back from a point well past the bell.
    advance(&mut s, 48);
    recall(&mut s);
    reach_cue(&mut s, "Watch the return", 16)?;
    assert!(!s.game.slipping() && s.game.home() < 3);
    Ok(())
}

fn from_first_ring(lag: usize) -> Result<Session, &'static str> {
    let mut s = Session::default();
    s.resume_journey(Progress {
        place: Place::Square,
        fitted: true,
        through: true,
        ..Progress::default()
    });
    launch(&mut s);
    reach_cue(&mut s, "Recall now", 360)?;
    advance(&mut s, lag);
    recall(&mut s);
    reach_cue(&mut s, "Turn to the far bell", 340)?;
    advance(&mut s, lag);
    s.queue(Action::Recenter, 0.);
    reach_cue(&mut s, "Slip across now", 240)?;
    advance(&mut s, lag);
    Ok(s)
}

#[test]
fn the_recall_cue_scales_with_the_actual_speed_of_the_crossing() -> Result<(), &'static str> {
    use gilrs::{Axis, Button};
    for percent in [30, 36, 44, 54, 66, 100] {
        for lag in [22, 30] {
            let mut s = from_first_ring(lag)?;
            // Independent steering keeps the stick deflection proportional to speed.
            s.records.free_look = true;
            let raw = crate::flight::input::stick_deflection(percent as f32 / 100.);
            s.queue(Action::Axis(Axis::LeftStickY, raw), 0.);
            s.queue(Action::Analog(Button::RightTrigger2, 0.8), 0.);
            s.queue(Action::Analog(Button::RightTrigger2, 0.), 0.);
            reach_cue(&mut s, "Recall now", 350)?;
            advance(&mut s, lag);
            s.queue(Action::Button(Button::LeftTrigger, true), 0.);
            s.queue(Action::Button(Button::LeftTrigger, false), 0.);
            advance(&mut s, 110);
            assert_eq!(
                ox(&s)?.lesson,
                Lesson::Final,
                "{percent}% after {lag} ticks"
            );
        }
    }
    Ok(())
}

fn line_up_for_the_final_pass(s: &mut Session, lag: usize) -> Result<(), &'static str> {
    reach_cue(s, "Make room for the pass", 200)?;
    advance(s, lag);
    tap(s, Key::Tab);
    s.key(Key::KeyW, true);
    reach_cue(s, "Read the next shoulder", 220)?;
    advance(s, lag);
    s.key(Key::KeyW, false);
    reach_cue(s, "Answer the lit bell", 360)?;
    advance(s, lag);
    tap(s, Key::Tab);
    advance(s, 72);
    Ok(())
}

#[test]
fn both_lessons_and_the_final_pass_can_be_read_off_the_live_prompts() -> Result<(), &'static str> {
    for lag in [22, 24, 27, 30] {
        let mut s = from_first_ring(lag)?;
        let slip = |s: &mut Session| -> Result<(), &'static str> {
            launch(s);
            reach_cue(s, "Recall now", 300)?;
            advance(s, lag);
            recall(s);
            Ok(())
        };
        slip(&mut s)?;
        line_up_for_the_final_pass(&mut s, lag)?;
        assert!(ox(&s)?.side() < 0.);
        // The Saint first faces away. Even after the requested pan
        // the two rims overlap, so the cue should still name the light.
        let v = s.presented.ok_or("No view")?;
        let o = ox(&s)?;
        let lit = v.project(o.target()).ok_or("Lost the lit bell")?;
        let other = v.project(o.bell(-o.side())).ok_or("Lost the second bell")?;
        assert!((lit.x - 0.5).abs() < 0.04 && (lit.x - other.x).abs() < 0.04);
        reach_cue(&mut s, "Answer the lit bell", 1)?;
        slip(&mut s)?;
        reach_cue(&mut s, "Turn to the far bell", 340)?;
        advance(&mut s, lag);
        s.queue(Action::Recenter, 0.);
        reach_cue(&mut s, "Slip across now", 240)?;
        advance(&mut s, lag);
        slip(&mut s)?;
        advance(&mut s, 120);
        assert_eq!(ox(&s)?.phase, Phase::Bow, "lag {lag}");
        assert!(
            s.night.as_ref().is_some_and(|n| n.mask == 3),
            "mask lost on {lag}"
        );
    }
    Ok(())
}

#[test]
fn a_moving_graze_gives_time_to_turn_read_and_tap_once() -> Result<(), &'static str> {
    for (pan, lag) in [(36, 0), (36, 24), (48, 22), (54, 24)] {
        let mut s = Session::default();
        s.resume_journey(Progress {
            place: Place::Square,
            fitted: true,
            through: true,
            ..Progress::default()
        });
        launch(&mut s);
        reach_cue(&mut s, "Recall now", 360)?;
        // Deliberately call late enough to brush the bell and leave it loose.
        advance(&mut s, 43);
        recall(&mut s);
        reach_cue(&mut s, "Turn back to the bell", 120)?;
        advance(&mut s, 24);
        s.queue(Action::Recenter, 0.);
        advance(&mut s, pan);
        launch(&mut s);
        if pan == 48 {
            // The loose-bell capture is 18 ticks into the return flight.
            advance(&mut s, 18);
            let n = s.night.as_ref().ok_or("Missing square")?;
            let cue = crate::flight::guidance::objective(&s, n, s.game.pose);
            assert_eq!(cue.action, "Close on the loose bell");
            assert_eq!(cue.target, Some(ox(&s)?.target()));
            assert!(!ox(&s)?.strike_now(s.game.pose));
            assert!(cue.sub.contains("coral wings"));
            assert!(!cue.sub.contains("Strike"));
            s.options.guidance = crate::flight::guidance::Level::Off;
            let quiet = crate::flight::guidance::objective(&s, n, s.game.pose);
            assert_eq!(quiet.action, cue.action);
            assert_eq!(quiet.target, cue.target);
            assert!(quiet.sub.contains("rim") && !quiet.sub.contains("coral"));
            s.options.guidance = crate::flight::guidance::Level::Full;
        }
        // Follow the one strike signal rather than a line of text.
        for _ in 0..180 {
            if crate::flight::guidance::lens::strike(&s).is_some() {
                break;
            }
            step(&mut s);
        }
        assert!(ox(&s)?.strike_now(s.game.pose));
        let n = s.night.as_ref().ok_or("Missing square")?;
        let title = crate::flight::guidance::objective(&s, n, s.game.pose).action;
        assert!(!title.contains("Strike"), "{title}");
        advance(&mut s, lag);
        s.queue(Action::Strike, 0.);
        advance(&mut s, 12);
        let o = ox(&s)?;
        let at = o.last.ok_or("no stroke despite following the prompts")?;
        assert!(o.rescued && !o.interrupted && at.group.is_none());
        assert!(at.at.distance(at.target) <= cf_gameplay::flight::ceremony::REACH);
    }
    Ok(())
}

#[test]
fn a_charged_rematch_can_ring_both_raised_bells_and_earn_a_second_bow() -> Result<(), &'static str>
{
    let mut s = Session::default();
    let prior = Progress {
        place: Place::Square,
        fitted: true,
        through: true,
        trusted: true,
        finished: true,
        groups: [Species::Starling, Species::Starling, Species::Beetle],
        wins: 1,
        lesson: Lesson::Final,
        ..Progress::default()
    };
    s.resume_journey(prior);
    s.key(Key::KeyW, true);
    advance(&mut s, 149);
    s.key(Key::KeyW, false);
    advance(&mut s, 51);
    assert!(
        s.night
            .as_ref()
            .is_some_and(|n| n.ox.is_none() && n.invitation(s.game.pose))
    );
    tap(&mut s, Key::KeyJ);
    step(&mut s);
    assert!(ox(&s)?.rematch());
    let elapsed = ox(&s)?.time;
    tap(&mut s, Key::Tab);
    s.key(Key::ShiftLeft, true);
    advance(&mut s, 52);
    assert!(s.gesture.charging() && s.gesture.wind == 1.);
    assert!(!s.game.slipping() && s.game.grounded());
    assert!(ox(&s)?.time - elapsed > 0.42);
    s.key(Key::ShiftLeft, false);
    reach_cue(&mut s, "Recall now", 360)?;
    advance(&mut s, 24);
    recall(&mut s);
    high_sweep(&mut s)?;
    assert_eq!(ox(&s)?.lesson, Lesson::Final);
    line_up_for_the_final_pass(&mut s, 24)?;
    launch(&mut s);
    reach_cue(&mut s, "Recall now", 360)?;
    advance(&mut s, 24);
    recall(&mut s);
    high_sweep(&mut s)?;
    assert_eq!(ox(&s)?.phase, Phase::Bow);
    assert_eq!(ox(&s)?.misses, 0);
    assert!(s.night.as_ref().is_some_and(|n| n.mask == 3));
    assert_eq!(s.checkpoint, Some(prior));
    assert!(!s.records.encore);
    advance(&mut s, 420);
    assert!(s.records.encore);
    assert_eq!(s.checkpoint, Some(Progress { wins: 2, ..prior }));
    Ok(())
}

fn high_sweep(s: &mut Session) -> Result<(), &'static str> {
    reach_cue(s, "Watch the high bell", 240)?;
    assert!(ox(s)?.high_sweep());
    advance(s, 24);
    tap(s, Key::Tab);
    reach_cue(s, "Climb to the far bell", 240)?;
    advance(s, 24);
    launch(s);
    // Pitch up for a fifth of a second, then level before the return.
    s.mouse_look(vec2(0., -0.67), 0.);
    advance(s, 24);
    s.mouse_look(vec2(0., 0.67), 0.);
    reach_cue(s, "Recall now", 180)?;
    advance(s, 24);
    recall(s);
    advance(s, 90);
    assert!(
        ox(s)?
            .last
            .is_some_and(|c| c.group.is_some() && c.target.y > 3.9)
    );
    Ok(())
}

/// Both lines ring on the very same tick. The bank changes whether the
/// last birds come home before touchdown. See docs/bell-ox.md.
#[test]
fn the_same_bell_tick_can_mean_a_late_ring_or_a_full_stop() -> Result<(), &'static str> {
    for (bank, home, foot, pivot) in [
        (false, [782, 797, 831], 818, 900),
        (true, [803, 815, 834], 838, 834),
    ] {
        let mut s = Session::default();
        let (mut landing, mut turn, mut stop) = (None, None, None);
        for t in 0..900 {
            crate::flight::rehearsal::return_line(&mut s, t, bank);
            let tick = ox(&s)?.ticks + 1;
            s.advance(1. / f64::from(HZ), 1.6, |cue, _, _| match cue {
                Cue::Land | Cue::LightLand => landing = Some(tick),
                Cue::Interrupt => stop = Some(tick),
                _ => {}
            });
            if ox(&s)?.phase == Phase::Pivot {
                turn.get_or_insert(tick);
            }
        }
        let o = ox(&s)?;
        let ring = o.last.ok_or("Missed the third group")?;
        assert_eq!((ring.group, ring.tick, ring.exposed), (Some(2), 824, bank));
        assert_eq!(o.arrivals, home.map(Some));
        assert_eq!(landing, Some(foot));
        assert_eq!(turn, Some(pivot));
        assert_eq!(stop, bank.then_some(home[2]));
        assert!(s.night.as_ref().is_some_and(|n| n.mask == 3));
    }
    Ok(())
}
