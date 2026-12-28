//! One live input sequence for the comparison reel, its score and the stills.
//! Use the same opening line each time. Only the pilot's Shift gesture and
//! recall button change. All the timing after takeoff comes from the Ox.
use super::{
    ASPECT, Action, BufWriter, Cue, IsTerminal, Key, Panel, Pose, Result, Score, Session, Sheet,
    View, Write,
};
use crate::flight::comparison::Style;
use cf_gameplay::flight::{DT, HZ, Impulse, ceremony::Phase};

const CHAPTER: usize = 15 * HZ as usize;
const LENGTH: usize = Style::ALL.len() * CHAPTER;
const CARD: usize = 4 * HZ as usize;
const FLIGHT: usize = CARD + HZ as usize;
const WIND: usize = 52;
const BEAT: usize = 58;
const RESPONSE: usize = 24; // 200 ms between seeing a prompt and acting.

fn press(s: &mut Session, key: Key) {
    s.key(key, true);
    s.key(key, false);
}

#[derive(Clone)]
pub(in crate::flight) struct Pilot {
    style: Style,
    phase: Phase,
    release: Option<usize>,
    turn: Option<usize>,
    second: Option<usize>,
}
impl Pilot {
    pub(in crate::flight) const TICKS: u16 = (CHAPTER - CARD - 1) as u16;

    pub(in crate::flight) fn new(style: Style) -> Self {
        Self {
            style,
            phase: Phase::Tell,
            release: None,
            turn: None,
            second: None,
        }
    }

    // The viewer opens directly on the selected flight, after the menu card.
    pub(in crate::flight) fn fly(&mut self, s: &mut Session, tick: u16) -> Result<()> {
        self.drive(s, CARD + 1 + usize::from(tick))
    }

    fn drive(&mut self, s: &mut Session, tick: usize) -> Result<()> {
        if tick == CARD {
            press(s, Key::Enter);
            if s.comparison.as_ref().map(|t| t.style) != Some(self.style) {
                return Err(format!("Failed to enter {} from its card", self.style.name()).into());
            }
        }
        if tick < CARD || s.comparison_done() {
            return Ok(());
        }
        let ox = s
            .night
            .as_ref()
            .and_then(|n| n.ox.as_ref())
            .ok_or("Lost the Bell Ox")?;
        if self.phase != ox.phase {
            self.phase = ox.phase;
            match ox.phase {
                Phase::Pivot => self.turn = Some(tick + RESPONSE),
                Phase::Sweep => self.second = Some(tick + RESPONSE),
                Phase::Recover => {
                    return Err(format!("{:?} missed at step {tick}", self.style).into());
                }
                _ => {}
            }
        }
        if ox.release_now() && self.release.is_none() {
            self.release = Some(tick + RESPONSE);
        }
        if self.turn == Some(tick) {
            press(s, Key::Tab);
        }

        // The first charge winds while the square is waiting. The second
        // winds during a moving sweep. Neither skips a frame or a sound.
        let first = if self.style == Style::Launch {
            FLIGHT - WIND
        } else {
            FLIGHT
        };
        if tick == first || self.second == Some(tick) {
            if self.style == Style::Wingbeat {
                press(s, Key::ShiftLeft);
            } else {
                s.key(Key::ShiftLeft, true);
            }
        }
        if self.style == Style::Launch
            && (tick == FLIGHT || self.second.is_some_and(|start| tick == start + WIND))
        {
            s.key(Key::ShiftLeft, false);
        }
        if self.style == Style::Wingbeat && tick == FLIGHT + BEAT {
            press(s, Key::ShiftLeft);
        }
        if self.release == Some(tick) {
            if self.style.separate() {
                s.queue(Action::RightMouse(true), 0.);
                s.queue(Action::RightMouse(false), 0.);
            } else {
                s.key(Key::ShiftLeft, false);
            }
            self.release = None;
        }
        Ok(())
    }
}

struct Sample<'a> {
    tick: usize,
    session: &'a Session,
    pose: Pose,
    view: View,
    sounds: &'a [(Cue, f32, f32)],
    still: Option<&'static str>,
}

fn perform(mut visit: impl FnMut(Sample<'_>) -> Result<()>) -> Result<()> {
    let mut sounds = Vec::new();
    let mut s = Session::welcome(Default::default(), None);
    for (index, style) in Style::ALL.into_iter().enumerate() {
        // Enter through Practice, then reuse the comparison after each bow.
        if index == 0 {
            press(&mut s, Key::ArrowDown);
            press(&mut s, Key::Enter);
            press(&mut s, Key::ArrowDown);
        }
        press(&mut s, Key::ArrowDown);
        press(&mut s, Key::Enter);
        if index > 0 {
            press(&mut s, Key::ArrowDown);
        }
        if s.panel != Panel::Styles || s.menu != Some(index) {
            return Err("Could not choose the next flight style".into());
        }
        let mut pilot = Pilot::new(style);
        let mut captured = false;
        let mut rings = 0;
        let mut bows = 0;
        for tick in 0..CHAPTER {
            pilot.drive(&mut s, tick)?;
            sounds.clear();
            let (pose, view) = s.advance(1. / f64::from(HZ), ASPECT, |cue, weight, pan| {
                rings += usize::from(cue == Cue::Answer);
                bows += usize::from(cue == Cue::Meet);
                sounds.push((cue, weight, pan));
            });
            // Photograph the charged cloak, the downstroke and the open
            // return at actual video frames, before the next controls appear.
            let mut still = None;
            if tick == 1 && index == 0 {
                still = Some("night-styles.png");
            } else if !captured && tick % 2 == 1 {
                still = match (style, s.game.pulse()) {
                    (Style::Launch, _) if s.gesture.charging() && s.gesture.wind >= 1. => {
                        Some("night-launch.png")
                    }
                    (Style::Carry, Some((Impulse::Carry, age))) if age >= 0.08 => {
                        Some("night-carry.png")
                    }
                    (Style::Wingbeat, Some((Impulse::Beat, age))) if age >= 0.09 => {
                        Some("night-wingbeat.png")
                    }
                    _ => None,
                };
                captured = still.is_some();
            }
            visit(Sample {
                tick: tick + index * CHAPTER,
                session: &s,
                pose,
                view,
                sounds: &sounds,
                still,
            })?;
        }
        if !captured
            || rings != 2
            || bows != 1
            || s.panel != Panel::Finish
            || !s
                .comparison
                .as_ref()
                .is_some_and(|t| t.answers.complete && t.answers.rings == 2)
        {
            return Err(format!("Incomplete {style:?} pass. Photo {captured}, {rings} rings, {bows} bows, panel {:?}", s.panel).into());
        }
    }
    Ok(())
}

pub(super) fn verify(sheet: &mut Sheet) -> Result<()> {
    let mut voiced = [0; 3];
    let mut lit = [false; 3];
    let mut profile = None;
    perform(|shot| {
        let s = shot.session;
        let state = (s.profile(), s.records);
        if state != *profile.get_or_insert(state) {
            return Err("A flight trial changed the campaign or records".into());
        }
        for &(cue, _, _) in shot.sounds {
            match cue {
                Cue::Carry => voiced[0] += 1,
                Cue::LaunchReady => voiced[1] += 1,
                Cue::Wingbeat => voiced[2] += 1,
                _ => {}
            }
        }
        if shot.still.is_some()
            && let Some(trial) = &s.comparison
        {
            sheet.check_accent(
                s,
                shot.pose,
                shot.view,
                super::LightCheck::Foil(trial.style),
            )?;
            lit[trial.style as usize] = true;
        }
        Ok(())
    })?;
    if lit != [true; 3] || voiced != [2, 2, 1] {
        return Err(format!("Missing flight feedback. Light {lit:?}, cues {voiced:?}").into());
    }
    eprintln!(
        "PASS Compare flight. 3 styles, 6 rings, 3 shared bows and 5 flight cues. Story unchanged."
    );
    Ok(())
}

pub(super) fn stills(sheet: &mut Sheet) -> Result<()> {
    perform(|shot| {
        if let Some(name) = shot.still {
            sheet.save(name, shot.session, shot.pose, shot.view)?;
        }
        Ok(())
    })
}

pub(in crate::flight) fn styles_film(audio_only: bool) -> Result<()> {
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
    perform(|shot| {
        let p = shot.pose;
        let j = shot.tick;
        if let Some(sheet) = &mut sheet {
            if j % 2 == 1 {
                sheet.render(shot.session, p, shot.view);
                out.write_all(&sheet.pixels()?)?;
            }
        } else {
            for &(cue, weight, pan) in shot.sounds {
                if cue != Cue::Step {
                    eprintln!("{:.3}s  {cue:?}", j as f32 * DT);
                }
                score.play(cue, weight, pan);
            }
            score.theme(shot.session.theme());
            score.mix(p.velocity.length(), p.velocity.y, p.scatter, &mut samples);
            let fade = (j as f32 / 28.).min((LENGTH - 1 - j) as f32 / 118.).min(1.);
            for value in &mut samples {
                *value *= fade;
            }
            out.write_all(bytemuck::cast_slice(&samples))?;
        }
        Ok(())
    })?;
    out.flush()?;
    eprintln!("Carry, Launch and Wingbeat. Six bells and three shared bows.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_live_passes_keep_their_cues_and_close_their_own_ceremony() -> Result<()> {
        let mut stills = vec![];
        let mut pulses = vec![];
        let mut count = [0; 3];
        let mut ticks = 0;
        let mut finish = [0; 3];
        let mut charging = 0;
        let mut prompt = None;
        perform(|shot| {
            assert_eq!(shot.tick, ticks);
            ticks += 1;
            let chapter = shot.tick / CHAPTER;
            let s = shot.session;
            assert!(s.checkpoint.is_none() && !s.quit);
            assert!(shot.pose.feet.is_finite() && shot.view.matrix().is_finite());
            if shot.tick % CHAPTER < CARD {
                assert_eq!((s.panel, s.menu), (Panel::Styles, Some(chapter)));
            }
            if s.gesture.charging() {
                charging += 1;
            }
            if s.night
                .as_ref()
                .and_then(|n| n.ox.as_ref())
                .is_some_and(|ox| ox.release_now())
            {
                prompt.get_or_insert(shot.tick + 1);
            }
            if let Some(name) = shot.still {
                assert_eq!(shot.tick % 2, 1);
                if name == "night-launch.png" {
                    assert!(
                        s.gesture.charging() && s.gesture.wind >= 1.,
                        "the launch reference must show the jade ready cue, got {}",
                        s.gesture.wind
                    );
                }
                stills.push(name);
            }
            if let Some((impulse, 0.)) = s.game.pulse() {
                pulses.push(impulse);
            }
            for &(cue, _, _) in shot.sounds {
                match cue {
                    Cue::Answer => count[chapter] += 1,
                    Cue::Recall => assert_eq!(prompt.take(), Some(shot.tick - 24)),
                    _ => {}
                }
            }
            if s.panel == Panel::Finish {
                let trial = s.comparison.as_ref().ok_or("lost the trial")?;
                assert_eq!(
                    trial
                        .visits
                        .iter()
                        .filter(|&&v| v == crate::flight::comparison::Visit::Bow)
                        .count(),
                    chapter + 1
                );
                finish[chapter] += 1;
            }
            Ok(())
        })?;
        assert_eq!(ticks, 45 * 120);
        assert_eq!(charging, 2 * 52);
        assert_eq!(count, [2, 2, 2]);
        assert_eq!(
            stills,
            [
                "night-styles.png",
                "night-carry.png",
                "night-launch.png",
                "night-wingbeat.png"
            ]
        );
        assert_eq!(
            pulses,
            [
                Impulse::Carry,
                Impulse::Carry,
                Impulse::Launch(1.),
                Impulse::Launch(1.),
                Impulse::Beat
            ]
        );
        assert!(finish.into_iter().all(|n| n >= 120));
        Ok(())
    }
}
