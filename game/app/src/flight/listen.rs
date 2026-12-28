//! The Sound check cursor. It only browses cues and never advances play.
use super::sound::Cue;

#[derive(Clone, Copy)]
pub(in crate::flight) struct AuditionState {
    pub index: usize,
    pub pan: i32,
    pub solo: bool,
    pub play: bool,
}
impl Default for AuditionState {
    fn default() -> Self {
        Self {
            index: Cue::Hoof as usize,
            pan: 0,
            solo: true,
            play: false,
        }
    }
}
impl AuditionState {
    // Jump points in the same sequence used for continuous browsing and
    // offline playback. The cue row can still step across every boundary.
    const SECTIONS: &[(Cue, &str)] = &[
        (Cue::Step, "Flight"),
        (Cue::Ring, "Chimes"),
        (Cue::Hoof, "Bell practice"),
        (Cue::Plant, "Bell Ox"),
        (Cue::Shell, "Gardens"),
        (Cue::Crack, "Mask & flight"),
        (Cue::Focus, "Menus"),
        (Cue::Jade, "Encounters"),
        (Cue::CarpDive, "Wind carp"),
        (Cue::Ticket, "Ferry & hall"),
        (Cue::Fold, "Water & silk"),
        (Cue::Bend, "Discoveries"),
        (Cue::RecallOpen, "Double turn"),
        (Cue::DanceJoin, "Last dance"),
    ];
    fn section(self) -> usize {
        Self::SECTIONS.partition_point(|&(cue, _)| cue as usize <= self.index) - 1
    }
    pub fn collection(self) -> &'static str {
        Self::SECTIONS[self.section()].1
    }
    pub fn jump(&mut self, dir: i32) {
        let next = (self.section() as i32 + dir).rem_euclid(Self::SECTIONS.len() as i32);
        self.index = Self::SECTIONS[next as usize].0 as usize;
        self.play = true;
    }
    pub fn cue(self) -> Cue {
        Cue::ALL[self.index]
    }
    pub fn select(&mut self, dir: i32) {
        self.index = (self.index as i32 + dir).rem_euclid(Cue::ALL.len() as i32) as usize;
        self.play = true;
    }
    pub fn description(self) -> &'static str {
        match self.cue() {
            Cue::Step => "Alternate feet strike the wet paving.",
            Cue::Jump => "The robe lifts as the foot leaves the ground.",
            Cue::Split => "The cloak opens into three groups.",
            Cue::Recall => "One breath calls the flock home.",
            Cue::WingFirst => "The first group reaches the collar.",
            Cue::WingSecond => "The second group answers a little higher.",
            Cue::WingHome => "The last group closes the collar.",
            Cue::Land => "All home. The drum lands with the first foot.",
            Cue::LightLand => "A light tap leaves room for the late wings.",
            Cue::Ring => "The opening note of the chime course.",
            Cue::Complete => "The final chime completes the phrase.",
            Cue::Reset => "The exercise starts over.",
            Cue::Hoof => "The second footfall carries more weight.",
            Cue::Graze => "A clipped rim leaves the bell loose.",
            Cue::Answer => "The returning flock rings the bronze bell.",
            Cue::Interrupt => "The hooves slide as the Ox checks its step.",
            Cue::Pulse => "A low wave rolls out across the stones.",
            Cue::Stumble => "The wave catches the Saint on the ground.",
            Cue::Strike => "One short sleeve strike rescues a graze.",
            Cue::Plant => "A hoof settles before the wave rolls out.",
            Cue::Lead => "The opening shoulder creaks under its bell.",
            Cue::Charge => "The yoke cuts a line down the street.",
            Cue::Sweep => "The far shoulder swings across your path.",
            Cue::Meet => "Both bells touch above the shared bow.",
            Cue::Shell => "The last plate clicks into your sleeve.",
            Cue::Close => "A shortcut makes the beetle fold shut.",
            Cue::Trust => "The beetle leaves the basin to join you.",
            Cue::Crack => "The mask breaks. Your discoveries stay.",
            Cue::Carry => "Air slides under the cloak as you call.",
            Cue::LaunchReady => "The cloak pulls taut. Release to launch.",
            Cue::Wingbeat => "Both wings drive the mask forward.",
            Cue::Focus => "The paper lifts under a new selection.",
            Cue::Confirm => "The seal settles on your choice.",
            Cue::Jade => "The mask catches jade above the awning.",
            Cue::ShellChime => "A returning beetle rings the white chime.",
            Cue::Check => "The sleeve catches the Ox mid-step.",
            Cue::Feint => "One group peels away from the flock.",
            Cue::CarpDive => "The wind carp dives towards the canal.",
            Cue::CarpTurn => "The carp turns to follow your feint.",
            Cue::CarpLantern => "The carp passes a lit lantern.",
            Cue::CarpLost => "The carp slips back into its orbit.",
            Cue::CarpTrust => "The wind carp chooses to stay close.",
            Cue::Ticket => "A paper ticket opens beside the ferry.",
            Cue::Singer => "The singer sends a phrase across the water.",
            Cue::Rope => "The wooden catch holds the first rope.",
            Cue::Moon => "The stage moon meets its reflection.",
            Cue::Fold => "The weaver taps the taut side of the silk.",
            Cue::Thread => "A rising string marks the opening.",
            Cue::Shoal => "The glass minnows part in two wakes.",
            Cue::Slack => "The thread slips loose. Try another line.",
            Cue::Spill => "A low wash sends the flock tumbling.",
            Cue::Bend => "The carp teaches a turn to the scout.",
            Cue::Mend => "A crack closes with a porcelain note.",
            Cue::Favor => "A new discovery fills the journal.",
            Cue::Boat => "An oar catches as the boat sets out.",
            Cue::FanLow => "Bamboo rings at the foot of the climb.",
            Cue::FanHigh => "The high fan answers above the rafters.",
            Cue::FanDive => "A falling note marks the dive to the rail.",
            Cue::Brace => "A waiting spider takes the thread.",
            Cue::RecallOpen => "Call the flock through the high bell.",
            Cue::LowCheck => "The sleeve catches the planted hoof.",
            Cue::SoloBell => "The charge stops on a single bell.",
            Cue::BatFold => "Bats fold their wings.",
            Cue::BatHome => "Bats tuck into the cloak.",
            Cue::Silk => "The ends of a torn seam sing together.",
            Cue::DanceJoin => "A fourth opens the dance.",
            Cue::DanceFirst => "The first step strikes the high drum.",
            Cue::DanceSecond => "The second step sounds the deeper drum.",
            Cue::OxEcho => "Two small feet and a bronze reply.",
            Cue::SquareEcho => "The beetles join the answering steps.",
            Cue::DanceLeap => "An open fifth rises with the cloak.",
            Cue::DanceHome => "Three notes climb back to the sleeve.",
            Cue::DanceBow => "The bells meet after the last reply.",
            Cue::DanceEnd => "A shell taps as the parade sets off.",
        }
    }
    pub fn name(self) -> &'static str {
        match self.cue() {
            Cue::Step => "Running step",
            Cue::Jump => "Jump",
            Cue::Split => "Scatter",
            Cue::Recall => "Recall",
            Cue::WingFirst => "First group",
            Cue::WingSecond => "Second group",
            Cue::WingHome => "Last group",
            Cue::Land => "Full landing",
            Cue::LightLand => "Early landing",
            Cue::Ring => "First chime",
            Cue::Complete => "Six chimes",
            Cue::Reset => "Reset",
            Cue::Hoof => "Two steps",
            Cue::Graze => "Loose bell",
            Cue::Answer => "Bell answer",
            Cue::Interrupt => "Interrupt",
            Cue::Pulse => "Low wave",
            Cue::Stumble => "Stumble",
            Cue::Strike => "Sleeve strike",
            Cue::Plant => "Hoof plant",
            Cue::Lead => "Yoke strain",
            Cue::Charge => "Charge",
            Cue::Sweep => "Far shoulder",
            Cue::Meet => "Bells meet",
            Cue::Shell => "Porcelain",
            Cue::Close => "Fold shut",
            Cue::Trust => "On the sleeve",
            Cue::Crack => "Mask break",
            Cue::Carry => "Carry",
            Cue::LaunchReady => "Launch ready",
            Cue::Wingbeat => "Wingbeat",
            Cue::Focus => "Paper tab",
            Cue::Confirm => "Seal",
            Cue::Jade => "Jade chime",
            Cue::ShellChime => "Shell chime",
            Cue::Check => "Sleeve check",
            Cue::Feint => "Feint",
            Cue::CarpDive => "Carp dive",
            Cue::CarpTurn => "Carp turn",
            Cue::CarpLantern => "Lantern pass",
            Cue::CarpLost => "Carp slips away",
            Cue::CarpTrust => "Carp trust",
            Cue::Ticket => "Ferry ticket",
            Cue::Singer => "Lost phrase",
            Cue::Rope => "Rope catch",
            Cue::Moon => "Whole moon",
            Cue::Fold => "Weaver tap",
            Cue::Thread => "Open thread",
            Cue::Shoal => "Glass shoal",
            Cue::Slack => "Slack line",
            Cue::Spill => "Spill",
            Cue::Bend => "River bend",
            Cue::Mend => "Mask mend",
            Cue::Favor => "Discovery",
            Cue::Boat => "Lantern boat",
            Cue::FanLow => "First fan",
            Cue::FanHigh => "High fan",
            Cue::FanDive => "Diving fan",
            Cue::Brace => "Pearl pin",
            Cue::RecallOpen => "Recall opening",
            Cue::LowCheck => "Low check",
            Cue::SoloBell => "Solo bell",
            Cue::BatFold => "Fold",
            Cue::BatHome => "Velvet",
            Cue::Silk => "Silk spiders",
            Cue::DanceJoin => "Join the ring",
            Cue::DanceFirst => "First sole",
            Cue::DanceSecond => "Second sole",
            Cue::OxEcho => "Ox and children",
            Cue::SquareEcho => "Whole square",
            Cue::DanceLeap => "Lift the flock",
            Cue::DanceHome => "Three replies",
            Cue::DanceBow => "Shared bow",
            Cue::DanceEnd => "Walk away",
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_collection_starts_on_its_own_cue_and_wraps_both_ways() {
        let mut p = AuditionState {
            index: 0,
            ..Default::default()
        };
        for &(cue, name) in AuditionState::SECTIONS {
            assert_eq!((p.cue(), p.collection()), (cue, name));
            p.jump(1);
            p.jump(-1);
            assert_eq!(p.cue(), cue);
            p.jump(1);
        }
        assert_eq!(p.index, 0);
    }
    #[test]
    fn every_cue_has_one_stop_and_an_unambiguous_name() {
        let mut preview = AuditionState::default();
        let initial = preview.cue();
        let mut names = std::collections::HashSet::new();
        for _ in &Cue::ALL {
            assert!(names.insert(preview.name()));
            assert_eq!(preview.index, preview.cue() as usize);
            preview.select(1);
        }
        assert_eq!(initial, preview.cue());
        preview.select(-1);
        preview.select(1);
        assert_eq!(initial, preview.cue());
    }
}
