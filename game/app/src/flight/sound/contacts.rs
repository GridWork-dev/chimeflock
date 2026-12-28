//! Physical contact is timed from the gameplay event. A loose fitting, a
//! rescuing sleeve and a scrape each have a shape of their own. Only an
//! earned Answer excites the body of the bell.

use super::{Cue, Mixer, Strike};

const GLAZE: f32 = 1174.;

impl Mixer {
    pub(super) fn graze(&mut self, hit: Strike) {
        // Rock the fitting against the rim. Each rebound loses weight
        // and closes the gap. Neither side excites the low bell.
        self.tone(hit.layer(0.178, 0., 0.), 345., 61., 0.001, 0.029);
        self.tone(hit.layer(0.091, 0., 0.), 1647., 24., 0.0007, 0.027);
        for (delay, gain, pitch, side) in [
            (0., 1., 939., 0.),
            (0.068, 0.84, 879., -0.27),
            (0.126, 0.54, 948., -0.07),
        ] {
            let knock = hit.layer(gain, delay, side * hit.pan);
            self.tone(knock.layer(0.161, 0., 0.), pitch, 21., 0.0006, 0.021);
            self.tone(knock.layer(0.099, 0., 0.), pitch * 2.63, 41., 0.0006, 0.015);
            self.friction(knock.layer(0.38, 0., 0.), [890., 5800.], [0.0006, 0.01], 0.);
        }
    }

    pub(super) fn sleeve(&mut self, hit: Strike) {
        // A quick turn saves the bell even during the first knock. Dampen
        // the lip and cancel pending knocks before the wrist comes across.
        for voice in &mut self.voices {
            if voice.cue() == Some(Cue::Graze) {
                voice.release(self.seconds_per_sample / 0.005);
            }
        }
        self.tone(hit.layer(0.188, 0., 0.), 398., 654., 0.0007, 0.016);
        self.friction(hit.layer(0.53, 0., 0.), [1450., 8100.], [0.0006, 0.014], 0.);
        let wrist = hit.layer(1., 0.011, -0.76 * hit.pan);
        self.friction(wrist.layer(0.61, 0., 0.), [420., 4650.], [0.016, 0.036], 0.);
        self.tone(wrist.layer(0.105, 0.009, 0.), 1380., 817., 0.005, 0.018);
        self.friction(
            wrist.layer(0.25, 0.034, -0.54 * hit.pan),
            [1140., 4760.],
            [0.006, 0.018],
            0.,
        );
    }

    pub(super) fn ox_bell(&mut self, hit: Strike) {
        // A single clapper. The lip bends and closes quickly. Keep the
        // strike in front of the slower flex of the hanging body.
        self.friction(hit.layer(0.51, 0., 0.), [510., 7200.], [0.00045, 0.007], 0.);
        self.tone(hit.layer(0.181, 0., 0.), 319., 208., 0.00065, 0.015);
        self.tone(hit.layer(0.061, 0., 0.), 4816., 53., 0.0006, 0.022);
        self.tone(hit.layer(0.079, 0., 0.), 3893., 37., 0.0007, 0.09);
        self.tone(hit.layer(0.093, 0., 0.), 2678., 11., 0.0009, 0.134);
        self.tone(hit.layer(0.087, 0., 0.), 1647., 8., 0.001, 0.182);
        self.tone(hit.layer(0.089, 0., 0.), 937., 4., 0.0015, 0.21);
        self.tone(hit.layer(0.069, 0., 0.), 571., 4., 0.002, 0.272);
        self.tone(hit.layer(0.086, 0., 0.), 332.1, 3., 0.002, 0.201);
        self.tone(hit.layer(0.155, 0., 0.), 220., 3., 0.002, 0.261);
        self.tone(hit.layer(0.237, 0., 0.), 110., 4., 0.004, 0.117);
        // Paired modes at the opposite rim beat at different rates.
        // They swing towards centre as the last group gathers.
        let swing = -0.54 * hit.pan;
        self.tone(hit.layer(0.048, 0.008, swing), 1642.7, 0., 0.025, 0.222);
        self.tone(hit.layer(0.058, 0.007, swing), 941.9, 0., 0.031, 0.282);
        self.tone(hit.layer(0.057, 0.016, swing), 578., 0., 0.038, 0.258);
        self.tone(hit.layer(0.075, 0.049, swing), 111.7, 0., 0.062, 0.265);
        self.tone(hit.layer(0.096, 0.035, swing), 222.3, 0., 0.047, 0.278);
    }

    pub(super) fn check_stride(&mut self, hit: Strike) {
        // Start at the braced hoof. As it skids the second toe drags in
        // under the body, then catches at the same edge. Mirror the
        // movement with the listener, even when facing away from the Ox.
        let gather = hit.layer(1., 0., -0.52 * hit.pan);
        self.friction(hit.layer(0.46, 0., 0.), [175., 2350.], [0.001, 0.016], 0.);
        self.tone(hit.layer(0.118, 0., 0.), 139., 65., 0.002, 0.029);
        self.tone(hit.layer(0.175, 0.027, 0.), 103., -16., 0.028, 0.24);
        self.tone(gather.layer(0.129, 0.013, 0.), 146.83, 14., 0.012, 0.181);
        self.friction(
            hit.layer(0.365, 0.018, 0.),
            [1330., 4730.],
            [0.009, 0.042],
            0.,
        );
        self.friction(
            gather.layer(0.69, 0.038, 0.),
            [430., 2890.],
            [0.026, 0.09],
            23.,
        );
        self.friction(hit.layer(0.8, 0.081, 0.), [74., 1440.], [0.047, 0.155], 11.);
        // The leather yoke draws taut under the turn. The quick upward
        // bend survives a mono fold and leaves the far B clear above it.
        self.tone(hit.layer(0.091, 0.089, 0.), 391., -127., 0.025, 0.043);
        self.tone(hit.layer(0.165, 0.156, 0.), 115., 98., 0.003, 0.072);
        self.friction(
            hit.layer(0.35, 0.157, 0.),
            [176., 2980.],
            [0.0015, 0.029],
            0.,
        );
    }

    pub(super) fn chip(&mut self, hit: Strike) {
        // A hairline crack shares the mask's first partials. No falling
        // pieces yet. The wet sole scuffs away under the brittle attack.
        self.ceramic(hit.layer(0.117, 0., 0.), GLAZE);
        self.tone(hit.layer(0.18, 0., 0.), 117., 113., 0.002, 0.038);
        self.friction(
            hit.layer(0.48, 0., -0.09),
            [130., 1760.],
            [0.001, 0.027],
            0.,
        );
        self.friction(
            hit.layer(0.32, 0.013, 0.16),
            [770., 3800.],
            [0.008, 0.046],
            0.,
        );
        self.friction(
            hit.layer(0.22, 0.032, 0.19),
            [250., 1570.],
            [0.014, 0.049],
            23.,
        );
    }

    pub(super) fn crack(&mut self, hit: Strike) {
        // Time stops with the last hit. Cancel pending hoof falls and let
        // the wave already in the room die away without cutting its phase.
        for voice in &mut self.voices {
            voice.release(self.seconds_per_sample / 0.009);
        }
        self.ceramic(hit.layer(0.139, 0., 0.), GLAZE);
        self.friction(hit.layer(0.53, 0., 0.), [330., 5800.], [0.001, 0.018], 0.);
        self.tone(hit.layer(0.22, 0., 0.), 127., 165., 0.002, 0.107);
        self.tone(hit.layer(0.15, 0.013, 0.), 89., 73., 0.019, 0.182);
        // The gold seam opens. Three plates break away in the same
        // rhythm as the mask on the recovery screen.
        self.friction(
            hit.layer(0.39, 0.087, 0.),
            [1340., 6100.],
            [0.056, 0.062],
            31.,
        );
        for (time, gain, hz, side) in [
            (0.16, 0.137, 2593., -0.38),
            (0.218, 0.1, 1832., 0.56),
            (0.392, 0.098, 1365., -0.71),
        ] {
            self.ceramic(hit.layer(gain, time, side), hz);
        }
        // A silk tie draws taut on either side. Leave the menu quiet.
        self.friction(
            hit.layer(0.29, 0.365, 0.),
            [220., 2400.],
            [0.041, 0.104],
            7.,
        );
        self.tone(hit.layer(0.058, 0.759, -0.51), 593., -49., 0.005, 0.046);
        self.tone(hit.layer(0.044, 0.781, 0.63), 891., -53., 0.003, 0.052);
    }
}
