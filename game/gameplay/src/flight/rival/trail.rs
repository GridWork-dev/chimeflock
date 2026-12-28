//! The Saint's own last few beats, one pose per step.
use super::{BEAT, BEHIND, HZ, Pose, Vec3};
use std::collections::VecDeque;

/// Steps the robe may fall back while it heeds a call.
pub(super) const SPARE: f32 = 100.;
const KEEP: usize = (BEAT * HZ * BEHIND[0] + SPARE) as usize + 3;

#[derive(Clone, Debug)]
pub(super) struct Trail(VecDeque<(Pose, bool)>);

impl Trail {
    pub(super) fn new(start: Pose) -> Self {
        let mut steps = VecDeque::with_capacity(KEEP + 1);
        steps.push_back((start, false));
        Self(steps)
    }

    pub(super) fn push(&mut self, pose: Pose, aloft: bool) {
        self.0.push_back((pose, aloft));
        if self.0.len() > KEEP {
            self.0.pop_front();
        }
    }

    /// Only where it was a fractional number of steps ago.
    pub(super) fn feet(&self, ago: f32) -> Vec3 {
        let whole = ago.max(0.) as usize;
        let at = |back: usize| self.0[(self.0.len() - 1).saturating_sub(back)].0.feet;
        at(whole).lerp(at(whole + 1), ago.max(0.).fract())
    }

    /// The pose a fractional number of steps ago, and whether it was off
    /// the ground. Before the first step the Saint was standing still.
    pub(super) fn sample(&self, ago: f32) -> (Pose, bool) {
        let whole = ago.max(0.) as usize;
        let last = self.0.len() - 1;
        let (after, aloft) = self.0[last.saturating_sub(whole)];
        let (before, _) = self.0[last.saturating_sub(whole + 1)];
        (before.between(after, 1. - ago.max(0.).fract()), aloft)
    }
}
