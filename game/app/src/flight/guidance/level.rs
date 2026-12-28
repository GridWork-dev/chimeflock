//! One saved guidance level. Every guidance cue in the interface and the
//! world asks it before drawing. Rule outcomes never read it.

/// Full shows every cue. Light keeps the marks and drops the words.
/// Off keeps only the world's own state and the objective title.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::flight) enum Level {
    #[default]
    Full,
    Light,
    Off,
}

impl Level {
    pub const ALL: [Self; 3] = [Self::Full, Self::Light, Self::Off];

    /// The sub-line, the control strip, the timing word at the mask and
    /// the word on the climb or dive chip.
    pub fn words(self) -> bool {
        self == Self::Full
    }

    /// The lens, the charge gauge, the goal marker, the off-screen arrow,
    /// route marks and the echoes added to the world.
    pub fn marks(self) -> bool {
        self != Self::Off
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Full => "Full",
            Self::Light => "Light",
            Self::Off => "Off",
        }
    }

    /// Menu arrows move one level at a time and wrap at either end.
    pub fn step(self, dir: i32) -> Self {
        let i = Self::ALL.iter().position(|&l| l == self).unwrap_or(0) as i32;
        Self::ALL[(i + dir).rem_euclid(Self::ALL.len() as i32) as usize]
    }

    /// Earlier saves stored Control hints and Aim and route marks. Light
    /// is the old minimal setup with hints off. Words without marks has no
    /// level of its own and opens one step below Full.
    pub fn from_toggles(prompts: bool, guide: bool) -> Self {
        match (prompts, guide) {
            (true, true) => Self::Full,
            (false, true) | (true, false) => Self::Light,
            (false, false) => Self::Off,
        }
    }

    pub fn code(self) -> u8 {
        self as u8
    }

    pub fn from_code(code: u8) -> Option<Self> {
        Self::ALL.get(usize::from(code)).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_menu_cycles_through_every_level_in_both_directions() {
        let mut seen = vec![];
        let mut level = Level::Full;
        for _ in 0..3 {
            seen.push(level);
            level = level.step(1);
        }
        assert_eq!(seen, Level::ALL);
        assert_eq!(level, Level::Full);
        assert_eq!(Level::Full.step(-1), Level::Off);
        assert_eq!(Level::Off.step(1), Level::Full);
    }

    #[test]
    fn each_pair_of_old_toggles_opens_at_the_nearest_level() {
        assert_eq!(Level::from_toggles(true, true), Level::Full);
        assert_eq!(Level::from_toggles(false, true), Level::Light);
        assert_eq!(Level::from_toggles(true, false), Level::Light);
        assert_eq!(Level::from_toggles(false, false), Level::Off);
        for level in Level::ALL {
            assert_eq!(Level::from_code(level.code()), Some(level));
        }
        assert_eq!(Level::from_code(3), None);
    }

    #[test]
    fn light_keeps_marks_and_drops_words() {
        assert!(Level::Full.words() && Level::Full.marks());
        assert!(!Level::Light.words() && Level::Light.marks());
        assert!(!Level::Off.words() && !Level::Off.marks());
    }
}
