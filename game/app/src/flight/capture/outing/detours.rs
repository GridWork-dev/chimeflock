//! Use default controls from the canal entrances. Every outing begins with the
//! main story still selected and no optional rewards or variations.
use super::{Chapter, Key, Outing, Place, Progress, Result, Session, proof::Trip};
use crate::flight::sound::Cue;
use cf_gameplay::flight::journey::{
    CarpPhase,
    waters::{BALCONY, CROWN, EDGE, FISH, LOOM, Roof, SIGN, Weaver},
};
use glam::{Vec3, vec2, vec3};
use std::f32::consts::{FRAC_PI_2, PI};

const LEVEL: f32 = 0.127;

fn start(upstream: bool) -> Trip {
    let mut s = Session::default();
    s.resume_journey(Progress {
        upstream,
        outing: Outing::default(),
        ..super::veteran(Place::Canal)
    });
    Trip {
        s,
        tick: 0,
        cues: Vec::new(),
    }
}

fn fish(upstream: bool) -> Result<()> {
    let mut t = start(upstream);
    // Respond to the first dive. Call back the scout and run through
    // both lamp pairs with the real carp under the central arch.
    t.wait(100);
    t.check(t.cues.contains(&Cue::CarpDive), "hear the dive")?;
    t.s.key(Key::ShiftLeft, true);
    t.wait(20);
    t.s.key(Key::ShiftLeft, false);
    t.s.mouse_look(vec2(0.092, -0.023), 0.);
    t.wait(14);
    t.tap(Key::KeyQ);
    for _ in 0..120 {
        if t.cues.contains(&Cue::CarpTurn) {
            break;
        }
        t.step();
    }
    t.check(
        t.s.game.feint_group().is_some() && t.cues.contains(&Cue::CarpTurn),
        "turn the carp",
    )?;
    t.tap(Key::KeyK);
    let along = if upstream { 1. } else { -1. };
    t.walk(vec3(-1.65, 0., -4.45) * along)?;
    t.walk(vec3(0.55, 0., 3.) * along)?;
    t.walk(vec3(3.6, 0., 12.5) * along)?;
    t.check(
        t.s.night
            .as_ref()
            .is_some_and(|n| n.carp.phase() == CarpPhase::Trusted && n.carp.teaching()),
        "earn the carp's trust at the lamps",
    )?;

    // Hold on one wing, bank right and let the scout reach the reed.
    // The skill belongs to the return, never the outgoing flight.
    t.face(if upstream { PI } else { 0. }, LEVEL);
    t.s.key(Key::AltLeft, true);
    t.tap(Key::ShiftLeft);
    t.wait(8);
    t.s.key(Key::KeyQ, true);
    t.wait(10);
    t.s.key(Key::KeyD, true);
    t.wait(13);
    t.s.key(Key::KeyD, false);
    t.s.key(Key::KeyQ, false);
    t.wait(59);
    t.check(
        t.s.game.feint_arrived() && t.s.checkpoint.is_some_and(|p| !p.outing.curve),
        "send a bend without collecting the lesson",
    )?;
    t.tap(Key::KeyK);
    t.wait(120);
    t.s.key(Key::AltLeft, false);
    t.check(
        t.s.checkpoint
            .is_some_and(|p| p.outing.curve && !p.outing.fish)
            && t.cues.contains(&Cue::Bend),
        "learn the curve on recall",
    )?;
    // The child's steps stay on the west bank even when the course reverses.
    if !upstream {
        t.walk(vec3(-1.8, 0., 3.4))?;
    }
    t.walk(FISH)?;
    t.wait(240);
    t.stage(Place::Canal, Chapter::Start)?;
    t.check(
        t.s.checkpoint
            .is_some_and(|p| p.outing.fish && p.outing.curve)
            && t.cues.contains(&Cue::Favor),
        "raise the paper fish",
    )
}

fn roof() -> Result<()> {
    let mut t = start(true);
    // Climb from the quay, brake above the bridge, then touch down
    // between the brass rail ends and walk to the takeoff mark.
    t.face(PI, -0.32);
    t.tap(Key::ShiftLeft);
    t.wait(122);
    t.s.key(Key::AltLeft, true);
    t.wait(42);
    t.tap(Key::KeyE);
    t.wait(95);
    t.s.key(Key::AltLeft, false);
    t.walk(CROWN)?;
    t.face(-FRAC_PI_2, LEVEL);
    t.check(
        t.s.game.pose.feet.distance(CROWN) < 0.2 && t.s.game.grounded(),
        "land on the crown",
    )?;

    // Fly level through the edge, raise the aim during the bank to the
    // hanging sign, then level out again before the running landing.
    t.tap(Key::ShiftLeft);
    for _ in 0..160 {
        let Some(n) = &t.s.night else { break };
        let p = t.s.game.pose.feet;
        let (target, pitch) = match n.waters.roof {
            Roof::Sign(_) => (SIGN, -0.29),
            Roof::Tiles(_) if p.x > 19.7 => {
                t.check(
                    !n.progress.outing.roof,
                    "withhold the reward before touchdown",
                )?;
                t.tap(Key::KeyE);
                t.steer(Vec3::X * 2.);
                break;
            }
            Roof::Tiles(_) => (BALCONY, LEVEL),
            Roof::Missed(_) => break,
            _ => (EDGE + Vec3::X, LEVEL),
        };
        t.steer(target - p);
        t.s.mouse_look(
            vec2(0., (pitch - t.s.camera.elevation).clamp(-0.055, 0.055)),
            0.,
        );
        t.step();
    }
    t.wait(48);
    t.stage(Place::Canal, Chapter::Start)?;
    t.check(
        t.s.checkpoint.is_some_and(|p| p.outing.roof) && t.cues.contains(&Cue::Favor),
        "land on the lit roof",
    )
}

fn free_lantern(mut t: Trip) -> Result<()> {
    t.check(
        t.s.night
            .as_ref()
            .is_some_and(|n| n.waters.weaver.through() && !n.progress.outing.weaver),
        "pass under the hem before calling",
    )?;
    t.tap(Key::KeyK);
    t.wait(128);
    t.stage(Place::Canal, Chapter::Start)?;
    t.check(
        t.s.checkpoint.is_some_and(|p| p.outing.weaver)
            && t.cues.contains(&Cue::Thread)
            && !t.cues.contains(&Cue::Spill)
            && t.cues.contains(&Cue::Favor),
        "free the lantern on a clean return",
    )
}

fn sleeve() -> Result<()> {
    let mut t = start(true);
    let foot = Weaver::default().foot();
    t.walk(foot.with_x(-7.3))?;
    t.face(PI, LEVEL);
    for _ in 0..160 {
        if t.s
            .night
            .as_ref()
            .is_some_and(|n| n.waters.weaver.planted())
        {
            break;
        }
        t.steer(foot - t.s.game.pose.feet);
        t.step();
    }
    // Leave the stick neutral so the checked step shapes the launch.
    t.steer(Vec3::ZERO);
    t.tap(Key::KeyJ);
    t.wait(6);
    t.check(
        t.s.night
            .as_ref()
            .is_some_and(|n| n.waters.weaver.checked()),
        "meet tap two",
    )?;
    t.tap(Key::ShiftLeft);
    t.wait(20);
    free_lantern(t)
}

fn scout() -> Result<()> {
    let mut t = start(true);
    // Aim diagonally across the silk and hover until the far foot turns.
    let spot = LOOM.with_y(0.) + vec3(1.65, 0., -8.76);
    let d = Weaver::default().loose_post() - spot;
    t.walk(spot.with_z(-15.75))?;
    t.face((-d.x).atan2(-d.z), LEVEL);
    for _ in 0..95 {
        let delta = spot - t.s.game.pose.feet;
        if delta.length() < 0.28 {
            break;
        }
        t.steer(delta);
        t.step();
    }
    t.steer(Vec3::ZERO);
    t.s.key(Key::AltLeft, true);
    t.tap(Key::ShiftLeft);
    t.wait(10);
    t.tap(Key::KeyQ);
    t.face(PI, LEVEL);
    for _ in 0..105 {
        if t.s
            .night
            .as_ref()
            .is_some_and(|n| n.waters.weaver.exposed())
        {
            break;
        }
        t.step();
    }
    t.check(
        t.s.night.as_ref().is_some_and(|n| n.waters.weaver.drawn()),
        "draw the far foot",
    )?;
    t.s.key(Key::AltLeft, false);
    t.wait(48);
    t.s.key(Key::AltLeft, true);
    t.wait(24);
    free_lantern(t)
}

pub(super) fn run() -> Result<()> {
    fish(true)?;
    fish(false)?;
    roof()?;
    sleeve()?;
    scout()?;
    eprintln!(
        "PASS Canal detours. Wind carp, river bend, paper fish, roof, sleeve and scout returns."
    );
    Ok(())
}

#[cfg(test)]
#[test]
fn detours_from_the_canal_entrances() -> Result<()> {
    run()
}
