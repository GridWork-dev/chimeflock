//! The hall answers a real pull. A missed loop has the same silk but no
//! wooden catch. The weaver sends each tap separately on the simulation beat.
use super::{Cue, Mixer, Strike, Theme};
use cf_gameplay::flight::journey::{Journey, OutingCue};

impl Theme {
    pub(in crate::flight) fn opera(n: &Journey) -> Self {
        // A late page cannot add an answer to a catch already in progress.
        let late = n
            .hall
            .recovered
            .zip(n.hall.last_pull(n.progress.outing.chapter))
            .is_some_and(|(page, pull)| page > pull);
        if n.progress.outing.score && !late {
            Self::OperaScore
        } else {
            Self::Opera
        }
    }
}

/// The stage follows the same west catch as the musical response. Restored
/// progress can change the arrangement but cannot replay a gesture.
pub(in crate::flight) fn score_age(n: &Journey, t: f32) -> Option<f32> {
    let pull = n.hall.last_pull(n.progress.outing.chapter)?;
    (Theme::opera(n) == Theme::OperaScore && t >= pull).then_some(t - pull)
}

impl Cue {
    pub(in crate::flight) fn outing(event: OutingCue) -> (Self, f32) {
        use OutingCue::*;
        use cf_gameplay::flight::journey::opera::Beat;
        match event {
            Ticket => (Self::Ticket, 0.84),
            Landing => (Self::Ticket, 0.69),
            Audience => (Self::Singer, 0.76),
            East => (Self::Rope, 0.89),
            Moon => (Self::Moon, 0.96),
            Home => (Self::Singer, 0.86),
            Song => (Self::Singer, 0.94),
            Fish | Secret => (Self::Favor, 0.78),
            Roof | Weaver => (Self::Favor, 0.90),
            Score => (Self::Singer, 0.82),
            Curve => (Self::Bend, 0.89),
            Mend => (Self::Mend, 0.92),
            Fold => (Self::Fold, 0.82),
            Spill => (Self::Spill, 0.71),
            Thread => (Self::Thread, 0.84),
            Miss => (Self::Slack, 0.59),
            Flash => (Self::Shoal, 0.81),
            Performance(beat) => match beat {
                Beat::Ready => (Self::Ticket, 0.74),
                Beat::Boat => (Self::Boat, 0.88),
                Beat::Gate(1) => (Self::FanLow, 0.87),
                Beat::Gate(2) => (Self::FanHigh, 0.87),
                Beat::Gate(_) => (Self::FanDive, 0.87),
                Beat::Landed(_) => (Self::Favor, 0.94),
                Beat::Time | Beat::Rail | Beat::Slipped => (Self::Slack, 0.65),
                Beat::Challenge => (Self::Ticket, 0.64),
                Beat::Cast => (Self::Thread, 0.62),
                Beat::Braced => (Self::Brace, 0.88),
                Beat::Mended => (Self::Silk, 0.95),
                Beat::Rest => (Self::Slack, 0.54),
                Beat::Overture | Beat::Resume => (Self::Singer, 0.82),
                Beat::Shadow => (Self::Rope, 0.94),
                Beat::Curtain => (Self::Moon, 0.96),
            },
        }
    }
}

impl Mixer {
    pub(super) fn boat(&mut self, hit: Strike) {
        // A hollow oarlock and the rush of water at the bow.
        self.tone(hit.layer(0.18, 0., -0.08), 165., 30., 0.001, 0.105);
        self.tone(hit.layer(0.064, 0.008, 0.), 495., 65., 0.003, 0.062);
        self.friction(
            hit.layer(0.24, 0.028, 0.13),
            [310., 3100.],
            [0.039, 0.144],
            4.,
        );
        self.tone(hit.layer(0.091, 0.095, 0.11), 220., 6., 0.005, 0.184);
    }
    pub(super) fn rain_fan(&mut self, hit: Strike, note: f32) {
        // The same bamboo slat at three lengths. Short water transients
        // leave room for the next fan even on a fast descent.
        self.friction(hit.layer(0.205, 0., 0.), [1060., 4840.], [0.004, 0.046], 4.);
        self.tone(hit.layer(0.127, 0.01, 0.), note, 8., 0.002, 0.163);
        self.tone(
            hit.layer(0.045, 0.025, -0.14),
            note * 2.01,
            17.,
            0.003,
            0.077,
        );
        self.tone(hit.layer(0.062, 0.081, 0.18), note * 1.5, 5., 0.002, 0.103);
    }
    pub(super) fn reel(&mut self, hit: Strike, closed: bool) {
        // A single pin catches. Only the completed seam answers from
        // the far end of the line.
        self.friction(hit.layer(0.21, 0., 0.), [940., 6700.], [0.002, 0.022], 0.);
        self.tone(hit.layer(0.111, 0.003, -0.12), 880., 32., 0.001, 0.096);
        self.tone(hit.layer(0.063, 0.044, 0.05), 1318.51, 16., 0.002, 0.115);
        if closed {
            self.tone(hit.layer(0.099, 0.10, 0.16), 659.25, 9., 0.003, 0.233);
            self.tone(hit.layer(0.103, 0.175, 0.11), 440., 3., 0.025, 0.224);
            self.tone(hit.layer(0.067, 0.192, -0.1), 293.66, 2., 0.038, 0.239);
        }
    }

    pub(super) fn ticket(&mut self, hit: Strike) {
        // One crease, a dry snap and the ferry's two strings a fourth apart.
        self.friction(hit.layer(0.34, 0., 0.), [790., 6300.], [0.006, 0.031], 24.);
        self.tone(hit.layer(0.108, 0.005, 0.), 635., 128., 0.001, 0.017);
        self.friction(
            hit.layer(0.24, 0.049, 0.),
            [320., 2530.],
            [0.001, 0.015],
            0.,
        );
        self.tone(hit.layer(0.09, 0.052, -0.11), 220., 8., 0.004, 0.089);
        self.tone(hit.layer(0.079, 0.138, 0.12), 293.66, 4., 0.004, 0.116);
    }

    pub(super) fn singer(&mut self, hit: Strike) {
        // The opening fourth of the Aviary, drawn in a single breath. The
        // mouth opens as the second harmonic rises through the first.
        self.friction(hit.layer(0.109, 0., 0.), [590., 3330.], [0.017, 0.068], 0.);
        for (at, hz, bend, level, decay, side) in [
            (0., 220., -15., 0.107, 0.111, -0.17),
            (0.147, 293.66, -33., 0.117, 0.205, 0.08),
        ] {
            self.tone(hit.layer(level, at, side), hz, bend, 0.031, decay);
            self.tone(
                hit.layer(level * 0.41, at, side),
                hz * 2.,
                bend * 2.,
                0.063,
                decay * 0.78,
            );
            self.tone(
                hit.layer(level * 0.18, at, side),
                hz * 3.,
                bend * 3.,
                0.088,
                decay * 0.60,
            );
        }
    }

    pub(super) fn rigging(&mut self, hit: Strike, complete: bool) {
        self.friction(hit.layer(0.34, 0., 0.), [630., 5030.], [0.003, 0.029], 22.);
        self.tone(hit.layer(0.127, 0., 0.), 468., -204., 0.007, 0.034);
        self.tone(hit.layer(0.157, 0.035, 0.), 186., 39., 0.001, 0.059);
        self.tone(hit.layer(0.096, 0.037, 0.), 812., 17., 0.001, 0.026);
        if complete {
            // The first catch stops at the wood. The second lowers a fifth
            // into the water and sends the high reflection to the far aisle.
            let pool = hit.layer(1., 0.095, -hit.pan);
            self.friction(pool.layer(0.14, 0., 0.), [280., 3400.], [0.051, 0.091], 7.);
            self.tone(pool.layer(0.121, 0., -0.22), 146.83, 28., 0.052, 0.235);
            self.tone(pool.layer(0.088, 0.037, 0.22), 220., 19., 0.077, 0.218);
            self.tone(
                pool.layer(0.069, 0.092, -hit.pan * 0.55),
                587.33,
                -21.,
                0.096,
                0.21,
            );
        }
    }

    pub(super) fn weaver(&mut self, hit: Strike) {
        self.tone(hit.layer(0.174, 0., 0.), 287., 56., 0.001, 0.029);
        self.tone(hit.layer(0.101, 0.002, 0.), 1420., 79., 0.001, 0.012);
        self.friction(hit.layer(0.31, 0., 0.), [490., 3930.], [0.001, 0.016], 0.);
        self.tone(hit.layer(0.067, 0.013, 0.), 623., -117., 0.012, 0.068);
    }

    pub(super) fn thread(&mut self, hit: Strike) {
        self.friction(hit.layer(0.185, 0., 0.), [660., 3800.], [0.007, 0.032], 14.);
        self.tone(hit.layer(0.12, 0., 0.), 659.26, -253., 0.008, 0.071);
        self.tone(
            hit.layer(0.076, 0.049, -0.36 * hit.pan),
            987.77,
            -94.,
            0.012,
            0.071,
        );
        self.tone(hit.layer(0.027, 0.05, 0.), 1972., -131., 0.004, 0.04);
    }

    pub(super) fn shoal(&mut self, hit: Strike) {
        // Two staggered wakes separate in pitch as well as stereo position.
        self.friction(hit.layer(0.25, 0., 0.), [680., 4780.], [0.013, 0.059], 18.);
        for (at, hz, side) in [
            (0., 1318.5, -0.17),
            (0.029, 1479.98, 0.34),
            (0.062, 1174.66, -0.52),
            (0.098, 1760., 0.67),
        ] {
            self.tone(hit.layer(0.085, at, side), hz, -142., 0.003, 0.062);
        }
    }

    pub(super) fn unravel(&mut self, hit: Strike, spill: bool) {
        // The soft downward rasp alone means the player can keep flying.
        self.friction(hit.layer(0.21, 0., 0.), [270., 3120.], [0.005, 0.047], 17.);
        self.tone(hit.layer(0.081, 0., 0.), 276., 235., 0.009, 0.058);
        if spill {
            self.tone(hit.layer(0.154, 0.015, 0.), 127., 92., 0.017, 0.076);
            for (at, side) in [(0.021, -0.34), (0.045, 0.34)] {
                self.friction(hit.layer(0.24, at, side), [161., 1820.], [0.029, 0.078], 9.);
            }
        }
    }

    pub(super) fn bend(&mut self, hit: Strike) {
        // Echo the wind carp's shape an octave down, then curve back in.
        self.friction(hit.layer(0.169, 0., 0.), [610., 3890.], [0.012, 0.068], 11.);
        for (at, hz, bend, side) in [(0., 587.33, -258., -0.26), (0.111, 440., 153., 0.28)] {
            let turn = hit.layer(0.111, at, side);
            self.tone(turn, hz, bend, 0.015, 0.096);
            self.tone(turn.layer(0.26, 0., 0.), hz * 2.01, bend * 2., 0.009, 0.056);
        }
    }

    pub(super) fn mend(&mut self, hit: Strike) {
        // Converge above the bronze. Three voices fit even when the last
        // bird, interrupt, landing, charged launch and feint arrive together.
        for side in [-1., 1.] {
            self.tone(
                hit.layer(0.095, 0., side * 0.34),
                1568.,
                side * 138.,
                0.01,
                0.154,
            );
        }
        // The lower octave rings on after the planted hoof and drum.
        self.tone(hit.layer(0.118, 0.096, 0.), 783.99, 5., 0.004, 0.2);
    }

    pub(super) fn favor(&mut self, hit: Strike) {
        // A brushstroke settles on the paper and a high string answers.
        self.friction(hit.layer(0.192, 0., 0.), [850., 4210.], [0.007, 0.035], 17.);
        for (at, hz, side) in [
            (0., 369.99, -0.14),
            (0.074, 440., 0.),
            (0.167, 587.33, 0.19),
        ] {
            let note = hit.layer(0.097, at, side);
            self.tone(note, hz, 6., 0.004, 0.122);
            self.tone(note.layer(0.31, 0., 0.), hz * 2.02, 7., 0.002, 0.042);
        }
    }
}
