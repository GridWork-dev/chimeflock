//! Controls and hit regions for the native scene viewer. Selection is explicit:
//! searching or scrolling never rebuilds a playback or moves the live world.
mod controls;
mod layout;
#[cfg(test)]
mod tests;

use super::inspect::Subject;
use Subject::*;
pub(in crate::flight) use layout::{Area, Button, Layout, ROWS};

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::flight) enum Filter {
    #[default]
    All,
    Places,
    Details,
    Replays,
}

impl Filter {
    pub const TABS: [Self; 4] = [Self::All, Self::Places, Self::Details, Self::Replays];
    pub fn name(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Places => "Places",
            Self::Details => "Details",
            Self::Replays => "Replays",
        }
    }
    pub fn matches(self, scene: Subject) -> bool {
        match self {
            Self::All => true,
            Self::Places => matches!(
                scene,
                Aviary | Street | Festival | Garden | Canal | Homecoming | Square | Opera
            ),
            Self::Details => scene != Square && !scene.is_replay(),
            Self::Replays => scene.is_replay(),
        }
    }
}

// Lead with the complete route and signature interactions. This is a display
// order, independent of the old bracket shortcuts and capture identifiers.
const ORDER: [Subject; Subject::ALL.len()] = [
    Moment,
    FirstNight,
    WindCarp,
    RiverBend,
    AwningWeaver,
    Opera,
    MoonRopes,
    RainGallery,
    SilkSpider,
    MovingSeam,
    Encore,
    LastDance,
    Mend,
    Sleeve,
    Feint,
    Inside,
    Wide,
    Bow,
    Homecoming,
    Aviary,
    Street,
    Festival,
    Garden,
    Canal,
    Square,
    Saint,
    Mask,
    Flock,
    Motion,
    Beetle,
    Pearl,
    LanternBoat,
    Mixed,
    SilkTurn,
    Guardian,
    Bell,
    Chime,
    Lantern,
    Tailor,
    Children,
    Spectators,
    Float,
    Carp,
    FreeFlight,
    BellPractice,
    Rival,
    Bats,
    Carry,
    Launch,
    Wingbeat,
    RoofRun,
    WaterRun,
    Recovery,
];

fn keywords(scene: Subject) -> &'static str {
    match scene {
        WindCarp => "silk canal dive trust fish lantern",
        Carp => "kite paper fish",
        Sleeve => "strike shoulder ox step melee",
        BellPractice => "interrupt rescue wave graze",
        Bats => "practice compare starling bell ox scout",
        Rival => "practice trial opponent follow echo empty hood collar",
        Feint => "group ox scout decoy flock",
        Recovery => "shatter break cracked mask miss retry recovery",
        RiverBend => "second outing silk canal carp scout feint curve turn reed lesson",
        AwningWeaver => "second outing silk canal spider sleeve thread knot lantern",
        Opera => "second outing hall sisters audience singer stage",
        MoonRopes => "second outing opera hall sisters catch loop silk stage",
        RainGallery => "opera race lantern boat rain fans rail time crossing",
        MovingSeam => "opera silk spider pearl keeper rematch timing retry recovery",
        SilkSpider => "opera silk spiders seam cradle needle anchor pearl feint",
        Encore => "opera encore second song sisters west east ropes stage moon performance",
        LastDance => "second outing finale ending square ox sisters children tailor steps bow card",
        Mend => "second outing ox rematch repair chip crack interrupt ceremony",
        Inside | Wide | Bow => "ox ceremony bell final",
        FirstNight => "chapter campaign story journey",
        Guardian | Festival => "guardian ox boss",
        Mixed => "flock beetles starlings",
        Beetle => "trust insect companion",
        Pearl => "spider silk opera wild companion pearl reel",
        LanternBoat => "crane skiff scull oar oarsman pilot boat lantern opera rain gallery",
        SilkTurn => "spiders anchor bank hold return recall starlings beetles silk flock colony",
        Spectators | Children => "crowd audience people",
        Saint | Motion => "dancer character cloak mask",
        WaterRun | RoofRun => "lantern race timed",
        Launch | Carry | Wingbeat => "flight style",
        _ => "",
    }
}

#[derive(Default)]
pub(in crate::flight) struct Gallery {
    pub study: super::study::Study,
    pub open: bool,
    pub tuning: bool,
    pub tailoring: bool,
    pub selected: usize,
    pub preset: Option<(bool, super::study::Tuning)>,
    pub notice: &'static str,
    pub typing: bool,
    pub filter: Filter,
    pub query: String,
    pub cursor: usize,
    pub start: usize,
    pub over: Option<Button>,
    pub dragging: bool,
    // An art-direction check lasts for this visit. Never persist it as a
    // Picture preference when the archive syncs on a redraw.
    pub effects: super::gpu::Effects,
    wheel: f32,
    results: Vec<Subject>,
}

impl Gallery {
    pub fn begin(&mut self, subject: Subject) {
        *self = Self {
            study: super::study::Study {
                grid: false,
                ..self.study
            },
            open: true,
            ..Self::default()
        };
        self.refresh();
        self.locate(subject);
    }
    pub fn results(&self) -> &[Subject] {
        &self.results
    }
    fn refresh(&mut self) {
        self.results.clear();
        for scene in ORDER {
            if self.filter.matches(scene)
                && (self.query.is_empty() || {
                    let haystack =
                        format!("{} {}", scene.name().to_ascii_lowercase(), keywords(scene));
                    self.query
                        .split_ascii_whitespace()
                        .all(|word| haystack.contains(word))
                })
            {
                // A detail can share every word of its title with a
                // replay's tags. Enter should still open the named work.
                if scene.name().eq_ignore_ascii_case(self.query.trim()) {
                    self.results.insert(0, scene);
                } else {
                    self.results.push(scene);
                }
            }
        }
        self.cursor = 0;
        self.start = 0;
        self.wheel = 0.;
        self.over = None;
    }
    fn locate(&mut self, subject: Subject) {
        if !self.results.contains(&subject) {
            self.filter = Filter::All;
            self.query.clear();
            self.refresh();
        }
        self.focus(self.results.iter().position(|s| *s == subject).unwrap_or(0));
    }
    fn focus(&mut self, cursor: usize) {
        self.cursor = cursor.min(self.results.len().saturating_sub(1));
        self.start = self
            .start
            .clamp((self.cursor + 1).saturating_sub(ROWS), self.cursor);
        self.over = None;
    }
    fn page(&mut self, delta: i32) {
        let limit = self.results.len().saturating_sub(ROWS);
        self.start = self.start.saturating_add_signed(delta as isize).min(limit);
        self.cursor = self.cursor.clamp(self.start, self.start + ROWS - 1);
        self.over = None;
    }
    fn rotate_filter(&mut self, delta: i32) {
        let index = (self.filter as i32 + delta).rem_euclid(Filter::TABS.len() as i32);
        self.filter = Filter::TABS[index as usize];
        self.refresh();
    }
    pub fn release(&mut self) {
        self.over = None;
        self.dragging = false;
        self.typing = false;
    }
}
