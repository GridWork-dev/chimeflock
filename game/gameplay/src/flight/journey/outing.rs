//! The second outing. Only facts that survive a return home belong in Outing.
//! A paused journal borrows this record. Trying a costume is a client concern.
use super::{Journey, Place, Progress, Tick};
use glam::Vec3;

use crate::flight::layout::{CANAL, v};
pub const FERRY: Vec3 = v(CANAL.place.ferry);
pub const LANDING: Vec3 = v(CANAL.place.landing);
pub const DOCK: Vec3 = v(CANAL.place.dock);

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd)]
#[repr(u8)]
pub enum Chapter {
    #[default]
    Start,
    Ticket,
    Landing,
    Audience,
    East,
    Moon,
    Home,
}
impl Chapter {
    pub const ALL: [Self; 7] = [
        Self::Start,
        Self::Ticket,
        Self::Landing,
        Self::Audience,
        Self::East,
        Self::Moon,
        Self::Home,
    ];
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(u8)]
pub enum Lead {
    #[default]
    Story,
    Carp,
    Song,
    Fish,
    Roof,
    Weaver,
    Score,
    Secret,
    Ox,
    Race,
    Silk,
    Encore,
}

impl Lead {
    pub const ALL: [Self; 12] = [
        Self::Story,
        Self::Carp,
        Self::Song,
        Self::Fish,
        Self::Roof,
        Self::Weaver,
        Self::Score,
        Self::Secret,
        Self::Ox,
        Self::Race,
        Self::Silk,
        Self::Encore,
    ];

    pub fn known(self, p: Progress) -> bool {
        match self {
            Self::Story => true,
            Self::Ox | Self::Carp => p.opened(),
            Self::Score | Self::Secret => p.outing.chapter >= Chapter::Landing,
            Self::Race | Self::Silk | Self::Encore => p.outing.chapter == Chapter::Home,
            _ => p.finished,
        }
    }
    pub fn complete(self, p: Progress) -> bool {
        let o = p.outing;
        match self {
            Self::Story => o.chapter == Chapter::Home,
            Self::Carp => o.curve,
            Self::Song => o.song,
            Self::Fish => o.fish,
            Self::Roof => o.roof,
            Self::Weaver => o.weaver,
            Self::Score => o.score,
            Self::Secret => o.secret,
            Self::Ox => p.wins > 1,
            Self::Race => o.rain_best > 0,
            Self::Silk => o.silk,
            Self::Encore => o.encore,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Outfit {
    pub mask: u8,
    pub mantle: u8,
    pub sash: u8,
    pub dye: u8,
}

impl Outfit {
    pub fn available(p: Progress, slot: usize, choice: u8) -> bool {
        match (slot, choice) {
            (0..=3, 0) => true,
            (0 | 2 | 3, 1) => p.opened(),
            (1, 1) => p.trusted,
            (0, 2) => p.outing.curve,
            (1, 2) => p.outing.weaver,
            (2, 2) => p.outing.fish,
            (3, 2) => p.outing.chapter >= Chapter::Moon,
            _ => false,
        }
    }
    pub fn valid(self, p: Progress) -> bool {
        [self.mask, self.mantle, self.sash, self.dye]
            .into_iter()
            .enumerate()
            .all(|(slot, choice)| Self::available(p, slot, choice))
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Outing {
    pub chapter: Chapter,
    pub curve: bool,
    pub tight: bool,
    pub song: bool,
    pub fish: bool,
    pub roof: bool,
    pub weaver: bool,
    pub score: bool,
    pub secret: bool,
    /// Personal best in fixed steps. Zero until the first clean landing.
    pub rain_best: u16,
    pub silk: bool,
    pub encore: bool,
    /// The whole square has danced. The story of this chapter is over.
    pub danced: bool,
    pub outfit: Outfit,
    pub pin: Lead,
}

impl Outing {
    pub fn valid(self, p: Progress) -> bool {
        let later =
            self.chapter != Chapter::Start || self.song || self.fish || self.roof || self.weaver;
        let stage = p.place == Place::Opera || self.score || self.secret;
        (!later || p.finished)
            && (!stage || self.chapter >= Chapter::Landing)
            && (self.chapter == Chapter::Home
                || !(self.rain_best > 0 || self.silk || self.encore || self.danced))
            && self.rain_best < super::opera::RACE_TICKS
            && (!self.curve || p.opened())
            && (!(self.tight || self.secret) || self.curve)
            && self.outfit.valid(p)
            && self.pin.known(p)
            && (self.pin == Lead::Story || !self.pin.complete(p))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OutingCue {
    Performance(super::opera::reprise::Beat),
    Ticket,
    Landing,
    Audience,
    East,
    Moon,
    Home,
    Song,
    Fish,
    Roof,
    Weaver,
    Score,
    Secret,
    Curve,
    Mend,
    Fold,
    Spill,
    Thread,
    Miss,
    Flash,
}
impl Journey {
    pub fn near(&self, at: Vec3, p: super::Pose) -> bool {
        (at - p.center()).length_squared() < 3.9 * 3.9 && !self.in_passage() && !self.broken()
    }
    pub fn at_boat(&self, p: super::Pose) -> bool {
        let pr = self.progress;
        pr.finished
            && match pr.place {
                Place::Canal if pr.outing.chapter == Chapter::Start => self.near(FERRY, p),
                Place::Canal if pr.outing.chapter >= Chapter::Landing => self.near(DOCK, p),
                Place::Opera => self.near(super::OPERA_EXIT, p),
                _ => false,
            }
    }

    pub(super) fn crossing(&mut self, p: super::Pose, strike: bool, tick: &mut Tick) -> bool {
        if !self.progress.finished || self.in_passage() || self.broken() {
            return false;
        }
        if self.progress.place == Place::Canal
            && self.progress.outing.chapter == Chapter::Ticket
            && self.near(LANDING, p)
        {
            self.progress.outing.chapter = Chapter::Landing;
            tick.outing = Some(OutingCue::Landing);
            return true;
        }
        if !strike || !self.at_boat(p) {
            return false;
        }
        if self.progress.place == Place::Opera {
            self.leave(Place::Canal, false);
        } else if self.progress.outing.chapter == Chapter::Start {
            self.progress.outing.chapter = Chapter::Ticket;
            tick.outing = Some(OutingCue::Ticket);
        } else {
            self.leave(Place::Opera, false);
        }
        true
    }
}
#[cfg(test)]
mod tests;
