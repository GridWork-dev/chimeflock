//! A pluck starts with an asymmetrically displaced string. Each trip around
//! its delay line rounds the corners and leaves more of the fundamental.
//! The remaining instruments have smoothly moving partials. Nothing here
//! allocates after the output stream has been built.

use super::{Table, sine, white};

fn balance(pan: f32) -> [f32; 2] {
    let p = pan.clamp(-1., 1.);
    [((1. - p) * 0.5).sqrt(), ((1. + p) * 0.5).sqrt()]
}

struct StringVoice {
    wire: Box<[f32]>,
    period: usize,
    offset: f32,
    at: usize,
    last: f32,
    smooth: f32,
    gain: f32,
    age: f32,
    damping: f32,
    pan: [f32; 2],
}

impl StringVoice {
    fn new(hz: u32) -> Self {
        Self {
            // The lowest string used is B2. Reserve a little extra room.
            wire: vec![0.; (hz / 90 + 4) as usize].into_boxed_slice(),
            period: 0,
            at: 0,
            last: 0.,
            smooth: 0.,
            offset: 0.,
            gain: 0.,
            age: 0.,
            damping: 0.,
            pan: [0.; 2],
        }
    }

    fn pluck(&mut self, rng: &mut u32, dt: f32, hz: f32, gain: f32, pan: f32) {
        // The averaging filter already contributes half a sample of delay.
        let period = (1. / (dt * hz) - 0.5).clamp(3., self.wire.len() as f32);
        self.period = period as usize;
        self.offset = period.fract();
        self.at = 0;
        self.age = 0.;
        self.gain = gain;
        self.pan = balance(pan);
        let near = 0.2 + white(rng) * 0.087;
        let mut average = 0.;
        for (i, p) in self.wire[..self.period].iter_mut().enumerate() {
            let x = i as f32 / period;
            *p = (x / near).min((1. - x) / (1. - near)) * 2. - 1. + white(rng) * 0.26;
            average += *p;
        }
        // Remove the DC component of the excitation before recirculating it.
        for p in &mut self.wire[..self.period] {
            *p -= average / self.period as f32;
        }
        self.last = self.wire[self.period - 1];
        self.smooth = self.last;
        self.damping = (-dt / (0.47 - hz * 0.00016).max(0.17)).exp();
    }

    fn sample(&mut self, dt: f32) -> f32 {
        let current = self.wire[self.at];
        let split = current + (self.last - current) * self.offset;
        self.wire[self.at] = (self.smooth + split) * 0.5;
        self.last = current;
        self.smooth = split;
        self.at += 1;
        if self.at == self.period {
            self.at = 0;
        }
        self.age = (self.age + dt * 540.).min(1.);
        self.gain *= self.damping;
        current * self.gain * self.age
    }
}

/// The synthesized ensemble's instrument families.
#[derive(Clone, Copy, Default)]
pub enum Timbre {
    #[default]
    Bow,
    Clay,
    Drum,
    Reed,
    Vowel,
}

#[derive(Clone, Copy, Default)]
struct Note {
    voice: Timbre,
    phase: f32,
    overtone: f32,
    step: f32,
    pan: [f32; 2],
    gain: f32,
    decay: f32,
    attack: f32,
    edge: f32,
    edge_loss: f32,
    vibrato: f32,
    age: f32,
}

impl Note {
    fn sample(&mut self, dt: f32, table: &Table) -> f32 {
        self.age = (self.age + self.attack).min(1.);
        self.gain *= self.decay;
        self.edge *= self.edge_loss;
        self.vibrato = (self.vibrato + dt * 4.4).fract();
        let v = sine(table, self.vibrato);
        let (pitch, ratio, depth, overtone) = match self.voice {
            Timbre::Vowel => {
                // Enter from just below the note. Vibrato and the upper
                // partials open together once the pitch has settled.
                let open = 1. - self.edge;
                let pitch = 1. - self.edge * 0.025 + open * v * 0.005;
                self.phase = (self.phase + self.step * pitch).fract();
                let partial = |n: f32| sine(table, (self.phase * n).fract());
                let mouth = partial(1.)
                    + (0.19 + 0.23 * open) * partial(2.)
                    + open * (0.18 * partial(3.) + 0.057 * partial(5.));
                return self.age * self.gain * mouth;
            }
            Timbre::Bow => (
                1. + v * 0.0026 - 0.009 * self.edge,
                2.006,
                0.044 + 0.01 * v,
                0.092,
            ),
            Timbre::Reed => (1. + v * 0.004 - self.edge * 0.019, 1.002, 0.037, 0.16),
            Timbre::Clay => (
                1. - self.edge * 0.012,
                2.61,
                0.057 * self.edge,
                0.29 * self.edge,
            ),
            Timbre::Drum => (
                1. + 0.47 * self.edge,
                1.61,
                0.12 * self.edge,
                0.51 * self.edge,
            ),
        };
        self.phase = (self.phase + self.step * pitch).fract();
        self.overtone = (self.overtone + self.step * pitch * ratio).fract();
        let partial = sine(table, self.overtone);
        let osc = sine(table, (self.phase + depth * partial + 1.).fract());
        self.age * self.gain * (osc + partial * overtone)
    }
}

/// Two unequal, low-passed delay paths. Only the ensemble feeds them, so
/// they never repeat the host's event voices.
struct Space {
    line: Box<[[f32; 2]]>,
    head: usize,
    short: usize,
    written: usize,
    low: [f32; 2],
    rate: f32,
}
impl Space {
    fn new(hz: u32) -> Self {
        Self {
            line: vec![[0.; 2]; (hz * 277 / 1000 + 1) as usize].into_boxed_slice(),
            head: 0,
            short: (hz * 173 / 1000).max(1) as usize,
            written: 0,
            low: [0.; 2],
            rate: 1. - (-std::f32::consts::TAU * 2450. / hz as f32).exp(),
        }
    }
    fn sample(&mut self, mut pair: [f32; 2]) -> [f32; 2] {
        let len = self.line.len();
        let l = if self.written < self.short {
            0.
        } else {
            self.line[(len + self.head - self.short) % len][1]
        };
        let r = if self.written < len {
            0.
        } else {
            self.line[self.head][0]
        };
        for (i, echo) in [l, r].into_iter().enumerate() {
            self.low[i] += (pair[i] + 0.34 * echo - self.low[i]) * self.rate;
            pair[i] += echo * 0.26;
        }
        self.line[self.head] = self.low;
        self.head = (self.head + 1) % len;
        self.written = len.min(self.written + 1);
        pair
    }
}

const STRING_SEED: u32 = 0xe25c_483b;

/// Six plucked strings and ten struck or sustained notes in a shared
/// two-path room. Each new note takes the quietest slot.
pub struct Ensemble {
    dt: f32,
    strings: [StringVoice; 6],
    notes: [Note; 10],
    rng: u32,
    space: Space,
}

impl Ensemble {
    pub fn new(hz: u32) -> Self {
        Self {
            dt: 1. / hz as f32,
            rng: STRING_SEED,
            strings: std::array::from_fn(|_| StringVoice::new(hz)),
            notes: [Note::default(); 10],
            space: Space::new(hz),
        }
    }

    pub fn clear(&mut self) {
        self.notes.fill(Note::default());
        for s in &mut self.strings {
            s.gain = 0.;
        }
        self.space.written = 0;
        self.space.low = [0.; 2];
    }

    pub fn rewind(&mut self) {
        self.rng = STRING_SEED;
    }

    pub fn release(&mut self) {
        let fade = (-self.dt / 0.17).exp();
        for n in &mut self.notes {
            n.decay = n.decay.min(fade);
        }
        for s in &mut self.strings {
            s.damping = s.damping.min(fade);
        }
    }

    pub fn pluck(&mut self, pitch: f32, gain: f32, pan: f32) {
        if pitch != 0.
            && let Some(string) = self
                .strings
                .iter_mut()
                .min_by(|a, b| a.gain.total_cmp(&b.gain))
        {
            string.pluck(&mut self.rng, self.dt, pitch, gain, pan);
        }
    }

    pub fn play(&mut self, voice: Timbre, pitch: f32, gain: f32, pan: f32) {
        let Some(note) = self
            .notes
            .iter_mut()
            .min_by(|a, b| a.gain.total_cmp(&b.gain))
        else {
            return;
        };
        let (attack, decay, edge) = match voice {
            Timbre::Bow => (0.34, 1.07, 0.21),
            Timbre::Clay => (0.007, 0.38, 0.09),
            Timbre::Reed => (0.096, 0.48, 0.061),
            Timbre::Drum => (0.004, 0.082, 0.021),
            Timbre::Vowel => (0.121, 0.69, 0.093),
        };
        *note = Note {
            voice,
            step: (pitch + white(&mut self.rng) * 0.42) * self.dt,
            gain,
            pan: balance(pan),
            attack: self.dt / attack,
            decay: (-self.dt / decay).exp(),
            edge: 1.,
            edge_loss: (-self.dt / edge).exp(),
            vibrato: (white(&mut self.rng) + 1.) * 0.5,
            ..Note::default()
        };
    }

    pub fn sample(&mut self, table: &Table) -> [f32; 2] {
        let mut pair = [0.; 2];
        for string in &mut self.strings {
            if string.gain > 0.000_04 {
                let mono = string.sample(self.dt);
                pair[0] += mono * string.pan[0];
                pair[1] += mono * string.pan[1];
            }
        }
        for note in &mut self.notes {
            if note.gain > 0.000_04 {
                let mono = note.sample(self.dt, table);
                pair[0] += mono * note.pan[0];
                pair[1] += mono * note.pan[1];
            }
        }
        self.space.sample(pair)
    }
}

#[cfg(test)]
mod tests {
    use super::super::table;
    use super::*;

    fn phrase(band: &mut Ensemble) -> Vec<[f32; 2]> {
        let table = table();
        band.pluck(246.94, 0.4, -0.5);
        for (i, voice) in [
            Timbre::Bow,
            Timbre::Clay,
            Timbre::Drum,
            Timbre::Reed,
            Timbre::Vowel,
        ]
        .into_iter()
        .enumerate()
        {
            band.play(voice, 220. * (i + 1) as f32, 0.2, 0.3);
        }
        (0..24_000).map(|_| band.sample(&table)).collect()
    }

    #[test]
    fn a_rewound_ensemble_repeats_its_phrase_and_a_release_fades_it() {
        let mut band = Ensemble::new(24_000);
        let first = phrase(&mut band);
        assert!(
            first
                .iter()
                .flatten()
                .all(|v| v.is_finite() && v.abs() < 1.)
        );
        assert!(first.iter().flatten().any(|v| v.abs() > 0.01));
        band.clear();
        band.rewind();
        assert_eq!(phrase(&mut band), first);
        band.release();
        let table = table();
        for _ in 0..48_000 {
            band.sample(&table);
        }
        let tail = (0..2_400).map(|_| band.sample(&table)[0].abs());
        assert!(tail.fold(0., f32::max) < 0.001);
    }
}
