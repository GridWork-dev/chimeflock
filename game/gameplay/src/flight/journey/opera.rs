//! Drowned Opera. A catch is permanent. The silk, the shoal and the
//! prompter's vanes keep only the current visit's observations.
pub mod reprise;
mod ropes;
mod shoal;
pub use reprise::{Act, Beat, RACE_TICKS};
pub use ropes::Adjustment;
#[cfg(test)]
mod tests;

use super::{Chapter, Journey, Lead, Objective, OutingCue, Tick};
use crate::flight::layout::{OPERA, Opera, v};
use crate::flight::{Court, Flight, Kind, Pose, Release, Solid};
use glam::{Vec3, vec3};

pub const EXIT: Vec3 = v(OPERA.place.exit);

#[derive(Default, Clone, Debug)]
pub struct Hall {
    pub act: Act,
    pub aisle: Option<Lead>,
    pub swapped: bool,
    pub boat_start: Option<f32>,
    last_beat: Option<(f32, Beat)>,
    pub invitation: Option<f32>,
    pub pulls: [Option<f32>; 2],
    pub miss: Option<(f32, Vec3)>,
    vanes: u8,
    pub turns: [Option<f32>; 3],
    pub vane_miss: Option<f32>,
    pub split: Option<f32>,
    pub lift: Option<f32>,
    pub recovered: Option<f32>,
    pub spill: Option<f32>,
    row: u8,
    sending: bool,
    returning: ropes::Return,
    pub setup: Option<Adjustment>,
    pub retry: Adjustment,
    pub aligned: bool,
    circling: bool,
    pub landing: reprise::Landing,
    pub keeper: reprise::Keeper,
    pub stitch_ready: bool,
    at_wing: bool,
}

impl Hall {
    /// At the encore the last catch is east. Choreography and score must
    /// both wait for that second pull, even if the player pauses between.
    pub fn reprise(&self, chapter: Chapter) -> bool {
        chapter == Chapter::Home && self.invitation.is_some()
    }
    pub fn last_pull(&self, chapter: Chapter) -> Option<f32> {
        self.pulls[usize::from(!self.reprise(chapter))]
    }
    pub fn active_loop(&self, chapter: Chapter) -> Option<(Vec3, usize)> {
        match self.act {
            Act::West => Some((Self::WEST, 1)),
            Act::East => Some((Self::EAST, 0)),
            _ => ropes::loop_at(chapter),
        }
    }

    fn reset_return(&mut self) {
        self.miss = None;
        self.setup = None;
        self.aligned = false;
        self.returning = ropes::Return::default();
    }

    pub fn sending_to_vanes(&self) -> bool {
        self.sending
    }

    /// A wing already in the air when the mask entered the ring cannot
    /// turn the vanes. A bend started inside can still be steered.
    pub fn retry_vanes(&self, game: &Flight) -> bool {
        if self.sending {
            game.feint_choice().is_none() && (!game.feint_bent() || game.feint_arrived())
        } else {
            self.at_wing && game.feint_group().is_some()
        }
    }

    pub fn turned(&self) -> usize {
        usize::from(self.vanes)
    }

    pub const EAST: Vec3 = v(OPERA.place.east);
    pub const WEST: Vec3 = v(OPERA.place.west);
    pub const LIP: f32 = OPERA.place.lip;
    pub const SISTERS: Vec3 = v(OPERA.place.sisters);
    // Leave room on the left for the third group. A hovering beetle
    // starts just over three metres from the mask before it turns in.
    pub const WING: Vec3 = v(OPERA.place.wing);
    pub const VANES: [Vec3; 3] = [
        v(OPERA.place.vanes[0]),
        v(OPERA.place.vanes[1]),
        v(OPERA.place.vanes[2]),
    ];
    pub const STAND: Vec3 = v(OPERA.place.stand);
    pub const SHOAL: Vec3 = v(OPERA.place.shoal);
}

/// Solid scenery uses these same slabs for collision, camera and mesh.
/// Seat backs in the flooded rows rise less than one step out of the water.
/// The hall from the built layout.
pub fn court() -> Court {
    court_in(&OPERA)
}

/// The hall from a run's layout, in the solver's order.
pub fn court_in(l: &Opera) -> Court {
    let mut solids = Vec::new();
    let mut add = |kind, center: Vec3, size: Vec3| {
        solids.push(Solid {
            kind,
            min: center - size * 0.5,
            max: center + size * 0.5,
        });
    };
    let (one, two) = (&l.solid, &l.mirrored);
    let block = |b: &crate::flight::layout::Block| (v(b.center), v(b.size));
    let (c, z) = block(&one.back_wall);
    add(Kind::Tower, c, z);
    let (c, z) = block(&one.front_wall);
    add(Kind::Tower, c, z);
    let (c, z) = block(&one.balcony);
    add(Kind::Deck, c, z);
    let (c, z) = block(&one.flies);
    add(Kind::Deck, c, z);
    let (c, z) = block(&one.door_step);
    add(Kind::Terrace, c, z);
    for side in [-1., 1.] {
        let at = |x: f32, y, z| vec3(side * x, y, z);
        let mirror = |b: &crate::flight::layout::Block| at(b.center[0], b.center[1], b.center[2]);
        add(Kind::Tower, mirror(&two.side_wall), v(two.side_wall.size));
        add(
            Kind::Deck,
            mirror(&two.low_gallery),
            v(two.low_gallery.size),
        );
        add(
            Kind::Deck,
            mirror(&two.high_gallery),
            v(two.high_gallery.size),
        );
        add(Kind::Pier, mirror(&two.proscenium), v(two.proscenium.size));
        let cols = &l.columns;
        for z in cols.z {
            add(Kind::Pier, at(cols.x, cols.y, z), v(cols.size));
        }
        let seat = &l.sister_seat;
        add(
            Kind::Terrace,
            at(seat.x, seat.y, l.place.sisters[2]),
            v(seat.size),
        );
    }
    // The paper vanes hang free between the ribs of the prompter's glass case.
    let (c, z) = block(&one.prompter_case);
    add(Kind::Pier, c, z);
    let (c, z) = block(&one.case_lid);
    add(Kind::Deck, c, z);
    let posts = &l.case_posts;
    for x in posts.x {
        for z in posts.z {
            add(Kind::Pier, vec3(x, posts.y, z), v(posts.size));
        }
    }
    add(
        Kind::Pier,
        v(l.place.stand) - v(l.stand_rail.offset),
        v(l.stand_rail.size),
    );
    Court { solids }
}

fn vanes(n: &mut Journey, game: &Flight, before: Pose, tick: &mut Tick) {
    let h = &mut n.hall;
    if n.progress.outing.secret {
        return;
    }
    h.at_wing = game.pose.center().distance(Hall::WING) < 2.6;
    if tick.flight.feint {
        h.sending = h.at_wing;
        h.vanes = 0;
    }
    if !h.sending {
        return;
    }
    let Some(scout) = game.feint_group() else {
        h.sending = false;
        h.vane_miss = Some(n.age);
        h.vanes = 0;
        tick.hint(OutingCue::Miss);
        return;
    };
    let i = usize::from(h.vanes);
    let center = Hall::VANES[i];
    let a = before.flock[scout];
    let d = game.pose.flock[scout] - a;
    if d.z >= 0. {
        return;
    }
    let end = i == 2;
    if end && !(game.feint_bent() && n.progress.outing.curve) {
        return;
    }
    // A starling may start a metre to the left of the mask. The near vanes
    // have wide paper tails. The last is round the turn, out of a tap's path.
    let closest = ((center - a).dot(d) / d.length_squared().max(f32::EPSILON)).clamp(0., 1.);
    let radius = if end { 1.35 } else { 1.7 };
    if (a + d * closest).distance(center) < radius {
        h.turns[i] = Some(n.age);
        h.vanes += 1;
        if end {
            h.sending = false;
            n.progress.outing.secret = true;
            tick.outing = Some(OutingCue::Secret);
        }
    }
}

pub fn step(
    n: &mut Journey,
    game: &mut Flight,
    before: Pose,
    strike: bool,
    returning: Release,
    tick: &mut Tick,
) {
    if n.progress.outing.chapter == Chapter::Landing
        && strike
        && game.grounded()
        && n.near(Hall::SISTERS, game.pose)
    {
        n.progress.outing.chapter = Chapter::Audience;
        n.hall.invitation = Some(n.age);
        tick.outing = Some(OutingCue::Audience);
        return;
    }
    // Each aisle remains playable while the sisters wait. Keep a caught
    // west rope for this visit and let the next input reach the detour.
    n.hall.aisle = reprise::aisle(n, game.pose);
    if n.hall.aisle.is_some() {
        n.hall.pause_song();
    }
    let performing = n.hall.act != Act::Idle;
    reprise::step(n, game, before, strike, tick);
    n.hall.forecast(game, returning);
    if performing || n.hall.act != Act::Idle {
        // Let a deliberate invitation supersede any incidental approach
        // in the aisles. No phantom miss from a suspended shoal or vane.
        n.hall.split = None;
        n.hall.lift = None;
        n.hall.sending = false;
        n.hall.at_wing = false;
        if !n.progress.outing.secret {
            n.hall.vanes = 0;
        }
        ropes::step(n, game, before, returning, tick);
        return;
    }
    shoal::step(n, game, before, tick);
    vanes(n, game, before, tick);
    // Keep a completed turn, but retire any unfinished attempt before the
    // echo calls the scout home. Only a player's recall can miss the case.
    if tick.spilled && n.hall.sending {
        n.hall.sending = false;
        n.hall.vanes = 0;
    }
    ropes::step(n, game, before, returning, tick);
}

pub fn goal(n: &Journey, lead: Lead) -> (Vec3, Objective) {
    let outing = n.progress.outing;
    if outing.chapter == Chapter::Home
        && let Some(goal) = reprise::goal(n, lead)
    {
        return goal;
    }
    let lead = n.hall.act.lead().unwrap_or(lead);
    match lead {
        Lead::Score if !outing.score => return shoal::goal(n),
        Lead::Secret if !outing.secret => {
            return if !outing.curve {
                (Hall::WING, Objective::LearnBendFirst)
            } else if n.hall.at_wing || n.hall.sending {
                (Hall::WING.with_z(Hall::VANES[2].z), Objective::TurnVanes)
            } else {
                (Hall::WING, Objective::FindGlassCase)
            };
        }
        _ => {}
    }
    if let Some((at, index)) = n.hall.active_loop(outing.chapter) {
        let east = index == 0;
        return if n.hall.aligned {
            (at, Objective::RecallThroughLoop)
        } else if let Some(adjustment) = n.hall.setup {
            (at, Objective::AdjustReturn(adjustment))
        } else if n.hall.miss.is_some_and(|(time, _)| n.age - time < 3.6) {
            let retry = n.hall.retry;
            if east {
                (at, Objective::PullEastAgain(retry))
            } else {
                (at, Objective::PullWestAgain(retry))
            }
        } else if east {
            (at, Objective::PullEast)
        } else {
            (at, Objective::PullWest)
        };
    }
    match outing.chapter {
        Chapter::Landing => (Hall::SISTERS, Objective::MeetSisters),
        Chapter::Moon => (EXIT, Objective::TakeSistersHome),
        _ => (EXIT, Objective::BoardFerry),
    }
}
