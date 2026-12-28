//! The beetle waits a few body lengths ahead. Following the bank closes
//! the distance. Cutting across the crack forfeits only the current bend.
use crate::flight::{DT, wrap};
use glam::{Vec3, vec3};
use std::f32::consts::{FRAC_PI_2, TAU};

pub const BANK: f32 = 9.8;
const ARC: f32 = 3. * FRAC_PI_2;
const LEAD: f32 = 0.37;

#[derive(Clone, Copy, Default, Debug)]
pub struct Trust {
    pub following: bool,
    pub angle: f32,
    pub closed: f32,
    pub join: f32,
    pub beats: u8,
    pub(super) checkpoint: f32,
}

#[derive(PartialEq, Eq, Debug, Default)]
pub(super) enum Change {
    #[default]
    None,
    Follow,
    Tick,
    Fold,
    Join,
}

impl Trust {
    pub fn at(a: f32) -> Vec3 {
        vec3(a.sin() * BANK, 0.60, a.cos() * BANK)
    }
    pub fn guide(&self) -> Vec3 {
        let lead = if self.following { LEAD } else { 0. };
        Self::at((self.angle + lead).min(ARC))
    }
    pub fn fraction(&self) -> f32 {
        self.angle / ARC
    }

    pub(super) fn step(&mut self, p: Vec3) -> Change {
        self.closed = (self.closed - DT).max(0.);
        let flat = p.with_y(0.);
        // The near edge of the meeting circle extends into the crack.
        // Start on the same bank the beetle will follow on the next tick.
        let on_bank = (6.95..=13.4).contains(&flat.length());
        if !self.following {
            if self.closed == 0.
                && on_bank
                && p.y < 2.9
                && flat.distance(self.guide().with_y(0.)) < 3.2
            {
                self.following = true;
                return Change::Follow;
            }
            return Change::None;
        }
        let angle = p.x.atan2(p.z).rem_euclid(TAU);
        let advance = wrap(angle - self.angle);
        if !on_bank || p.y > 4.2 || !(-0.6..=0.44).contains(&advance) {
            self.closed = 1.15;
            self.following = false;
            self.angle = self.checkpoint;
            self.beats = (self.angle / FRAC_PI_2 * 4.).round() as u8;
            return Change::Fold;
        }
        // Progress comes from following the arc continuously, never elapsed time.
        self.angle = (self.angle + advance.max(0.)).min(ARC);
        if self.angle > ARC - 0.115 {
            self.angle = ARC;
            self.beats = 12;
            return Change::Join;
        }
        if self.angle >= self.checkpoint + FRAC_PI_2 {
            self.checkpoint += FRAC_PI_2;
        }
        let beats = (self.angle / FRAC_PI_2 * 4.) as u8;
        if beats > self.beats {
            self.beats = beats;
            return Change::Tick;
        }
        Change::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_beetle_cannot_wake_and_fold_on_the_same_patch_of_cracked_earth() {
        for i in 0..3 {
            let bend = f32::from(i) * FRAC_PI_2;
            let mut t = Trust {
                checkpoint: bend,
                angle: bend,
                beats: i * 4,
                ..Trust::default()
            };
            let radius = Trust::at(bend).with_y(0.).normalize();
            for _ in 0..180 {
                assert_eq!(t.step(radius * 6.8), Change::None);
            }
            assert_eq!(t.step(radius * 7.), Change::Follow);
            assert_eq!(t.step(radius * 7.), Change::None);
            assert_eq!(t.step(radius * 6.8), Change::Fold);
        }
    }

    #[test]
    fn pause_and_wrong_turn_cannot_unlock_the_colony() {
        let mut t = Trust::default();
        let start = Trust::at(0.);
        assert_eq!(t.step(start), Change::Follow);
        for _ in 0..1000 {
            assert_eq!(t.step(start), Change::None);
        }
        assert_eq!(t.step(Trust::at(-0.7)), Change::Fold);
        assert_eq!(t.angle, 0.);
        assert!(!t.following);
    }
    #[test]
    fn the_crack_rewinds_only_the_current_bend() {
        let mut t = Trust::default();
        for i in 0..90 {
            t.step(Trust::at(i as f32 * 0.02));
        }
        assert_eq!(t.step(Vec3::ZERO), Change::Fold);
        assert_eq!(t.angle, FRAC_PI_2);
        for _ in 0..180 {
            t.step(Trust::at(FRAC_PI_2));
        }
        assert!(t.following);
        assert!((0..160).any(|i| t.step(Trust::at(FRAC_PI_2 + i as f32 * 0.02)) == Change::Join));
    }
}
