//! The chimes belong to this crossing. Only the float and the rescued
//! paper ox survive a checkpoint, so a new colony can try either line.
use super::{Flight, GATE, Journey, Moment, Place, Pose, TOY, Tick, Vec3, cart, in_gate};
use crate::flight::Species;
use crate::flight::{BODY, Chime, FLOAT_LINTEL, FLOAT_OPENING};

pub const AWNING: Vec3 = crate::flight::layout::v(crate::flight::layout::STREET.place.awning);
const SHELL: Vec3 = crate::flight::layout::v(crate::flight::layout::STREET.place.shell);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StreetChime {
    Jade,
    Shell,
}

impl StreetChime {
    pub const fn at(self) -> Vec3 {
        match self {
            Self::Jade => AWNING,
            Self::Shell => SHELL,
        }
    }
}

/// Local times of the first contact. Nothing here modifies the journal.
#[derive(Clone, Copy, Debug, Default)]
pub struct Market {
    pub jade: Option<f32>,
    pub shell: Option<f32>,
    pub toy: Option<f32>,
    heard: bool,
    toy_pass: bool,
}

impl Journey {
    pub(super) fn visit_street(&mut self, game: &Flight, before: Pose, tick: &mut Tick) {
        let p = game.pose;
        if !self.street.heard && self.age > 0.36 {
            self.street.heard = true;
            tick.moment = Some(Moment::Children);
        }
        // Flight has already entered the return on the call tick. The mask
        // still crossed this stretch of the gap or chimes in one slip.
        let passing = game.slipping() || tick.flight.recall;
        let center = cart(self.age);
        if (before.feet.z - center.z) * (p.feet.z - center.z) <= 0. && before.feet.z != p.feet.z {
            if (p.feet.x - center.x).abs() < FLOAT_OPENING * 0.5
                && p.feet.y + BODY < FLOAT_LINTEL + 0.01
                && passing
            {
                self.crossed_here = true;
                self.progress.through = true;
                tick.moment = Some(Moment::Gap);
            } else if !self.progress.through {
                tick.moment = Some(Moment::MissedGap);
            }
        }
        if !self.progress.toy && Self::brush(game, before, TOY, 1.7).is_some() {
            self.progress.toy = true;
            self.street.toy = Some(self.age);
            tick.moment = Some(Moment::PaperOx);
        }
        // The dye yard call belongs to the low line. It should never
        // interrupt a player already aiming for the canopy.
        if !self.street.toy_pass
            && p.feet.z < -6.
            && p.feet.z > -14.
            && p.feet.x < 1.
            && p.feet.y < 2.5
            && !self.progress.toy
        {
            self.street.toy_pass = true;
            if tick.moment.is_none() {
                tick.moment = Some(Moment::HaveCompany);
            }
        }
        if self.progress.through {
            tick.chime = self.play_chimes(game, before, passing);
            if in_gate(&self.scenery, p.feet, GATE, 4.) {
                self.leave(Place::Square, false);
            }
        }
    }

    fn play_chimes(&mut self, game: &Flight, before: Pose, passing: bool) -> Option<StreetChime> {
        // The green notes belong to the mask, including a call on the
        // crossing tick. The white note needs a real homing beetle.
        let line = Chime {
            center: AWNING,
            normal: Vec3::Z,
        };
        if self.street.jade.is_none() {
            if passing && line.crossed(before.center(), game.pose.center()) {
                self.street.jade = Some(self.age);
                return Some(StreetChime::Jade);
            }
        } else if self.street.shell.is_none()
            && Self::brushes(game, before, StreetChime::Shell.at(), 1.28)
                .any(|i| game.groups[i] == Species::Beetle)
        {
            self.street.shell = Some(self.age);
            return Some(StreetChime::Shell);
        }
        None
    }
}

#[cfg(test)]
mod tests;
