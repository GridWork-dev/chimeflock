//! The map, quest ticket and Continue describe the same saved journey.
//! A passage is the next local step, even if the goal is several stops away.
use super::{Chapter, Lead, Place, Progress, dance_due, done, tracked_quest};
use cf_gameplay::flight::ceremony::Lesson;

pub(in crate::flight) fn destination(p: Progress, lead: Lead) -> Place {
    match lead {
        Lead::Ox => Place::Square,
        Lead::Secret if !p.outing.curve => Place::Canal,
        Lead::Score | Lead::Secret | Lead::Race | Lead::Silk | Lead::Encore => Place::Opera,
        Lead::Story if p.finished => match p.outing.chapter {
            Chapter::Start | Chapter::Ticket => Place::Canal,
            Chapter::Landing | Chapter::Audience | Chapter::East | Chapter::Moon => Place::Opera,
            Chapter::Home if dance_due(p) => Place::Square,
            Chapter::Home => Place::Canal,
        },
        Lead::Story if !p.fitted || p.trusted => Place::Aviary,
        Lead::Story if !p.through => Place::Street,
        Lead::Story if !p.opened() => Place::Square,
        Lead::Story => Place::Garden,
        _ => Place::Canal,
    }
}
// The pin names the eventual goal. Describe only the first crossing from
// this district, including the return route around the one-way procession.
pub(in crate::flight) fn passage(p: Progress, lead: Lead) -> Option<&'static str> {
    let goal = destination(p, lead);
    if done(p, lead) || goal == p.place {
        return None;
    }
    Some(match p.place {
        Place::Aviary if p.opened() && goal != Place::Square => {
            "Take the green arch to Silk Canal."
        }
        Place::Aviary => "Take the gold arch to Lantern Street.",
        Place::Street => "Take the gold arch to Festival Square.",
        Place::Square => "Take the north arch to Porcelain Gardens.",
        Place::Garden => "Take the north arch to Silk Canal.",
        Place::Canal if goal == Place::Garden => "Take the south arch to the gardens.",
        Place::Canal if goal == Place::Opera => "Board the ferry by the garden steps.",
        Place::Canal => "Take the north arch to the Aviary.",
        Place::Opera => "Take the ferry back to Silk Canal.",
    })
}

pub(in crate::flight) fn current_action(p: Progress) -> &'static str {
    let Some(lead) = tracked_quest(p) else {
        return "Roam freely or choose a quest in the journal.";
    };
    if let Some(next) = passage(p, lead) {
        return next;
    }
    match lead {
        Lead::Story if !p.fitted => "Fly past the stray and call it home.",
        Lead::Story if !p.through => "Slip low through the lantern float.",
        Lead::Story if !p.opened() => match p.lesson {
            Lesson::Charge => "Call the flock through the lit bell.",
            Lesson::Sweep => "Cross the sweep to ring the far bell.",
            Lesson::Final => "Answer both bells in one pass.",
        },
        Lead::Story if !p.trusted => "Follow the beetle around the basin.",
        Lead::Story if !p.finished && !p.mixed() => "Change one group at the low perch.",
        Lead::Story if !p.finished => "Call your mixed flock through a ribbon.",
        Lead::Story => match p.outing.chapter {
            Chapter::Start => "Meet the ferryman by the square lamp.",
            Chapter::Ticket => "Find the bench by the garden steps.",
            Chapter::Landing => "Meet the sisters in the front row.",
            Chapter::Audience => "Send a scout through the high loop.",
            Chapter::East => "Send a scout through the low loop.",
            Chapter::Moon => "Board the ferry at the back of the hall.",
            Chapter::Home if dance_due(p) => "Step into the lit ring in front of the Ox.",
            Chapter::Home => "Roam freely or choose a quest in the journal.",
        },
        Lead::Ox => "Step into the gold circle for a rematch.",
        Lead::Secret if !p.outing.curve => "Learn River bend from the wind carp.",
        Lead::Carp => "Turn the diving carp with a feint.",
        Lead::Fish => "Lead the carp to the child's paper fish.",
        Lead::Song => "Find the silent window by the bridge.",
        Lead::Weaver => "Meet the weaver's second step.",
        Lead::Roof => "Launch east from the top of the bridge.",
        Lead::Score => "Skim the white crests above the shoal.",
        Lead::Secret => "Hover by the glass in the right wing.",
        Lead::Race => "Start at the gold fan by the theatre doors.",
        Lead::Silk => "Climb to the pearl cradle above the glass.",
        Lead::Encore => "Invite the sisters to trade places.",
    }
}
