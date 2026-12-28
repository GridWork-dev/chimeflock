//! Struck voices: a sine mode with a settling bend or band-passed noise,
//! each under an attack and an exponential decay. A fixed bank of slots
//! admits new voices by priority and tapers any voice it displaces.
use std::f32::consts::TAU;

pub const TABLE_SIZE: usize = 512;
/// One sine period with a guard sample for interpolation.
pub type Table = [f32; TABLE_SIZE + 1];

pub fn table() -> Table {
    std::array::from_fn(|i| (i as f32 * TAU / TABLE_SIZE as f32).sin())
}

/// Interpolated sine of a phase in `[0, 1)`.
pub fn sine(table: &Table, phase: f32) -> f32 {
    let index = phase * TABLE_SIZE as f32;
    let lower = index as usize;
    table[lower] + (table[lower + 1] - table[lower]) * (index - lower as f32)
}

/// Xorshift white noise in `[-1, 1)`. The seed is the caller's state.
pub fn white(rng: &mut u32) -> f32 {
    *rng ^= *rng << 13;
    *rng ^= *rng >> 17;
    *rng ^= *rng << 5;
    (*rng >> 8) as f32 * (2.0 / 16_777_216.0) - 1.0
}

/// The difference of two one-pole low-passes. A host may retune the upper
/// rate while the band runs.
#[derive(Clone, Copy)]
pub struct Band {
    lower_rate: f32,
    upper_rate: f32,
    lower: f32,
    upper: f32,
}

impl Band {
    pub fn new(dt: f32, lower_hz: f32, upper_hz: f32) -> Self {
        Self {
            lower_rate: 1.0 - (-TAU * lower_hz * dt).exp(),
            upper_rate: 1.0 - (-TAU * upper_hz * dt).exp(),
            lower: 0.0,
            upper: 0.0,
        }
    }

    /// The share of the gap to the input the upper low-pass closes each
    /// sample, from 0 to 1.
    pub fn set_upper_rate(&mut self, rate: f32) {
        self.upper_rate = rate;
    }

    pub fn sample(&mut self, input: f32) -> f32 {
        self.lower += self.lower_rate * (input - self.lower);
        self.upper += self.upper_rate * (input - self.upper);
        self.upper - self.lower
    }
}

#[derive(Clone, Copy)]
pub enum Source {
    Mode {
        phase: f32,
        step: f32,
        bend: f32,
        settle: f32,
    },
    Friction {
        band: Band,
        phase: f32,
        flutter: f32,
    },
}

impl Source {
    /// A sine mode at `pitch` Hz whose `bend` Hz settles over about 29 ms.
    pub fn mode(dt: f32, pitch: f32, bend: f32) -> Self {
        Self::Mode {
            phase: 0.0,
            step: pitch * dt,
            bend: bend * dt,
            settle: (-dt / 0.029).exp(),
        }
    }

    /// Band-passed noise. A nonzero `flutter` in Hz pulses its level.
    pub fn friction(dt: f32, band: [f32; 2], phase: f32, flutter: f32) -> Self {
        Self::Friction {
            band: Band::new(dt, band[0], band[1]),
            phase,
            flutter: flutter * dt,
        }
    }
}

/// The host's cue tag can raise or lower a voice's claim on a full bank.
pub trait Weight: Copy {
    fn weight(self) -> f32;
}

/// A scheduled hit and its layers. Each layer scales the gain and adds
/// delay and pan to its parent.
#[derive(Clone, Copy)]
pub struct Strike<C> {
    pub cue: C,
    pub delay: f32,
    pub gain: f32,
    pub pan: f32,
}

impl<C: Copy> Strike<C> {
    pub fn layer(self, gain: f32, delay: f32, pan: f32) -> Self {
        Self {
            cue: self.cue,
            delay: self.delay + delay,
            gain: self.gain * gain,
            pan: self.pan + pan,
        }
    }
}

/// One slot of the bank. Build it with [`Voice::new`] and play it through
/// [`admit`] and [`mix`]. Hosts read its cue and can [`release`](Self::release) it.
#[derive(Clone, Copy)]
pub struct Voice<C> {
    cue: Option<C>,
    source: Source,
    pan: [f32; 2],
    delay: u32,
    level: f32,
    last: f32,
    opening: f32,
    /// Opening gained per sample.
    attack: f32,
    /// Level kept per sample.
    decay: f32,
}

impl<C: Copy> Voice<C> {
    pub const SILENT: Self = Self {
        cue: None,
        source: Source::Mode {
            phase: 0.0,
            step: 0.0,
            bend: 0.0,
            settle: 0.0,
        },
        pan: [0.0; 2],
        delay: 0,
        level: 0.0,
        last: 0.0,
        opening: 0.0,
        attack: 0.0,
        decay: 0.0,
    };

    /// A voice for `strike` with attack and decay times in seconds.
    pub fn new(strike: Strike<C>, attack: f32, decay: f32, source: Source, dt: f32) -> Self {
        let pan = strike.pan.clamp(-1.0, 1.0);
        Self {
            cue: Some(strike.cue),
            source,
            pan: [((1.0 - pan) * 0.5).sqrt(), ((1.0 + pan) * 0.5).sqrt()],
            delay: (strike.delay / dt) as u32,
            level: strike.gain,
            last: 0.,
            opening: 0.0,
            attack: dt / attack,
            decay: (-dt / decay).exp(),
        }
    }

    /// The cue that started the voice, so a host can release related
    /// voices together. Unused slots have no cue.
    pub fn cue(&self) -> Option<C> {
        self.cue
    }

    /// Test hooks: inspect the envelope and source, or silence the output
    /// while the voice keeps running.
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn level(&self) -> f32 {
        self.level
    }
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn delay(&self) -> u32 {
        self.delay
    }
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn source(&self) -> Source {
        self.source
    }
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn set_pan(&mut self, pan: [f32; 2]) {
        self.pan = pan;
    }

    /// Damp a sounding voice at `rate` per sample. A voice still waiting
    /// for its delay never starts.
    pub fn release(&mut self, rate: f32) {
        if self.delay != 0 {
            self.level = 0.0;
        } else {
            self.decay = self.decay.min(1.0 - rate.min(1.0));
            self.attack = 0.0;
        }
    }

    pub fn sample(&mut self, table: &Table, rng: &mut u32) -> f32 {
        if self.delay != 0 {
            self.delay -= 1;
            return 0.0;
        }

        let value = match &mut self.source {
            Source::Mode {
                phase,
                step,
                bend,
                settle,
            } => {
                *phase = (*phase + (*step + *bend).min(0.45)).fract();
                *bend *= *settle;
                sine(table, *phase)
            }
            Source::Friction {
                band,
                phase,
                flutter,
            } => {
                *phase = (*phase + *flutter).fract();
                let pulse = if *flutter > 0.0 {
                    0.63 + 0.37 * sine(table, *phase)
                } else {
                    1.0
                };
                band.sample(white(rng)) * pulse * pulse
            }
        };

        self.opening = (self.opening + self.attack).min(1.0);
        self.level *= self.decay;
        if self.level < 0.000_09 {
            self.level = 0.0;
        }
        self.last = value * self.opening * self.level;
        self.last
    }
}

impl<C: Weight> Voice<C> {
    /// Rate the whole envelope, including the attack that has yet to
    /// sound, so a quiet long mode can outlive a loud short one and then
    /// yield as it decays. The cue weight only matters at capacity.
    pub fn priority(&self) -> f32 {
        self.level * self.cue.map_or(1., C::weight)
    }
}

/// Take the first silent slot. With none free, replace the lowest priority
/// voice if the new one outranks it and add its last sample to `retiring`.
pub fn admit<C: Weight>(voices: &mut [Voice<C>], retiring: &mut [f32; 2], voice: Voice<C>) {
    if let Some(free) = voices.iter_mut().find(|v| v.level == 0.) {
        *free = voice;
    } else if let Some(quiet) = voices
        .iter_mut()
        .min_by(|a, b| a.priority().total_cmp(&b.priority()))
        && voice.priority() > quiet.priority()
    {
        for (tail, pan) in retiring.iter_mut().zip(quiet.pan) {
            *tail += quiet.last * pan;
        }
        *quiet = voice;
    }
}

/// Sum the sounding voices with any displaced tails. Even in overload,
/// taper each tail from its last sample within a millisecond.
pub fn mix<C: Copy>(
    voices: &mut [Voice<C>],
    retiring: &mut [f32; 2],
    table: &Table,
    rng: &mut u32,
    dt: f32,
) -> [f32; 2] {
    let mut dry = *retiring;
    if dry != [0.; 2] {
        let fall = 1. - (dt / 0.0008).min(1.);
        *retiring = dry.map(|v| if v.abs() < 0.00001 { 0. } else { v * fall });
    }
    for voice in voices {
        if voice.level != 0.0 {
            let sound = voice.sample(table, rng);
            dry[0] += sound * voice.pan[0];
            dry[1] += sound * voice.pan[1];
        }
    }
    dry
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Copy, PartialEq, Debug)]
    enum Tag {
        Soft,
        Loud,
    }
    impl Weight for Tag {
        fn weight(self) -> f32 {
            match self {
                Self::Soft => 0.25,
                Self::Loud => 8.,
            }
        }
    }

    const DT: f32 = 1. / 48_000.;

    fn hit(cue: Tag, gain: f32) -> Voice<Tag> {
        let strike = Strike {
            cue,
            delay: 0.,
            gain,
            pan: 0.,
        };
        Voice::new(strike, 0.002, 0.05, Source::mode(DT, 440., 0.), DT)
    }

    #[test]
    fn a_full_bank_admits_by_weighted_level_and_tapers_the_displaced_tail() {
        let mut voices = [Voice::SILENT; 2];
        let mut retiring = [0.; 2];
        admit(&mut voices, &mut retiring, hit(Tag::Soft, 1.));
        admit(&mut voices, &mut retiring, hit(Tag::Loud, 0.2));
        let table = table();
        let mut rng = 1;
        for _ in 0..40 {
            mix(&mut voices, &mut retiring, &table, &mut rng, DT);
        }
        // 0.25 against 1.6: a soft voice cannot displace the loud one.
        admit(&mut voices, &mut retiring, hit(Tag::Soft, 0.9));
        assert_eq!(voices.map(|v| v.cue), [Some(Tag::Soft), Some(Tag::Loud)]);
        assert_eq!(retiring, [0.; 2]);
        admit(&mut voices, &mut retiring, hit(Tag::Loud, 0.9));
        assert_eq!(voices.map(|v| v.cue), [Some(Tag::Loud); 2]);
        assert!(retiring[0] != 0. && retiring[0] == retiring[1]);
        let before = retiring[0].abs();
        mix(&mut voices, &mut retiring, &table, &mut rng, DT);
        assert!(retiring[0].abs() < before);
    }

    #[test]
    fn a_delayed_voice_waits_then_decays_to_silence() {
        let mut voice = hit(Tag::Loud, 1.);
        voice.delay = 3;
        let table = table();
        let mut rng = 1;
        for _ in 0..3 {
            assert_eq!(voice.sample(&table, &mut rng), 0.);
        }
        assert!(voice.level > 0.);
        let mut released = voice;
        released.delay = 1;
        released.release(0.5);
        assert_eq!(released.level, 0.);
        for _ in 0..48_000 {
            voice.sample(&table, &mut rng);
        }
        assert_eq!(voice.level, 0.);
    }

    #[test]
    fn friction_noise_stays_bounded_and_repeats_from_the_same_seed() {
        let run = || {
            let strike = Strike {
                cue: Tag::Soft,
                delay: 0.,
                gain: 1.,
                pan: -1.,
            };
            let mut voice = Voice::new(
                strike,
                0.001,
                0.02,
                Source::friction(DT, [300., 3000.], 0.25, 12.),
                DT,
            );
            let (table, mut rng) = (table(), 0x75c0_5341);
            let samples: Vec<f32> = (0..2_000).map(|_| voice.sample(&table, &mut rng)).collect();
            (voice.pan, samples)
        };
        let (pan, a) = run();
        assert_eq!(pan, [1., 0.]);
        assert!(a.iter().all(|v| v.is_finite() && v.abs() < 2.));
        assert!(a.iter().any(|v| v.abs() > 0.01));
        assert_eq!(a, run().1);
    }
}
