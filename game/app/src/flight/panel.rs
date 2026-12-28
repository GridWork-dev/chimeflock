//! A single source for keyboard order, controller selection, pointer hit
//! testing and the visible menu. No renderer or device advances these states.
use super::{comparison::Style, gpu::Effects, guidance::Level, levels::Part};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Options {
    pub muted: bool,
    pub steady: bool,
    pub invert: bool,
    pub sensitivity: f32,
    pub guidance: Level,
    pub effects: Effects,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            muted: false,
            steady: false,
            invert: false,
            sensitivity: 1.,
            guidance: Level::Full,
            effects: Effects::default(),
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(super) enum Panel {
    First,
    Title,
    Practice,
    Settings,
    Replace,
    Journey,
    Journal,
    Trial,
    Pass,
    Styles,
    Finish,
    Runs,
    Broken,
    Keys,
    Pad,
    #[default]
    Square,
    Picture,
    Controls,
    Sound,
    #[cfg(feature = "dev-viewer")]
    Listen,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Choice {
    New,
    Continue,
    Night,
    Home,
    Title,
    Confirm,
    Recover,
    Keys,
    Pad,
    Bind(usize),
    Defaults,
    Play,
    Practice,
    Settings,
    Journal,
    Flight,
    Compare,
    Fly(Style),
    Bell,
    DoubleTurn,
    #[cfg(feature = "dev-viewer")]
    Rival,
    #[cfg(feature = "dev-viewer")]
    Bats,
    Runs,
    Rooftops,
    River,
    #[cfg(feature = "dev-viewer")]
    Inspect,
    #[cfg(feature = "dev-viewer")]
    Listen,
    Picture,
    Controls,
    Sound,
    Reset,
    Quit,
    Look,
    Zoom,
    Pitch,
    Pilot,
    Motion,
    Audio,
    Volume(Part),
    Guidance,
    Bloom,
    Reflection,
    Rim,
    Particles,
    #[cfg(feature = "dev-viewer")]
    Sample,
    #[cfg(feature = "dev-viewer")]
    Collection,
    #[cfg(feature = "dev-viewer")]
    Audition,
    #[cfg(feature = "dev-viewer")]
    Mix,
    #[cfg(feature = "dev-viewer")]
    Pan,
    Back,
}
use Choice::*;
impl Panel {
    pub fn rows(self) -> &'static [Choice] {
        match self {
            Self::First => &[
                New,
                Practice,
                #[cfg(feature = "dev-viewer")]
                Inspect,
                Settings,
                Quit,
            ],
            Self::Title => &[
                Continue,
                New,
                Practice,
                #[cfg(feature = "dev-viewer")]
                Inspect,
                Settings,
                Quit,
            ],
            Self::Practice => &[
                Flight,
                Bell,
                Compare,
                Runs,
                DoubleTurn,
                #[cfg(feature = "dev-viewer")]
                Rival,
                #[cfg(feature = "dev-viewer")]
                Bats,
                Back,
            ],
            Self::Settings => &[
                Controls,
                Picture,
                Sound,
                #[cfg(feature = "dev-viewer")]
                Listen,
                Back,
            ],
            Self::Runs => &[Rooftops, River, Back],
            Self::Styles => &[
                Fly(Style::Carry),
                Fly(Style::Launch),
                Fly(Style::Wingbeat),
                Back,
            ],
            Self::Pass => &[
                Play,
                Reset,
                Compare,
                #[cfg(feature = "dev-viewer")]
                Inspect,
                Settings,
                Night,
                Title,
                Quit,
            ],
            Self::Finish => &[Reset, Compare, Night, Title, Quit],
            Self::Trial => &[
                Play,
                Reset,
                Runs,
                Compare,
                #[cfg(feature = "dev-viewer")]
                Inspect,
                Settings,
                Night,
                Title,
                Quit,
            ],
            Self::Replace => &[Back, Confirm],
            Self::Broken => &[Recover, Home, Title, Quit],
            Self::Journey => &[
                Play,
                Journal,
                #[cfg(feature = "dev-viewer")]
                Inspect,
                Settings,
                Reset,
                Home,
                Practice,
                Title,
                Quit,
            ],
            Self::Keys => &[
                Bind(0),
                Bind(1),
                Bind(2),
                Bind(3),
                Bind(4),
                Bind(5),
                Bind(6),
                Bind(7),
                Bind(8),
                Bind(9),
                Defaults,
                Back,
            ],
            Self::Pad => &[Bind(0), Bind(1), Bind(2), Bind(3), Defaults, Back],
            Self::Square => &[
                Play,
                Reset,
                Practice,
                #[cfg(feature = "dev-viewer")]
                Inspect,
                Settings,
                Night,
                Title,
                Quit,
            ],
            Self::Controls => &[Look, Pitch, Pilot, Guidance, Audio, Keys, Pad, Back],
            Self::Journal => &[Back],
            Self::Sound => &[
                Audio,
                Volume(Part::Effects),
                Volume(Part::Ambience),
                Volume(Part::Music),
                Back,
            ],
            Self::Picture => &[Zoom, Motion, Bloom, Reflection, Rim, Particles, Back],
            #[cfg(feature = "dev-viewer")]
            Self::Listen => &[Sample, Collection, Audition, Pan, Mix, Audio, Back],
        }
    }
    pub fn heading(self) -> &'static str {
        match self {
            Self::First | Self::Title => "Chimeflock",
            Self::Practice => "Practice",
            Self::Settings => "Settings",
            Self::Journey => "The journey",
            Self::Journal => "Journal",
            Self::Styles => "Compare flight",
            Self::Pass => "Bell Ox",
            Self::Finish => "Two bells, one voice",
            Self::Trial | Self::Runs => "Lantern runs",
            Self::Replace => "Begin again?",
            Self::Broken => "The mask broke",
            Self::Keys => "Keyboard",
            Self::Pad => "Controller",
            Self::Square => "Festival Square",
            Self::Picture => "Picture & camera",
            Self::Controls => "Controls",
            Self::Sound => "Sound",
            #[cfg(feature = "dev-viewer")]
            Self::Listen => "Sound check",
        }
    }
    /// Only the comparison and route choosers have two possible parents.
    /// A retry returns to the activity it came from, never the title menu.
    pub fn parent(self, root: Self) -> Self {
        match self {
            Self::Keys | Self::Pad => Self::Controls,
            Self::Controls | Self::Picture | Self::Sound => Self::Settings,
            #[cfg(feature = "dev-viewer")]
            Self::Listen => Self::Settings,
            Self::Runs | Self::Styles if root.rows().contains(&Practice) => Self::Practice,
            _ => root,
        }
    }
    pub fn home_row(self, child: Panel) -> usize {
        let target = match child {
            Self::Practice => Practice,
            Self::Settings => Settings,
            Self::Styles if self == Self::Broken => Home,
            Self::Journal => Journal,
            Self::Keys => Keys,
            Self::Pad => Pad,
            Self::Controls => Controls,
            Self::Picture => Picture,
            Self::Sound => Sound,
            #[cfg(feature = "dev-viewer")]
            Self::Listen => Listen,
            Self::Replace => New,
            Self::Runs => Runs,
            Self::Styles => Compare,
            _ => Play,
        };
        self.rows().iter().position(|x| *x == target).unwrap_or(0)
    }
    pub fn root(self) -> bool {
        matches!(
            self,
            Self::First
                | Self::Title
                | Self::Broken
                | Self::Journey
                | Self::Square
                | Self::Trial
                | Self::Pass
                | Self::Finish
        )
    }
    pub fn step(self) -> f32 {
        match self {
            Self::Keys => 36.,
            Self::Controls => 45.,
            Self::First | Self::Title => 61.,
            Self::Practice | Self::Settings => 55.,
            Self::Journey => 44.,
            Self::Square | Self::Trial | Self::Pass => 45.,
            _ => 46.,
        }
    }
}
