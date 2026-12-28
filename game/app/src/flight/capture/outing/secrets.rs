//! Both aisles from one theatre landing, under the default flight pilot.
use super::{Chapter, Key, Outing, Place, Progress, Result, Session, proof::Trip};
use crate::flight::sound::Cue;
use cf_gameplay::flight::Species;
use cf_gameplay::flight::journey::{Hall, Lead};
use glam::{Vec3, vec2};

pub(super) fn pin(t: &mut Trip, lead: Lead) -> Result<()> {
    t.tap(Key::Enter);
    t.tap(Key::Digit2);
    let p = t.s.checkpoint.ok_or("No landing in the journal")?;
    for _ in 0..t.s.folio.rows(p) {
        if t.s.folio.lead(p) == lead {
            break;
        }
        t.tap(Key::ArrowDown);
    }
    t.tap(Key::Enter);
    t.tap(Key::Escape);
    t.check(
        t.s.menu.is_none() && t.s.profile().journey.is_some_and(|p| p.outing.pin == lead),
        &format!("pin {lead:?} in the theatre"),
    )
}

fn hear(t: &mut Trip, cue: Cue) -> bool {
    let start = t.cues.len();
    for _ in 0..120 {
        t.step();
        if t.cues[start..].contains(&cue) {
            return true;
        }
    }
    false
}

fn score(t: &mut Trip) -> Result<()> {
    pin(t, Lead::Score)?;
    t.walk(Hall::SHOAL + Vec3::Z * 6.)?;
    t.face(0., 0.127);
    t.tap(Key::ShiftLeft);
    // Skim the white wakes, pitch up at the flash and level off as the
    // paper rises. Fly beyond it before making the one shared call.
    let split = hear(t, Cue::Shoal);
    t.check(split, "split the real shoal")?;
    for _ in 0..100 {
        let elevation = if t.s.game.pose.center().y < 2.7 {
            -0.36
        } else {
            0.127
        };
        t.s.mouse_look(
            vec2(0., (elevation - t.s.camera.elevation).clamp(-0.1, 0.1)),
            0.,
        );
        t.step();
        if t.cues.contains(&Cue::Thread) {
            break;
        }
    }
    t.wait(18);
    t.check(
        t.cues.contains(&Cue::Thread)
            && t.s.night.as_ref().is_some_and(|n| {
                n.hall.lift.is_some()
                    && !n.progress.outing.score
                    && t.s.game.pose.center().z < n.hall.page(n.age, false).z
            }),
        "lift the page and fly past it without collecting it",
    )?;
    t.tap(Key::KeyK);
    let caught = hear(t, Cue::Singer);
    t.check(
        caught
            && t.s.night.as_ref().is_some_and(|n| {
                n.hall.recovered.is_some()
                    && n.progress.outing.score
                    && n.progress.outing.pin == Lead::Story
                    && (0..3).any(|i| t.s.game.homing(i))
            }),
        "brush the raised page with a returning group",
    )?;
    t.wait(140);
    t.stage(Place::Opera, Chapter::Landing)
}

fn vanes(t: &mut Trip, tight: bool) -> Result<()> {
    pin(t, Lead::Secret)?;
    t.walk(Hall::WING)?;
    t.face(0., 0.127);
    t.s.key(Key::AltLeft, true);
    t.tap(Key::ShiftLeft);
    t.wait(30);
    t.tap(Key::KeyQ);
    t.wait(94);
    t.check(
        t.s.night
            .as_ref()
            .is_some_and(|n| n.hall.turned() == 2 && !n.progress.outing.secret),
        "turn just the near vanes on a straight send",
    )?;
    t.tap(Key::KeyK);
    t.wait(140);
    t.check(
        t.cues.contains(&Cue::Slack)
            && t.s
                .night
                .as_ref()
                .is_some_and(|n| n.hall.turned() == 0 && n.progress.outing.pin == Lead::Secret),
        "reset the missed vanes and keep their pin",
    )?;

    // Stay on the same mark. Hold the next scout, steer right, then release.
    t.tap(Key::ShiftLeft);
    t.wait(30);
    t.s.key(Key::KeyQ, true);
    t.wait(6);
    t.s.key(Key::KeyD, true);
    t.wait(10);
    t.s.key(Key::KeyD, false);
    t.wait(if tight { 44 } else { 8 });
    t.check(
        t.s.game
            .feint_wing()
            .is_some_and(|(side, ready)| side > 0. && ready == tight),
        "set up a right turn",
    )?;
    t.s.key(Key::KeyQ, false);
    t.wait(94);
    t.check(
        t.s.game.feint_bent()
            && t.s
                .night
                .as_ref()
                .is_some_and(|n| n.hall.turned() == 3 && n.progress.outing.secret)
            && t.cues.contains(&Cue::Favor),
        "turn all three vanes on the outward bend",
    )?;
    t.tap(Key::KeyK);
    t.s.key(Key::AltLeft, false);
    t.wait(140);
    t.stage(Place::Opera, Chapter::Landing)
}

fn aisles(third_beetle: bool, tight: bool) -> Result<()> {
    let seed = Progress {
        groups: [
            Species::Starling,
            Species::Beetle,
            Species::original(third_beetle),
        ],
        outing: Outing {
            chapter: Chapter::Landing,
            curve: true,
            tight,
            ..Outing::default()
        },
        ..super::veteran(Place::Opera)
    };
    let mut t = Trip {
        s: Session::default(),
        tick: 0,
        cues: Vec::new(),
    };
    t.s.resume_journey(seed);
    t.stage(Place::Opera, Chapter::Landing)?;
    score(&mut t)?;
    vanes(&mut t, tight)?;
    t.check(
        t.s.game.grounded()
            && t.s.game.home() == 3
            && t.s
                .checkpoint
                .is_some_and(|p| p.outing.score && p.outing.secret && p.outing.pin == Lead::Story),
        "save both discoveries and resume the invitation",
    )?;
    t.tap(Key::KeyR);
    t.stage(Place::Opera, Chapter::Landing)?;
    t.check(
        t.s.checkpoint
            .is_some_and(|p| p.outing.score && p.outing.secret),
        "keep both discoveries on a visit from the door",
    )
}

pub(super) fn run() -> Result<()> {
    aisles(false, false)?;
    eprintln!("PASS Opera aisles. Raised score, missed vanes, curved scout and story restored.");
    Ok(())
}

#[cfg(test)]
#[test]
fn both_wings_from_the_door() -> Result<()> {
    run()?;
    aisles(true, true)
}
