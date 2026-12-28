//! Earn two visits from the title with ordinary inputs. Replay the first
//! approach for a near miss and the second for an optional higher sweep.
use super::{
    ASPECT, Action, Cue, HZ, Key, LENGTH, Lesson, Performance, Phase, Place, Pose, Result, Session,
    Sheet, Vec3, View, feed, lens, right_click, tap,
};
use crate::flight::archive::Profile;
use cf_gameplay::flight::ceremony::{REACH, rehearsal};

// Keep the bell and the mask inside the frame, including on the second
// half of the rescue as the Saint passes the charging shoulder.
fn combat_still(
    sheet: Option<&mut Sheet>,
    name: &str,
    s: &Session,
    p: Pose,
    v: View,
    bell: Vec3,
) -> Result<()> {
    for at in [p.center(), bell] {
        if !v
            .project(at)
            .is_some_and(|uv| uv.min_element() > 0.08 && uv.max_element() < 0.92)
        {
            return Err(format!("Lost the bell or the mask on {name}").into());
        }
    }
    if let Some(sheet) = sheet {
        sheet.save(&format!("night-{name}.png"), s, p, v)?;
    }
    Ok(())
}

pub(super) fn sleeve(profile: Profile, mut sheet: Option<&mut Sheet>) -> Result<()> {
    let mut s = Session::welcome(profile, None);
    tap(&mut s, Key::Enter);
    tap(&mut s, Key::ShiftLeft);
    let (mut release, mut graze, mut strike) = (None, None, None);
    let (mut taps, mut strikes, mut rings) = (0, 0, 0);
    let mut reached = false;
    for t in 0..520 {
        // Let the flock graze the moving bell. React 200 ms after the
        // rattle, pan for 400 ms, then slip back into reach.
        if release == Some(t) {
            right_click(&mut s);
        }
        if let Some(at) = graze {
            if t == at + 24 {
                tap(&mut s, Key::Tab);
            }
            if t == at + 72 {
                tap(&mut s, Key::ShiftLeft);
            }
        }
        if strike == Some(t) {
            s.queue(Action::Strike, 0.);
            taps += 1;
        }
        let (p, v) = s.advance(1. / f64::from(HZ), ASPECT, |c, _, _| match c {
            Cue::Graze => graze = Some(t),
            Cue::Strike => strikes += 1,
            Cue::Answer => rings += 1,
            _ => {}
        });
        let n = s.night.as_ref().ok_or("Lost the first visit")?;
        let o = n.ox.as_ref().ok_or("Lost the charge on a graze")?;
        if o.release_now() {
            release.get_or_insert(t + 43);
        }
        if graze == Some(t) && (o.loose <= 0. || o.in_reach(s.game.pose)) {
            return Err("The missed line did not require a return".into());
        }
        if graze.is_some_and(|at| t == at + 90) {
            combat_still(sheet.as_deref_mut(), "loose", &s, p, v, o.target())?;
        }
        // Give the cue another 183 ms before the deliberate close strike.
        if o.strike_now(s.game.pose) && strike.is_none() {
            strike = Some(t + 22);
        }
        if !reached && o.in_reach(s.game.pose) {
            reached = true;
            combat_still(sheet.as_deref_mut(), "in-reach", &s, p, v, o.target())?;
        }
        if (0.08..0.2).contains(&o.ring_age()) {
            if !reached
                || (taps, strikes, rings) != (1, 1, 1)
                || !o.rescued
                || o.interrupted
                || !o
                    .last
                    .is_some_and(|c| c.group.is_none() && c.at.distance(c.target) <= REACH)
            {
                return Err("Expected a single sleeve rescue without a full interrupt".into());
            }
            return combat_still(sheet, "strike", &s, p, v, o.target());
        }
    }
    Err(format!("No sleeve rescue. Release {release:?}, graze {graze:?}, tap {strike:?}").into())
}

fn invite(s: &mut Session, sheet: Option<&mut Sheet>) -> Result<()> {
    // The approach uses a stick. Release it before retrying on foot.
    feed(s, Default::default(), false);
    tap(s, Key::KeyR);
    s.key(Key::KeyW, true);
    for t in 0..200 {
        if t == 149 {
            s.key(Key::KeyW, false);
        }
        s.advance(1. / f64::from(HZ), ASPECT, |_, _, _| {});
        if s.night.as_ref().is_none_or(|n| n.ox.is_some()) || s.records.encore {
            return Err("The rematch began without an invitation".into());
        }
    }
    if s.night.as_ref().is_none_or(|n| !n.invitation(s.game.pose)) {
        return Err("No invitation in the procession".into());
    }
    if let Some(sheet) = sheet {
        let (p, v) = s.advance(0., ASPECT, |_, _, _| {});
        sheet.save("night-invite.png", s, p, v)?;
    }
    s.key(Key::KeyJ, true);
    s.advance(1. / f64::from(HZ), ASPECT, |_, _, _| {});
    s.key(Key::KeyJ, false);
    Ok(())
}

pub(super) fn rematch(s: &mut Session, mut sheet: Option<&mut Sheet>) -> Result<()> {
    let prior = s.checkpoint.ok_or("No first bow")?;
    invite(s, sheet.as_deref_mut())?;
    let (mut rings, mut meetings, mut high, mut low) = (0, 0, 0, 0);
    let mut frames = 0;
    for _ in 0..3600 {
        let n = s.night.as_ref().ok_or("No rematch")?;
        let o = n.ox.as_ref().ok_or("The invitation failed")?;
        if !o.rematch()
            || o.misses > 0
            || s.checkpoint != Some(prior)
            || n.mask != 3
            || s.records.encore
        {
            return Err(
                "The rematch missed a turn, lost a mask point or granted early progress".into(),
            );
        }
        let (yaw, tilt) = lens(s, n);
        let (mut input, answer) = rehearsal::pilot(o, &s.game);
        // The same raised sweep accepts two routes. Rise for 200 ms
        // on the first turn. Wait for the falling bell on the linked pass.
        if o.phase == Phase::Sweep {
            if o.lesson == Lesson::Sweep {
                input.lift = f32::from(o.time < 0.2);
            } else if o.progress() < 0.62 {
                input = Default::default();
            } else {
                input.lift = 0.;
            }
        }
        let frame = match (o.lesson, o.phase, (o.time * HZ).round() as u32) {
            (Lesson::Sweep, Phase::Pivot, 156) => Some("encore-turn"),
            (Lesson::Sweep, Phase::Sweep, 32) => Some("encore-climb"),
            (Lesson::Final, Phase::Sweep, 288) => Some("encore-drop"),
            (Lesson::Final, Phase::Bow, 203) => Some("encore-salute"),
            _ => None,
        };
        super::aim(s, yaw, tilt, input);
        feed(s, input, answer);
        let mut answers = 0;
        let (p, v) = s.advance(1. / f64::from(HZ), ASPECT, |c, _, _| {
            answers += usize::from(c == Cue::Answer);
            meetings += usize::from(c == Cue::Meet);
        });
        let n = s.night.as_ref().ok_or("The procession disappeared")?;
        if answers != 0 {
            rings += answers;
            let o = n.ox.as_ref().ok_or("Missing answer")?;
            let hit = o.last.ok_or("No contact at ring")?;
            if hit.group.is_none() {
                return Err("Unexpected strike on a clean rematch".into());
            }
            high += usize::from(o.crossed && hit.target.y > 3.9 && p.feet.y > 2.);
            low += usize::from(o.crossed && hit.target.y < 2.1 && p.feet.y < 1.);
        }
        if let Some(stem) = frame {
            let bell = n.ox.as_ref().ok_or("Missing bell on the rematch")?.target();
            combat_still(sheet.as_deref_mut(), stem, s, p, v, bell)?;
            frames += 1;
        }
        if n.ox.is_none() {
            let mut expected = prior;
            expected.wins += 1;
            if s.checkpoint != Some(expected) || n.progress != expected || !s.records.encore {
                return Err("The rematch failed to keep its stamp or colony".into());
            }
            if (rings, meetings, high, low, frames) != (4, 1, 1, 1, 4) {
                return Err(format!("Rematch recorded {rings} answers, {meetings} meetings, {high} high, {low} low and {frames} frames").into());
            }
            eprintln!(
                "PASS Sleeve rescue, high and low returns, one shared bow and a rematch stamp."
            );
            return Ok(());
        }
    }
    Err("The high sweep did not return to the procession".into())
}

pub(super) fn verify(mut sheet: Option<&mut Sheet>) -> Result<()> {
    let mut s = Session::welcome(Default::default(), None);
    let mut run = Performance::new(false);
    let mut first = None;
    for _ in 0..LENGTH {
        run.step(&mut s, |_, _, _| {})?;
        if first.is_none() && s.checkpoint.is_some_and(|p| p.place == Place::Square) {
            first = Some(s.profile());
        }
        if run.returned {
            break;
        }
    }
    run.check(&s)?;
    sleeve(
        first.ok_or("Missed the original charge")?,
        sheet.as_deref_mut(),
    )?;
    rematch(&mut s, sheet)
}

#[test]
fn rescue_a_graze_then_answer_both_heights_with_a_mixed_colony() -> Result<()> {
    verify(None)
}
