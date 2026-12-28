//! Contact, warnings and discovery follow the same queue as a footstep.
//! In particular, a sweep is allowed to cut across a sustained drum.

use super::{Cue, Mixer, Strike, white};

impl Mixer {
    pub(super) fn eave(&mut self, hit: Strike, shell: bool) {
        // A fixed interval between the two pendants. Leave the eight-note
        // practice phrase and full trust fanfare to their own activities.
        let plate = if shell {
            self.shell(hit.layer(0.76, 0., 0.), 0.82);
            hit.layer(1., 0.037, 0.)
        } else {
            self.friction(hit.layer(0.23, 0., 0.), [810., 4300.], [0.002, 0.016], 0.);
            hit
        };
        let pitch = if shell { 1174. } else { 880. };
        self.tone(plate.layer(0.142, 0., 0.), pitch, 2., 0.002, 0.148);
        self.tone(plate.layer(0.067, 0., 0.), pitch * 2.63, 4., 0.001, 0.056);
        self.tone(plate.layer(0.041, 0., 0.), pitch * 4.35, 8., 0.001, 0.026);
        self.tone(
            plate.layer(0.058, 0.012, -0.31 * hit.pan),
            pitch + 5.7,
            0.,
            0.028,
            0.151,
        );
        self.tone(plate.layer(0.059, 0.004, 0.), pitch * 0.5, 7., 0.003, 0.082);
    }

    pub(super) fn recall_open(&mut self, hit: Strike) {
        // One quick upward bird call. Keep the octave on its leading edge
        // so the pitch slides clear of the yoke and leaves no ringing tail.
        self.tone(hit.layer(0.064, 0., 0.), 2180., -1150., 0.009, 0.026);
        self.tone(hit.layer(0.019, 0., 0.), 4360., -2300., 0.005, 0.012);
    }

    pub(super) fn lead(&mut self, hit: Strike) {
        // The rope tightens before the yoke responds. The fifth remains
        // pinched and high to distinguish a warning from an earned ring.
        self.friction(hit.layer(0.38, 0., 0.), [340., 2200.], [0.016, 0.067], 18.);
        self.tone(hit.layer(0.152, 0., 0.), 174., -65., 0.022, 0.073);
        self.tone(hit.layer(0.101, 0.022, 0.), 369., -53., 0.036, 0.123);
        self.tone(hit.layer(0.057, 0.057, 0.), 555., -36., 0.073, 0.119);
        self.tone(hit.layer(0.039, 0.086, 0.), 1108., -41., 0.092, 0.12);
        self.friction(
            hit.layer(0.207, 0.101, 0.),
            [630., 3900.],
            [0.026, 0.088],
            7.,
        );
    }

    pub(super) fn charge(&mut self, hit: Strike) {
        // Bent reed and a ragged exhalation. Hooves are separate events.
        self.tone(hit.layer(0.173, 0., 0.), 82.4, 41., 0.021, 0.176);
        self.tone(hit.layer(0.112, 0., 0.), 164.8, 76., 0.014, 0.126);
        self.tone(hit.layer(0.057, 0.009, 0.), 246., 112., 0.039, 0.161);
        self.tone(hit.layer(0.054, 0.014, 0.), 327., 151., 0.022, 0.103);
        self.friction(hit.layer(0.63, 0., 0.), [100., 1020.], [0.043, 0.182], 12.);
        self.friction(
            hit.layer(0.35, 0.102, 0.),
            [780., 3750.],
            [0.077, 0.131],
            0.,
        );
    }

    pub(super) fn sweep(&mut self, hit: Strike, travel: f32) {
        // A braced shoulder takes the short way across the yoke. The rise
        // reaches B earlier but holds the same target in either turn.
        // Timing still carries that difference on a mono speaker.
        let hit = Strike { gain: 0.9, ..hit };
        let travel = travel.clamp(Cue::sweep_travel(true), 1.);
        let span = 0.74 + 0.86 * travel;
        self.friction(
            hit.layer(0.44, 0., -span * hit.pan),
            [180., 2120.],
            [0.029 * travel, 0.097 * travel],
            0.,
        );
        self.tone(
            hit.layer(0.116, 0., -(span - 0.2) * hit.pan),
            247.,
            -95.,
            0.032 * travel,
            0.092 * travel,
        );
        self.tone(
            hit.layer(0.085, 0.048 * travel, -hit.pan),
            370.,
            -83.,
            0.044 * travel,
            0.107 * travel,
        );
        self.friction(
            hit.layer(0.39, 0.058 * travel, -hit.pan),
            [440., 3800.],
            [0.066 * travel, 0.128 * travel],
            0.,
        );
        self.tone(
            hit.layer(0.125, 0.121 * travel, 0.),
            493.9,
            -60.,
            0.081 * travel,
            0.19,
        );
        self.tone(
            hit.layer(0.063, 0.127 * travel, 0.),
            743.,
            -59.,
            0.12 * travel,
            0.143,
        );
        self.friction(
            hit.layer(0.29, 0.137 * travel, 0.),
            [1260., 6500.],
            [0.08 * travel, 0.117],
            4.,
        );
    }

    pub(super) fn meet(&mut self, hit: Strike) {
        // The bells touch once. Nearly equal modes travel apart until the
        // small difference in their tuning sounds like a single slow pulse.
        self.friction(hit.layer(0.36, 0., 0.), [370., 6200.], [0.001, 0.023], 0.);
        for (hz, gain, decay) in [
            (146.83, 0.203, 0.53),
            (220., 0.152, 0.49),
            (381., 0.094, 0.265),
            (659.25, 0.074, 0.365),
            (1116., 0.066, 0.288),
            (1898., 0.065, 0.137),
            (3703., 0.032, 0.051),
        ] {
            self.tone(hit.layer(gain, 0., 0.), hz, hz * 0.008, 0.002, decay);
        }
        for s in [-1., 1.] {
            // The bright pair spreads out above the two swinging hums.
            self.tone(
                hit.layer(0.036, 0.019, 0.64 * s),
                1116. + s * 2.7,
                0.,
                0.05,
                0.34,
            );
            self.tone(
                hit.layer(0.094, 0., 0.54 * s),
                293.66 + 0.73 * s,
                0.,
                0.035,
                0.65,
            );
            self.tone(
                hit.layer(0.071, 0., 0.67 * s),
                440. + 1.07 * s,
                0.,
                0.061,
                0.53,
            );
        }
    }

    pub(super) fn shell(&mut self, hit: Strike, strength: f32) {
        // Two edges of a hard shell, followed by the lower plate on cloth.
        // The basin receives the tips of the feet. At the sleeve the
        // same shape resonates through the whole shell.
        let contact = white(&mut self.rng) * (1. - strength);
        let hit = hit.layer(0.36 + 0.64 * strength, 0., 0.);
        let edge = 1397. + 170. * strength + 180. * contact;
        self.ceramic(hit.layer(0.122, 0., 0.), edge);
        self.tone(
            hit.layer(0.109, 0.004, 0.),
            541. + 90. * contact,
            13.,
            0.0015,
            0.027,
        );
        let seat = hit.layer(0.33 + 0.67 * strength, 0.023 + 0.006 * contact, 0.);
        self.tone(
            seat.layer(0.155, 0.004, 0.),
            786. + 65. * contact,
            4.,
            0.0008,
            0.036,
        );
        self.tone(seat.layer(0.095, 0.008, 0.), 292., 27., 0.002, 0.042);
        self.friction(seat.layer(0.31, 0., 0.), [370., 3750.], [0.001, 0.013], 0.);
    }

    pub(super) fn fold(&mut self, hit: Strike) {
        for (delay, pitch) in [(0., 1046.), (0.041, 785.), (0.062, 524.)] {
            self.ceramic(hit.layer(0.128, delay, 0.), pitch);
        }
        self.friction(
            hit.layer(0.45, 0.057, 0.),
            [225., 2540.],
            [0.005, 0.037],
            0.,
        );
        self.tone(hit.layer(0.152, 0.067, 0.), 164., 52., 0.004, 0.065);
    }

    pub(super) fn trust(&mut self, hit: Strike) {
        // The home phrase answers the shell, one voice on each sleeve.
        self.shell(hit.layer(0.73, 0., 0.), 1.);
        for (delay, hz, pan) in [
            (0.041, 440., -0.28),
            (0.174, 587.33, 0.28),
            (0.363, 739.99, 0.),
        ] {
            self.tone(hit.layer(0.1, delay, pan), hz, -4., 0.007, 0.192);
            self.tone(hit.layer(0.051, delay, -pan), hz * 2.016, 3., 0.004, 0.065);
            self.tone(
                hit.layer(0.063, delay + 0.005, -pan),
                hz * 0.5,
                -6.,
                0.021,
                0.19,
            );
        }
    }
}
