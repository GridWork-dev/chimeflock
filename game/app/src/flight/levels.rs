//! How loud each part of the sound plays. Full is the authored mix, so a
//! player who never opens the Sound page hears exactly that. Mute is separate
//! and leaves these alone.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Volume {
    Off,
    Low,
    Medium,
    #[default]
    Full,
}

impl Volume {
    pub const ALL: [Self; 4] = [Self::Off, Self::Low, Self::Medium, Self::Full];

    /// Each step halves the amplitude, about six decibels, so neighbours are
    /// easy to tell apart.
    pub fn gain(self) -> f32 {
        match self {
            Self::Off => 0.,
            Self::Low => 0.25,
            Self::Medium => 0.5,
            Self::Full => 1.,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Low => "Low",
            Self::Medium => "Medium",
            Self::Full => "Full",
        }
    }

    /// Arrows stop at either end, so holding the louder side never lands on
    /// Off. Choosing the row steps up and starts again, which lets one button
    /// or a click reach every step.
    pub fn step(self, dir: i32, confirm: bool) -> Self {
        let last = Self::ALL.len() as i32 - 1;
        let next = self as i32 + dir;
        let next = if confirm && next > last { 0 } else { next };
        Self::ALL[next.clamp(0, last) as usize]
    }
}

/// The three parts of the mix with their own level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Part {
    Effects,
    Ambience,
    Music,
}

/// One level per [`Part`], in that order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Levels(pub [Volume; 3]);

impl Levels {
    pub fn get(self, part: Part) -> Volume {
        self.0[part as usize]
    }
    pub fn step(&mut self, part: Part, dir: i32, confirm: bool) {
        let level = &mut self.0[part as usize];
        *level = level.step(dir, confirm);
    }
    /// One byte per part, for the save file and the audio thread.
    pub fn codes(self) -> [u8; 3] {
        self.0.map(|level| level as u8)
    }
    pub fn from_codes(codes: [u8; 3]) -> Option<Self> {
        let [a, b, c] = codes.map(|code| Volume::ALL.get(usize::from(code)).copied());
        Some(Self([a?, b?, c?]))
    }
    pub fn gains(self) -> [f32; 3] {
        self.0.map(Volume::gain)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_player_hears_the_authored_mix_and_codes_round_trip() {
        assert_eq!(Levels::default().gains(), [1.; 3]);
        for (code, level) in Volume::ALL.into_iter().enumerate() {
            assert_eq!(level as usize, code);
        }
        for a in Volume::ALL {
            for b in Volume::ALL {
                for c in Volume::ALL {
                    let levels = Levels([a, b, c]);
                    assert_eq!(Levels::from_codes(levels.codes()), Some(levels));
                }
            }
        }
        assert_eq!(Levels::from_codes([0, 4, 0]), None);
    }

    #[test]
    fn arrows_stop_at_both_ends_and_a_choice_visits_every_step() {
        use Volume::*;
        assert_eq!(Full.step(1, false), Full);
        assert_eq!(Off.step(-1, false), Off);
        assert_eq!(
            Off.step(-1, true),
            Off,
            "the left arrow never jumps to Full"
        );
        assert_eq!(Full.step(-1, false), Medium);
        let mut level = Full;
        let seen = [(); 4].map(|()| {
            level = level.step(1, true);
            level
        });
        assert_eq!(seen, [Off, Low, Medium, Full]);
    }
}
