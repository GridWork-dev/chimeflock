//! Draw the yoke, the moving float and the Saint at the same point between
//! simulation ticks. A read-only sample cannot feed poses back into scoring.
use super::{Ceremony, DT, STRIDE};
use std::f32::consts::TAU;

impl Ceremony {
    /// Same 0..1 presentation fraction as Flight::interpolated. A discrete
    /// handoff (contact, change of lead or phase) belongs to the new move.
    pub fn sampled(&self, fraction: f32) -> impl std::ops::Deref<Target = Self> {
        struct ReadOnly(Ceremony);
        impl std::ops::Deref for ReadOnly {
            type Target = Ceremony;
            fn deref(&self) -> &Ceremony {
                &self.0
            }
        }
        let mut pose = self.clone();
        if fraction.is_finite() && self.ticks > 0 {
            pose.lag = (1. - fraction.clamp(0., 1.)) * DT;
            pose.time = (self.time - pose.lag).max(0.);
            pose.stride = (self.stride - TAU * self.speed * pose.lag / STRIDE).rem_euclid(TAU);
        }
        ReadOnly(pose)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::{Events, Flight, Input};

    #[test]
    fn redrawing_between_steps_keeps_both_shoulders_and_the_float_in_phase() {
        let mut game = Flight::default();
        let mut ox = Ceremony::default();
        let mut fast = 0;
        for _ in 0..1800 {
            let before = game.pose;
            let previous = ox.clone();
            ox.prepare(&mut game);
            game.step(Input::default());
            ox.step(&mut game, before, Events::default(), false);
            let midpoint = ox.sampled(0.5);
            let half = previous.float().lerp(ox.float(), 0.5);
            assert!(midpoint.float().distance(half) < 1e-4);
            if previous.phase == ox.phase && ox.time > DT {
                let base = ox.sampled(0.);
                let end = ox.sampled(1.);
                for side in [-1., 1.] {
                    let old = previous.bell(side);
                    let now = ox.bell(side);
                    assert!(base.bell(side).distance(old) < 1e-4);
                    assert!(midpoint.bell(side).distance(old.lerp(now, 0.5)) < 5e-4);
                    assert_eq!(end.bell(side), now);
                    fast += usize::from(now.distance(old) > 0.04);
                }
                assert!(crate::flight::wrap(previous.stride() - base.stride()).abs() < 1e-5);
            }
            assert_eq!(ox.sampled(f32::NAN).target(), ox.target());
        }
        assert!(fast > 150);
    }
}
