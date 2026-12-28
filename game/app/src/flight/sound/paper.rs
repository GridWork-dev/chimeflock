//! The desk belongs to the same paper, wood and porcelain as the Aviary.
//! No bronze or landing drum plays while the player is making a choice.

use super::{Cue, Mixer, Strike, white};

impl Mixer {
    pub(super) fn paper(&mut self, hit: Strike) {
        // A quick scroll should make one continuous leaf of paper. Retire
        // unsounded folds before one starts on the next line.
        for voice in &mut self.voices {
            if voice.cue() == Some(Cue::Focus) {
                voice.release(self.seconds_per_sample / 0.003);
            }
        }
        let hit = hit.layer(0.73, 0., 0.);
        let grain = white(&mut self.rng);
        let edge = 1. + 0.045 * grain;
        self.friction(
            hit.layer(0.21, 0., 0.),
            [760., 4400. * edge],
            [0.003, 0.022],
            0.,
        );
        self.friction(
            hit.layer(0.099, 0.009, -0.4 * hit.pan),
            [1320., 6300. * edge],
            [0.008, 0.015],
            0.,
        );
        self.tone(hit.layer(0.074, 0., 0.), 690. * edge, 172., 0.001, 0.021);
        self.tone(
            hit.layer(0.043, 0.004, 0.),
            1380. * edge,
            162.,
            0.002,
            0.013,
        );
    }

    pub(super) fn seal(&mut self, hit: Strike) {
        // Flat wood on paper, then the top's ceramic cap. Let the pitch
        // settle by the time a launch or note from the next scene can sound.
        let hit = hit.layer(0.85, 0., 0.);
        self.tone(hit.layer(0.137, 0., 0.), 291., 77., 0.0015, 0.031);
        self.tone(hit.layer(0.054, 0.0015, 0.), 732., 49., 0.001, 0.019);
        self.friction(hit.layer(0.18, 0., 0.), [242., 2880.], [0.0017, 0.012], 0.);
        self.ceramic(hit.layer(0.058, 0.016, -0.17 * hit.pan), 1174.);
    }
}
