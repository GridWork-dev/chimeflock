//! Earn the mixed colony on the low line. Retry the Street checkpoint
//! with Launch, use mouse aim to climb right, and run off the silk.
use super::{
    ASPECT, Cue, HZ, Key, LENGTH, Performance, Place, Pose, Result, Session, Sheet, View, face,
    right_click, tap, vec2, vec3, wrap,
};
use cf_gameplay::flight::journey::{AWNING, CANOPY, GATE, StreetChime};

fn revisit() -> Result<Session> {
    let mut s = Session::welcome(Default::default(), None);
    let mut trip = Performance::new(false);
    for _ in 0..LENGTH {
        trip.step(&mut s, |_, _, _| {})?;
        if s.checkpoint
            .is_some_and(|p| p.place == Place::Street && p.toy && p.finished && p.mixed())
        {
            // Let go of the approach stick before retrying on the keyboard.
            // A real retry preserves a held walking direction.
            super::feed(&mut s, Default::default(), false);
            tap(&mut s, Key::KeyR);
            return Ok(s);
        }
    }
    Err("No mixed colony after the low paper ox line".into())
}

fn still(sheet: Option<&mut Sheet>, name: &str, s: &Session, p: Pose, v: View) -> Result<()> {
    for point in [p.center(), AWNING, StreetChime::Shell.at()] {
        if !v
            .project(point)
            .is_some_and(|uv| uv.min_element() > 0.075 && uv.max_element() < 0.925)
        {
            return Err(format!("Cropped {point} on {name} at {:?}", v.project(point)).into());
        }
    }
    if let Some(sheet) = sheet {
        sheet.save(name, s, p, v)?;
    }
    Ok(())
}

pub(super) fn crossing(mut sheet: Option<&mut Sheet>) -> Result<()> {
    let mut s = revisit()?;
    let saved = s.profile();
    tap(&mut s, Key::KeyH);
    s.key(Key::KeyW, true);
    let mut climbed = false;
    let mut called = false;
    let mut replied = false;
    let mut landed = false;
    let mut notes = (0, 0, 0, 0, 0);
    for tick in 0..660 {
        if tick == 114 {
            tap(&mut s, Key::ShiftLeft);
        }
        let feet = s.game.pose.feet;
        if feet.z < 3.25 {
            if !called && feet.z < AWNING.z - 0.31 {
                right_click(&mut s);
                s.key(Key::KeyW, false);
                called = true;
            }
            let yaw = if landed {
                face(feet, GATE)
            } else {
                ((feet.x - AWNING.x) * 0.26).atan()
            };
            let pitch = if feet.y < 5.46 && !called {
                -0.56
            } else {
                0.13
            };
            let delta = vec2(wrap(s.camera.yaw - yaw), pitch - s.camera.elevation);
            s.mouse_look((delta * 0.28).clamp_length_max(0.071), 0.);
        }

        let (p, chase) = s.advance(1. / f64::from(HZ), ASPECT, |cue, _, _| match cue {
            Cue::Split => notes.0 += 1,
            Cue::Recall => notes.1 += 1,
            Cue::Jade => notes.2 += 1,
            Cue::ShellChime => notes.3 += 1,
            Cue::Ring => notes.4 += 1,
            _ => {}
        });
        let n = s.night.as_ref().ok_or("Left the awning exercise")?;
        if !climbed && p.feet.z < -3.2 {
            if !n.crossed_here || p.velocity.y < 1. {
                return Err("Expected a climb out of the moving float".into());
            }
            still(sheet.as_deref_mut(), "night-awning.png", &s, p, chase)?;
            climbed = true;
        }
        if !replied && n.street.shell.is_some_and(|t| n.age - t >= 0.058) {
            // A second view at the end of the awning can see the white
            // chime spring back as the last group comes in from behind.
            let reverse = View {
                eye: vec3(1.00, 8.48, -17.68),
                aim: vec3(4.46, 7.5, -13.94),
                fov: 56_f32.to_radians(),
                ..chase
            };
            still(sheet.as_deref_mut(), "night-jade.png", &s, p, reverse)?;
            replied = true;
        }
        if n.progress.place == Place::Square {
            if climbed
                && landed
                && replied
                && notes == (1, 1, 1, 1, 1)
                && n.progress.finished
                && n.progress.mixed()
                && n.ox.is_none()
            {
                return Ok(());
            }
            return Err(format!("Incomplete awning line. Climb {climbed}, landing {landed}, response {replied}, cues {notes:?}").into());
        }
        if s.profile() != saved {
            return Err("The awning rewrote the checkpoint".into());
        }
        if !landed && s.game.grounded() && (s.game.pose.feet.y - CANOPY.max.y).abs() < 0.001 {
            s.key(Key::KeyW, true);
            landed = true;
        }
    }
    Err(format!(
        "Awning line stalled at {:?} with cues {notes:?}",
        s.game.pose.feet
    )
    .into())
}

#[test]
fn one_mouse_launch_reaches_a_second_reply_and_the_changed_square() -> Result<()> {
    crossing(None)
}
