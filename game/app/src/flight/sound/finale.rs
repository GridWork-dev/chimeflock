//! The band can vamp for any number of bars. The soles, answer and return
//! start from the player's contacts, even halfway through a bar.
use super::{Cue, Mixer, Strike, Theme};
use cf_gameplay::flight::journey::{Act, DanceCue, Finale, finale::ECHO};

const BEAT: f32 = ECHO / 4.;

impl Theme {
    pub(super) fn in_finale(self) -> bool {
        matches!(self, Self::Gather | Self::Dance | Self::Chorus | Self::Coda)
    }

    pub(in crate::flight) fn finale(f: Finale) -> Self {
        match f.act {
            Act::Waiting => Self::Gather,
            Act::Close => Self::Coda,
            _ if f.round > 0 => Self::Chorus,
            _ => Self::Dance,
        }
    }
}

impl Cue {
    pub(in crate::flight) fn dance(event: DanceCue, joined: f32) -> (Self, f32) {
        match event {
            DanceCue::Join => (Self::DanceJoin, 0.82),
            DanceCue::Step(1) => (Self::DanceFirst, 0.9),
            DanceCue::Step(_) => (Self::DanceSecond, 1.),
            DanceCue::Echo(0) => (Self::OxEcho, 0.85),
            DanceCue::Echo(_) => (Self::SquareEcho, 1.),
            DanceCue::Leap(_) => (Self::DanceLeap, 0.3 + 0.7 * joined),
            DanceCue::Home(_) => (Self::DanceHome, 0.6 + 0.4 * joined),
            DanceCue::Close => (Self::DanceBow, 0.92),
            DanceCue::End => (Self::DanceEnd, 0.6),
        }
    }
}

impl Mixer {
    pub(super) fn join_ring(&mut self, hit: Strike) {
        self.ceramic(hit.layer(0.12, 0., -0.24), 880.);
        self.tone(hit.layer(0.134, 0., 0.), 220., 3., 0.006, 0.19);
        self.tone(hit.layer(0.112, 0.134, 0.25), 587.33, 2., 0.007, 0.2);
    }

    // One skin under the actual footstep. Give each an upper rim that
    // survives when the listener's speaker rolls off below middle C.
    pub(super) fn sole(&mut self, hit: Strike, second: bool) {
        let (skin, rim) = if second {
            (110., 440.)
        } else {
            (146.83, 587.33)
        };
        self.drum(hit.layer(0.268, 0., 0.), skin, 68., 0.094);
        self.tone(hit.layer(0.12, 0.003, 0.), rim, 29., 0.001, 0.043);
    }

    pub(super) fn echo(&mut self, hit: Strike, all: bool) {
        // Step two sounded just one tick ago. A soft yoke behind it,
        // then the same skins on beats two and three, leaving four open.
        self.tone(hit.layer(0.081, 0., 0.), 330., -31., 0.013, 0.075);
        for (second, side, delay) in [(false, -0.44, BEAT), (true, 0.44, 2. * BEAT)] {
            let foot = hit.layer(0.88, delay, side);
            self.sole(foot, second);
            self.step(foot.layer(0.83, 0.019, 0.), 0.76);
            if all {
                self.shell(foot.layer(0.86, 0.048, -2. * side), 1.);
            }
        }
        // Lip and shoulder modes from the Ox's bell, struck with the heel.
        for (hz, gain) in [
            (220., 0.129),
            (332.1, 0.086),
            (571., 0.09),
            (578., 0.061),
            (937., 0.084),
            (1647., 0.089),
            (2678., 0.055),
        ] {
            self.tone(hit.layer(gain, BEAT * 2., 0.09), hz, 4., 0.002, 0.129);
        }
    }

    pub(super) fn lift(&mut self, hit: Strike) {
        for (pitch, pan) in [(293.66, -0.36), (440., 0.36)] {
            self.tone(hit.layer(0.105, 0., pan), pitch, -65., 0.037, 0.14);
            self.tone(hit.layer(0.066, 0.116, pan), pitch * 2., -25., 0.045, 0.15);
        }
    }

    pub(super) fn replies(&mut self, hit: Strike) {
        // The real arrivals retain their own timing. Sing F#–B–E back
        // an octave lower, in the gap before the two bells meet.
        for (i, pitch) in [369.99, 493.88, 659.25].into_iter().enumerate() {
            let note = hit.layer(1., 0.044 + i as f32 * BEAT / 2., (i as f32 - 1.) * 0.36);
            self.tone(note.layer(0.131, 0., 0.), pitch, 2., 0.005, 0.134);
            self.tone(note.layer(0.058, 0., 0.), pitch * 2., 3., 0.002, 0.072);
        }
    }

    pub(super) fn bow(&mut self, hit: Strike) {
        self.tone(hit.layer(0.11, 0., 0.), 146.83, 5., 0.028, 0.21);
        self.meet(hit.layer(0.87, 2. * BEAT, 0.));
    }

    pub(super) fn depart(&mut self, hit: Strike) {
        self.shell(hit.layer(0.46, 0., -0.31), 0.67);
        self.tone(hit.layer(0.096, 0., 0.27), 293.66, 0., 0.006, 0.182);
    }
}
