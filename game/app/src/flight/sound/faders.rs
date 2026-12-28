//! A level change glides to its new gain, so it can land on the peak of a
//! bell without a step. At rest on Full a fader returns exactly one, which
//! keeps the default mix identical sample for sample.
use super::super::levels::Levels;
use std::sync::atomic::{AtomicU32, Ordering};

/// The levels the app thread publishes for the next audio callback. One word
/// holds all three, so a callback never mixes an old choice with a new one.
pub(super) struct Published(AtomicU32);

impl Default for Published {
    fn default() -> Self {
        Self(AtomicU32::new(word(Levels::default())))
    }
}

impl Published {
    pub(super) fn set(&self, levels: Levels) {
        self.0.store(word(levels), Ordering::Relaxed);
    }
    pub(super) fn get(&self) -> Levels {
        let [effects, ambience, music, _] = self.0.load(Ordering::Relaxed).to_le_bytes();
        Levels::from_codes([effects, ambience, music]).unwrap_or_default()
    }
}

fn word(levels: Levels) -> u32 {
    let [effects, ambience, music] = levels.codes();
    u32::from_le_bytes([effects, ambience, music, 0])
}

/// One gain for each part of the mix, in the order of `Levels`.
pub(super) struct Faders {
    now: [f32; 3],
    target: [f32; 3],
    rate: f32,
}

impl Faders {
    pub(super) fn new(dt: f32) -> Self {
        Self {
            now: [1.; 3],
            target: [1.; 3],
            // The full range takes 30 ms.
            rate: dt / 0.03,
        }
    }

    pub(super) fn aim(&mut self, levels: Levels) {
        self.target = levels.gains();
    }

    /// Skip the glide while nothing is sounding. When a muted or paused room
    /// opens again, a glide would let the old level through for a moment.
    pub(super) fn jump(&mut self) {
        self.now = self.target;
    }

    pub(super) fn sample(&mut self) -> [f32; 3] {
        for (now, target) in self.now.iter_mut().zip(self.target) {
            let left = target - *now;
            *now = if left.abs() <= self.rate {
                target
            } else {
                *now + self.rate.copysign(left)
            };
        }
        self.now
    }
}
