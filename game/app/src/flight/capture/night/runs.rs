//! Drive the actual menu and clock with ordinary keys and mouse deltas.
//! The pilot can only read the next world-space gate. No progress injection.
use super::{ASPECT, Cue, HZ, Impulse, Key, Place, Result, Session, Sheet, tap};
use crate::flight::{
    panel::{Choice, Panel},
    pilot::MouseLine,
};
use cf_gameplay::flight::HOOP_RADIUS;
use glam::Vec3;

pub(in super::super) fn select(s: &mut Session, choice: Choice) -> Result<()> {
    let rows = s.panel.rows();
    let to = rows
        .iter()
        .position(|c| *c == choice)
        .ok_or_else(|| format!("Missing {choice:?} in {:?}", s.panel))?;
    let current = s.menu.ok_or("No menu open")?;
    let key = if to < current {
        Key::ArrowUp
    } else {
        Key::ArrowDown
    };
    for _ in 0..current.abs_diff(to) {
        tap(s, key);
    }
    if s.menu != Some(to) {
        return Err(format!("Could not select {choice:?}").into());
    }
    tap(s, Key::Enter);
    Ok(())
}

pub(super) fn verify(sheet: Option<&mut Sheet>) -> Result<()> {
    let mut s = Session::welcome(Default::default(), None);
    select(&mut s, Choice::New)?;
    courses(&mut s, sheet)
}

// Play once on a new story for the pictures and again after the rematch
// for the on-disk journal check. A run cannot change the original save.
pub(super) fn courses(s: &mut Session, mut sheet: Option<&mut Sheet>) -> Result<()> {
    tap(s, Key::Escape);
    let checkpoint = s.profile();
    for (name, place, course) in [
        ("roof", Place::Street, Choice::Rooftops),
        ("water", Place::Canal, Choice::River),
    ] {
        if s.panel == Panel::Journey {
            select(s, Choice::Practice)?;
        }
        select(s, Choice::Runs)?;
        if let Some(sheet) = sheet.as_deref_mut() {
            let (p, v) = s.advance(0., ASPECT, |_, _, _| {});
            sheet.save(&format!("run-{name}-menu.png"), s, p, v)?;
        }
        select(s, course)?;
        let mut pilot = MouseLine::default();
        for tick in 0..48 {
            pilot.drive(s, tick)?;
            s.advance(1. / f64::from(HZ), ASPECT, |_, _, _| {});
        }
        if s.run
            .as_ref()
            .is_none_or(|r| r.place != place || r.ticks > 0)
        {
            return Err("Missing route or early timer".into());
        }
        // Show the canal at rest and the roofs at full draw, both at clock zero.
        let mut save_start = |s: &mut Session| -> Result<()> {
            let (p, v) = s.advance(0., ASPECT, |_, _, _| {});
            if place == Place::Street {
                let ring = s.run.as_ref().ok_or("Missing roof route")?.target();
                let rim = Vec3::Y * HOOP_RADIUS;
                let crown = p.feet + Vec3::Y * 2.;
                let height = |at| v.project(at).map(|uv| uv.y).ok_or("Lost roof approach");
                if height(ring + rim)? <= 0. || height(ring - rim)? >= height(crown)? {
                    return Err("The first roof ring must clear the Saint's silhouette".into());
                }
            }
            if let Some(sheet) = sheet.as_deref_mut() {
                sheet.save(&format!("run-{name}-start.png"), s, p, v)?;
            }
            Ok(())
        };
        if place == Place::Canal {
            save_start(s)?;
        }
        let mut ready = 0;
        for tick in 48..108 {
            pilot.drive(s, tick)?;
            s.advance(1. / f64::from(HZ), ASPECT, |cue, _, _| {
                ready += usize::from(cue == Cue::LaunchReady);
            });
        }
        if ready != 1 || s.game.slipping() || s.run.as_ref().is_none_or(|r| r.ticks != 0) {
            return Err("A standing wind-up should arm one Launch without starting the run".into());
        }
        if place == Place::Street {
            save_start(s)?;
        }
        let mut rings = 0;
        let mut finishes = 0;
        let mut recalls = 0;
        let mut last = 0;
        for tick in 0..1800 {
            if tick == 92 {
                let now = s.game.pose;
                tap(s, Key::Escape);
                for _ in 0..9 {
                    s.advance(0.08, ASPECT, |_, _, _| {});
                }
                if s.game.pose != now || s.run.as_ref().is_none_or(|r| r.ticks != tick) {
                    return Err("Pause consumed trial time".into());
                }
                tap(s, Key::Escape);
            }
            // Never re-press Shift after the pause. Let the camera fly
            // the whole course, then run through the finish on foot.
            pilot.drive(s, tick as u16 + 108)?;
            let (p, v) = s.advance(1. / f64::from(HZ), ASPECT, |cue, _, _| {
                rings += usize::from(cue == Cue::Ring);
                finishes += usize::from(cue == Cue::Complete);
                recalls += usize::from(cue == Cue::Recall);
            });
            if tick == 0 && s.game.pulse() != Some((Impulse::Launch(1.), 0.)) {
                return Err("Releasing Shift did not launch at full draw".into());
            }
            let run = s.run.as_ref().ok_or("Lost run on movement")?;
            if s.profile() != checkpoint || s.checkpoint.is_none() {
                return Err("Lantern run replaced the story".into());
            }
            if let Some(sheet) = sheet.as_deref_mut() {
                let mark = if run.complete() {
                    Some("finish")
                } else if run.next != last && run.next == 2 {
                    Some("climb")
                } else if run.next != last && run.landing() {
                    Some("land")
                } else {
                    None
                };
                if let Some(stem) = mark {
                    sheet.save(&format!("run-{name}-{stem}.png"), s, p, v)?;
                }
            }
            last = run.next;
            if run.complete() {
                if recalls != 1
                    || rings != run.count()
                    || finishes != 1
                    || !s.new_best
                    || s.records.time(place) != Some(tick + 1)
                {
                    return Err("Invalid lantern finish or best time".into());
                }
                eprintln!(
                    "{name}: {rings} lanterns, one recall and finish in {} ticks",
                    run.ticks
                );
                break;
            }
        }
        if finishes != 1 {
            return Err(format!("{name} never finished, cleared {last}").into());
        }
        let best = s.records.time(place);
        s.key(Key::KeyW, false);
        tap(s, Key::KeyR);
        if s.new_best
            || s.records.time(place) != best
            || s.run.as_ref().is_none_or(|r| r.ticks != 0 || r.next != 0)
        {
            return Err("Retry lost the best or retained a start".into());
        }
        tap(s, Key::Escape);
    }
    tap(s, Key::Digit3);
    if s.profile() != checkpoint
        || s.run.is_some()
        || s.night
            .as_ref()
            .is_none_or(|n| Some(n.progress) != checkpoint.journey)
    {
        return Err("Exercise stole the story".into());
    }
    Ok(())
}

#[test]
fn two_runs_pause_retry_and_return_to_the_same_journey() -> Result<()> {
    verify(None)
}
