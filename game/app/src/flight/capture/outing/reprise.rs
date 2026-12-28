//! Continue the same save into all three post-ferry invitations. Use the
//! live pilot, public journal actions and measured crossings throughout.
mod duet;
mod keeper;
use super::{Chapter, Key, Place, Result, Session, proof::Trip, secrets::pin};
use crate::flight::{
    archive::{Profile, Record},
    panel::Choice,
    sound::Cue,
};
use cf_gameplay::flight::{
    Species,
    journey::{
        DOCK, Hall, Lead, OPERA_EXIT,
        opera::reprise::{self, Act, Beat, FINISH, GATES, SEAM, START},
    },
};
use glam::{Vec3, vec2};

fn act(t: &Trip) -> Option<Act> {
    t.s.night.as_ref().map(|n| n.hall.act)
}

fn rain(t: &mut Trip, show: &mut impl FnMut(&str, &Session) -> Result<()>) -> Result<()> {
    pin(t, Lead::Race)?;
    t.walk(START)?;
    t.answer();
    t.check(act(t) == Some(Act::Ready), "accept the boat race")?;
    show("invitation", &t.s)?;
    t.face(-0.245, -0.69);
    let start = t.cues.len();
    t.tap(Key::ShiftLeft);
    let mut gates = 0;
    let mut lit = false;
    for _ in 0..480 {
        let p = t.s.game.pose.center();
        let gate = GATES.get(gates).copied();
        let target = gate.unwrap_or(FINISH + Vec3::Y);
        let d = target - p;
        if gate.is_none() && d.with_y(0.).length() < 1.6 {
            break;
        }
        let climb = match gates {
            0 => -0.69,
            1 => {
                if d.y > 0.98 {
                    -0.54
                } else {
                    0.127
                }
            }
            2 => {
                if d.y < -1.2 {
                    0.77
                } else {
                    0.127
                }
            }
            _ => {
                if d.y < -1.9 {
                    0.58
                } else {
                    0.127
                }
            }
        };
        t.s.mouse_look(
            vec2(0., (climb - t.s.camera.elevation).clamp(-0.09, 0.09)),
            0.,
        );
        t.steer(d.with_y(0.).normalize_or_zero() * 3.);
        t.step();
        let Some(Act::Race { gates: passed, .. }) = act(t) else {
            break;
        };
        if usize::from(passed) > gates {
            gates += 1;
            show(["low-fan", "gallery", "dive"][gates - 1], &t.s)?;
            if passed == 3 {
                t.check(
                    t.s.night
                        .as_ref()
                        .is_some_and(|n| n.hall.landing == reprise::Landing::Approach),
                    "withhold Drop outside the scoring deck",
                )?;
            }
        }
        if !lit
            && t.s
                .night
                .as_ref()
                .is_some_and(|n| n.hall.landing == reprise::Landing::Drop)
        {
            lit = true;
            // From this dive the carpet is below the frame. Its lamp
            // must already be clear of the notice and bottom controls.
            t.check(
                t.s.presented
                    .and_then(|v| v.project(crate::flight::opera::finish_lamp()))
                    .is_some_and(|uv| (0.05..0.95).contains(&uv.x) && (0.18..0.78).contains(&uv.y)),
                "see the west pennant at the first safe drop",
            )?;
            show("drop", &t.s)?;
        }
    }
    t.check(gates == 3, "pass each fan from its bright side")?;
    t.check(lit, "light the carpet on a reachable landing")?;
    t.steer(Vec3::ZERO);
    t.s.key(Key::AltLeft, true);
    t.tap(Key::KeyE);
    t.wait(140);
    t.s.key(Key::AltLeft, false);
    t.stage(Place::Opera, Chapter::Home)?;
    let heard: Vec<_> = t.cues[start..]
        .iter()
        .copied()
        .filter(|c| {
            matches!(
                c,
                Cue::Boat | Cue::FanLow | Cue::FanHigh | Cue::FanDive | Cue::Favor | Cue::Slack
            )
        })
        .collect();
    t.check(
        heard
            == [
                Cue::Boat,
                Cue::FanLow,
                Cue::FanHigh,
                Cue::FanDive,
                Cue::Favor,
            ]
            && t.s
                .checkpoint
                .is_some_and(|p| p.outing.rain_best > 0 && p.outing.pin == Lead::Story)
            && t.s.night.as_ref().is_some_and(|n| {
                n.hall.last_result(n.age) == Some(Beat::Landed(n.progress.outing.rain_best))
            }),
        "bring the best landing back to the journal",
    )?;
    show("rail", &t.s)
}

fn pearl(t: &mut Trip, show: &mut impl FnMut(&str, &Session) -> Result<()>) -> Result<()> {
    t.tap(Key::KeyR);
    pin(t, Lead::Silk)?;
    t.walk(START)?;
    t.face(-std::f32::consts::FRAC_PI_4, -0.44);
    t.tap(Key::ShiftLeft);
    t.wait(57);
    t.s.key(Key::AltLeft, true);
    t.wait(60);
    t.check(
        reprise::at_cradle(t.s.game.pose),
        "brake inside the pearl cradle",
    )?;
    t.tap(Key::Tab);
    t.wait(40);
    show("cradle", &t.s)?;
    t.tap(Key::KeyQ);
    t.wait(100);
    t.check(
        act(t) == Some(Act::Braced) && t.cues.contains(&Cue::Brace),
        "leave a scout at the pearl",
    )?;
    show("thread", &t.s)?;
    t.tap(Key::Tab);
    t.wait(40);
    t.s.key(Key::AltLeft, false);
    t.wait(59);
    t.s.key(Key::AltLeft, true);
    t.wait(70);
    t.check(
        reprise::across(t.s.game.pose)
            && act(t) == Some(Act::Braced)
            && t.s.night.as_ref().is_some_and(|n| n.hall.stitch_ready),
        "bank away while the spider holds the scout",
    )?;
    show("tassel", &t.s)?;
    t.tap(Key::KeyK);
    let mut closed = false;
    for _ in 0..160 {
        let from = t.s.game.pose.flock[2];
        let count = t.cues.len();
        t.step();
        if t.cues[count..].contains(&Cue::Silk) {
            let to = t.s.game.pose.flock[2];
            closed = t.s.game.homing(2)
                && from.x > SEAM.x
                && to.x <= SEAM.x
                && from
                    .lerp(to, (from.x - SEAM.x) / (from.x - to.x))
                    .distance(SEAM)
                    < 1.95;
            show("mended", &t.s)?;
        }
    }
    t.s.key(Key::AltLeft, false);
    t.stage(Place::Opera, Chapter::Home)?;
    t.check(
        closed
            && t.s
                .checkpoint
                .is_some_and(|p| p.outing.silk && p.outing.pin == Lead::Story),
        "stitch the tear with the returning scout",
    )
}

fn encore(t: &mut Trip, show: &mut impl FnMut(&str, &Session) -> Result<()>) -> Result<()> {
    t.tap(Key::KeyR);
    pin(t, Lead::Encore)?;
    t.walk(Hall::SISTERS)?;
    t.answer();
    t.check(
        act(t) == Some(Act::West),
        "invite the sisters to sing again",
    )?;
    show("trade", &t.s)?;
    t.rope(Hall::WEST, Cue::Rope)?;
    let west = t.s.night.as_ref().ok_or("Missing stage")?.hall.pulls[1];
    t.check(
        west.is_some() && act(t) == Some(Act::East),
        "release the shadow on the first catch",
    )?;
    show("echo", &t.s)?;
    // Change focus with the real journal. The sisters keep their place
    // while the uncollected score becomes interactive again.
    pin(t, Lead::Score)?;
    t.check(
        t.s.night.as_ref().is_some_and(|n| {
            n.hall.intermission(Chapter::Home)
                && n.hall.pulls == [None, west]
                && crate::flight::guidance::outing::active_lead(n) == Lead::Score
        }),
        "pause at the east rope when the player follows the lost score",
    )?;
    pin(t, Lead::Encore)?;
    t.walk(Hall::SISTERS)?;
    t.answer();
    t.check(
        act(t) == Some(Act::East),
        "resume the second verse at the front row",
    )?;
    t.rope(Hall::EAST, Cue::Slack)?;
    t.check(
        act(t) == Some(Act::East)
            && t.s
                .night
                .as_ref()
                .is_some_and(|n| n.hall.pulls == [None, west]),
        "keep the first verse through a miss",
    )?;
    t.rope(Hall::EAST, Cue::Moon)?;
    t.check(
        act(t) == Some(Act::Idle)
            && t.s
                .checkpoint
                .is_some_and(|p| p.outing.encore && p.outing.pin == Lead::Story),
        "save the second performance",
    )?;
    show("encore", &t.s)?;
    t.walk(OPERA_EXIT)?;
    t.answer();
    t.stage(Place::Canal, Chapter::Home)
}

fn fit(t: &mut Trip, show: &mut impl FnMut(&str, &Session) -> Result<()>) -> Result<()> {
    t.tap(Key::Escape);
    for _ in t.s.panel.rows() {
        if t.s
            .menu
            .is_some_and(|row| t.s.panel.rows().get(row) == Some(&Choice::Home))
        {
            break;
        }
        t.tap(Key::ArrowDown);
    }
    t.tap(Key::Enter);
    t.wait(60);
    t.stage(Place::Aviary, Chapter::Home)?;
    t.tap(Key::Enter);
    t.tap(Key::Digit4);
    for _ in 0..2 {
        if t.s.folio.groups[0] == Species::Spider {
            break;
        }
        t.tap(Key::ArrowLeft);
    }
    t.tap(Key::Enter);
    t.tap(Key::Escape);
    t.wait(36);
    t.check(
        t.s.game.groups[0] == Species::Spider
            && t.s.checkpoint.is_some_and(|p| p.groups == t.s.game.groups),
        "fit the new colony at the Aviary",
    )?;
    let profile = t.s.profile();
    t.check(
        Profile::parse(&profile.bytes()) == Ok(profile),
        "restore the spiders, outing and best time together",
    )?;
    let corner = t.cues.len();
    t.face(0., 0.127);
    t.tap(Key::ShiftLeft);
    t.wait(38);
    t.s.key(Key::KeyD, true);
    t.wait(14);
    t.s.key(Key::KeyD, false);
    t.check(t.s.game.silk_anchor(0).is_some(), "brace at a live turn")?;
    t.check(
        t.cues[corner..]
            .iter()
            .filter(|&&cue| cue == Cue::Brace)
            .count()
            == 1,
        "play one pin when the turn catches",
    )?;
    show("anchor", &t.s)?;
    t.tap(Key::KeyK);
    t.wait(162);
    t.check(
        t.s.game.home() == 3 && t.s.game.silk_anchor(0).is_none(),
        "bring all three groups home with one recall",
    )
}

pub(super) fn run(t: &mut Trip, mut show: impl FnMut(&str, &Session) -> Result<()>) -> Result<()> {
    duet::verify()?;
    keeper::verify(&mut show)?;
    let stamps = t.s.records;
    t.walk(DOCK)?;
    t.answer();
    t.stage(Place::Opera, Chapter::Home)?;
    rain(t, &mut show)?;
    pearl(t, &mut show)?;
    encore(t, &mut show)?;
    fit(t, &mut show)?;
    t.check(
        t.s.records == stamps,
        "leave all separate route records intact",
    )?;
    eprintln!(
        "PASS Opera encore. Three fans and real landing, pearl crossing, moving seam missed and recovered by all three scouts, west then east through a detour and a miss, one recall for the mixed colony."
    );
    Ok(())
}
