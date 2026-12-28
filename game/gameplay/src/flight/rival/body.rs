//! The robe on foot. It shares the Saint's solids and court edges.
mod way;
pub(super) use way::reach;

use super::{Court, Pose, Rival, TURN, Vec3};
use crate::flight::{
    BODY, DT, HALF_DEPTH, HALF_WIDTH, RADIUS, approach, damp, stride_length, wrap,
};
use glam::Quat;
use std::f32::consts::{PI, TAU};

/// A few steps. It neither crowds a standing Saint nor lets one walk away.
const NEAR: f32 = 2.7;
const FAR: f32 = 4.6;
const RUN: f32 = 9.6;

impl Pose {
    /// On foot with nothing away from the cloak.
    pub(super) fn gathered(self) -> Self {
        Self {
            home: [true; 3],
            flock: [self.center(); 3],
            ..self
        }
    }
}

pub(super) fn inside(p: Vec3) -> Vec3 {
    let (x, z) = (HALF_WIDTH - RADIUS, HALF_DEPTH - RADIUS);
    Vec3::new(p.x.clamp(-x, x), p.y, p.z.clamp(-z, z))
}

/// The share of a way to the side that the whole robe has clear, from its
/// feet to its hood.
pub(super) fn room(feet: Vec3, off: Vec3, court: &Court) -> f32 {
    // The same width that blocks a body, so standing against a solid is not
    // standing in it.
    const SLIM: f32 = RADIUS - 0.0001;
    let to = feet + off;
    let mut clear = 1_f32;
    for s in &court.solids {
        if feet.y > s.max.y - 0.001 || feet.y + BODY < s.min.y + 0.001 {
            continue;
        }
        let level = |p: Vec3| p.with_y(s.max.y);
        clear = clear.min(s.clearance(level(feet), level(to), SLIM));
    }
    let edge = inside(to) - to;
    for axis in [0, 2] {
        if edge[axis] != 0. {
            clear = clear.min(1. + edge[axis] / off[axis]);
        }
    }
    if clear < 1. {
        clear -= 0.002 / off.length().max(0.01);
    }
    clear.clamp(0., 1.)
}

/// A clear place to stand in front of the Saint, straight ahead if it can.
pub(super) fn facing(saint: Pose, here: Vec3, court: &Court) -> Vec3 {
    [0., 0.7, -0.7, 1.4, -1.4, 2.2, -2.2, PI]
        .into_iter()
        .map(|turn| saint.feet + Quat::from_rotation_y(turn) * saint.forward() * 3.)
        .find(|&p| inside(p) == p && !court.solids.iter().any(|s| s.blocks(p, BODY)))
        .unwrap_or(here)
}

impl Rival {
    pub(super) fn wait(&mut self, saint: Pose, court: &Court) {
        // It never takes the side by a wall, where no turn could cross it.
        let chest = saint.center();
        let room = |side: f32| {
            let out = saint.forward().cross(Vec3::Y) * (side * TURN);
            court.camera_limit(chest, chest + out, RADIUS)
        };
        self.side = if room(self.wish) < room(-self.wish) {
            -self.wish
        } else {
            self.wish
        };
        // It may still arrive at full speed. It stops short of the Saint.
        let gap = (saint.feet - self.pose.feet).with_y(0.);
        let way = gap.normalize_or_zero();
        let fast = self.pose.velocity.dot(way) - (gap.length() - NEAR).max(0.) * 6.;
        self.pose.velocity -= way * fast.max(0.);
        match self.side() {
            Some(side) => self.shoulder(saint, side, court),
            // Never at its back, where the robe would stand in the lens.
            None => {
                let gap = self.pose.feet - saint.feet;
                if gap.dot(saint.forward()) < -0.5 {
                    let side = gap.dot(saint.forward().cross(Vec3::Y));
                    self.shoulder(saint, 1_f32.copysign(side), court);
                } else {
                    self.stand(saint, court);
                }
            }
        }
    }

    /// Walk to a shoulder. In the second exchange it will fly beside this one.
    fn shoulder(&mut self, saint: Pose, side: f32, court: &Court) {
        let ahead = saint.forward();
        let spot = saint.feet + ahead.cross(Vec3::Y) * (side * 3.1) + ahead * 0.4;
        let way = (inside(spot) - self.pose.feet).with_y(0.);
        let gap = (self.pose.feet - saint.feet).with_y(0.);
        // Round the Saint, never through.
        let clear = gap.normalize_or(ahead) * (2.4 - gap.length()).clamp(0., 1.) * 9.;
        let round = gap.normalize_or(ahead).cross(Vec3::Y);
        let past = if way.dot(gap) < 0. && gap.length() < 3.4 {
            round * round.dot(way).signum() * 7.
        } else {
            Vec3::ZERO
        };
        let pace = if way.length() > 0.35 {
            (way * 5.).clamp_length_max(RUN)
        } else {
            Vec3::ZERO
        };
        self.stride(pace + clear + past, court);
        // It looks where the Saint looks.
        self.turn_to(ahead);
    }

    pub(super) fn stand(&mut self, saint: Pose, court: &Court) {
        let gap = (saint.feet - self.pose.feet).with_y(0.);
        let reach = gap.length();
        let way = gap.normalize_or(Vec3::Z);
        let pace = if reach > FAR {
            ((reach - FAR) * 4.).min(RUN)
        } else {
            ((reach - NEAR) * 3.).clamp(-3., 0.)
        };
        self.stride(way * pace, court);
        self.turn_to(gap);
    }

    pub(super) fn rest(&mut self, saint: Pose, court: &Court) {
        self.stride(Vec3::ZERO, court);
        self.turn_to(saint.feet - self.pose.feet);
    }

    /// Returns the distance still to walk.
    pub(super) fn walk_to(&mut self, spot: Vec3, saint: Pose, court: &Court) -> f32 {
        let gap = (spot - self.pose.feet).with_y(0.);
        self.stride((gap * 5.).clamp_length_max(6.), court);
        self.turn_to(saint.feet - self.pose.feet);
        gap.length()
    }

    /// Lose the last of a flight and settle on the paving, clear of the Saint.
    pub(super) fn drift(&mut self, saint: Pose, court: &Court) {
        let gap = (self.pose.feet - saint.feet).with_y(0.);
        let away = (NEAR + 0.8 - gap.length()).clamp(0., 1.);
        let push = gap.normalize_or(-saint.forward()) * away * 7.;
        self.stride(push, court);
        self.turn_to(-gap);
    }

    // A small walking body over the same steps and edges. A robe already
    // overlapping a solid may leave it, so it cannot be trapped there.
    fn stride(&mut self, wish: Vec3, court: &Court) {
        let start = self.pose.feet;
        let grounded = start.y <= court.floor(start, RADIUS, 0.) + 0.001;
        let trapped = court.solids.iter().any(|s| s.blocks(start, BODY));
        let p = &mut self.pose;
        let mut v = p.velocity.with_y(0.);
        v = v.lerp(wish, damp(if grounded { 9. } else { 4.5 }));
        for axis in [0usize, 2] {
            let mut next = p.feet;
            next[axis] += v[axis] * DT;
            next = inside(next);
            match court.step_over(next, start.y, grounded) {
                Ok(clear) => p.feet = clear,
                Err(_) if trapped => p.feet = next,
                Err(_) => v[axis] = 0.,
            }
        }
        let floor = court.floor(p.feet, RADIUS - 0.0001, 0.);
        let mut fall = (p.velocity.y - 22. * DT).clamp(-9., 2.);
        p.feet.y += fall * DT;
        if p.feet.y <= floor {
            p.feet.y = floor;
            fall = 0.;
        }
        let aloft = p.feet.y > floor + 0.05;
        let travel = (p.feet - start).with_y(0.).length();
        p.velocity = v + Vec3::Y * fall;
        p.gait_speed = approach(p.gait_speed, v.length(), 10.);
        p.stride += travel * TAU / stride_length(p.gait_speed.max(v.length()));
        p.airborne = approach(p.airborne, f32::from(u8::from(aloft)), 14.);
        p.scatter = approach(p.scatter, 0., 11.);
        p.landing = approach(p.landing, 0., 9.);
        p.pitch = approach(p.pitch, 0., 9.);
        p.bank = approach(p.bank, 0., 9.);
        *p = p.gathered();
    }

    pub(super) fn turn_to(&mut self, way: Vec3) {
        if way.with_y(0.).length_squared() > 0.01 {
            let turn = wrap((-way.x).atan2(-way.z) - self.pose.yaw);
            self.pose.yaw = wrap(self.pose.yaw + turn * damp(9.));
        }
    }
}
