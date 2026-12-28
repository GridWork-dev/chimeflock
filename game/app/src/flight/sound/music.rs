//! An eight-pulse phrase through the lantern districts. The score has its own
//! voices and clock so playing a chord cannot steal the last bird's reply.

mod aria;
mod finale;

use super::{Band, Cue, TABLE_SIZE, Theme, sine, white};
use cf_runtime::audio::instruments::{Ensemble, Timbre::*};
#[cfg(test)]
mod tests;

const CROWD_SEED: u32 = 0xd181_1cd3;

impl Theme {
    fn in_dance(self) -> bool {
        matches!(
            self,
            Self::Square | Self::Charge | Self::Sweep | Self::Inside
        )
    }
    fn on_water(self) -> bool {
        matches!(self, Self::Canal | Self::CanalSong)
    }
    fn in_hall(self) -> bool {
        matches!(self, Self::Opera | Self::OperaScore)
    }
    pub(super) fn bpm(self) -> u32 {
        match self {
            Self::Aviary | Self::Home => 76,
            Self::Street | Self::Parade => 100,
            Self::Square | Self::Charge | Self::Sweep | Self::Inside | Self::Bow => 112,
            Self::Gather | Self::Dance | Self::Chorus | Self::Coda => 112,
            Self::Garden => 56,
            Self::Canal | Self::CanalSong => 84,
            Self::Opera | Self::OperaScore => super::OPERA_BPM,
            Self::Study => 60,
        }
    }
}

// One upper line over the district's existing metre. A new answer replaces
// its predecessor instead of queuing up phrases after a busy exchange.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reply {
    Lift,
    Gather,
    Pivot,
    Follow,
    Trust,
    Sisters,
}

pub(super) struct Music {
    pub(super) rain: f32,
    pub(super) theme: Theme,
    hz: u32,
    dt: f32,
    pulse: u32,
    until: u32,
    tail: f32,
    level: f32,
    target: f32,
    hold: u32,
    reply: Option<(Reply, usize)>,
    score_age: Option<u32>,
    ensemble: Ensemble,
    market: [Band; 2],
    crowd: f32,
    ebb: f32,
    rng: u32,
}

impl Music {
    pub(super) fn new(hz: u32) -> Self {
        Self {
            hz,
            dt: 1. / hz as f32,
            rain: 1.,
            theme: Theme::Study,
            pulse: 0,
            until: 0,
            tail: 0.,
            level: 1.,
            target: 1.,
            hold: 0,
            reply: None,
            score_age: None,
            ensemble: Ensemble::new(hz),
            market: [Band::new(1. / hz as f32, 166., 820.); 2],
            crowd: 0.,
            ebb: 0.,
            rng: CROWD_SEED,
        }
    }

    pub(super) fn clear(&mut self, keep_reply: bool) {
        self.ensemble.clear();
        self.tail = 0.;
        if self.theme == Theme::Study {
            self.rain = 1.;
        }
        self.crowd = 0.;
        self.hold = 0;
        if !keep_reply {
            self.reply = None;
            self.score_age = None;
        }
        self.level = 1.;
        self.target = 1.;
    }

    pub(super) fn rewind(&mut self) {
        self.pulse = 0;
        self.until = 0;
        self.ebb = 0.;
        self.rain = 1.;
        self.rng = CROWD_SEED;
        self.market = [Band::new(self.dt, 166., 820.); 2];
        self.ensemble.rewind();
    }

    pub(super) fn visit(&mut self, theme: Theme) {
        if self.theme == theme {
            return;
        }
        // A missed verse keeps its place in time. Walking into the next
        // street changes tempo and starts the new answer over the previous tail.
        if !(self.theme.in_dance() && theme.in_dance()
            || self.theme.on_water() && theme.on_water()
            || self.theme.in_hall() && theme.in_hall())
        {
            self.pulse = 0;
            self.until = 0;
            self.ensemble.release();
            self.reply = None;
        }
        self.theme = theme;
        self.score_age = None;
        // The inspection panel can open while a string is still sounding.
        // Give its waveform and the two echoes a short, click-free exit.
        self.tail = f32::from(theme == Theme::Study);
    }

    pub(super) fn duck(&mut self, cue: Cue) {
        if self.theme == Theme::Study {
            return;
        }
        self.hear(cue);
        let (level, seconds) = match cue {
            Cue::DanceFirst | Cue::DanceSecond => (0.53, 0.1),
            Cue::DanceEnd => (0.43, 0.65),
            Cue::Meet => (0.03, 1.75),
            Cue::Moon => (0.09, 0.67),
            Cue::Singer => (0.18, 0.42),
            Cue::Brace | Cue::Silk | Cue::Rope | Cue::Mend | Cue::Fold | Cue::Shoal => (0.28, 0.23),
            Cue::Thread | Cue::Bend | Cue::Favor | Cue::Spill => (0.38, 0.22),
            Cue::Boat | Cue::FanLow | Cue::FanHigh | Cue::FanDive | Cue::Ticket | Cue::Slack => {
                (0.52, 0.124)
            }
            // On the street the imitation yields to the answering drum
            // 200 ms later. The actual warning keeps the band low longer.
            Cue::Lead if self.theme == Theme::Street => (0.44, 0.09),
            Cue::Lead | Cue::Sweep | Cue::Charge | Cue::Crack => (0.16, 0.44),
            Cue::Trust | Cue::CarpTrust => (0.26, 0.48),
            Cue::Answer | Cue::Interrupt => (0.26, 0.37),
            Cue::Check | Cue::CarpTurn => (0.37, 0.19),
            Cue::Feint | Cue::CarpDive | Cue::CarpLantern | Cue::CarpLost => (0.56, 0.13),
            Cue::Split | Cue::WingHome => (0.65, 0.068),
            Cue::Recall | Cue::Shell | Cue::Graze | Cue::Close | Cue::Jade | Cue::ShellChime => {
                (0.46, 0.17)
            }
            _ => return,
        };
        self.target = self.target.min(level);
        self.hold = self.hold.max((self.hz as f32 * seconds) as u32);
    }

    pub(super) fn sample(&mut self, table: &[f32; TABLE_SIZE + 1]) -> [f32; 2] {
        let fade = if self.theme == Theme::Study {
            if self.tail == 0. {
                return [0.; 2];
            }
            self.tail = (self.tail - self.dt / 0.018).max(0.);
            if self.tail == 0. {
                self.clear(false);
                return [0.; 2];
            }
            self.rain += (1. - self.rain) * self.dt * 130.;
            self.tail
        } else {
            1.
        };
        let rain = match self.theme {
            Theme::Garden => 0.03,
            Theme::Aviary | Theme::Home => 0.41,
            Theme::Gather | Theme::Dance | Theme::Chorus => 0.44,
            Theme::Coda => 0.17,
            Theme::Bow => 0.36,
            Theme::Canal | Theme::CanalSong => 0.67,
            Theme::Opera | Theme::OperaScore => 0.17,
            _ => 1.,
        };
        self.rain += (rain - self.rain) * self.dt * 2.3;
        if self.hold == 0 {
            self.target = 1.;
        }
        self.hold = self.hold.saturating_sub(1);
        let ease = if self.target < self.level { 120. } else { 3.6 };
        self.level += (self.target - self.level) * self.dt * ease;
        if self.until == 0 {
            self.play_pulse();
            self.play_reply();
            self.until = (self.hz * 30 / self.theme.bpm()).max(1);
            self.pulse = self.pulse.wrapping_add(1);
        }
        self.until -= 1;
        // The stagehand taps the singer's A–D a fourth apart. Stay on the
        // music bus so a warning still takes precedence over her answer.
        if let Some(age) = self.score_age {
            let [first, last] = super::SCORE_TAPS.map(|at| (at * self.hz as f32) as u32);
            if age == first {
                self.ensemble.play(Clay, A * 2., 0.033, 0.39);
            }
            if age == last {
                self.ensemble.play(Clay, D * 4., 0.031, 0.39);
            }
            self.score_age = (age < last).then_some(age + 1);
        }
        // A distant band of voices recedes to let the two feet speak.
        let bustle = match self.theme {
            Theme::Street | Theme::Parade => 0.057,
            Theme::Gather | Theme::Dance => 0.027,
            Theme::Chorus => 0.036,
            Theme::Square => 0.033,
            Theme::Charge | Theme::Sweep | Theme::Inside => 0.018,
            _ => 0.,
        };
        self.crowd += (bustle - self.crowd) * self.dt * 4.;
        self.ebb = (self.ebb + self.dt * 0.57).fract();
        let voices = self.crowd * (0.72 + 0.28 * sine(table, self.ebb));
        let pair = self.ensemble.sample(table);
        std::array::from_fn(|ear| {
            let background = self.market[ear].sample(white(&mut self.rng));
            self.level * fade * (pair[ear] + voices * background)
        })
    }

    fn hear(&mut self, cue: Cue) {
        // The street band leaves the children space to answer, and the
        // final bow belongs entirely to the resonance of the two bells.
        if matches!(self.theme, Theme::Dance | Theme::Chorus)
            && matches!(cue, Cue::OxEcho | Cue::SquareEcho)
        {
            // Let the second sole set the downbeat, however long it took.
            self.pulse = 0;
            self.until = 0;
            self.ensemble.release();
            return;
        }
        if self.theme.in_hall() {
            // Only the final catch brings the sisters together. Movement
            // stays free of the antiphonal line in this room.
            match cue {
                Cue::Moon => {
                    self.reply = Some((Reply::Sisters, 0));
                    self.score_age = (self.theme == Theme::OperaScore).then_some(0);
                }
                Cue::Reset | Cue::Crack => {
                    self.reply = None;
                    self.score_age = None;
                }
                _ => {}
            }
            return;
        }
        if !(self.theme.in_dance() || self.theme == Theme::Garden || self.theme.on_water()) {
            return;
        }
        let line = self.reply.map(|(line, _)| line);
        let next = match cue {
            Cue::Meet | Cue::Crack | Cue::Reset | Cue::Stumble => None,
            Cue::Trust | Cue::CarpTrust => Some(Reply::Trust),
            _ if line == Some(Reply::Trust) => return,
            Cue::CarpLost => None,
            Cue::CarpTurn => Some(Reply::Follow),
            Cue::Check | Cue::Interrupt => Some(Reply::Pivot),
            // A landing and relaunch can arrive together with a turn.
            // Keep the earned counterphrase even if both inputs land.
            _ if matches!(line, Some(Reply::Pivot | Reply::Follow)) => return,
            Cue::Split => Some(Reply::Lift),
            Cue::WingHome => Some(Reply::Gather),
            Cue::Recall | Cue::LightLand | Cue::Land if line == Some(Reply::Lift) => None,
            _ => return,
        };
        self.reply = next.map(|voice| (voice, 0));
    }

    fn play_reply(&mut self) {
        let Some((voice, beat)) = self.reply else {
            return;
        };
        // Never anticipate an answer in the middle of a warning. Start on
        // the next free eighth, sharing the original clock and voice pool.
        if self.hold > 0 || self.level < 0.46 {
            return;
        }
        let (line, side, gain) = match voice {
            Reply::Lift => ([A / 2., D, F], -0.44, 0.025),
            Reply::Gather => ([E, D, A / 2.], 0.36, 0.023),
            Reply::Pivot => ([F, D, A / 2.], -0.39, 0.027),
            Reply::Follow => ([D, E, F], 0.43, 0.027),
            Reply::Trust => ([F, E, D], -0.46, 0.034),
            Reply::Sisters => {
                aria::duet(&mut self.ensemble, beat, 1.);
                self.reply = (beat < 3).then_some((voice, beat + 1));
                return;
            }
        };
        let pan = side * (1. - beat as f32);
        self.ensemble.play(Reed, line[beat], gain, pan);
        if beat == 2 && voice == Reply::Trust {
            self.ensemble.play(Bow, D / 2., 0.032, side);
        }
        self.reply = (beat + 1 < line.len()).then_some((voice, beat + 1));
    }

    fn play_pulse(&mut self) {
        let step = (self.pulse % 8) as usize;
        let bar = (self.pulse / 8) as usize;
        let root = [D / 2., B / 4., G / 2., A / 2.][bar % 4];
        let side = if bar.is_multiple_of(2) { 1. } else { -1. };
        let band = &mut self.ensemble;
        match self.theme {
            Theme::Study | Theme::Bow => {}
            Theme::Gather | Theme::Dance | Theme::Chorus => {
                finale::square(band, self.theme, bar, step, side);
            }
            Theme::Coda => finale::bow(band, self.pulse),
            Theme::Aviary | Theme::Home => {
                if step == 0 {
                    band.play(Bow, root, 0.036, -0.29 * side);
                    if self.theme == Theme::Home {
                        band.play(Bow, root * 1.498, 0.018, 0.27 * side);
                    }
                }
                let mut note = SONG[bar % SONG.len()][step];
                if bar / 8 % 2 == 1 && bar % 4 == 1 {
                    note *= 2.;
                }
                band.pluck(note, 0.073, 0.23 * side);
                if self.theme == Theme::Home && step == 6 {
                    // The missing answer, played on a resonant shell.
                    let answer = [D, B / 2., G / 2., D][bar % 4];
                    band.play(Clay, answer * 2., 0.034, -0.52 * side);
                    band.pluck(answer, 0.049, -0.23 * side);
                } else if bar % 4 == 2 && step == 3 {
                    band.play(Reed, A, 0.024, -0.44);
                }
            }
            Theme::Street | Theme::Parade => {
                // Twelve eighths fit the children's 3.6-second rehearsal.
                // They take two steps in the gap, then the band answers.
                let measure = (self.pulse / 12) as usize;
                let figure = (self.pulse % 12) as usize;
                let base = [D / 2., G / 2., B / 4., A / 2.][measure % 4];
                let voices = if measure.is_multiple_of(2) {
                    [A / 2., 0., 0., 0., D, F, E, 0., A, 0., F, E]
                } else {
                    [D, 0., 0., 0., E, 0., F, 0., D, A / 2., B / 2., 0.]
                };
                band.pluck(voices[figure], 0.061, side * 0.28);
                match figure {
                    0 => band.play(Bow, base, 0.038, 0.29),
                    4 => band.play(Drum, 132., 0.069, -0.09),
                    7 | 10 => band.play(Drum, 180., 0.039, 0.15),
                    9 => band.pluck(base, 0.056, -0.46),
                    _ => {}
                }
                if self.theme == Theme::Parade && matches!(figure, 0 | 6 | 9) {
                    let answer = if figure == 9 { E } else { base * 2. };
                    band.play(Clay, answer, 0.042, -0.35);
                    band.play(Reed, answer * 1.5, 0.025, 0.34);
                }
                if figure == 8 {
                    band.play(Reed, [B, A, F, E][measure % 4], 0.031, -0.39);
                }
            }
            Theme::Square | Theme::Charge | Theme::Sweep | Theme::Inside => {
                // The Ox moves in the same metre throughout the three
                // lessons. Only the subdivision changes under the crossing.
                let bass = [110., 110., B / 4., D / 2., 110., B / 4., G / 2., E / 2.][bar % 8];
                if step == 0 {
                    band.play(Bow, bass, 0.04, 0.2 * side);
                }
                match self.theme {
                    Theme::Charge => {
                        if step.is_multiple_of(2) {
                            band.play(Drum, if step == 0 { 117. } else { 142. }, 0.057, 0.);
                        }
                        band.pluck([A / 2., B / 2., D, B / 2.][step % 4], 0.036, side * 0.22);
                    }
                    Theme::Inside => {
                        // Fold the long ribbon back into two close plucks.
                        // Keep the dance clock and leave the next downbeat
                        // open for the player's answer.
                        let tucked = [D, F, 0., 0., A / 2., E, 0., 0.];
                        band.pluck(tucked[step], 0.054, 0.15 * side);
                        if matches!(step, 1 | 5) {
                            band.play(Clay, tucked[step] / 2., 0.031, -0.21 * side);
                        }
                    }
                    Theme::Sweep => {
                        if matches!(step, 0 | 3 | 6) {
                            band.play(Drum, 152., 0.042, 0.17 * side);
                        }
                        let ribbon = [F, A, 0., B, 0., F, E, 0.];
                        band.pluck(ribbon[step], 0.042, (step as f32 - 4.) * 0.13 * side);
                    }
                    _ => {
                        if matches!(step, 0 | 4) {
                            band.pluck(bass * 2., 0.049, -0.24);
                        }
                        if step == 6 && bar.is_multiple_of(2) {
                            band.play(Reed, E, 0.019, 0.44);
                        }
                    }
                }
            }
            Theme::Garden => {
                if step == 0 {
                    band.play(Bow, root * 1.498, 0.016, -0.28);
                }
                // The echoes of the basin leave space for actual footsteps
                // on porcelain. The music never invents a plate closing.
                let tone = [A, F, E, B, D, 0., F, D][bar % 8];
                if step == 1 && tone > 0. {
                    band.play(Clay, tone * 2., 0.031, 0.41 * side);
                }
                if step == 5 && bar.is_multiple_of(4) {
                    band.play(Reed, F, 0.019, -0.56);
                }
            }
            Theme::Canal | Theme::CanalSong => {
                if step == 0 {
                    band.play(Bow, root, 0.045, -0.23 * side);
                    band.play(Bow, root * 2.003, 0.022, 0.29 * side);
                }
                let reflection = [F, 0., E, A / 2., B / 2., 0., D, 0.];
                let pitch = if bar.is_multiple_of(2) {
                    reflection[step]
                } else {
                    SONG[bar % SONG.len()][step]
                };
                if pitch != 0. {
                    band.pluck(pitch, 0.055, 0.41 * side);
                    band.play(Clay, pitch * 2., 0.021, -0.42 * side);
                }
                if self.theme == Theme::CanalSong {
                    aria::ferry(band, bar, step, side);
                }
            }
            Theme::Opera | Theme::OperaScore => aria::hall(band, self.pulse, self.reply.is_none()),
        }
    }
}

// A, D, F-sharp, E. The tailor asks in a fourth and leaves a space on
// the fourth beat of each bar. Distant districts borrow parts of the line.
const D: f32 = 293.66;
const E: f32 = 329.63;
const F: f32 = 369.99;
const G: f32 = 392.;
const A: f32 = 440.;
const B: f32 = 493.88;
const SONG: [[f32; 8]; 8] = [
    [A / 2., 0., D, F, E, 0., 0., 0.],
    [0., 0., B / 2., 0., D, A / 2., 0., 0.],
    [G / 2., 0., B / 2., D, 0., E, 0., 0.],
    [A / 2., 0., E, 0., 0., 0., 0., B / 2.],
    [D, 0., A / 2., F, E, 0., 0., 0.],
    [F, 0., E, 0., B / 2., 0., 0., F / 2.],
    [0., B / 2., 0., D, E, F, 0., 0.],
    [E, 0., A / 2., 0., 0., 0., 0., 0.],
];
