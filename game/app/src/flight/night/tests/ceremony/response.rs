//! Exercise the actual Launch gesture and visible objective with no
//! directional input through the call. Tab aims once before each pass.
use super::*;

fn face_lead(left: bool) -> Result<Session, &'static str> {
    let mut s = Session::default();
    s.resume_journey(Progress {
        place: Place::Square,
        fitted: true,
        through: true,
        lesson: Lesson::Final,
        ..Progress::default()
    });
    // On the other lead wait for the Ox to finish the first rush.
    for _ in 0..1500 {
        if (ox(&s)?.lead < 0.) == left {
            break;
        }
        step(&mut s);
    }
    assert_eq!((ox(&s)?.lead < 0., ox(&s)?.phase), (left, Phase::Tell));
    tap(&mut s, Key::Tab);
    advance(&mut s, 72);
    Ok(s)
}

fn follow_launch(s: &mut Session, lag: usize) -> Result<(), &'static str> {
    launch(s);
    reach_cue(s, "Recall now", 360)?;
    let o = ox(s)?;
    let (side, phase) = (o.side(), o.phase);
    assert!(
        o.is_set_up(s.game.pose) && !s.game.opening(),
        "early cue on {side} {phase:?}"
    );
    advance(s, lag);
    recall(s);
    let start = ox(s)?.ticks;
    for _ in 0..110 {
        step(s);
        if let Some(c) = ox(s)?.last
            && c.tick > start
        {
            assert!(c.group.is_some() && c.side == side);
            return Ok(());
        }
    }
    Err("no returning group rang after the cue")
}

#[test]
fn cancelling_a_second_takeoff_preserves_the_ringing_line() -> Result<(), &'static str> {
    for left in [false, true] {
        let mut normal = face_lead(left)?;
        let mut cancel = face_lead(left)?;
        for s in [&mut normal, &mut cancel] {
            launch(s);
            reach_cue(s, "Recall now", 360)?;
            recall(s);
            advance(s, 2);
        }
        launch(&mut cancel);
        advance(&mut cancel, 2);
        recall(&mut cancel);
        advance(&mut normal, 90);
        advance(&mut cancel, 88);
        let ring = |s: &Session| {
            let o = ox(s)?;
            let contact = o
                .last
                .ok_or("The cancelled grip erased the original ring")?;
            Ok::<_, &'static str>((contact.tick, contact.group, o.interrupted))
        };
        assert_eq!(ring(&cancel)?, ring(&normal)?);
        assert_eq!(normal.game.pose.feet, cancel.game.pose.feet);
    }
    Ok(())
}

#[test]
fn fly_to_aim_can_recall_on_the_first_lit_frame_or_after_a_beat() -> Result<(), &'static str> {
    for left in [false, true] {
        for lag in [0, 6, 12, 18, 22, 24, 27, 30] {
            let mut s = face_lead(left)?;
            assert!(s.mouse_aim());
            follow_launch(&mut s, lag)?;
            reach_cue(&mut s, "Turn to the far bell", 340)?;
            advance(&mut s, 24);
            tap(&mut s, Key::Tab);
            reach_cue(&mut s, "Slip across now", 240)?;
            advance(&mut s, 24);
            follow_launch(&mut s, lag)?;
            advance(&mut s, 60);
            assert_eq!(ox(&s)?.phase, Phase::Bow, "left={left}, lag={lag}");
            assert!(s.night.as_ref().is_some_and(|n| n.mask == 3));
        }
    }
    Ok(())
}

#[test]
fn fast_reactions_work_through_the_run_up_and_the_side_on_tell() -> Result<(), &'static str> {
    // The longer 22–30 tick versions also check where the bells project.
    for lag in [0, 6, 12, 18] {
        let mut s = from_first_ring(lag)?;
        follow_launch(&mut s, lag)?;
        line_up_for_the_final_pass(&mut s, lag)?;
        assert_eq!(ox(&s)?.phase, Phase::Tell);
        follow_launch(&mut s, lag)?;
        reach_cue(&mut s, "Turn to the far bell", 340)?;
        advance(&mut s, lag);
        tap(&mut s, Key::Tab);
        reach_cue(&mut s, "Slip across now", 240)?;
        advance(&mut s, lag);
        follow_launch(&mut s, lag)?;
        advance(&mut s, 60);
        assert_eq!(ox(&s)?.phase, Phase::Bow, "lag={lag}");
        assert!(s.night.as_ref().is_some_and(|n| n.mask == 3));
    }
    Ok(())
}

#[test]
fn a_wide_line_still_grazes_without_promising_a_clean_return() -> Result<(), &'static str> {
    // These mouse offsets leave the moving waist roughly two metres off
    // the line. The player can still choose to call and rescue the brush.
    for (left, yaw, ticks) in [(false, 0.05, 211), (true, -0.07, 201)] {
        let mut s = if left {
            face_lead(true)?
        } else {
            let mut s = Session::default();
            s.resume_journey(Progress {
                place: Place::Square,
                fitted: true,
                through: true,
                ..Default::default()
            });
            s
        };
        s.mouse_look(vec2(yaw, 0.), 0.);
        launch(&mut s);
        for _ in 0..ticks {
            step(&mut s);
            assert!(!ox(&s)?.release_now(), "false recall on left={left}");
        }
        recall(&mut s);
        advance(&mut s, 85);
        let o = ox(&s)?;
        assert!(o.loose > 0. && o.last.is_none(), "no graze on left={left}");
    }
    Ok(())
}
