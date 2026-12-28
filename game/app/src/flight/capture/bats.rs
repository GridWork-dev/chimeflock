//! Matched lines through the live controls. Each cut starts a fresh
//! exercise. No positions or contact outcomes are supplied to either trial.
use super::{Cue, Key, Pose, Result, Session, View};
use crate::flight::pilot::right_click;
use cf_gameplay::flight::HZ;
use glam::vec2;

const TAKE: u16 = 7 * HZ as u16 / 2;
pub(in crate::flight) const TICKS: u16 = 8 * TAKE;

pub(in crate::flight) fn caption(tick: u16) -> &'static str {
    match tick / TAKE {
        0 => "Starlings    /    A level pass",
        1 => "Velvet bats    /    Same line, same call",
        2 => "Starlings    /    Call early on the climb",
        3 => "Velvet bats    /    The same early call",
        4 => "Velvet bats    /    Too low to stop the wave",
        5 => "Velvet bats    /    Lift before calling",
        6 => "Starling scout    /    Just before green",
        _ => "Bat scout    /    Same call, half a beat to wait",
    }
}

pub(in crate::flight) fn step(
    s: &mut Session,
    tick: u16,
    play: impl FnMut(Cue, f32, f32),
) -> Result<(Pose, View)> {
    let shot = tick / TAKE;
    let t = tick % TAKE;
    let robe = shot >= 6;
    if t == 0 {
        s.bat_trial(robe, matches!(shot, 1 | 3 | 4 | 5 | 7));
        s.tell(caption(tick));
    }
    let launch = if robe { 96 } else { 60 };
    let call = launch
        + match shot {
            0 | 1 => 80,
            2 | 3 => 47,
            4 | 5 => 62,
            _ => 152,
        };
    let lift = if matches!(shot, 2 | 3 | 5) { 24 } else { 0 };
    if !robe && (42..92).contains(&t) {
        s.scroll(-0.12);
    }
    if !robe && (300..350).contains(&t) {
        s.scroll(0.12);
    }
    if robe && t < 85 {
        let yaw = s.camera.yaw + std::f32::consts::FRAC_PI_2;
        s.mouse_look(vec2(yaw * 0.104, (0.1 - s.camera.elevation) * 0.09), 0.);
    }
    if t == if robe { launch } else { 0 } {
        s.key(Key::ShiftLeft, true);
    }
    if t == launch {
        s.key(Key::KeyW, true);
        s.key(Key::ShiftLeft, false);
    }
    if robe && t == launch + 20 {
        s.key(Key::KeyQ, true);
        s.key(Key::KeyQ, false);
    }
    if (call - lift..call).contains(&t) {
        s.mouse_look(vec2(0., -0.045), 0.);
    }
    if t == call {
        right_click(s);
    }
    if lift > 0 && t >= call && t < call + 20 {
        s.mouse_look(vec2(0., (0.08 - s.camera.elevation) * 0.14), 0.);
    }
    // Look across the return. Strafe through the turn so both flocks
    // follow the same shoulder while the camera moves to its open side.
    if !robe {
        let angle = |n: u16| {
            let u = (f32::from(n.saturating_sub(call + 4)) / 46.).min(1.);
            0.86 * u * u * (3. - 2. * u)
        };
        s.mouse_look(vec2(angle(t) - angle(t + 1), 0.), 0.);
        if t == call + 24 {
            s.key(Key::KeyD, true);
        }
        if t == call + 84 {
            s.key(Key::KeyD, false);
            s.key(Key::KeyW, false);
        }
    } else if t == call {
        s.key(Key::KeyW, false);
    }
    // Follow the mend, then turn round to see the shoulder or the robe.
    if t > call + 20 {
        let ease = |n: u16| {
            let x =
                (f32::from(n.saturating_sub(call + 65)) / if robe { 140. } else { 215. }).min(1.);
            x * x * (3. - 2. * x)
        };
        let turn = if robe { 1.15 } else { 1.94 };
        // Stay above the rail lanterns until the turn clears the flank.
        let pitch = if !robe && t < call + 205 { 0.36 } else { 0.12 };
        s.mouse_look(
            vec2(
                -turn * (ease(t + 1) - ease(t)),
                (pitch - s.camera.elevation) * 0.07,
            ),
            0.,
        );
    }
    let frame = s.advance(1. / f64::from(HZ), 16. / 9., play);
    if t == TAKE - 1 {
        let correct = if robe {
            s.rival
                .as_ref()
                .is_some_and(|b| b.rival.lights == u8::from(shot == 7))
        } else {
            s.practice.as_ref().is_some_and(|p| {
                (p.rings, p.interrupts)
                    == match shot {
                        0 | 3 | 5 => (1, 1),
                        2 => (0, 0),
                        _ => (1, 0),
                    }
            })
        };
        if !correct || s.game.home() != 3 {
            return Err(format!("Velvet bats take {} missed its mark", shot + 1).into());
        }
    }
    Ok(frame)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::{
        archive::{Profile, Record},
        panel::{Choice, Panel},
        sound::Cue,
    };
    use cf_gameplay::flight::{
        Species,
        journey::{Place, Progress},
    };

    #[test]
    fn bats_never_enter_the_archive_records_or_colony() -> Result<()> {
        let mut s = Session::default();
        let progress = Progress {
            fitted: true,
            through: true,
            wins: 1,
            lesson: cf_gameplay::flight::ceremony::Lesson::Final,
            trusted: true,
            groups: [Species::Starling, Species::Beetle, Species::Beetle],
            ..Progress::default()
        };
        assert!(progress.valid());
        s.checkpoint = Some(progress);
        let kept = |s: &Session| {
            (
                s.profile().bytes(),
                s.records.bytes(),
                s.checkpoint,
                s.saved,
            )
        };
        let before = kept(&s);
        s.open(Panel::Practice);
        s.menu = Some(
            Panel::Practice
                .rows()
                .iter()
                .position(|c| *c == Choice::Bats)
                .ok_or("No bats")?,
        );
        s.choose(0, true);
        assert_eq!(s.game.bats(), [true; 3]);
        s.reset();
        assert_eq!(s.game.bats(), [true; 3]);
        for (key, slots) in [
            (Key::Digit4, [false; 3]),
            (Key::Digit4, [true; 3]),
            (Key::Digit5, [false, false, true]),
            (Key::Digit5, [false; 3]),
            (Key::Digit2, [false; 3]),
        ] {
            s.key(key, true);
            s.key(key, false);
            assert_eq!(s.game.bats(), slots);
            s.reset();
            assert_eq!(s.game.bats(), slots);
            assert_eq!(s.game.groups, [Species::Starling; 3]);
            assert!(kept(&s) == before);
        }
        s.bat_trial(true, true);
        let restored = Profile::parse(&s.profile().bytes()).map_err(|_| "Corrupt save")?;
        s.resume_journey(restored.journey.ok_or("No colony")?);
        assert_eq!(s.game.bats(), [false; 3]);
        assert_eq!(s.game.groups, progress.groups);
        assert!(kept(&s) == before);
        s.bat_trial(false, true);
        s.start_run(Place::Street);
        assert_eq!(s.game.bats(), [false; 3]);
        assert_eq!(
            Species::ALL,
            [Species::Starling, Species::Beetle, Species::Spider]
        );
        Ok(())
    }

    #[test]
    fn bats_cue_invites_the_actual_early_bell_call() -> Result<()> {
        use cf_gameplay::flight::drill::ReturnCue;
        for shot in [2, 3] {
            let mut s = Session::default();
            for t in 0..107 {
                step(&mut s, shot * TAKE + t, |_, _, _| {})?;
            }
            let cue = s.practice.as_ref().ok_or("No bell")?.effects.return_cue;
            assert_eq!(cue == ReturnCue::Recall, shot == 3, "{shot}: {cue:?}");
        }
        Ok(())
    }

    #[test]
    fn bats_ignore_a_second_click_and_feint_during_the_wait() -> Result<()> {
        let line = |repeat| -> Result<_> {
            let mut s = Session::default();
            let mut voices = Vec::new();
            for t in 0..240 {
                if repeat && t == 155 {
                    assert!(s.game.hanging(0));
                    right_click(&mut s);
                    s.key(Key::KeyQ, true);
                    s.key(Key::KeyQ, false);
                }
                step(&mut s, TAKE + t, |cue, _, _| {
                    if matches!(cue, Cue::Recall | Cue::BatFold | Cue::BatHome) {
                        voices.push((t, cue));
                    }
                })?;
                assert!(s.game.feint_target().is_none());
            }
            assert_eq!(s.game.home(), 3);
            assert_eq!(voices.len(), 7);
            Ok(voices)
        };
        assert_eq!(line(true)?, line(false)?);
        Ok(())
    }

    #[test]
    fn bats_joining_a_coincident_mask_keep_their_own_voice() {
        use cf_gameplay::flight::Input;
        let mut s = Session::default();
        s.bat_trial(false, true);
        for t in 0..82 {
            s.game.step(Input {
                launch: t == 0,
                held: t < 50,
                ..Input::default()
            });
        }
        assert!(s.game.hanging(0));
        let mut next = s.game.clone();
        next.pose.flock[0] = next.pose.center();
        next.step(Input::default());
        assert!(next.pose.home[0]);
        let here = next.pose.flock[0];
        s.game.pose.flock[0] = here;
        let e = s.game.step(Input::default());
        assert_eq!(s.game.pose.flock[0], here);
        assert_eq!(e.wings, 1);
        let mut voices = Vec::new();
        crate::flight::session::emit(e, &s.game, |cue, _, _| voices.push(cue));
        assert!(voices.contains(&Cue::BatHome), "{voices:?}");
    }

    fn bell(shot: u16) -> Result<(f32, u32, u32)> {
        let mut s = Session::default();
        let mut height = None;
        for t in 0..280 {
            let y = s.game.pose.feet.y;
            step(&mut s, shot * TAKE + t, |cue, _, _| {
                if cue == Cue::Recall {
                    height = Some(y);
                }
            })?;
        }
        let p = s.practice.ok_or("Lost the Ox")?;
        Ok((height.ok_or("No recall")?, p.rings, p.interrupts))
    }

    #[test]
    fn bats_save_the_early_bell_on_the_same_climb() -> Result<()> {
        let (height, rings, _) = bell(2)?;
        let (same, saved, _) = bell(3)?;
        assert_eq!((height, rings, saved), (same, 0, 1));
        Ok(())
    }

    #[test]
    fn bats_need_height_to_finish_before_touchdown() -> Result<()> {
        let (low, rings, late) = bell(4)?;
        let (high, answers, full) = bell(5)?;
        eprintln!("Bat calls at {low:.3} m and {high:.3} m");
        assert!(high > low + 0.8);
        assert_eq!((rings, late, answers, full), (1, 0, 1, 1));
        Ok(())
    }

    #[test]
    fn bats_keep_the_trail_when_flying_straight_past_the_bell() {
        use crate::flight::{mesh::Mesh, scene};
        let mut s = Session::default();
        s.bat_trial(false, true);
        s.key(Key::ShiftLeft, true);
        let mut m = Mesh::moving();
        for t in 0..211 {
            if t == 60 {
                s.key(Key::KeyW, true);
                s.key(Key::ShiftLeft, false);
            }
            if t == 140 {
                right_click(&mut s);
            }
            let (p, v) = s.advance(1. / f64::from(HZ), 16. / 9., |_, _, _| {});
            if t < 185 {
                continue;
            }
            scene::animate(&mut m, s.world(), p, v);
            let ink = m.vertices.iter().any(|pt| {
                pt.color[..3] == [0x97, 0x22, 0x73]
                    && v.project(pt.position.into())
                        .is_some_and(|q| q.min_element() > 0. && q.max_element() < 1.)
            });
            assert!(ink, "no plum stroke at {t}");
        }
    }

    #[test]
    fn bats_leave_plum_in_the_play_camera_after_arrival_and_rest_in_steady() -> Result<()> {
        use crate::flight::{mesh::Mesh, scene};
        let mut s = Session::default();
        let mut m = Mesh::moving();
        let mut home = None;
        let mut peak = 0;
        let mut visible = 0;
        for t in 0..270 {
            let (p, v) = step(&mut s, TAKE + t, |_, _, _| {})?;
            if t < 165 {
                continue;
            }
            if s.game.home() == 3 {
                home.get_or_insert(t);
            }
            let after = home.map(|at| t - at);
            if t % 4 != 0 && !matches!(after, Some(12 | 32)) {
                continue;
            }
            let mut count = |steady| {
                let mut world = s.world();
                world.steady = steady;
                scene::animate(&mut m, world, p, v);
                peak = peak.max(size_of_val(m.vertices.as_slice()));
                m.vertices
                    .iter()
                    .filter(|pt| {
                        pt.color[..3] == [0x97, 0x22, 0x73]
                            && v.project(pt.position.into())
                                .is_some_and(|q| q.min_element() > 0.035 && q.max_element() < 0.965)
                    })
                    .count()
            };
            let ink = count(false);

            if s.game
                .bats()
                .iter()
                .enumerate()
                .any(|(i, &bat)| bat && s.game.homing(i))
                && ink > 0
            {
                visible += 1;
            }
            if after == Some(12) {
                assert!(ink > 0, "missing afterimage at {t}");
                assert_eq!(count(true), 0);
            }
            if after == Some(32) {
                assert_eq!(ink, 0);
            }
        }
        assert!(
            home.is_some_and(|at| at < 238) && visible >= 3,
            "{home:?} {visible}"
        );
        assert!(peak <= Mesh::MOVING_BYTES);
        eprintln!(
            "Bat dive peak {peak}/{} bytes, last home {home:?}",
            Mesh::MOVING_BYTES
        );
        Ok(())
    }

    #[test]
    fn bats_film_rings_early_pays_for_a_low_call_and_catches_on_green() -> Result<()> {
        let mut s = Session::default();
        let mut folds = 0;
        let mut arrivals = 0;
        let mut green = false;
        for tick in 0..TICKS {
            let ready = s
                .rival
                .as_ref()
                .and_then(|b| b.rival.gate)
                .is_some_and(|g| g.ready);
            let mut called = false;
            step(&mut s, tick, |cue, _, _| {
                folds += usize::from(cue == Cue::BatFold);
                arrivals += usize::from(cue == Cue::BatHome);
                called |= cue == Cue::Recall;
            })?;
            if called && s.rival.is_some() {
                green = ready;
                assert_eq!(green, s.game.bats()[2]);
            }
        }
        assert!(green);
        assert_eq!((folds, arrivals), (13, 13));
        Ok(())
    }
}

#[test]
#[ignore = "writes stills to CF_BAT_STILLS"]
fn bats_stills() -> Result<()> {
    use glam::Vec3;
    let folder =
        std::path::PathBuf::from(std::env::var_os("CF_BAT_STILLS").ok_or("Set CF_BAT_STILLS")?);
    std::fs::create_dir_all(&folder)?;
    let mut sheet = super::Sheet::create(1600, 900)?;
    let reserved = sheet.moving_capacity();
    let mut s = Session::default();
    for tick in 0..TICKS {
        let (p, v) = step(&mut s, tick, |_, _, _| {})?;
        let shot = tick / TAKE;
        let t = tick % TAKE;
        let close = |aim: glam::Vec3, delta: glam::Vec3| View {
            aim,
            eye: aim + delta,
            fov: 0.72,
            ..v
        };
        let view = match (shot, t) {
            (1, 4) => close(p.center() + Vec3::Y * 0.04, glam::vec3(0.22, 0.19, 1.75)),
            (1, 162 | 172) => close(p.flock[0], glam::vec3(0.41, 0.32, 1.95)),
            (1, 180 | 186) => close(p.flock[0], glam::vec3(0.92, 2.32, 0.57)),
            (0 | 1, 101 | 133 | 165 | 182)
            | (1, 190 | 203 | 223)
            | (2 | 3, 117 | 155 | 243)
            | (3, 150)
            | (4 | 5, 165 | 185 | 205)
            | (6 | 7, 245 | 270 | 305 | 325) => v,
            _ => continue,
        };
        s.hidden = view.eye != v.eye;
        sheet.render(&s, p, view);
        assert_eq!(reserved, sheet.moving_capacity());
        s.hidden = false;
        let path = folder.join(format!("{shot}-{t}.png"));
        cf_runtime::readback::write_png(&path, 1600, 900, &sheet.pixels()?)?;
    }
    Ok(())
}
