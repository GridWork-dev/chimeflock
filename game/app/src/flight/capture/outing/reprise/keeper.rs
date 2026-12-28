//! Revisit the keeper on the live pilot. Miss a moving beat, then return
//! from that landing with no reset. After takeoff use mapped pad controls.
use super::*;
use crate::flight::input::Action;
use gilrs::Button;

fn button(t: &mut Trip, button: Button, held: bool) {
    t.s.pad = true;
    t.s.queue(Action::Button(t.s.keys.button(button), held), 0.);
}

fn tap(t: &mut Trip, b: Button) {
    button(t, b, true);
    button(t, b, false);
}

fn face(t: &mut Trip) {
    t.s.queue(Action::Recenter, 0.);
    t.wait(40);
}

fn lit(t: &Trip) -> bool {
    t.s.night.as_ref().is_some_and(|n| n.hall.stitch_ready)
}

fn pull(t: &mut Trip, show: &mut impl FnMut(&str, &Session) -> Result<()>) -> Result<()> {
    t.walk(START)?;
    t.face(-std::f32::consts::FRAC_PI_4, -0.44);
    t.tap(Key::ShiftLeft);
    t.wait(57);
    button(t, Button::LeftThumb, true);
    t.wait(60);
    t.check(
        t.s.night
            .as_ref()
            .is_some_and(|n| reprise::invitation(n, &t.s.game) == Some(Lead::Silk)),
        "offer the rematch only on a slow return",
    )?;
    show("rematch", &t.s)?;
    tap(t, Button::West);
    t.step();
    t.check(act(t) == Some(Act::Challenge), "choose the moving seam")?;
    face(t);
    tap(t, Button::RightTrigger);
    t.wait(100);
    t.check(
        act(t) == Some(Act::Braced),
        "catch the scout in the rematch",
    )?;
    face(t);
    button(t, Button::LeftThumb, false);
    t.wait(59);
    button(t, Button::LeftThumb, true);
    t.wait(70);
    t.check(
        t.s.night
            .as_ref()
            .is_some_and(|n| n.hall.keeper.aligned && !n.hall.stitch_ready),
        "wait under the tassel as the keeper shifts the sash",
    )?;
    Ok(())
}

pub(super) fn verify(mut show: impl FnMut(&str, &Session) -> Result<()>) -> Result<()> {
    for scout in Species::ALL {
        let mut progress = super::super::veteran(Place::Opera);
        progress.outing.chapter = Chapter::Home;
        progress.outing.silk = true;
        progress.groups[2] = scout;
        let mut t = Trip {
            s: Session::default(),
            tick: 0,
            cues: Vec::new(),
        };
        t.s.resume_journey(progress);
        t.wait(60);
        let profile = t.s.profile();
        let records = t.s.records;
        let mut capture = |k: &str, s: &Session| {
            if scout == Species::Spider {
                show(k, s)?;
            }
            Ok(())
        };
        pull(&mut t, &mut capture)?;
        tap(&mut t, Button::LeftTrigger);
        t.step();
        t.check(
            t.s.night
                .as_ref()
                .is_some_and(|n| n.hall.keeper.slip == Some(reprise::Slip::Timing)),
            "explain the early return",
        )?;
        capture("missed-beat", &t.s)?;
        button(&mut t, Button::LeftThumb, false);
        t.wait(85);
        capture("miss-rest", &t.s)?;
        t.wait(75);
        pull(&mut t, &mut |_, _| Ok(()))?;
        capture("move", &t.s)?;
        // Look back at the work in the keeper's paws. This turns the
        // camera only on the player's request, while the hover holds.
        face(&mut t);
        capture("watch", &t.s)?;
        let start = t.cues.len();
        for _ in 0..228 {
            if lit(&t) {
                break;
            }
            t.step();
        }
        t.check(
            lit(&t) && t.cues[start..].contains(&Cue::Brace),
            "signal the open seam on the next beat",
        )?;
        t.wait(38);
        capture("opening", &t.s)?;
        t.wait(39);
        t.check(lit(&t), "keep the last tick playable")?;
        tap(&mut t, Button::LeftTrigger);
        t.wait(50);
        t.check(
            t.s.night.as_ref().is_some_and(|n| {
                n.hall.keeper.rematch && n.hall.last_result(n.age) == Some(Beat::Mended)
            }) && t.cues[start..].contains(&Cue::Silk),
            "mend the seam after missing the first beat",
        )?;
        capture("bow", &t.s)?;
        button(&mut t, Button::LeftThumb, false);
        t.wait(115);
        t.stage(Place::Opera, Chapter::Home)?;
        t.check(
            t.s.profile() == profile && t.s.records == records && t.s.game.home() == 3,
            "preserve the earned colony and the separate record",
        )?;
    }
    Ok(())
}

#[test]
fn focus_and_leaving_hover_can_arrive_either_side_of_a_frame() -> Result<()> {
    for after in [0, 1, 4] {
        let mut progress = super::super::veteran(Place::Opera);
        progress.outing.chapter = Chapter::Home;
        let mut t = Trip {
            s: Session::default(),
            tick: 0,
            cues: Vec::new(),
        };
        t.s.resume_journey(progress);
        t.wait(60);
        t.walk(START)?;
        t.face(-std::f32::consts::FRAC_PI_4, -0.44);
        t.tap(Key::ShiftLeft);
        t.wait(57);
        t.s.key(Key::AltLeft, true);
        t.wait(60);
        // Line up by hand. The steep launch pitch remains while hovering.
        t.face(0., -0.44);
        t.tap(Key::KeyQ);
        t.wait(99);
        t.s.mouse_look(vec2(0.03, 0.), 0.);
        t.step();
        t.check(
            act(&t) == Some(Act::Braced),
            "catch the scout with a manual yaw",
        )?;
        t.s.key(Key::AltLeft, false);
        for _ in 0..after {
            // One raw mouse count on either side of the redraw should
            // not split the release from the explicit Focus request.
            t.s.mouse_look(vec2(0.00255, 0.), 0.);
            t.step();
        }
        t.tap(Key::Tab);
        t.wait(59);
        t.s.key(Key::AltLeft, true);
        t.wait(70);
        t.check(
            lit(&t),
            "finish the turn when Hover and Focus share a frame",
        )?;
        t.tap(Key::KeyK);
        t.wait(140);
        t.check(
            t.s.checkpoint.is_some_and(|p| p.outing.silk),
            "land the promised crossing",
        )?;
    }
    Ok(())
}
