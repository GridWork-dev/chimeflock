//! The words for what the rules ask of the player.
use cf_gameplay::flight::journey::{Objective, opera::Adjustment};

/// The action and the line under it.
pub(super) fn words(objective: Objective) -> (&'static str, &'static str) {
    match objective {
        Objective::WindowSings => ("The window sings", "A new phrase follows the ferry"),
        Objective::RecallThroughStrip => {
            ("Bank back and recall", "Bring the scout through the strip")
        }
        Objective::SkimUnderBridge => (
            "Skim under the bridge",
            "Bank back before calling the scout",
        ),
        Objective::SendPastWindow => ("Send past the window", "Fly low by the west pier and feint"),
        Objective::PatchedFish => (
            "A patched paper fish",
            "The child sent a knot to the Aviary",
        ),
        Objective::WaitForTail => ("Wait for the tail", "Watch the water across the steps"),
        Objective::LiftPaperFish => ("Lift the paper fish", "Lead the carp low by the west steps"),
        Objective::LeadCarpThroughLamps => {
            ("Lead the wind carp", "Pass between both pairs of lamps")
        }
        Objective::BefriendCarp => ("Befriend the carp", "Feint into the dive, then lead it"),
        Objective::LanternFree => ("The lantern is free", "A silk mantle waits at the Aviary"),
        Objective::MeetFerryman => (
            "Meet the ferryman",
            "Find the square lamp at the north quay",
        ),
        Objective::FlyUnderEave => (
            "Fly under the eave",
            "Follow the cloth east at bridge height",
        ),
        Objective::BankAtSign => ("Bank left at the sign", "Climb across the hanging pennant"),
        Objective::LandRunning => ("Land running", "Keep moving onto the lit tiles"),
        Objective::RideCrossing => (
            "Ride the high crossing",
            "Follow the wind to the square lamp",
        ),
        Objective::RetryFromCrown => ("Try from the crown", "Launch east along the bridge deck"),
        Objective::TakeCrossing => (
            "Take the high crossing",
            "Launch from the tiles towards the ferry",
        ),
        Objective::LandOnBridge => ("Land on the bridge", "Launch east between the rails"),
        Objective::GatherOnWalk => ("Gather on the walk", "Wait for the next loose thread"),
        Objective::CallThroughKnot => (
            "Call through the knot",
            "A returning group frees the lantern",
        ),
        Objective::LaunchUnderHem => (
            "Launch under the hem",
            "Let the turn carry you past the knot",
        ),
        Objective::TakeOpenSide => ("Take the open side", "Bank low through the rising hem"),
        Objective::WaitForSnap => ("Wait for the snap", "Take the other side on the second tap"),
        Objective::FeintToPost => (
            "Feint to the far post",
            "Turn its feet before the second tap",
        ),
        Objective::MeetFoot => ("Meet the foot", "Strike beside the foot, then launch"),
        Objective::WatchWeaver => ("Watch the weaver", "Meet tap two or feint to the far post"),
        Objective::WatchCarp => ("Watch the wind carp", "Fly low and wait for the dive"),
        Objective::TurnCarp => ("Turn the carp", "Fly low and feint toward its dive"),
        Objective::LeadCarp => ("Lead the carp", "Fly low between the paired lamps"),
        Objective::RecallFirstScout => (
            "Recall the first scout",
            "Launch again beside the last lamps",
        ),
        Objective::ReturnToLamps => (
            "Return to the last lamps",
            "Watch the carp turn around the reed",
        ),
        Objective::BendFromLamps => (
            "Bend from the last lamps",
            "Hold a feint, steer aside, release then recall",
        ),
        Objective::CatchScore => (
            "Catch the lost score",
            "Recall through the paper as it rises",
        ),
        Objective::ClimbPage => ("Climb across the page", "Beat the two wakes to the score"),
        Objective::SkimShoal => ("Skim the shoal", "Fly low through the white wakes"),
        Objective::WaveFan => (
            "Climb through the wave fan",
            "Fly through the bright face of the fan",
        ),
        Objective::CraneFan => (
            "Bank through the crane fan",
            "Fly through the bright face of the fan",
        ),
        Objective::PearlFan => (
            "Dive through the pearl fan",
            "Fly through the bright face of the fan",
        ),
        Objective::BeatBoat => (
            "Beat the lantern boat",
            "Launch to start. Climb through the wave fan",
        ),
        Objective::DropOntoRail => (
            "Drop onto the west rail",
            "Hold this line to land on the carpet",
        ),
        Objective::LandOnRail => (
            "Land on the west rail",
            "Steer onto the carpet before the boat arrives",
        ),
        Objective::FlyOverCarpet => ("Fly over the carpet", "Drop when the flag turns jade"),
        Objective::MovingSeam => (
            "The moving seam",
            "Send a scout or leave the cradle to cancel",
        ),
        Objective::WatchSpider => ("Watch the silk spider", "Let the scout reach the pearl"),
        Objective::DrawSilk => (
            "Draw the silk left",
            "Keep the scout out and fly to the far tassel",
        ),
        Objective::CloseSeam => ("Close the seam", "Keep the mask on the far side"),
        Objective::RaceBoat => ("Race the lantern boat", "Land on the gold fan by the doors"),
        Objective::MeetSpider => (
            "Meet the silk spider",
            "Hover in the pearl cradle above the glass",
        ),
        Objective::Encore => ("An encore for two", "Meet the sisters in the front row"),
        Objective::PullEast => (
            "Pull the east loop",
            "Hover five metres back. Send through the loop",
        ),
        Objective::PullWest => (
            "Pull the west loop",
            "Hover five metres back. Send through the loop",
        ),
        Objective::RecallThroughLoop => (
            "Recall through the loop",
            "Let the mask drop as the flock returns",
        ),
        Objective::LearnBendFirst => (
            "A bend in the glass",
            "Learn River bend from the canal carp",
        ),
        Objective::TurnVanes => ("Turn three vanes", "Hold Feint, steer right, release Feint"),
        Objective::FindGlassCase => (
            "Find the glass case",
            "Hover on the blue ring facing the stage",
        ),
        Objective::MeetSisters => (
            "Meet the sisters",
            "Walk to the front row to speak with them",
        ),
        Objective::TakeSistersHome => (
            "Take the sisters home",
            "Board by the lamp at the back of the hall",
        ),
        Objective::BoardFerry => ("Board the ferry", "Look for the square lamp at the back"),
        Objective::PullEastAgain(a) => ("Pull the east loop", correction(a)),
        Objective::PullWestAgain(a) => ("Pull the west loop", correction(a)),
        Objective::AdjustReturn(a) => ("Adjust the return", correction(a)),
    }
}

pub(super) fn correction(adjustment: Adjustment) -> &'static str {
    match adjustment {
        Adjustment::Near => "Wait for the scout to pass",
        Adjustment::Room => "Back away from the loop",
        Adjustment::Steady => "Ease off the steering to check the return",
        Adjustment::Low => "Back up and aim higher",
        Adjustment::High => "Aim below the top cord",
        Adjustment::Wide => "Line up with the centre",
    }
}

#[cfg(test)]
mod tests;
