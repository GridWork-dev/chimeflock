//! Three flight gestures, all triggered by the accepted movement. Stay
//! between the landing drum and the rising notes of the returning flock.
use super::{Mixer, Strike, white};

impl Mixer {
    pub(super) fn unfurl(&mut self, hit: Strike, draw: f32) {
        // Release owns the porcelain snap. Even a tap lifts the same mask.
        // The accepted impulse determines how hard the wings push afterwards.
        let opening = Strike { gain: 0.91, ..hit };
        self.ceramic(opening.layer(0.083, 0., 0.), 933.);
        self.friction(
            opening.layer(0.37, 0., 0.),
            [280., 3050.],
            [0.009, 0.049],
            0.,
        );
        self.tone(opening.layer(0.071, 0.005, 0.), 194., 137., 0.012, 0.038);
        let thrust = hit.layer(0.6 + 0.4 * draw, 0.008, 0.);
        self.friction(thrust.layer(0.59, 0., 0.), [75., 995.], [0.03, 0.067], 0.);
        self.tone(
            thrust.layer(0.11 + 0.059 * draw, 0.01, 0.),
            146.,
            122.,
            0.038,
            0.068,
        );
        // Short strokes at the wrists, then the looser outer pinions.
        for (side, delay) in [(-1., 0.019), (1., 0.033)] {
            self.friction(
                opening.layer(0.155, delay, side * 0.26),
                [630., 3680.],
                [0.007, 0.023],
                0.,
            );
            self.friction(
                thrust.layer(0.235, delay + 0.038, side * 0.71),
                [420., 2850. + 1090. * draw],
                [0.015, 0.07 + 0.02 * draw],
                9. + side,
            );
        }
    }

    pub(super) fn carry(&mut self, hit: Strike) {
        // A falling pitch under Recall's short breath. Let the call speak
        // first, then round it out without adding a fourth flock answer.
        self.tone(hit.layer(0.073, 0., 0.), 228., 178., 0.032, 0.041);
        self.friction(
            hit.layer(0.21, 0.008, 0.08),
            [140., 1380.],
            [0.036, 0.044],
            0.,
        );
    }

    pub(super) fn taut(&mut self, hit: Strike) {
        // Silk draws tight once at full wind-up. Two fibres rise together
        // and let go quickly, even if the player keeps holding the cloak.
        self.tone(hit.layer(0.084, 0., 0.), 662., -168., 0.009, 0.042);
        self.tone(hit.layer(0.034, 0.003, -0.14), 1288., -304., 0.011, 0.021);
        self.tone(hit.layer(0.032, 0.022, 0.15), 1325., -41., 0.002, 0.016);
        self.friction(
            hit.layer(0.146, 0., 0.11),
            [1400., 5700.],
            [0.005, 0.021],
            24.,
        );
    }

    pub(super) fn downstroke(&mut self, hit: Strike) {
        // Pressure builds over the first four simulation steps. The outer
        // vanes separate just behind the shoulders as the wings turn down.
        let flex = white(&mut self.rng);
        self.friction(hit.layer(0.72, 0., 0.), [82., 810.], [0.032, 0.053], 0.);
        self.tone(
            hit.layer(0.182, 0., 0.),
            146. + 6. * flex,
            163.,
            0.03,
            0.044,
        );
        for side in [-1., 1.] {
            self.friction(
                hit.layer(0.35, 0.026 + side * 0.007 * flex, 0.58 * side),
                [338., 3260. + 290. * side * flex],
                [0.018, 0.044],
                0.,
            );
            self.friction(
                hit.layer(0.177, 0.049 + side * 0.006, 0.78 * side),
                [1025., 4780. + side * 375.],
                [0.007, 0.028],
                0.,
            );
        }
        // A softer fold as the tips follow. Leave space for another beat
        // immediately at the end of the 300 ms stroke.
        self.friction(
            hit.layer(0.20, 0.092, -0.23 * flex),
            [720., 4100.],
            [0.014, 0.033],
            14.,
        );
    }
}
