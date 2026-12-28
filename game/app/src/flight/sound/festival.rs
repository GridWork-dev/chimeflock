//! The sleeve and the departing birds have no bell partials. In the canal,
//! the carp bends one airy call through a dive and back up on a real turn.
use super::{Cue, Mixer, Strike};

impl Mixer {
    pub(super) fn sleeve_check(&mut self, hit: Strike) {
        // Palm on the step, then the sleeve sweeps back toward the mask.
        // A check never damps a loose bell. Only a rescue does that.
        let silk = hit.layer(1., 0.019, -0.72 * hit.pan);
        if hit.cue == Cue::LowCheck {
            // Four ticks can put the launch snap only 33 ms after the
            // palm. Stop the low knock early and tuck the silk behind it.
            self.friction(hit.layer(0.25, 0., 0.), [340., 2510.], [0.001, 0.016], 0.);
            self.tone(hit.layer(0.24, 0., 0.), 179., 28., 0.0017, 0.010);
            self.tone(hit.layer(0.092, 0.002, 0.), 476., 77., 0.001, 0.009);
            self.friction(silk.layer(0.081, 0., 0.), [260., 3770.], [0.002, 0.015], 0.);
            self.tone(silk.layer(0.025, 0., 0.), 486., -153., 0.002, 0.005);
            return;
        }
        self.friction(hit.layer(0.39, 0., 0.), [490., 4560.], [0.001, 0.016], 0.);
        self.tone(hit.layer(0.183, 0., 0.), 179., 28., 0.0017, 0.051);
        self.tone(hit.layer(0.092, 0.002, 0.), 476., 77., 0.001, 0.023);
        self.friction(silk.layer(0.42, 0., 0.), [260., 3770.], [0.017, 0.035], 0.);
        self.tone(silk.layer(0.062, 0., 0.), 486., -153., 0.017, 0.028);
    }

    pub(super) fn feint(&mut self, hit: Strike) {
        // Keep the collar light. A scout can leave on the launch tick,
        // so let the one rising chirp outlast the porcelain snap.
        let collar = hit.layer(1., 0., -hit.pan);
        self.friction(
            collar.layer(0.245, 0., 0.),
            [510., 4720.],
            [0.003, 0.018],
            0.,
        );
        self.tone(collar.layer(0.064, 0., 0.), 556., -156., 0.004, 0.018);
        self.friction(
            hit.layer(0.25, 0.012, 0.),
            [310., 2740.],
            [0.022, 0.047],
            18.,
        );
        self.tone(hit.layer(0.095, 0.018, 0.), 1091., -431., 0.024, 0.052);
        self.tone(hit.layer(0.026, 0.021, 0.), 2187., -818., 0.024, 0.039);
    }

    pub(super) fn carp_glide(&mut self, hit: Strike, turn: bool) {
        // Glide between E5 and D6. The airy edge fades first, so the
        // whistle settles into the canal's tuning in either direction.
        let (pitch, bend) = if turn {
            (1174.66, -515.4)
        } else {
            (659.26, 515.4)
        };
        self.tone(hit.layer(0.104, 0., 0.), pitch, bend, 0.014, 0.091);
        self.tone(
            hit.layer(0.026, 0., 0.),
            pitch * 2.004,
            bend * 2.,
            0.008,
            0.042,
        );
        self.friction(hit.layer(0.168, 0., 0.), [1210., 5680.], [0.008, 0.044], 0.);
        let fin = hit.layer(0.17, 0.031, -0.29 * hit.pan);
        self.friction(
            fin,
            [470., 2620.],
            [0.023, 0.078],
            if turn { 16. } else { 9. },
        );
    }

    pub(super) fn lantern(&mut self, hit: Strike) {
        // A fin brushes paper and flexes a thin bamboo hoop.
        self.friction(hit.layer(0.21, 0., 0.), [790., 5240.], [0.003, 0.021], 0.);
        self.tone(hit.layer(0.124, 0., 0.), 880., -14., 0.006, 0.076);
        self.tone(hit.layer(0.041, 0.002, 0.), 1785., 23., 0.003, 0.037);
        self.tone(hit.layer(0.033, 0.009, 0.), 2328., 5., 0.002, 0.025);
    }

    pub(super) fn carp_lost(&mut self, hit: Strike) {
        // Thin out the splash and let the downward bend through the rush.
        self.tone(hit.layer(0.079, 0., 0.), 440., 300., 0.022, 0.086);
        self.friction(hit.layer(0.142, 0., 0.), [260., 2380.], [0.009, 0.056], 0.);
        self.friction(
            hit.layer(0.12, 0.023, 0.),
            [146., 1290.],
            [0.019, 0.057],
            13.,
        );
    }

    pub(super) fn carp_trust(&mut self, hit: Strike) {
        // The carp takes the Aviary's opening fourth. It comes to rest
        // beside the Saint as the last D blooms with a softer lower octave.
        self.friction(hit.layer(0.17, 0., 0.), [870., 5570.], [0.004, 0.049], 0.);
        for (at, pitch, bend, gain, decay, pan) in [
            (0., 880., -59., 0.108, 0.078, 0.),
            (0.105, 1174.66, -92., 0.092, 0.075, -0.25),
            (0.195, 1479.98, -48., 0.067, 0.084, -0.55),
            (0.356, 1174.66, 13., 0.094, 0.168, -0.82),
        ] {
            let call = hit.layer(gain, at, pan * hit.pan);
            self.tone(call, pitch, bend, 0.013, decay);
            self.tone(
                call.layer(0.23, 0., 0.),
                2.004 * pitch,
                2. * bend,
                0.006,
                decay * 0.44,
            );
        }
        self.tone(hit.layer(0.06, 0.366, -hit.pan), 587.33, -9., 0.045, 0.144);
    }
}
