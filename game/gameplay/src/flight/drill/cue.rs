//! A planted bell can still be beside the mask after every group has
//! passed it. Ask the actual homing paths about a call, without scoring it.
use super::{Answer, DT, Drill, Phase};
use crate::flight::{Flight, Input, Release, seconds};

const LEAD_TICKS: u16 = 20;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ReturnCue {
    #[default]
    LineUp,
    Spread,
    /// A future flight tick that has a clean call on the held line.
    Prepare(u64),
    Recall,
    Turn,
}

#[cfg(any(test, feature = "dev-viewer"))]
fn bat_wait(game: &Flight) -> u16 {
    (0..3).map(|i| game.bat_delay(i)).max().unwrap_or_default()
}

impl Drill {
    /// A held approach can have automatic forward flight or a slow strafe.
    /// Releasing it restores physical steering and the walking speed.
    pub fn return_cue(
        &self,
        game: &Flight,
        approach: Input,
        call: Release,
        previous: ReturnCue,
    ) -> ReturnCue {
        let p = game.pose;
        if self.phase != Phase::Windup
            || self.answer != Answer::None
            || !game.slipping()
            || game.recall_pending
        {
            return ReturnCue::LineUp;
        }
        if game.opening() || !self.is_set_up(p) || game.pulse().is_some_and(|(_, age)| age < 0.20) {
            return ReturnCue::Spread;
        }
        let (along, lead, near) = self.line(game);
        if near && (-2.5..=lead).contains(&along) && self.would_ring(game, call) {
            return ReturnCue::Recall;
        }
        // The mask can pass the waist before the inside group reaches it.
        // Keep checking that opening until it rings or the pilot turns away.
        let pending = matches!(previous, ReturnCue::Prepare(at) if at > game.ticks);
        let distance = lead + p.velocity.length() * f32::from(LEAD_TICKS) * DT;
        if near
            && (pending || (-2.5..=distance).contains(&along))
            && let Some(tick) = self.opening_ahead(game, approach, call)
        {
            return ReturnCue::Prepare(tick);
        }
        if along < 0. {
            ReturnCue::Turn
        } else {
            ReturnCue::LineUp
        }
    }

    fn line(&self, game: &Flight) -> (f32, f32, bool) {
        let p = game.pose;
        let axis = p.velocity.normalize_or_zero();
        let toward = self.target(p.time) - p.center();
        // A group can cut inside a wide mask. This is only a cheap limit
        // on prediction work. The same swept contact still decides the ring.
        let along = toward.dot(axis);
        let lead = (p.velocity.length() * 0.14).min(3.);
        #[cfg(any(test, feature = "dev-viewer"))]
        let (lead, width) = {
            // On a climb the mask can come off the slope while the bats
            // are still folded. Give the swept prediction room for both.
            let wait = f32::from(bat_wait(game)) * DT;
            (
                lead + p.velocity.length() * wait,
                2.5 + p.velocity.y.abs() * wait,
            )
        };
        #[cfg(not(any(test, feature = "dev-viewer")))]
        let width = 2.5;
        (
            along,
            lead,
            toward.length_squared() - along * along <= width * width,
        )
    }

    fn opening_ahead(&self, game: &Flight, mut approach: Input, mut call: Release) -> Option<u64> {
        let mut flight = game.clone();
        let mut bell = self.clone();
        // A small bank can move a two-tick window to either side of the
        // old prediction. Check every reachable tick, earliest first.
        for _ in 0..LEAD_TICKS {
            let before = flight.pose;
            approach.yaw = call.advance().yaw;
            let events = flight.step(approach);
            bell.step(before, flight.pose, events, false);
            if bell.phase != Phase::Windup || !flight.slipping() || flight.recall_pending {
                return None;
            }
            let (along, lead, near) = bell.line(&flight);
            if near && (-2.5..=lead).contains(&along) && bell.would_ring(&flight, call) {
                return Some(flight.ticks);
            }
        }
        None
    }

    fn would_ring(&self, game: &Flight, mut call: Release) -> bool {
        let mut flight = game.clone();
        let mut bell = self.clone();
        // Only the short interval at the waist needs a prediction. Stop
        // at contact, last arrival or half a second plus any bat wait.
        let horizon = seconds(0.5);
        #[cfg(any(test, feature = "dev-viewer"))]
        let horizon = horizon + bat_wait(game);
        for _ in 0..horizon {
            let before = flight.pose;
            let events = flight.step(call.advance());
            let result = bell.step(before, flight.pose, events, false);
            if result.ring {
                return true;
            }
            if flight.home() == 3 || result.short_call {
                break;
            }
        }
        false
    }
}
