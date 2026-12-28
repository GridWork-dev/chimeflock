//! The yoke, feet, contact volumes and printed cues share these positions.
//! The side carrying the weight determines which arc the far bell traces.
use super::{Ceremony, PIVOT_RADIUS, PLANT_AT, Phase};
use crate::flight::{DT, HZ, ease};
use glam::{Quat, Vec3, vec3};
use std::f32::consts::{PI, TAU};

pub(super) const START: f32 = -11.5;
pub(super) const END: f32 = 1.5;
pub(super) const STEPS: [f32; 2] = [0.34, 0.73];
// Opening and finish in radians relative to the lead shoulder. An unbroken
// rush throws the far bell out across the court. The full return stops the
// rush, and the Ox braces directly under that bell to draw it back inside.
const OUTSIDE: (f32, f32) = (-0.58, 1.24);
const INSIDE: (f32, f32) = (-0.14, -1.55);
const YOKE: f32 = 2.52;
const EXTENSION: f32 = 0.93;

impl Ceremony {
    pub(super) fn float_at(&self, ticks: u64) -> Vec3 {
        // The first crossing lines up with the player entering from the arch.
        // A rematch starts much closer. Begin at the west turn so a panel
        // cannot spawn in the invitation or shove the first slip into the Ox.
        const LAP: u64 = 14 * HZ as u64;
        let opening = if self.rematch { 10 * HZ as u64 } else { 0 };
        let turn = ((ticks + opening) % LAP) as f32 / LAP as f32;
        let x = 12.6 * (TAU * turn - 0.058).sin();
        // Pull the outer wheels just inside the foot of the two staircases.
        let z = 6.8 - 1.35 * ease((x.abs() - 6.8) / 2.1);
        vec3(x, 0., z)
    }

    pub fn float(&self) -> Vec3 {
        let at = self.float_at(self.ticks);
        if self.lag > 0. {
            at.lerp(self.float_at(self.ticks.saturating_sub(1)), self.lag / DT)
        } else {
            at
        }
    }
    pub fn progress(&self) -> f32 {
        if self.phase == Phase::Complete {
            1.
        } else {
            (self.time / self.duration()).min(1.)
        }
    }
    /// Depth of the shared bow. Both partners rise before the path opens.
    pub fn bow(&self) -> f32 {
        if self.phase != Phase::Bow {
            return 0.;
        }
        ease((self.time - 0.74) / 0.76) * (1. - ease((self.time - 2.35) / 0.75))
    }
    pub fn meet(&self) -> f32 {
        if self.phase != Phase::Bow {
            return 0.;
        }
        ease((self.time - 0.18) / 0.92) * (1. - ease((self.time - 2.35) / 0.85))
    }
    /// The foot carrying the turn in yoke space. A late ring and a sleeve
    /// rescue both leave the weight on the original, leading side.
    pub fn pivot_side(&self) -> f32 {
        if self.interrupted {
            -self.lead
        } else {
            self.lead
        }
    }
    fn pivot_step(&self) -> f32 {
        // If the invitation itself was cut short, finish setting down the
        // lifted foreleg before stepping back. A running Ox is already in gait.
        let settle = if matches!(self.handoff, Some((Phase::Tell, ..))) {
            0.25
        } else {
            0.
        };
        ease((self.progress() - settle) / (PLANT_AT - settle))
    }
    /// Ground contact of the braced middle hoof. Finish the backward step
    /// before the pulse to give the player time to read the planted side.
    pub fn planted_hoof(&self) -> Vec3 {
        let rewind = if self.phase == Phase::Sweep {
            1.
        } else {
            self.pivot_step()
        };
        let start = self.turn_at.z;
        let room = (start + 4.).max(0.);
        let recoil = if self.interrupted { 1.8 } else { 0. };
        vec3(
            self.turn_at.x + self.pivot_side() * PIVOT_RADIUS,
            0.,
            start - rewind * (room + recoil),
        )
    }
    pub fn yaw(&self) -> f32 {
        let (open, finish) = if self.interrupted { INSIDE } else { OUTSIDE };
        match self.phase {
            Phase::Tell if self.double_turn => -0.37 * self.lead * self.fake(),
            Phase::Tell | Phase::Charge | Phase::Complete => 0.,
            Phase::Pivot => {
                let u = self.pivot_step();
                let wind = if self.interrupted {
                    0.27 * (PI * u).sin()
                } else {
                    0.
                };
                self.lead * (open * u + wind)
            }
            Phase::Sweep => self.lead * (open + (finish - open) * ease(self.progress())),
            Phase::Recover => self.turn_angle * (1. - ease(self.progress())),
            Phase::Bow => self.turn_angle * (1. - ease(self.time / 1.1)),
        }
    }
    /// A committed rush follows the same line shown on the paving.
    pub fn charge_path(&self, fraction: f32) -> Vec3 {
        let u = ease(fraction);
        vec3(
            self.cutoff() * u,
            0.,
            START + 0.56 + (END - START - 0.56) * u,
        )
    }
    /// Bearing of all six running feet. The yoke stays broadside.
    pub fn charge_heading(&self) -> Quat {
        Quat::from_rotation_y(self.cutoff().atan2(END - START - 0.56))
    }
    fn fake(&self) -> f32 {
        ease((self.time - 0.38) / 0.62) * (1. - self.commit())
    }
    /// The swing to the second line, finished as the hoof plants.
    fn commit(&self) -> f32 {
        ease((self.time - (self.feel.ox.double_plant - 0.6)) / 0.6)
    }
    pub fn origin(&self) -> Vec3 {
        let u = ease(self.progress());
        match self.phase {
            Phase::Tell => vec3(
                if self.double_turn {
                    -self.lead * self.fake() * 1.45
                } else {
                    0.
                },
                0.,
                START + 0.56 * ease(self.time / 0.88),
            ),
            Phase::Charge => self.charge_path(self.progress()),
            Phase::Pivot | Phase::Sweep => {
                let pivot = Vec3::X * (PIVOT_RADIUS * self.pivot_side());
                self.planted_hoof() - Quat::from_rotation_y(self.yaw()) * pivot
            }
            Phase::Recover => self.turn_at.lerp(vec3(0., 0., self.restart_z()), u),
            Phase::Bow => self.turn_at - Vec3::Z * self.bow_step * ease(self.time / 0.67),
            Phase::Complete => self.turn_at - Vec3::Z * self.bow_step,
        }
    }
    /// Distance-driven gait, in radians.
    pub fn stride(&self) -> f32 {
        self.stride
    }
    pub fn speed(&self) -> f32 {
        self.speed
    }
    fn lift_at(&self, side: f32, time: f32) -> f32 {
        let end = if self.double_turn && side == self.lead {
            self.feel.ox.double_plant
        } else {
            STEPS[usize::from(side == self.lead)]
        };
        let u = (1. + (time - end) / 0.32).clamp(0., 1.);
        (PI * u).sin().powi(2)
    }
    pub fn step_lift(&self, side: f32) -> f32 {
        if self.phase == Phase::Tell {
            self.lift_at(side, self.time)
        } else {
            0.
        }
    }
    /// Height of the outgoing step, for lowering a raised hoof into a pivot.
    pub fn departed_lift(&self, side: f32) -> f32 {
        match self.handoff {
            Some((Phase::Tell, progress, ..)) => {
                self.lift_at(side, progress * self.tell_duration())
            }
            _ => 0.,
        }
    }
    pub(super) fn hoofbeat(&self) -> bool {
        if self.double_turn {
            return self.planted() && self.time < self.feel.ox.double_plant + DT * 0.5;
        }
        self.phase == Phase::Tell && STEPS.iter().any(|s| (self.time - s).abs() <= DT * 0.5)
    }
    /// Signed in the local X axis of the yoke; never a screen-space index.
    pub fn side(&self) -> f32 {
        match self.phase {
            Phase::Bow if self.double_turn => self.lead,
            Phase::Pivot | Phase::Sweep | Phase::Bow | Phase::Complete => -self.lead,
            Phase::Recover => self.recover_side,
            Phase::Tell | Phase::Charge => self.lead,
        }
    }
    pub fn target(&self) -> Vec3 {
        self.bell(self.side())
    }

    /// Centre of the lane at full extension, before pendulum sway.
    /// This lets the player line up while the shoulder is still opening.
    /// Only the moving bronze at target() can actually score a return.
    pub fn charge_lane(&self) -> Vec3 {
        self.target()
            .with_x(self.origin().x + (YOKE + EXTENSION) * self.lead)
    }

    /// The previous pass can finish under the shoulder that leads next.
    /// Mark a line back out of the turning circle until the player has
    /// room for the split and a human-length response to the recall cue.
    /// A planted hoof is a second answer up close. Never point away from it.
    pub fn run_up(&self, p: crate::flight::Pose) -> Option<Vec3> {
        if self.lesson == super::Lesson::Sweep
            || !matches!(self.phase, Phase::Recover | Phase::Tell)
            || (self.phase == Phase::Tell && self.answered)
            || self.planted()
            || self.loose > 0.
            || p.home != [true; 3]
        {
            return None;
        }
        let side = if (self.lesson == super::Lesson::Final || self.double_turn)
            && self.phase == Phase::Recover
        {
            -self.lead
        } else {
            self.lead
        };
        let waist = vec3((YOKE + EXTENSION) * side, 0., START + 0.3);
        let d = p.feet.with_y(0.) - waist;
        // Leave room for the momentum of a long exit from the first sweep.
        // Hold the mark still while the Saint runs out. The raised route
        // already lands farther from the next shoulder.
        let (radius, run_z) = if self.rematch {
            (8.1, 0.75)
        } else {
            let drift = (1.4 * (self.sweep_exit - YOKE - EXTENSION)).clamp(0., 2.2);
            (6.6 + drift, 1.3)
        };
        // Aim beyond the point where the instruction changes.
        (d.length() < radius).then_some(waist + vec3(side * (radius + 1.4), 1.15, run_z))
    }

    /// World-space far bell along this turn. The projected warning on the
    /// stones uses the same rotating hinge and pendulum as actual contact.
    pub fn sweep_point(&self, fraction: f32) -> Vec3 {
        let start = match self.phase {
            Phase::Pivot => {
                self.ticks + ((self.duration() - self.time - self.lag).max(0.) / DT).round() as u64
            }
            Phase::Sweep => self.ticks.saturating_sub(u64::from(self.elapsed)),
            _ => return self.target(),
        };
        let mut turn = self.clone();
        turn.phase = Phase::Sweep;
        // The warning is a forecast of actual future ticks, independent of
        // where the redraw falls between the two current samples.
        turn.lag = 0.;
        turn.elapsed = (turn.duration() * fraction.clamp(0., 1.) / DT).round() as u32;
        turn.time = turn.elapsed as f32 * DT;
        turn.ticks = start + u64::from(turn.elapsed);
        turn.target()
    }

    /// During a rematch the unplanted shoulder lifts on the pivot. The
    /// early crossing needs height. Late in the turn the same bell falls
    /// back into the low lane, even if the charge ran its full course.
    pub fn high_sweep(&self) -> bool {
        self.rematch
            && (self.phase == Phase::Pivot
                || (self.phase == Phase::Sweep && self.sweep_lift() > 1.))
    }

    /// Height added to both the live sweep and its printed danger band.
    /// Carry the actual contact height through a successful early exit.
    pub fn sweep_lift(&self) -> f32 {
        if !self.rematch {
            return 0.;
        }
        let raised = |u: f32| 2. * (1. - ease((u - 0.32) / 0.36));
        match self.phase {
            Phase::Pivot => 2. * ease((self.progress() - 0.16) / 0.84),
            Phase::Sweep => raised(self.progress()),
            Phase::Recover | Phase::Bow => match self.handoff {
                Some((Phase::Sweep, u, ..)) => raised(u) * (1. - ease(self.time / 0.64)),
                _ => 0.,
            },
            _ => 0.,
        }
    }

    /// Center of the bronze waist in world space for either bell.
    pub fn bell(&self, side: f32) -> Vec3 {
        let active = side == self.side();
        let weight = match self.phase {
            Phase::Pivot => {
                let shift = ease(self.time / 0.72);
                if active {
                    shift
                } else if matches!(self.handoff, Some((Phase::Tell | Phase::Charge, ..))) {
                    1. - shift
                } else {
                    0.
                }
            }
            Phase::Recover => f32::from(active) * (1. - ease(self.time / 0.65)),
            Phase::Tell => f32::from(active) * ease(self.time / 0.58),
            Phase::Complete => 0.,
            Phase::Bow => f32::from(active) * (1. - ease(self.time / 0.5)),
            _ => f32::from(active),
        };
        let t = ((self.ticks % 1200) as f32 - self.lag / DT) / 1200. * TAU;
        let opening = 0.16 * (t * 5. + side).sin();
        let x = YOKE + opening * 0.4 + weight * (EXTENSION + opening * 0.6);
        let y = 2.08 + 0.065 * (t * 6. + side).cos() - weight * 0.075;
        let z = -0.25 + 0.11 * (t * 4. + side).sin();
        // Swing outward first, then up. Both the articulated yoke and the
        // sweep preview sample this same moving waist.
        let lift = if active { self.sweep_lift() } else { 0. };
        let reach = x + lift * (0.84 - 0.2 * lift);
        let high = if self.double_turn && side == self.lead {
            match self.phase {
                Phase::Tell => self.commit(),
                Phase::Charge => 1.,
                Phase::Recover | Phase::Bow => 1. - ease(self.time / 0.52),
                _ => 0.,
            }
        } else {
            0.
        };
        let pendulum = vec3(side * reach, y + lift + 1.26 * high, z);
        let salute = vec3(side * 0.56, 1.33 - 0.18 * self.bow(), 4.27);
        // Swing outside the shoulder before the two waists meet in front.
        let sweep = (PI * self.meet()).sin();
        let local = pendulum.lerp(salute, self.meet()) + vec3(side * 1.16, 0., 0.57) * sweep;
        self.origin() + Quat::from_rotation_y(self.yaw()) * local
    }
}
