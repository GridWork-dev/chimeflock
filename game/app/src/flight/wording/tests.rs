use super::*;

/// In the order of `Objective::all`.
const SENTENCES: &[(&str, &str)] = &[
    ("The window sings", "A new phrase follows the ferry"),
    ("Bank back and recall", "Bring the scout through the strip"),
    (
        "Skim under the bridge",
        "Bank back before calling the scout",
    ),
    ("Send past the window", "Fly low by the west pier and feint"),
    (
        "A patched paper fish",
        "The child sent a knot to the Aviary",
    ),
    ("Wait for the tail", "Watch the water across the steps"),
    ("Lift the paper fish", "Lead the carp low by the west steps"),
    ("Lead the wind carp", "Pass between both pairs of lamps"),
    ("Befriend the carp", "Feint into the dive, then lead it"),
    ("The lantern is free", "A silk mantle waits at the Aviary"),
    (
        "Meet the ferryman",
        "Find the square lamp at the north quay",
    ),
    (
        "Fly under the eave",
        "Follow the cloth east at bridge height",
    ),
    ("Bank left at the sign", "Climb across the hanging pennant"),
    ("Land running", "Keep moving onto the lit tiles"),
    (
        "Ride the high crossing",
        "Follow the wind to the square lamp",
    ),
    ("Try from the crown", "Launch east along the bridge deck"),
    (
        "Take the high crossing",
        "Launch from the tiles towards the ferry",
    ),
    ("Land on the bridge", "Launch east between the rails"),
    ("Gather on the walk", "Wait for the next loose thread"),
    (
        "Call through the knot",
        "A returning group frees the lantern",
    ),
    (
        "Launch under the hem",
        "Let the turn carry you past the knot",
    ),
    ("Take the open side", "Bank low through the rising hem"),
    ("Wait for the snap", "Take the other side on the second tap"),
    (
        "Feint to the far post",
        "Turn its feet before the second tap",
    ),
    ("Meet the foot", "Strike beside the foot, then launch"),
    ("Watch the weaver", "Meet tap two or feint to the far post"),
    ("Watch the wind carp", "Fly low and wait for the dive"),
    ("Turn the carp", "Fly low and feint toward its dive"),
    ("Lead the carp", "Fly low between the paired lamps"),
    (
        "Recall the first scout",
        "Launch again beside the last lamps",
    ),
    (
        "Return to the last lamps",
        "Watch the carp turn around the reed",
    ),
    (
        "Bend from the last lamps",
        "Hold a feint, steer aside, release then recall",
    ),
    (
        "Catch the lost score",
        "Recall through the paper as it rises",
    ),
    ("Climb across the page", "Beat the two wakes to the score"),
    ("Skim the shoal", "Fly low through the white wakes"),
    (
        "Climb through the wave fan",
        "Fly through the bright face of the fan",
    ),
    (
        "Bank through the crane fan",
        "Fly through the bright face of the fan",
    ),
    (
        "Dive through the pearl fan",
        "Fly through the bright face of the fan",
    ),
    (
        "Beat the lantern boat",
        "Launch to start. Climb through the wave fan",
    ),
    (
        "Drop onto the west rail",
        "Hold this line to land on the carpet",
    ),
    (
        "Land on the west rail",
        "Steer onto the carpet before the boat arrives",
    ),
    ("Fly over the carpet", "Drop when the flag turns jade"),
    (
        "The moving seam",
        "Send a scout or leave the cradle to cancel",
    ),
    ("Watch the silk spider", "Let the scout reach the pearl"),
    (
        "Draw the silk left",
        "Keep the scout out and fly to the far tassel",
    ),
    ("Close the seam", "Keep the mask on the far side"),
    ("Race the lantern boat", "Land on the gold fan by the doors"),
    (
        "Meet the silk spider",
        "Hover in the pearl cradle above the glass",
    ),
    ("An encore for two", "Meet the sisters in the front row"),
    (
        "Pull the east loop",
        "Hover five metres back. Send through the loop",
    ),
    (
        "Pull the west loop",
        "Hover five metres back. Send through the loop",
    ),
    (
        "Recall through the loop",
        "Let the mask drop as the flock returns",
    ),
    (
        "A bend in the glass",
        "Learn River bend from the canal carp",
    ),
    ("Turn three vanes", "Hold Feint, steer right, release Feint"),
    (
        "Find the glass case",
        "Hover on the blue ring facing the stage",
    ),
    (
        "Meet the sisters",
        "Walk to the front row to speak with them",
    ),
    (
        "Take the sisters home",
        "Board by the lamp at the back of the hall",
    ),
    ("Board the ferry", "Look for the square lamp at the back"),
    ("Pull the east loop", "Wait for the scout to pass"),
    ("Pull the east loop", "Back away from the loop"),
    (
        "Pull the east loop",
        "Ease off the steering to check the return",
    ),
    ("Pull the east loop", "Back up and aim higher"),
    ("Pull the east loop", "Aim below the top cord"),
    ("Pull the east loop", "Line up with the centre"),
    ("Pull the west loop", "Wait for the scout to pass"),
    ("Pull the west loop", "Back away from the loop"),
    (
        "Pull the west loop",
        "Ease off the steering to check the return",
    ),
    ("Pull the west loop", "Back up and aim higher"),
    ("Pull the west loop", "Aim below the top cord"),
    ("Pull the west loop", "Line up with the centre"),
    ("Adjust the return", "Wait for the scout to pass"),
    ("Adjust the return", "Back away from the loop"),
    (
        "Adjust the return",
        "Ease off the steering to check the return",
    ),
    ("Adjust the return", "Back up and aim higher"),
    ("Adjust the return", "Aim below the top cord"),
    ("Adjust the return", "Line up with the centre"),
];

#[test]
fn every_goal_keeps_its_words() {
    assert_eq!(Objective::all().map(words).collect::<Vec<_>>(), SENTENCES);
}

#[test]
fn every_correction_keeps_its_words() {
    assert_eq!(
        Adjustment::ALL.map(correction),
        [
            "Wait for the scout to pass",
            "Back away from the loop",
            "Ease off the steering to check the return",
            "Back up and aim higher",
            "Aim below the top cord",
            "Line up with the centre",
        ]
    );
}
