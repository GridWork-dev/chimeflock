//! Extra answers to the charge. They change the next line of travel, never
//! the scoring rules. A return still has to bring a real group into bronze.
use super::{
    CHARGE_WIDTH, Ceremony, Feedback, PLANT_AT, Phase, STRIDE, charge_back, motion::STEPS,
};
use crate::flight::{DT, Events, Flight, Form, Pose, ease, seconds};
use glam::{Quat, Vec3, vec3};
use std::f32::consts::TAU;

// The warning before a rush, the time a sent group needs and the earliest
// rush come from the run's tuning (`Feel::ox`).
const CARRY: f32 = 0.25;
const PACE: f32 = 12.;
const RETRY: f32 = 0.30;
const REACH: f32 = 1.92;
const READ_EDGE: f32 = 6.2;
// Leave half the charging flank outside the widest repeated line. A steeper
// heading would carry the inside forehoof across the spine at full stride.
const CUT_EDGE: f32 = READ_EDGE - CHARGE_WIDTH * 0.5;

#[derive(Clone, Copy, Debug)]
struct Check {
    tick: u64,
    foot: Vec3,
    side: f32,
    hand: f32,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Tactics {
    // Snapshot the approach at the start of a rush, never during its attack.
    pub(super) lane: Option<f32>,
    aim: Option<(u64, f32)>,
    watching: bool,
    closing: bool,
    bait: Option<u64>,
    // Only a rush that actually followed a scout teaches the next tell.
    wary: Option<f32>,
    check: Option<Check>,
    spent: bool,
    tried: Option<u64>,
}

impl Tactics {
    pub(super) fn enter(&mut self, phase: Phase) {
        if phase == Phase::Charge {
            self.wary = self.bait.and(self.aim).map(|(_, x)| x.signum());
        }
        if phase == Phase::Tell {
            self.aim = None;
            self.bait = None;
            self.watching = false;
            self.closing = false;
        }
        if matches!(phase, Phase::Tell | Phase::Pivot) {
            self.spent = false;
        }
    }
}

/// A short tangent through the normal velocity solver. It cannot displace
/// through scenery or put the grounded player in the air by itself.
#[derive(Clone, Debug, Default)]
pub(in crate::flight) struct Shoulder {
    pivot: Vec3,
    turn: f32,
    left: u16,
    lane: Option<Lane>,
}

#[derive(Clone, Debug)]
struct Lane {
    side: f32,
    edge: f32,
    launch_edge: f32,
}

impl Shoulder {
    pub(in crate::flight) fn around(pivot: Vec3, turn: f32) -> Self {
        Self {
            pivot,
            turn,
            left: seconds(CARRY),
            lane: None,
        }
    }

    pub(in crate::flight) fn active(&self) -> bool {
        self.left > 0
    }

    fn tangent(&self, feet: Vec3) -> Vec3 {
        let tangent = Vec3::Y.cross(feet - self.pivot).normalize_or_zero() * self.turn;
        let Some(lane) = &self.lane else {
            return tangent;
        };
        // Open towards the outside of the moving ribs, then roll out along
        // their flank. A stationary pivot would curl back into the charge.
        let gap = lane.edge - lane.side * feet.x;
        let out = (tangent.x * lane.side).max(gap.clamp(0., 0.95));
        let along = (1. - out * out).max(0.).sqrt();
        vec3(lane.side * out, 0., -self.turn * lane.side * along)
    }

    pub(in crate::flight) fn takeoff(&mut self, velocity: Vec3) -> Option<Vec3> {
        if !self.active() {
            return None;
        }
        if let Some(lane) = &mut self.lane {
            lane.edge = lane.launch_edge;
        }
        velocity.with_y(0.).try_normalize()
    }

    /// Give the lens back its heading during the last tenth of a second.
    /// Rotate the outgoing tangent instead of blending away its speed.
    pub(in crate::flight) fn exit(&self, velocity: Vec3, yaw: f32) -> Vec3 {
        if !self.active() || self.left > seconds(0.1) {
            return Vec3::ZERO;
        }
        let weight = ease(1. - f32::from(self.left - 1) * DT / 0.1);
        let from = (-velocity.x).atan2(-velocity.z);
        let turn = crate::flight::wrap(yaw - from);
        Quat::from_rotation_y(from + turn * weight) * Vec3::NEG_Z
    }

    pub(in crate::flight) fn carry(&mut self, feet: Vec3, velocity: Vec3, input: Vec3) -> Vec3 {
        if !self.active() {
            return velocity;
        }
        let tangent = self.tangent(feet);
        let weight = ease(f32::from(self.left) * DT / CARRY);
        self.left -= 1;
        // Let a firm counter-steer fully override the arc while held.
        // Never cap a faster launch.
        let turn = input.length() - input.dot(tangent);
        let speed = velocity.length().max(PACE);
        velocity.lerp(tangent * speed, weight * (0.84 - 0.74 * turn).max(0.))
    }
}

impl Ceremony {
    pub fn check_age(&self) -> f32 {
        self.age(self.tactics.check.map(|c| c.tick))
    }

    pub fn check_side(&self) -> f32 {
        self.tactics.check.map_or(0., |c| c.side)
    }

    /// Contact anchor for the last successful sleeve, fixed on the paving.
    pub fn checked_hoof(&self) -> Option<Vec3> {
        self.tactics.check.map(|c| c.foot)
    }

    /// The arm nearest the Ox changes when the Saint runs in reverse.
    pub fn check_hand(&self) -> f32 {
        if self.check_age() < 0.5 {
            self.tactics.check.map_or(0., |c| c.hand)
        } else {
            0.
        }
    }

    pub fn feint_age(&self) -> f32 {
        self.age(self.tactics.bait)
    }

    pub fn cutoff_age(&self) -> f32 {
        self.age(self.tactics.aim.map(|(tick, _)| tick))
    }

    /// Signed metres to the chosen lane. Both a feint and an anticipated
    /// retreat can move the charge. Once shown, the line cannot retarget.
    pub fn cutoff(&self) -> f32 {
        if self.double_turn {
            return if self.phase == Phase::Tell && !self.planted() {
                -2.65 * self.lead
            } else {
                2.65 * self.lead
            };
        }
        self.tactics.aim.map_or(0., |(_, x)| x)
    }

    /// A visible group can still divert this tell. A committed line is final.
    pub fn taking_bait(&self) -> bool {
        !self.double_turn
            && self.phase == Phase::Tell
            && self.tactics.aim.is_none()
            && !self.answered
            && self.duration() - self.time >= self.feel.ox.warn
    }

    /// A new send needs time to cover the ten-metre line at 29 m/s,
    /// including a little space for the third group trailing the mask.
    /// Scouts already on their way still have the entire listening window.
    pub fn time_for_feint(&self) -> bool {
        self.taking_bait()
            && !self.tactics.closing
            && self.duration() - self.time >= self.feel.ox.warn + self.feel.ox.send_time
    }

    /// A close approach can start the charge before the full tell runs out.
    /// Check the current pose for the rush and the next scout's travel time
    /// for its cue. An actual scout can still beat the rush on a late bank.
    pub(super) fn close_approach(&self, p: Pose, ahead: f32) -> bool {
        let first = (self.feel.ox.first_rush - self.time).max(0.);
        if first > ahead {
            return false;
        }
        let offset = (p.feet - self.charge_path(0.)).with_y(0.);
        let v = p.velocity.with_y(0.);
        let t = (-offset.dot(v) / v.length_squared().max(f32::EPSILON)).clamp(first, ahead);
        (offset + t * v).length_squared() < 8. * 8.
    }

    /// The folded ear marks the flank the Ox distrusts until the second
    /// stamp. The other flank can still draw the charge immediately.
    pub fn wary_side(&self) -> Option<f32> {
        if self.rematch && self.taking_bait() && self.time < STEPS[1] {
            self.tactics.wary
        } else {
            None
        }
    }

    pub(super) fn read_lane(&mut self, game: &Flight, events: Events, out: &mut Feedback) {
        if !self.taking_bait() {
            return;
        }
        let p = game.pose;
        self.tactics.closing = self.close_approach(p, self.feel.ox.send_time);
        let offset = self.origin();
        self.tactics.watching |= events.feint;
        // Read the visible group only when it has really opened a gap.
        // A blocked scout, an instant recall or a high feint draws no turn.
        if self.tactics.watching
            && let Some(i) = game.feint_group()
            && game.feint_visible()
        {
            let scout = p.flock[i];
            let rel = scout - offset;
            if scout.distance(p.center()) >= 2.7
                && (1.25..=8.5).contains(&rel.x.abs())
                && (-1.8..=14.).contains(&rel.z)
                && rel.y < 5.
                && self.wary_side() != Some(rel.x.signum())
            {
                self.tactics.aim = Some((self.ticks, rel.x.clamp(-3.8, 3.8)));
                self.tactics.bait = Some(self.ticks);
                out.feint = true;
                return;
            }
        }
        // Only the invitation rematch studies the player's approach. Give
        // the two ordinary hoof tells before it reads a repeated lane, or
        // the exposed side of a retreat. A late sidestep beats the read.
        let rel = p.feet - offset;
        if !self.rematch
            || self.time < STEPS[1]
            || !(1.85..=READ_EDGE).contains(&rel.x.abs())
            || !(0.5..=20.).contains(&rel.z)
            || rel.y > 4.5
        {
            return;
        }
        let repeated = self.tactics.lane.is_some_and(|x| (x - rel.x).abs() < 1.45);
        if repeated || p.velocity.z > 3. {
            // A repeated run can be wider than the lane a scout can draw.
            // Commit to that actual flank, then leave a sidestep unanswered.
            let x = rel.x + 0.16 * p.velocity.x.clamp(-5., 5.);
            self.tactics.aim = Some((self.ticks, x.clamp(-CUT_EDGE, CUT_EDGE)));
        }
    }

    /// The actual stamp sounds even if an early swing put the sleeve on
    /// cooldown. A bell can interrupt the tell on the very same tick.
    pub fn stamping_hoof(&self) -> Option<Vec3> {
        if self.double_turn {
            return self
                .planted()
                .then(|| self.origin() + vec3(1.2 * self.lead, 0., 1.88));
        }
        let time = match (self.phase, self.departed()) {
            (Phase::Tell, _) => self.time,
            (Phase::Pivot, Some((Phase::Tell, u, ..))) if self.elapsed == 0 => {
                u * self.tell_duration()
            }
            _ => return None,
        };
        STEPS
            .into_iter()
            .zip([-self.lead, self.lead])
            .find(|(at, _)| (0.0..0.22).contains(&(time - at)))
            .map(|(_, side)| self.origin() + vec3(1.2 * side, 0., 1.88))
    }

    /// Current planted sole. Front steps match the animation's alternating
    /// gait and 0.1 m toe offset. At the pivot use the fixed middle hoof.
    pub fn check_point(&self) -> Option<Vec3> {
        if self.tactics.spent || self.loose > 0. || self.age(self.tactics.tried) < RETRY {
            return None;
        }
        if self.double_turn {
            return self.stamping_hoof();
        }
        match self.phase {
            Phase::Tell => self.stamping_hoof(),
            Phase::Charge if self.speed() >= 2.6 => {
                let cycle = self.stride() / TAU;
                let side = if cycle < 0.5 { -1. } else { 1. };
                let stance = cycle.rem_euclid(0.5);
                (stance < 0.40).then(|| {
                    self.origin()
                        + self.charge_heading()
                            * vec3(1.2 * side, 0., 1.78 + (0.26 - stance) * STRIDE)
                        + Vec3::Z * 0.1
                })
            }
            Phase::Pivot if self.progress() >= PLANT_AT => Some(self.planted_hoof()),
            _ => None,
        }
    }

    pub fn check_open(&self, game: &Flight) -> bool {
        if self.check_at(game, game.pose.feet).is_none() {
            return false;
        }
        // A press on this frame meets the next pose of the hoof. Retire
        // the prompt before liftoff or a running exit from sleeve reach.
        let mut next = self.clone();
        next.advance_gait();
        next.check_at(game, game.pose.feet + game.pose.velocity * DT)
            .is_some()
    }

    fn check_at(&self, game: &Flight, feet: Vec3) -> Option<Vec3> {
        if !game.grounded || !matches!(game.form, Form::Gathered) || self.call.is_some() {
            return None;
        }
        let foot = self.check_point()?;
        let right = Quat::from_rotation_y(self.yaw()) * Vec3::X;
        let side = (foot - self.origin()).dot(right).signum();
        let reach = REACH
            + if self.double_turn && game.groups.contains(&crate::flight::Species::Beetle) {
                game.feel.ox.beetle_reach
            } else {
                0.
            };
        ((feet - self.origin()).dot(right) * side >= CHARGE_WIDTH
            && feet.distance_squared(foot) <= reach * reach)
            .then_some(foot)
    }

    pub(super) fn check(&mut self, game: &mut Flight, out: &mut Feedback) {
        let foot = self.check_at(game, game.pose.feet);
        // Swinging early never buffers a free check on the next step.
        self.tactics.tried = Some(self.ticks);
        let Some(foot) = foot else { return };
        let origin = self.origin();
        let axis = Quat::from_rotation_y(self.yaw());
        let side = (game.pose.feet - origin).dot(axis * Vec3::X).signum();
        let mut shoulder = Shoulder::around(origin + axis * Vec3::Z * 0.98, side);
        // Carry a reverse approach round the front rather than cancelling
        // the run. A standing check opens the way down the outside flank.
        let feet = game.pose.feet;
        if game.pose.velocity.dot(shoulder.tangent(feet)) < -2. {
            shoulder.turn *= -1.;
        }
        // A check against the second stamp can still be carrying the
        // Saint when the Ox releases the rush.
        if !self.double_turn
            && (self.phase == Phase::Charge || (self.phase == Phase::Tell && self.time >= STEPS[1]))
        {
            // Project the outside rear corner along the committed lane.
            // Running with the charge carries the Saint further ahead
            // before the ribs pass. Never lead beyond the end of the rush.
            let end = self.charge_path(1.) - origin;
            let edge = |distance| {
                let ahead = if shoulder.turn == side { 0. } else { distance };
                let depth = feet.z - origin.z + charge_back(CHARGE_WIDTH) + ahead;
                let lead = (end.x * side).max(0.) * (depth / end.z.max(f32::EPSILON)).clamp(0., 1.);
                origin.x * side + lead + CHARGE_WIDTH + 0.45
            };
            shoulder.lane = Some(Lane {
                side,
                edge: edge(PACE * CARRY),
                // A neutral launch continues down the lane during the turn
                // and the brief deceleration after handing back the stick.
                launch_edge: edge(game.feel.motion.fly * (CARRY + 0.1)),
            });
        }
        game.pose.velocity = shoulder.tangent(feet) * PACE;
        self.tactics.check = Some(Check {
            tick: self.ticks,
            foot,
            side,
            hand: -shoulder.turn,
        });
        game.shoulder = shoulder;
        self.tactics.spent = true;
        out.check = true;
    }
}
