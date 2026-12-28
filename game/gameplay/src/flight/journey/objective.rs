//! What the rules ask the player to do next, as values. The client owns
//! the words.
use super::opera::Adjustment;

macro_rules! objectives {
    ($($name:ident,)*) => {
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub enum Objective {
            $($name,)*
            /// The last east pull missed for this reason.
            PullEastAgain(Adjustment),
            /// The last west pull missed for this reason.
            PullWestAgain(Adjustment),
            /// The held return would miss for this reason.
            AdjustReturn(Adjustment),
        }

        impl Objective {
            /// Every value, so wording can be checked as a whole.
            pub fn all() -> impl Iterator<Item = Self> {
                let by_reason: [fn(Adjustment) -> Self; 3] =
                    [Self::PullEastAgain, Self::PullWestAgain, Self::AdjustReturn];
                [$(Self::$name,)*].into_iter().chain(
                    by_reason
                        .into_iter()
                        .flat_map(|make| Adjustment::ALL.map(make)),
                )
            }
        }
    };
}

objectives! {
    WindowSings,
    RecallThroughStrip,
    SkimUnderBridge,
    SendPastWindow,
    PatchedFish,
    WaitForTail,
    LiftPaperFish,
    LeadCarpThroughLamps,
    BefriendCarp,
    LanternFree,
    MeetFerryman,
    FlyUnderEave,
    BankAtSign,
    LandRunning,
    RideCrossing,
    RetryFromCrown,
    TakeCrossing,
    LandOnBridge,
    GatherOnWalk,
    CallThroughKnot,
    LaunchUnderHem,
    TakeOpenSide,
    WaitForSnap,
    FeintToPost,
    MeetFoot,
    WatchWeaver,
    WatchCarp,
    TurnCarp,
    LeadCarp,
    RecallFirstScout,
    ReturnToLamps,
    BendFromLamps,
    CatchScore,
    ClimbPage,
    SkimShoal,
    WaveFan,
    CraneFan,
    PearlFan,
    BeatBoat,
    DropOntoRail,
    LandOnRail,
    FlyOverCarpet,
    MovingSeam,
    WatchSpider,
    DrawSilk,
    CloseSeam,
    RaceBoat,
    MeetSpider,
    Encore,
    PullEast,
    PullWest,
    RecallThroughLoop,
    LearnBendFirst,
    TurnVanes,
    FindGlassCase,
    MeetSisters,
    TakeSistersHome,
    BoardFerry,
}
