//! A return ticket buys another evening in the same hall. The race clock,
//! the spider's grip and a half-pulled encore belong to this visit only.
use super::{
    Chapter, Flight, Hall, Journey, Lead, Objective, OutingCue, Pose, Release, Tick, Vec3,
};
use crate::flight::{Input, RADIUS, journey::Place};

mod keeper;
pub use keeper::{Keeper, Pull, Slip};
#[cfg(test)]
mod tests;
use crate::flight::layout::{OPERA, v};
pub const START: Vec3 = v(OPERA.race.start);
pub const GATES: [Vec3; 3] = [
    v(OPERA.race.gates[0]),
    v(OPERA.race.gates[1]),
    v(OPERA.race.gates[2]),
];
pub const FINISH: Vec3 = v(OPERA.race.finish);
pub const RACE_TICKS: u16 = 720;
pub const CLEAR: f32 = 2.1;

/// The painted rim and the scoring plane share the same inward normal.
/// Measure the sweep of the mask at that plane, even on a diagonal dive.
pub fn fan_normal(index: usize) -> Vec3 {
    let Some(&center) = GATES.get(index) else {
        return Vec3::NEG_Z;
    };
    let from = index.checked_sub(1).map_or(START, |i| GATES[i]);
    let to = GATES.get(index + 1).copied().unwrap_or(FINISH);
    let level = |d: Vec3| d.with_y(0.).normalize_or_zero();
    (level(center - from) + level(to - center)).normalize_or(Vec3::NEG_Z)
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Landing {
    #[default]
    Approach,
    Drop,
    Falling,
}

fn carpet(feet: Vec3, impact: f32) -> bool {
    let d = feet - FINISH;
    impact > 0. && d.y.abs() < 0.1 && (-19.85..=-16. + RADIUS).contains(&feet.x) && d.z.abs() <= 2.8
}

// Predict one tap of Land, including the dive, steering, balcony lip
// and finish clock. Let the court handle low passes. Even a foot slightly
// below the boards can still step over the lip on the following tick.
fn landing(g: &Flight, ticks: u16, mut returning: Release) -> Landing {
    if !g.slipping() {
        return Landing::Falling;
    }
    if (g.pose.feet - FINISH).with_y(0.).length() < 12. {
        let mut preview = g.clone();
        for after in 1..=120 {
            if ticks + after >= RACE_TICKS {
                break;
            }
            let e = preview.step(Input {
                land: after == 1,
                ..returning.advance()
            });
            if preview.grounded() {
                if carpet(preview.pose.feet, e.impact) {
                    return Landing::Drop;
                }
                break;
            }
        }
    }
    Landing::Approach
}

fn through(index: usize, from: Vec3, to: Vec3) -> bool {
    let Some(&gate) = GATES.get(index) else {
        return false;
    };
    let normal = fan_normal(index);
    let d0 = (from - gate).dot(normal);
    let d1 = (to - gate).dot(normal);
    d0 < 0. && d1 >= 0. && from.lerp(to, d0 / (d0 - d1)).distance_squared(gate) <= CLEAR * CLEAR
}
pub const CRADLE: Vec3 = v(OPERA.race.cradle);
pub const EYE: Vec3 = v(OPERA.race.eye);
pub const TURN: Vec3 = v(OPERA.race.turn);
pub const SEAM: Vec3 = v(OPERA.race.seam);

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Act {
    #[default]
    Idle,
    Ready,
    Race {
        gates: u8,
        ticks: u16,
    },
    Challenge,
    Cast,
    Braced,
    Reel,
    West,
    East,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Beat {
    Ready,
    Boat,
    Gate(u8),
    Landed(u16),
    Time,
    Rail,
    Challenge,
    Cast,
    Braced,
    Mended,
    Slipped,
    Rest,
    Overture,
    Resume,
    Shadow,
    Curtain,
}

impl Act {
    pub fn lead(self) -> Option<Lead> {
        match self {
            Self::Idle => None,
            Self::Ready | Self::Race { .. } => Some(Lead::Race),
            Self::Challenge | Self::Cast | Self::Braced | Self::Reel => Some(Lead::Silk),
            Self::West | Self::East => Some(Lead::Encore),
        }
    }
}

pub fn invitation(n: &Journey, game: &Flight) -> Option<Lead> {
    if n.progress.place != Place::Opera
        || n.progress.outing.chapter != Chapter::Home
        || n.in_passage()
    {
        return None;
    }
    // Passing the cradle with a scout or entering it during another
    // performance must not invite a rematch on the player's behalf.
    if n.progress.outing.silk
        && n.hall.act == Act::Idle
        && at_cradle(game.pose)
        && game.slipping()
        && !game.opening()
        && game.feint_group().is_none()
        && game.pose.velocity.length_squared() < 25.
    {
        return Some(Lead::Silk);
    }
    if !game.grounded() || game.home() != 3 {
        return None;
    }
    let p = game.pose.center();
    if !matches!(n.hall.act, Act::Idle | Act::West | Act::East) {
        return None;
    }
    if p.distance(START) < 2.8 {
        Some(Lead::Race)
    } else if p.distance(Hall::SISTERS) < 3.2
        && n.hall.invitation.is_none_or(|t| n.age - t > 0.55)
        && n.hall.pulls[0].is_none_or(|pull| n.age - pull > 1.42)
    {
        Some(Lead::Encore)
    } else {
        None
    }
}

// A ten-metre level cast from any green cradle position must be
// within reach of the pearl when facing it. Leave room for final drift.
pub fn at_cradle(p: Pose) -> bool {
    p.center().distance(CRADLE) < 1.75
}

pub fn across(p: Pose) -> bool {
    p.center().distance(TURN) < 2.8
}

pub(super) fn aisle(n: &Journey, p: Pose) -> Option<Lead> {
    let o = n.progress.outing;
    if o.chapter != Chapter::Home {
        return None;
    }
    let c = p.center();
    if !o.silk && at_cradle(p) {
        Some(Lead::Silk)
    } else if !o.secret && c.distance(Hall::WING) < 2.6 {
        Some(Lead::Secret)
    } else if !o.score && c.distance(Hall::SHOAL) < 3.65 {
        Some(Lead::Score)
    } else {
        None
    }
}

impl Hall {
    /// Backing out a few centimetres after a miss leaves no room to
    /// turn. Keep the approach point until the mask has cleared the rim.
    pub fn return_side(&self, p: Pose) -> Option<Vec3> {
        let Act::Race { gates, .. } = self.act else {
            return None;
        };
        let index = usize::from(gates);
        let gate = *GATES.get(index)?;
        let normal = fan_normal(index);
        let clearance = if self.circling { -2.35 } else { 0. };
        ((p.center() - gate).dot(normal) >= clearance).then_some(gate - normal * 4.)
    }

    /// Once the call is accepted, hold the opening until the actual
    /// crossing or miss, independent of the previous steering forecast.
    pub fn seam_lit(&self) -> bool {
        self.stitch_ready || self.act == Act::Reel
    }

    pub(super) fn forecast(&mut self, game: &Flight, release: Release) {
        self.circling = self.return_side(game.pose).is_some();
        self.landing = match self.act {
            Act::Race { gates: 3, ticks } => landing(game, ticks, release),
            _ => Landing::Approach,
        };
        self.stitch_ready = self.act == Act::Braced && self.keeper.forecast(game, release);
    }

    /// Rest the duet without changing the position of either performer,
    /// the moon, or the first caught rope. A ferry ride ends the visit.
    pub fn pause_song(&mut self) -> bool {
        if !matches!(self.act, Act::West | Act::East) {
            return false;
        }
        self.act = Act::Idle;
        self.reset_return();
        self.last_beat = None;
        true
    }
    pub fn intermission(&self, chapter: Chapter) -> bool {
        self.reprise(chapter) && self.act == Act::Idle && self.pulls[0].is_none()
    }

    pub(super) fn beat(&mut self, age: f32, tick: &mut Tick, beat: Beat) {
        self.last_beat = Some((age, beat));
        tick.outing = Some(OutingCue::Performance(beat));
    }
    /// Use the hall's clock for a response that can also be scrubbed in a
    /// rehearsal. Never play the last visit's gesture from a saved reward.
    pub fn beat_age(&self, beat: Beat, now: f32) -> Option<f32> {
        self.last_beat
            .filter(|(_, last)| *last == beat)
            .map(|(then, _)| (now - then).max(0.))
    }
    pub fn last_result(&self, age: f32) -> Option<Beat> {
        self.last_beat
            .filter(|(when, _)| age - when < 2.75)
            .map(|(_, beat)| beat)
    }
}

fn race(n: &mut Journey, game: &Flight, before: Pose, tick: &mut Tick, gates: u8, ticks: u16) {
    let h = &mut n.hall;
    let elapsed = ticks + 1;
    let p = game.pose;
    if elapsed >= RACE_TICKS {
        h.act = Act::Idle;
        h.beat(n.age, tick, Beat::Time);
        return;
    }
    // A call made on the plane still has an airborne segment. Count the
    // last fan only if the mask actually crossed its bright face.
    let passed = !tick.flight.split
        && (game.slipping() || gates == 2 && tick.flight.recall)
        && through(usize::from(gates), before.center(), p.center());
    let next = gates + u8::from(passed);
    if game.grounded() || tick.flight.split || (next < 3 && tick.flight.recall) {
        h.act = Act::Idle;
        // A new launch or a walk onto the rail cannot finish the dive.
        if next == 3 && !tick.flight.split && carpet(p.feet, tick.flight.impact) {
            let best = &mut n.progress.outing.rain_best;
            if *best == 0 || elapsed < *best {
                *best = elapsed;
            }
            h.beat(n.age, tick, Beat::Landed(elapsed));
        } else {
            h.beat(n.age, tick, Beat::Rail);
        }
        return;
    }
    if passed {
        h.circling = false;
        h.beat(n.age, tick, Beat::Gate(next));
    }
    h.act = Act::Race {
        gates: next,
        ticks: elapsed,
    };
}

/// Strike deliberately to start or swap performances. Walking away before
/// takeoff cancels the invitation without putting a timer on exploration.
pub(super) fn step(n: &mut Journey, g: &Flight, before: Pose, strike: bool, tick: &mut Tick) {
    if n.progress.outing.chapter != Chapter::Home {
        return;
    }
    if strike && let Some(lead) = invitation(n, g) {
        let h = &mut n.hall;
        h.reset_return();
        h.boat_start = None;
        let singing = h.pause_song();
        if lead == Lead::Silk {
            // Leave the previous result in place until the new cast.
            // Inviting or cancelling a retry cannot repair a missed seam.
            h.act = Act::Challenge;
            h.beat(n.age, tick, Beat::Challenge);
        } else if lead == Lead::Race {
            h.act = Act::Ready;
            h.beat(n.age, tick, Beat::Ready);
        } else if singing {
            h.beat(n.age, tick, Beat::Rest);
        } else if h.intermission(n.progress.outing.chapter) {
            h.act = if h.pulls[1].is_some() {
                Act::East
            } else {
                Act::West
            };
            h.beat(n.age, tick, Beat::Resume);
        } else {
            h.swapped = !h.swapped;
            h.pulls = [None; 2];
            h.invitation = Some(n.age);
            h.act = Act::West;
            h.beat(n.age, tick, Beat::Overture);
        }
        return;
    }
    if tick.flight.feint
        && (at_cradle(before) || at_cradle(g.pose))
        && ((!n.progress.outing.silk && n.hall.act == Act::Idle) || n.hall.act == Act::Challenge)
    {
        n.hall.reset_return();
        n.hall.keeper = Keeper::begin(n.hall.act == Act::Challenge);
        n.hall.act = Act::Cast;
        n.hall.beat(n.age, tick, Beat::Cast);
        return;
    }
    match n.hall.act {
        Act::Ready if tick.flight.split => {
            n.hall.boat_start = Some(n.age);
            n.hall.act = Act::Race { gates: 0, ticks: 0 };
            n.hall.beat(n.age, tick, Beat::Boat);
        }
        Act::Ready if !g.grounded() || g.pose.center().distance(START) > 3. => {
            n.hall.act = Act::Idle
        }
        Act::Race { gates, ticks } => race(n, g, before, tick, gates, ticks),
        Act::Challenge if !g.slipping() || !at_cradle(g.pose) => {
            n.hall.act = Act::Idle;
            n.hall.last_beat = None;
        }
        Act::Cast | Act::Braced | Act::Reel => keeper::step(n, g, before, tick),
        _ => {}
    }
}

pub(super) fn goal(n: &Journey, lead: Lead) -> Option<(Vec3, Objective)> {
    let act = n.hall.act;
    Some(match act {
        Act::Ready => (GATES[0], Objective::BeatBoat),
        Act::Race { gates, .. } => match GATES.get(usize::from(gates)) {
            Some(&gate) => (
                gate,
                [Objective::WaveFan, Objective::CraneFan, Objective::PearlFan][usize::from(gates)],
            ),
            None if n.hall.landing == Landing::Drop => (FINISH + Vec3::Y, Objective::DropOntoRail),
            None if n.hall.landing == Landing::Falling => (FINISH + Vec3::Y, Objective::LandOnRail),
            None => (FINISH + Vec3::Y, Objective::FlyOverCarpet),
        },
        Act::Challenge => (EYE, Objective::MovingSeam),
        Act::Cast => (EYE, Objective::WatchSpider),
        Act::Braced => (TURN, Objective::DrawSilk),
        Act::Reel => (SEAM, Objective::CloseSeam),
        Act::West | Act::East => return None,
        Act::Idle => match lead {
            Lead::Race => (START, Objective::RaceBoat),
            Lead::Silk => (CRADLE, Objective::MeetSpider),
            Lead::Encore => (Hall::SISTERS, Objective::Encore),
            _ => return None,
        },
    })
}
