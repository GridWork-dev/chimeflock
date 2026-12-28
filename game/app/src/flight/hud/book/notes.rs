//! Authored notes are a lens on earned facts. They never grant a reward.
use super::*;
#[cfg(test)]
use cf_gameplay::flight::Species;

pub(super) fn quest(p: Progress, l: Lead) -> (&'static str, &'static str, &'static str) {
    use Lead::*;
    let done = done(p, l);
    let (head, story, action) = match l {
        Story if !p.fitted => (
            "Gather the stray",
            "The tailor has sewn a flock into a cloak. One bird is still waiting above the sill.",
            "Slip beyond the last bird, then recall.",
        ),
        Story if !p.through => (
            "Through the float",
            "The children are playing at the edge of the procession. Follow their steps into Lantern Street.",
            "Slip low through the tear in the paper.",
        ),
        Story if !p.opened() => (
            "A dance with the Ox",
            "The bells hang from opposite shoulders. Answer the charge and cross the sweep in a single pass.",
            "Bring the flock back through the lit bell.",
        ),
        Story if !p.trusted => (
            "In the gardens",
            "The procession leaves a way through. Porcelain beetles keep to the outside of the garden path.",
            "Keep pace with the beetle as it turns.",
        ),
        Story if !p.finished && !p.mixed() => (
            "Two kinds of wing",
            "A short turn for starlings, a wide turn for beetles. The tailor wants to see both in one flock.",
            "At the Aviary, open Colony and change one group.",
        ),
        Story if !p.finished => (
            "Two paths, one call",
            "The tailor has hung paper ribbons beside the perch. A single wing can cut the paper on its way home.",
            "Fly past a ribbon and recall your mixed flock through it.",
        ),
        Story => match p.outing.chapter {
            Chapter::Start => (
                "A square lamp",
                "A ferryman waits at the north quay. He has kept a ticket with a familiar seal.",
                "Speak to the ferryman by the square lamp.",
            ),
            Chapter::Ticket => (
                "The singer's last stop",
                "He knows my seal. He says I promised to bring the singer back. The tailor only made this cloak tonight.",
                "Cross Silk Canal to the bench on the garden steps.",
            ),
            Chapter::Landing if p.place == Place::Opera => (
                "Two voices in the hall",
                "Two sisters face each other across the flooded stage. They recognize the sleeve from the empty seat.",
                "Walk to the front row and speak to the sisters.",
            ),
            Chapter::Landing => (
                "A matching ticket",
                "A second ticket lies on the empty seat, tucked into a sleeve cut to my size. Both tickets have a half-moon punched out.",
                "Board the boat beside the garden steps.",
            ),
            Chapter::Audience => (
                "The first rope",
                "Two sisters sing from opposite ends of a flooded stage. Between them the other half of the moon lies in the water.",
                "Send a scout through the high loop on the right, then recall.",
            ),
            Chapter::East => (
                "The second rope",
                "One end of the painted moon rests on the water. The first rope will hold while I find the second.",
                "Send a scout through the low loop on the left, then recall.",
            ),
            Chapter::Moon if p.place != Place::Opera => (
                "Two seats on the ferry",
                "The sisters are still waiting by the stage. The square lamp marks the boat at the back of the hall.",
                "Return to the Drowned Opera and take the sisters home.",
            ),
            Chapter::Moon => (
                "A moon made whole",
                "As the two halves touch, the sisters finish the phrase together. The square lamp is lit again.",
                "Board the ferry at the back of the hall.",
            ),
            Chapter::Home if done => (
                "A promise kept",
                "The whole square knows the two steps now.",
                "Visit the sisters again or take a side path.",
            ),
            Chapter::Home => (
                "Two voices home",
                "From the far bank the ferryman hears two voices where he expected one. He pockets both tickets and asks the way to Festival Square.",
                "Step into the lit ring in front of the Ox and strike to join.",
            ),
        },
        Carp if done => (
            "River bend",
            "A dip of the fin, a turn of the wrist. I can lead a group around a corner before calling it home.",
            "Try a tighter bend at the Aviary.",
        ),
        Carp => (
            "Learn River bend",
            "A carp swims against the current of lanterns. Turn its dive with a feint and guide it low through both pairs of lamps.",
            "From the last pair, bend a scout to the reed and recall.",
        ),
        Song if done => (
            "A voice on the river",
            "The shutters stay open. A new phrase joins the crossing each time the ferry leaves.",
            "Listen for the voice beneath the bridge.",
        ),
        Song => (
            "The silent window",
            "There is someone singing in the reflection under the bridge. The window above it is shut.",
            "Feint past the paper, skim underneath and call back.",
        ),
        Fish if done => (
            "A crooked knot",
            "The patched fish is flying again, its tail tied with the same cord as my new sash.",
            "Find the knot in Wardrobe.",
        ),
        Fish => (
            "The wrong bank",
            "A child keeps sending a paper fish into the wind. A friend under the water might give it a lift.",
            "Lead a trusting carp low past the child. Watch the far bank.",
        ),
        Roof if done => (
            "The upper crossing",
            "The shutters swing free. The wind now carries me from the lit tiles to the ferry.",
            "Launch west from the balcony.",
        ),
        Roof => (
            "The line above the market",
            "The pennant is almost within reach from the bridge. The lower awning catches a missed turn.",
            "Fly east off the crown. Bank left at the sign. Land running.",
        ),
        Weaver if done => (
            "The last thread",
            "The lantern hangs clear of the silk. The weaver has left a length of shimmering cloth.",
            "Find the new mantle in Wardrobe.",
        ),
        Weaver => (
            "A light in the silk",
            "The weaver taps twice before the fold falls. Meet the second step on foot or draw it away with a feint.",
            "Fly beneath the raised hem and call through the knot.",
        ),
        Score if done => (
            "A dry page",
            "The sisters have slid a fragile page onto the balcony rail, above the flood.",
            "Look for it over the left aisle.",
        ),
        Score => (
            "A page under water",
            "The glass minnows have a second wake that follows a beat late. Only the first one breaks the surface.",
            "Skim the shoal, climb over the page and call through it.",
        ),
        Secret if done => (
            "The prompter's box",
            "Three vanes stir behind the glass. A hidden seat looks straight across the water to the stage.",
            "Visit the right aisle to see the opening.",
        ),
        Secret if !p.outing.curve => (
            "Three vanes",
            "A little case by the right aisle. The vanes turn a corner that a straight line cannot follow.",
            "Learn River bend from the wind carp first.",
        ),
        Secret => (
            "Three vanes",
            "Hover on the blue ring facing the stage. Send a group along the glass and turn it at the corner.",
            "Hold a feint, steer right and release the feint.",
        ),
        Ox if done => (
            "The high sweep",
            "The Ox has learned my favorite line. It still bows when I get the better of it.",
            "Offer another dance at the gold circle.",
        ),
        Ox => (
            "A quicker step",
            "The Ox is watching which way I run. It cuts off a familiar retreat and hesitates over a repeated trick.",
            "Invite it at the gold circle in Festival Square.",
        ),
        Race if done => (
            "A dry landing",
            "The oarsman blames the current. He has already turned the boat around.",
            "Return to the gold fan for another race.",
        ),
        Race => (
            "Faster than a reflection",
            "The oarsman knows a shortcut through the flooded stalls. He says I can take the roof.",
            "Start at the gold fan. Cross three fans and land on the west rail before the boat reaches the stage.",
        ),
        Silk if done => (
            "A new thread",
            "When I turn, the spiders brace where I was. One call draws them home along the thread.",
            "Fit spiders at the Aviary. Hover in the cradle and invite the keeper to a rematch.",
        ),
        Silk => (
            "A stitch in the air",
            "Above the glass a spider is trying to join two torn halves of a curtain. It needs someone to hold the other end.",
            "Hover in the cradle. Face the pearl and tap Feint. Fly to the tassel and recall when it turns jade.",
        ),
        Encore if done => (
            "Two shadows",
            "From the front row, the stagehand sang the verse her sister usually takes. Neither quite managed to keep a straight face.",
            "Speak to the sisters to put the moon up again.",
        ),
        Encore => (
            "The understudy",
            "Tonight the stagehand wants to sing. Her sister has promised to take the ropes, if someone will help.",
            "Visit the front row. Pull the low west loop before the high east loop.",
        ),
    };
    // A remote lead keeps its story, but the instruction always starts
    // with the crossing the player can reach from the current district.
    (head, story, passage(p, l).unwrap_or(action))
}

// A reminder is narrative only. It must never compete with the pinned
// detour for the flag, the next action or the flight marker.
pub(super) fn waiting(p: Progress) -> Option<&'static str> {
    if p.outing.pin == Lead::Story || done(p, Lead::Story) {
        return None;
    }
    Some(match p.outing.chapter {
        _ if !p.trusted => "The tailor is waiting for the beetles.",
        _ if !p.finished => "The tailor is waiting for a mixed flock.",
        Chapter::Start => "A ferryman waits by the square lamp.",
        Chapter::Ticket | Chapter::Landing => "I promised to bring the singer home.",
        Chapter::Home => "Festival Square is waiting for one last dance.",
        _ => "I promised to bring the sisters home.",
    })
}

pub(super) fn goal(p: Progress, lead: Lead) -> &'static str {
    match lead {
        Lead::Story if !p.fitted => "The tailor's stray",
        Lead::Story if !p.through => "The lantern float",
        Lead::Story if !p.opened() => "The Bell Ox",
        Lead::Story if !p.trusted => "The porcelain beetle",
        Lead::Story if !p.finished && !p.mixed() => "The tailor's perch",
        Lead::Story if !p.finished => "The hanging ribbons",
        Lead::Story => match p.outing.chapter {
            Chapter::Start => "The ferryman",
            Chapter::Ticket => "The singer's seat",
            Chapter::Landing => "The sisters",
            Chapter::Audience => "The high loop",
            Chapter::East => "The low loop",
            Chapter::Home if dance_due(p) => "One last dance",
            Chapter::Moon | Chapter::Home => "The sisters' ferry",
        },
        Lead::Secret if !p.outing.curve => "The wind carp",
        Lead::Song => "The silent window",
        Lead::Fish => "The child's paper fish",
        Lead::Secret => "The glass vanes",
        Lead::Ox => "The Bell Ox",
        Lead::Race => "The lantern boat",
        Lead::Silk => "The silk spider",
        Lead::Encore => "The front row",
        _ => title(p, lead),
    }
}

pub(super) fn place(p: Progress, place: Place) -> &'static str {
    match place {
        Place::Aviary => "The tailor, the perch and the practice ribbons.",
        Place::Street => "A moving procession with a gap in its side.",
        Place::Square if dance_due(p) => "Everyone is gathering for one last dance.",
        Place::Square if p.outing.danced => "The whole square danced here. The Ox still will.",
        Place::Square if p.opened() => "The Ox waits by the gold circle for a rematch.",
        Place::Square => "The festival guardian carries twin bells.",
        Place::Garden => "Porcelain beetles patrol the bank.",
        Place::Canal if !p.finished => "The bridge has a low arch and a high crown.",
        Place::Canal => match p.outing.chapter {
            Chapter::Start => "A square lamp marks the north quay.",
            Chapter::Ticket => "A sleeve lies on the empty seat.",
            _ => "The dock is just past the empty bench.",
        },
        Place::Opera if p.outing.chapter < Chapter::Landing => {
            "A distant song carries over the canal."
        }
        Place::Opera => "A square lamp marks the back of the hall.",
    }
}

pub(super) const SLOTS: [&str; 4] = ["Mask", "Mantle", "Sash", "Dye"];
pub(super) const LOOKS: [[&str; 3]; 4] = [
    ["Moon porcelain", "Gold seams", "Carp fins"],
    ["Ink feathers", "Porcelain tips", "Woven silk"],
    ["Scarlet ribbon", "Bell knot", "Child's cord"],
    ["Midnight", "Persimmon", "Plum"],
];
pub(super) fn thread(p: Progress, row: usize) -> &'static str {
    match row {
        0 if !p.opened() => "Bow with the Ox to earn Gold seams.",
        0 if !p.outing.curve => "Learn River bend to earn Carp fins.",
        1 if !p.trusted => "Befriend the beetle for Porcelain tips.",
        1 if !p.outing.weaver => "Free the woven lantern for Woven silk.",
        2 if !p.opened() => "Bow with the Ox to earn the Bell knot.",
        2 if !p.outing.fish => "Help the child to earn the Child's cord.",
        3 if !p.opened() => "Bow with the Ox to earn Persimmon.",
        3 if p.outing.chapter < Chapter::Moon => "Lower the stage moon to earn Plum.",
        0 => "All masks earned.",
        1 => "All mantles earned.",
        2 => "All sashes earned.",
        _ => "All dyes earned.",
    }
}

pub(super) const MOVES: [&str; 6] = [
    "Launch",
    "Recall",
    "Sleeve check",
    "Feint",
    "River bend",
    "Mask mend",
];
pub(super) fn lesson(p: Progress, index: usize, tight: bool) -> (&'static str, &'static str) {
    match index {
        0 => (
            "Into the air",
            "Tap to take flight. For more speed, hold until the collar opens and release. Carry the line all the way to the ground.",
        ),
        1 => (
            "One call for every wing",
            "Pass a bell and call the flock back through it. Keep turning to shape the return. Stay aloft for the last wing to stop a charge.",
        ),
        2 => (
            "Around the shoulder",
            "With all three groups home, meet the planted foot as it drops. Launch immediately to ride the turn, then steer out of it.",
        ),
        3 => (
            "Send a single group",
            "In flight, tap to send the last group ahead. The Ox may turn its charge toward it. Recall brings all three back.",
        ),
        4 if !p.outing.curve => (
            "Learn from the carp",
            "Turn a dive with a feint. Lead the carp through both pairs of lanterns. From the last pair, bend a scout to the reed and call.",
        ),
        4 if tight => (
            "Tight bend",
            "Hold the feint for a longer beat and steer sideways. Release to turn the group on a short arc. A quick tap still sends it straight.",
        ),
        4 => (
            "Wide bend",
            "Hold a feint and steer to one side. Release to send a group around a broad corner. A quick tap still sends it straight.",
        ),
        _ if !p.finished => (
            "A lesson at home",
            "Return to the tailor with a mixed flock. Show what the birds and beetles can do together at the hanging ribbons.",
        ),
        _ => (
            "One repair per ceremony",
            "During a rematch, ring the leading bell cleanly. Stay airborne for the last wing to interrupt the charge. One crack closes. A final hit still breaks the mask.",
        ),
    }
}

#[test]
fn the_first_night_journal_leads_out_of_the_canal_then_explains_the_mixed_return() {
    use cf_gameplay::flight::ceremony::Lesson;
    let mut p = Progress {
        place: Place::Canal,
        fitted: true,
        through: true,
        lesson: Lesson::Final,
        wins: 1,
        ..Default::default()
    };
    for trusted in [false, true] {
        p.trusted = trusted;
        for upstream in [false, true] {
            p.upstream = upstream;
            assert!(p.valid());
            let step = quest(p, Lead::Story).2;
            let destination = if trusted {
                "north arch to the Aviary"
            } else {
                "south arch to the gardens"
            };
            assert!(step.contains(destination), "{step}");
        }
    }
    p.place = Place::Aviary;
    p.upstream = false;
    assert!(quest(p, Lead::Story).2.contains("open Colony"));
    p.groups[0] = Species::Beetle;
    assert!(quest(p, Lead::Story).2.contains("ribbon"));
}

#[test]
fn the_journal_keeps_the_rope_but_gives_the_next_local_step_on_resume() {
    use cf_gameplay::flight::{ceremony::Lesson, journey::Outing};
    for (chapter, next) in [
        (Chapter::Audience, "high loop"),
        (Chapter::East, "low loop"),
        (Chapter::Moon, "back of the hall"),
    ] {
        for place in [Place::Aviary, Place::Canal, Place::Opera] {
            let p = Progress {
                place,
                fitted: true,
                through: true,
                lesson: Lesson::Final,
                wins: 1,
                trusted: true,
                finished: true,
                outing: Outing {
                    chapter,
                    ..Default::default()
                },
                ..Default::default()
            };
            assert!(p.valid());
            let (title, _, action) = quest(p, Lead::Story);
            let expected = match place {
                Place::Aviary => "green arch",
                Place::Canal => "garden steps",
                _ => next,
            };
            assert!(action.contains(expected), "{place:?} {chapter:?}: {action}");
            if place == Place::Opera && chapter != Chapter::Moon {
                assert!(
                    action.contains("scout") && action.contains("recall"),
                    "{action}"
                );
            }
            if chapter == Chapter::East {
                assert_eq!(title, "The second rope");
            }
        }
    }
}
