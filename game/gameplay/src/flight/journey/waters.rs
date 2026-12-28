//! A second crossing of Silk Canal. The pin changes which invitation is
//! explained. The actual footfalls, group paths and fish work without it.
mod fold;
pub mod quay;
mod roof;

use super::{CarpPhase, FERRY, Flight, Journey, Lead, Objective, OutingCue, Pose, Tick};
use crate::flight::DT;
use glam::Vec3;
#[cfg(test)]
use glam::vec3;

pub use fold::{LOOM, Weaver};
pub use roof::{BALCONY, CROWN, EDGE, LOWER, Roof, SIGN};

/// Hanging score under the west pier and the little paper carp at the steps.
pub const PAPER: Vec3 = crate::flight::layout::v(crate::flight::layout::CANAL.place.paper);
pub const FISH: Vec3 = crate::flight::layout::v(crate::flight::layout::CANAL.place.fish);
pub const FAR_BANK: Vec3 = crate::flight::layout::v(crate::flight::layout::CANAL.place.far_bank);
pub const BREACH: f32 = 1.75;

#[derive(Clone, Default, Debug)]
pub struct Waters {
    pub weaver: Weaver,
    pub roof: Roof,
    /// Time since actual contact. A repeat visit can show the repaired
    /// things at rest without replaying the release, song or chase.
    pub writing: Option<f32>,
    pub chase: Option<f32>,
    pub release: Option<f32>,
    under: bool,
    scout: Option<(usize, Vec3)>,
    passed: bool,
    calling: bool,
}

impl Waters {
    /// A light at the window changes as the scout clears the shutter.
    pub fn through_paper(&self) -> bool {
        self.passed
    }

    fn song(&mut self, game: &Flight, before: Pose, tick: &Tick) -> bool {
        let p = game.pose;
        if tick.flight.split || game.home() == 3 && !self.calling {
            self.under = false;
            self.scout = None;
            self.passed = false;
            self.calling = false;
        }
        if game.slipping() {
            if tick.flight.feint {
                self.scout = game.feint_group().map(|i| (i, p.feet));
            }
            if let Some((i, from)) = self.scout {
                // The scout can touch the paper twice from a hover.
                // The mask must travel under the bridge on the same flight.
                self.under |= p.center().distance(PAPER) < 2.1
                    && p.feet.y < 1.49
                    && (p.feet - from).with_y(0.).length() > 1.15;
                let bird = p.flock[i];
                self.passed |= bird.distance(PAPER) < 1.13 && bird.distance(p.center()) > 1.8;
            }
        }
        if tick.flight.recall {
            self.calling = self.passed && self.under && !tick.flight.short_slip;
        }
        let heard = self.calling
            && self.scout.is_some_and(|(i, _)| {
                Journey::brushes(game, before, PAPER, 1.19).any(|hit| hit == i)
            });
        if game.home() == 3 {
            self.calling = false;
        }
        heard
    }
}

pub fn step(n: &mut Journey, game: &mut Flight, before: Pose, strike: bool, tick: &mut Tick) {
    let w = &mut n.waters;
    let out = &mut n.progress.outing;
    for t in [&mut w.writing, &mut w.chase, &mut w.release]
        .into_iter()
        .flatten()
    {
        *t += DT;
    }
    if !out.song && w.song(game, before, tick) {
        w.writing = Some(0.);
        out.song = true;
        tick.outing = Some(OutingCue::Song);
    }
    // The real fish can lag behind a turn, stay high or take the arch
    // while the player vaults the bridge. Leading the mask alone never lifts it.
    if !out.fish {
        if let Some(age) = w.chase {
            if age >= BREACH {
                out.fish = true;
                tick.outing = Some(OutingCue::Fish);
            }
        } else if n.carp.phase() == CarpPhase::Trusted && n.carp.position().distance(FISH) < 2.35 {
            w.chase = Some(0.);
        }
    }
    if !out.weaver && w.weaver.step(game, before, strike, tick) {
        w.release = Some(0.);
        out.weaver = true;
        tick.outing = Some(OutingCue::Weaver);
    }
    if tick.spilled {
        // The fold ended this flight. Do not turn the ensuing forced
        // recall into an unrelated failed roof attempt on the next tick.
        w.roof = Roof::Idle;
    } else if w.roof.step(game, before, out.roof, tick) {
        out.roof = true;
        tick.outing = Some(OutingCue::Roof);
    }
}

type Goal = (Vec3, Objective);

pub fn goal(n: &Journey, lead: Lead) -> Goal {
    let w = &n.waters;
    let out = n.progress.outing;
    match lead {
        Lead::Song if out.song => (PAPER, Objective::WindowSings),
        Lead::Song if w.passed && w.under => (PAPER, Objective::RecallThroughStrip),
        Lead::Song if w.passed => (PAPER, Objective::SkimUnderBridge),
        Lead::Song => (PAPER, Objective::SendPastWindow),
        Lead::Fish if out.fish => (FISH, Objective::PatchedFish),
        Lead::Fish if w.chase.is_some() => (FAR_BANK, Objective::WaitForTail),
        Lead::Fish if n.carp.phase() == CarpPhase::Trusted => (FISH, Objective::LiftPaperFish),
        Lead::Fish if n.carp.phase() == CarpPhase::Follow => {
            (n.carp.target(), Objective::LeadCarpThroughLamps)
        }
        Lead::Fish => (n.carp.target(), Objective::BefriendCarp),
        Lead::Roof => w.roof.goal(out.roof),
        Lead::Weaver if out.weaver => (LOOM, Objective::LanternFree),
        Lead::Weaver => w.weaver.goal(),
        _ => (FERRY, Objective::MeetFerryman),
    }
}

#[cfg(test)]
mod tests;
