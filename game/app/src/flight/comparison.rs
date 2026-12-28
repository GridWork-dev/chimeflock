//! Three reversible control trials on the same final pass. A trial has no
//! story checkpoint, unlock or timing record. Every ring still belongs to
//! the moving ceremony and every burst goes through the flight simulation.
use super::{panel::Panel, session::Session};
use cf_gameplay::flight::{
    Input,
    ceremony::{Feedback, Lesson},
    journey::{Journey, Place, Progress},
};

pub(super) use super::gesture::Style;

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(super) enum Visit {
    #[default]
    New,
    Tried,
    Bow,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Answers {
    pub rings: u16,
    pub stops: u16,
    pub rescues: u16,
    pub short: u16,
    pub complete: bool,
}

#[derive(Clone)]
pub(super) struct Comparison {
    pub style: Style,
    pub answers: Answers,
    pub visits: [Visit; 3],
    pub waiting: bool,
    pub double_turn: bool,
}

impl Comparison {
    fn new(style: Style, visits: [Visit; 3]) -> Self {
        Self {
            style,
            visits,
            answers: Answers::default(),
            waiting: true,
            double_turn: false,
        }
    }

    pub fn begin(&mut self, input: Input, strike: bool) {
        // Wait for a move, so the player can read the controls and look
        // around. A standing wind-up or a grip held through retry
        // is free. All three styles set launch on a fresh takeoff.
        if input.movement.length_squared() > 0. || input.launch || input.jump || strike {
            if self.waiting && self.visits[self.style as usize] == Visit::New {
                self.visits[self.style as usize] = Visit::Tried;
            }
            self.waiting = false;
        }
    }

    pub fn observe(&mut self, bell: Feedback) {
        // An earlier call can resolve after a fresh takeoff was queued.
        // The grip above owns the latch, even during that overlap.
        let results = &mut self.answers;
        results.rings = results.rings.saturating_add(u16::from(bell.ring));
        results.stops = results.stops.saturating_add(u16::from(bell.interrupt));
        results.rescues = results.rescues.saturating_add(u16::from(bell.rescue));
        results.short = results.short.saturating_add(u16::from(bell.short_call));
        results.complete |= bell.complete;
        if bell.complete {
            self.visits[self.style as usize] = Visit::Bow;
        }
    }
}

impl Session {
    pub(super) fn double_turn(&mut self) {
        let groups = self.checkpoint.unwrap_or_default().groups;
        let (night, game) = Journey::double_practice(&self.layout, groups);
        self.enter_scene(night, game);
        let mut trial = Comparison::new(Style::Launch, [Visit::New; 3]);
        trial.double_turn = true;
        self.comparison = Some(trial);
        self.panel = Panel::Pass;
        self.want_mouse = !self.pad;
    }
    pub(super) fn compare(&mut self, style: Style) {
        let (n, game) = Journey::resume_in(
            Progress {
                place: Place::Square,
                lesson: Lesson::Final,
                fitted: true,
                through: true,
                ..Progress::default()
            },
            &self.layout,
        );
        let visits = self
            .comparison
            .as_ref()
            .filter(|c| !c.double_turn)
            .map(|c| c.visits)
            .unwrap_or_default();
        self.enter_scene(n, game);
        self.comparison = Some(Comparison::new(style, visits));
        self.panel = Panel::Pass;
        self.want_mouse = !self.pad;
    }

    pub(super) fn comparison_done(&self) -> bool {
        self.comparison
            .as_ref()
            .is_some_and(|trial| trial.answers.complete)
    }
}

#[cfg(test)]
mod tests;
