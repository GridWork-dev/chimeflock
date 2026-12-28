//! A single input track drives the Metal frames, stereo mix and capture
//! manifest. No unlocked scene, prefilled save or window is needed.
use super::{
    ASPECT, Action, BufWriter, Cue, Input, IsTerminal, Key, Pose, Result, Score, Session, Sheet,
    View, Write, fs,
};
mod awning;
mod encore;
mod proof;
pub(super) mod runs;
mod studies;
mod turns;
use crate::flight::pilot::right_click;
pub(in crate::flight) use crate::flight::pilot::{MouseLine, feed};
use cf_gameplay::flight::{
    DT, HZ, Impulse,
    ceremony::{Lesson, Phase},
    journey::{Journey, PERCH, Place, REPLAY, Trust, rehearsal::Tour},
    wrap,
};
use gilrs::Button;
use glam::{Vec3, vec2, vec3};
pub(in crate::flight) use proof::{benchmark, frame_profile, verify};

const INTRO: usize = 2 * 120;
const LENGTH: usize = 72 * 120;
const NAMES: [&str; 12] = [
    "title", "tailor", "cart", "lead", "sweep", "bow", "garden", "trust", "canal", "perch",
    "mixed", "return",
];

#[derive(Default)]
struct Performance {
    tour: Tour,
    tick: usize,
    missed: bool,
    bowed: bool,
    mixed: bool,
    returned: bool,
}

fn face(eye: Vec3, at: Vec3) -> f32 {
    let d = at - eye;
    (-d.x).atan2(-d.z)
}

// Mouse-look and world-relative steering are independent. During a close
// pass keep looking along the run instead of turning through the mask.
pub(in crate::flight) fn lens(s: &Session, n: &Journey) -> (f32, f32) {
    let p = s.game.pose.feet;
    let state = n.progress;
    match state.place {
        Place::Opera => (0., 0.18),
        Place::Aviary if !state.fitted && n.age < 1.48 => (0.46, 0.22),
        Place::Aviary if state.trusted && !state.mixed() => (face(p, PERCH - Vec3::Z * 3.), 0.34),
        Place::Aviary if n.swapped > 0.32 => (0.61, 0.45),
        Place::Aviary if state.mixed() && !state.finished => (-2.76, 0.56),
        Place::Aviary => (0., 0.2),
        Place::Street => {
            let aim = if !state.toy && p.z < 3. && p.z > -11. {
                0.5
            } else {
                0.
            };
            (aim, 0.15)
        }
        Place::Square => {
            if let Some(o) = &n.ox {
                let point = if o.phase == Phase::Pivot {
                    o.sweep_point(0.)
                } else {
                    o.target()
                };
                let near = (p - point).with_y(0.).length() < 3.5;
                let keep = near || s.game.home() < 3 && !s.game.slipping() || o.phase == Phase::Bow;
                (if keep { s.camera.yaw } else { face(p, point) }, 0.25)
            } else if state.finished {
                (face(p, n.parade()), 0.17)
            } else if n.opened_for < 1. {
                (0.26, 0.12)
            } else {
                (0., 0.18)
            }
        }
        Place::Garden if n.trust.following && !state.trusted => {
            (face(p, Trust::at(n.trust.angle + 0.79)), 0.5)
        }
        Place::Garden if state.trusted && n.trust.join < 1. => (s.camera.yaw, 0.38),
        Place::Garden => (face(p, vec3(0., 0., -28.)), 0.27),
        Place::Canal => (0., 0.11),
    }
}

fn tap(s: &mut Session, key: Key) {
    s.key(key, true);
    s.key(key, false);
}

// The default pilot gets height from pitch. Keep the line in sight on
// level passes and pull up toward the paper kite or the raised bell.
pub(in crate::flight) fn aim(s: &mut Session, yaw: f32, tilt: f32, i: Input) {
    let spin = wrap(s.camera.yaw - yaw).clamp(-0.62, 0.62);
    let smooth = 1. - (-6.8 * DT).exp();
    let pitch = if i.held || i.launch {
        let level = tilt.clamp(0., 0.25);
        let wanted = if i.lift > 0. {
            -0.56
        } else if i.lift < 0. {
            0.87
        } else {
            level
        };
        ((wanted - s.camera.elevation) * 0.32).clamp(-0.068, 0.068)
    } else {
        (tilt - s.camera.elevation) * smooth
    };
    s.turn(vec2(spin * smooth, pitch));
}

impl Performance {
    fn new(retry: bool) -> Self {
        let mut perf = Self::default();
        perf.tour.retry_charge = retry;
        perf
    }
    fn step(&mut self, s: &mut Session, play: impl FnMut(Cue, f32, f32)) -> Result<(Pose, View)> {
        self.step_at(s, ASPECT, play)
    }
    // The frame profile frames each output size at its own aspect.
    fn step_at(
        &mut self,
        s: &mut Session,
        aspect: f32,
        play: impl FnMut(Cue, f32, f32),
    ) -> Result<(Pose, View)> {
        if self.tick == INTRO {
            tap(s, Key::Enter);
        }
        self.tick += 1;
        if !s.title {
            let n = s.night.as_ref().ok_or("The rehearsal left the journey")?;
            if n.broken() {
                return Err("The camera route lost the mask".into());
            }
            self.missed |= n.ox.as_ref().is_some_and(|o| o.misses > 0);
            self.bowed |= n.in_bow();
            self.mixed |= n.progress.mixed() && s.game.home() < 3;
            self.returned |=
                n.progress.place == Place::Square && n.progress.finished && n.ox.is_none();
            let (yaw, tilt) = lens(s, n);
            let (i, answer) = if self.returned {
                let d = REPLAY - s.game.pose.feet;
                (
                    Input {
                        movement: vec2(d.x, -d.z).clamp_length_max(0.73),
                        ..Input::default()
                    },
                    false,
                )
            } else {
                self.tour.input(n, &s.game)
            };
            // The pilot pauses on the starting mark after the exchange.
            // Use that pause to wind the mixed colony for its first pass.
            if n.progress.place == Place::Aviary
                && n.progress.mixed()
                && !n.progress.finished
                && i.movement == glam::Vec2::ZERO
                && !s.gesture.charging()
            {
                s.queue(Action::Analog(Button::RightTrigger2, 1.), 0.);
            }
            aim(s, yaw, tilt, i);
            feed(s, i, answer);
        }
        Ok(s.advance(1. / f64::from(HZ), aspect, play))
    }
    fn check(&self, s: &Session) -> Result<()> {
        if (!self.tour.retry_charge || self.missed)
            && self.bowed
            && self.mixed
            && self.returned
            && s.checkpoint
                .is_some_and(|p| p.finished && p.mixed() && p.toy && p.wins == 1)
        {
            Ok(())
        } else {
            Err(format!("Incomplete night after {} steps at {:?}. Checkpoint {:?}, missed {}, bowed {}, mixed {}, return {}",self.tick,s.game.pose.feet,s.checkpoint,self.missed,self.bowed,self.mixed,self.returned).into())
        }
    }
}

fn frame(s: &Session, n: &Journey) -> Option<usize> {
    let p = n.progress;
    if s.title {
        return (s.title_age >= 0.45).then_some(0);
    }
    if n.age < 0.5 {
        return None;
    }
    match p.place {
        Place::Aviary if !p.fitted && n.age > 1.12 => Some(1),
        Place::Street if !p.through && n.age > 1.18 => Some(2),
        Place::Square => {
            if let Some(o) = &n.ox {
                if o.lesson == Lesson::Charge && o.phase == Phase::Tell && o.time > 0.85 {
                    Some(3)
                } else if o.lesson == Lesson::Sweep && o.phase == Phase::Sweep && o.time > 0.24 {
                    Some(4)
                } else if n.in_bow() && o.time > 1.73 {
                    Some(5)
                } else {
                    None
                }
            } else if p.finished && n.age > 1.7 {
                Some(11)
            } else {
                None
            }
        }
        Place::Garden if n.trust.fraction() > 0.57 && !p.trusted => Some(7),
        Place::Garden if !n.trust.following && n.age > 0.97 => Some(6),
        Place::Canal if n.age > 1.08 => Some(8),
        Place::Aviary if p.trusted && !p.mixed() && s.game.pose.feet.z < 14. => Some(9),
        Place::Aviary
            if p.mixed() && !s.game.slipping() && s.game.home() < 3 && n.flick[0] > 0. =>
        {
            Some(10)
        }
        _ => None,
    }
}

pub(in crate::flight) fn stills_only() -> Result<()> {
    fs::create_dir_all("target/flight")?;
    let mut sheet = Sheet::create(1600, 900)?;
    stills(&mut sheet)?;
    inspections(&mut sheet)?;
    foreground(&mut sheet)
}

// The reel passes close to the yoke and to a hanging paper lantern.
// Keep these cuts reproducible when changing the camera or the print.
fn foreground(sheet: &mut Sheet) -> Result<()> {
    let mut s = Session::welcome(Default::default(), None);
    let mut run = Performance::new(true);
    let shots = [(25.25, "yoke"), (31.25, "shoulder"), (61., "lantern")];
    for (time, name) in shots {
        let stop = (time * HZ) as usize;
        while run.tick < stop {
            let (p, v) = run.step(&mut s, |_, _, _| {})?;
            if run.tick == stop {
                sheet.save(&format!("night-{name}.png"), &s, p, v)?;
            }
        }
    }
    Ok(())
}

fn inspections(sheet: &mut Sheet) -> Result<()> {
    let mut s = Session::default();
    s.key(Key::KeyI, true);
    for _ in 0..10 {
        s.key(Key::KeyD, true);
    }
    for name in ["tailor", "float", "beetle", "mixed", "bow"] {
        s.key(Key::KeyD, true);
        let (p, v) = s.advance(0., ASPECT, |_, _, _| {});
        sheet.save(&format!("inspect-{name}.png"), &s, p, v)?;
    }
    Ok(())
}

pub(super) fn stills(sheet: &mut Sheet) -> Result<()> {
    let mut seen = [false; NAMES.len()];
    let mut s = Session::welcome(Default::default(), None);
    let mut run = Performance::new(false);
    let mut finale = false;
    let mut traded = false;
    let mut album = [false; 10];
    let mut shutter = studies::Shutter::default();
    for _ in 0..LENGTH {
        let (p, v) = run.step(&mut s, |_, _, _| {})?;
        let n = s.night.as_ref().ok_or("No journey in the capture")?;
        if let Some((name, study)) = shutter.frame(n, run.tick, p, v) {
            sheet.save(&format!("night-{name}.png"), &s, p, study)?;
        }
        if let Some(i) = frame(&s, n)
            && !seen[i]
        {
            sheet.save(&format!("night-{}.png", NAMES[i]), &s, p, v)?;
            seen[i] = true;
        }
        let o = n.ox.as_ref();
        let f = n.favors;
        let moments = [
            (
                "kite",
                n.kite_out() && !n.progress.finished && f.kite.is_none() && p.feet.z < 2.,
            ),
            ("free", f.kite.is_some_and(|t| t > 0.16)),
            (
                "toy",
                n.progress.place == Place::Street
                    && n.progress.through
                    && !n.progress.toy
                    && p.feet.z < -5.,
            ),
            (
                "ring",
                o.is_some_and(|o| (0.038..0.13).contains(&o.ring_age())),
            ),
            (
                "stop",
                o.is_some_and(|o| (0.12..0.21).contains(&o.interrupt_age())),
            ),
            (
                "turn",
                o.is_some_and(|o| o.phase == Phase::Pivot && o.progress() > 0.66),
            ),
            ("pace", f.steps == 2),
            ("salute", f.salute.is_some_and(|t| t > 0.455)),
            ("lotus", n.river_echo && f.lotus.is_none()),
            ("lights", f.lotus.is_some_and(|t| t > 0.98)),
        ];
        for (found, (name, ready)) in album.iter_mut().zip(moments) {
            if !*found && ready {
                sheet.save(&format!("night-{name}.png"), &s, p, v)?;
                *found = true;
            }
        }
        if !traded && n.swapped > 0. && n.swapped < 0.51 {
            sheet.save("night-exchange.png", &s, p, v)?;
            traded = true;
        }
        if !finale && n.ending > 0. && n.ending < 6.53 {
            sheet.save("night-end.png", &s, p, v)?;
            finale = true;
        }
    }
    run.check(&s)?;
    if let Some(i) = seen.iter().position(|b| !*b) {
        return Err(format!("Missing night-{}", NAMES[i]).into());
    }
    if !traded || !finale {
        return Err("Missed the exchange or the last landing".into());
    }
    if !album.into_iter().all(|x| x) {
        return Err(format!("Missing flight or procession shot {album:?}").into());
    }
    s.key(Key::Escape, true);
    let (p, v) = s.advance(0., ASPECT, |_, _, _| {});
    sheet.save("night-journal.png", &s, p, v)?;
    shutter.check()?;
    studies::walk(Some(sheet))?;
    awning::crossing(Some(sheet))?;
    turns::pair(Some(sheet))?;
    proof::recovery(sheet)?;
    encore::verify(Some(sheet))?;
    runs::verify(Some(sheet))?;
    super::styles::stills(sheet)?;
    super::gallery::stills(sheet)?;
    super::outing::interface(sheet)
}

pub(in crate::flight) fn film(audio_only: bool) -> Result<()> {
    let stdout = std::io::stdout();
    if stdout.is_terminal() {
        return Err("Use the recording tool for binary output".into());
    }
    let mut out = BufWriter::new(stdout.lock());
    let mut sheet = if audio_only {
        None
    } else {
        Some(Sheet::create(1600, 900)?)
    };
    let mut score = Score::new();
    let mut samples = [0f32; 800];
    let mut s = Session::welcome(Default::default(), None);
    let mut run = Performance::new(true);
    for j in 0..LENGTH {
        let (p, v) = run.step(&mut s, |cue, strength, pan| {
            if audio_only {
                if cue != Cue::Step {
                    eprintln!("{:.3}s  {cue:?}", j as f32 * DT);
                }
                score.play(cue, strength, pan);
            }
        })?;
        if let Some(sheet) = &mut sheet {
            if j % 2 == 1 {
                sheet.render(&s, p, v);
                out.write_all(&sheet.pixels()?)?;
            }
        } else {
            score.theme(s.theme());
            score.mix(p.velocity.length(), p.velocity.y, p.scatter, &mut samples);
            let fade = (j as f32 / 28.).min((LENGTH - 1 - j) as f32 / 118.).min(1.);
            for sample in &mut samples {
                *sample *= fade;
            }
            out.write_all(bytemuck::cast_slice(&samples))?;
        }
    }
    out.flush()?;
    run.check(&s)?;
    eprintln!(
        "The first night. Missed lead, both answers, shared bow, trust, mixed recall and a second procession."
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn title_to_second_visit_uses_the_live_input_queue() -> Result<()> {
        for retry in [false, true] {
            let mut s = Session::welcome(Default::default(), None);
            let mut run = Performance::new(retry);
            let mut last = None;
            let mut stamps = [None; NAMES.len()];
            let mut meetings = 0;
            let (mut taps, mut charged) = (0, 0);
            for j in 0..LENGTH {
                let mut split = false;
                let (p, v) = run.step(&mut s, |cue, _, _| {
                    meetings += usize::from(cue == Cue::Meet);
                    split |= cue == Cue::Split;
                })?;
                let n = s.night.as_ref().ok_or("missing journey")?;
                assert!(
                    !s.records.free_look,
                    "film must teach the default mouse pilot"
                );
                if split {
                    match s.game.pulse() {
                        Some((Impulse::Launch(0.), 0.)) => taps += 1,
                        Some((Impulse::Launch(1.), 0.)) => {
                            assert_eq!(n.progress.place, Place::Aviary);
                            assert!(n.progress.mixed() && !n.progress.finished);
                            charged += 1;
                        }
                        pulse => return Err(format!("Unexpected takeoff impulse {pulse:?}").into()),
                    }
                }
                assert!(p.feet.is_finite() && v.matrix().is_finite());
                let phase = (n.progress, n.ox.as_ref().map(|o| o.phase));
                if last != Some(phase) {
                    eprintln!(
                        "{:.2}s   {:?} {:?}   {:?}   {:.1}",
                        j as f32 * DT,
                        n.progress.place,
                        n.progress.lesson,
                        phase.1,
                        p.feet
                    );
                    last = Some(phase);
                }
                if let Some(i) = frame(&s, n) {
                    stamps[i].get_or_insert(j);
                }
            }
            run.check(&s)?;
            assert!(taps > 0);
            assert_eq!(charged, 1, "The mixed colony should launch at full draw");
            assert_eq!(meetings, 1, "The two bells meet only at the bow");
            let r = s.records;
            assert!(r.kite && r.toy && r.parade && r.lotus && !r.encore, "{r:?}");
            assert!(stamps.iter().all(Option::is_some), "{stamps:?}");
        }
        Ok(())
    }
}

#[cfg(test)]
mod resume;
