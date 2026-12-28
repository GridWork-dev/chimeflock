//! The same foot curve drives the skeleton and the mark on wet paving.
use super::{PI, Quat, TAU, Vec3, lerp, smoothstep};
use cf_gameplay::flight::{DT, Events, FLOAT_HEIGHT, Pose, stride_length, wrap};

#[derive(Clone, Copy, Debug)]
struct Plant {
    ball: Vec3,
    heading: f32,
    time: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub(in crate::flight) struct Stance {
    feet: [Option<Plant>; 2],
    previous: Vec3,
    drift: Vec3,
    time: f32,
    last_step: f32,
    ground_speed: f32,
    ground_phase: f32,
    pivot: [f32; 2],
    petals: [[f32; 3]; 2],
    touchdown: Option<(f32, f32)>,
}

impl Stance {
    // Capture the actual stance on a fixed step. Camera changes, frame rate
    // and seeking through a rehearsal must not change the planted foot.
    pub(in crate::flight) fn observe(&mut self, p: Pose, e: Events) {
        // A moving float carries the feet without adding velocity. Keep the
        // anchor relative to the deck and interpolate that translation too.
        self.drift = Vec3::ZERO;
        if p.feet.y == FLOAT_HEIGHT && self.previous.y == FLOAT_HEIGHT {
            self.drift = (p.feet - self.previous - p.velocity * DT).with_y(0.);
            for plant in self.feet.iter_mut().flatten() {
                plant.ball += self.drift;
            }
        }
        self.previous = p.feet;
        self.time = p.time;
        // A planted turn follows actual travel, including a step that
        // glanced off a post. Use the signed sideways speed so a reversal
        // through zero cannot randomly pick a hip.
        let turn = p.forward().cross(p.velocity).y / p.horizontal_speed().max(1.6);
        self.pivot = [
            self.pivot[1],
            lerp(self.pivot[1], turn * (1. - p.airborne), 0.40),
        ];
        self.petals[0] = self.petals[1];
        self.petals[1] = p
            .flock
            .map(|group| smoothstep(0., 1.65, group.distance(p.center())));
        if e.impact > 0. {
            self.touchdown = Some((p.time, e.impact));
        }
        if p.airborne == 0. {
            self.last_step = p.time;
            self.ground_speed = p.gait_speed;
            self.ground_phase = p.stride;
        }
        if p.airborne > 0.5 || e.impact > 0. {
            self.feet = [None; 2];
        }
        if e.step || e.impact > 0. {
            let side = p.stride.cos().signum();
            let heading = p.yaw + Gait::new(p.gait_speed).shoe_yaw(side);
            self.feet[usize::from(side > 0.)] = Some(Plant {
                ball: footfall(p) + Quat::from_rotation_y(heading) * BALL.with_y(0.),
                heading,
                time: p.time,
            });
        }
    }

    pub(super) fn pivot(&self, time: f32) -> f32 {
        let lag = ((self.time - time) / DT).clamp(0., 1.);
        lerp(self.pivot[1], self.pivot[0], lag)
    }

    // Follow the actual distance of each group, including detours and
    // delayed starts. Leave a gap until that specific group is home.
    pub(super) fn petals(&self, p: &super::Pose) -> [f32; 3] {
        let lag = ((self.time - p.time) / DT).clamp(0., 1.);
        std::array::from_fn(|i| {
            if p.settled[i] {
                0.
            } else if self.time == 0. {
                1.
            } else {
                0.2 + 0.8 * lerp(self.petals[1][i], self.petals[0][i], lag)
            }
        })
    }

    // The hem is still travelling when the knees compress. It lifts a
    // little later, then comes to rest behind the shoulder seam.
    pub(super) fn hem(&self, p: &super::Pose) -> f32 {
        let Some((at, impact)) = self.touchdown else {
            return p.landing;
        };
        let age = p.time - at;
        impact * smoothstep(0.018, 0.11, age) * (1. - smoothstep(0.11, 0.30, age))
    }

    // The forward impulse can accelerate a standing Saint to a sprint
    // before either boot has left the paving. Keep the shape of that last
    // step until the knees begin folding, then pick up the landing leg.
    pub(super) fn depart(&self, p: &super::Pose) -> (f32, f32) {
        let age = p.time - self.last_step;
        if self.time == 0. || p.airborne <= 0. || !(0. ..0.135).contains(&age) {
            return (p.speed, p.stride);
        }
        let t = smoothstep(0.024, 0.135, age);
        (
            lerp(self.ground_speed, p.speed, t),
            lerp(self.ground_phase, p.stride, t),
        )
    }

    // Blend the draw of the silk, rather than the speed feeding its
    // nonlinear curve. Even a short Launch then has time to unfurl.
    pub(super) fn stream(&self, p: &super::Pose) -> f32 {
        let draw = smoothstep(0., 13., super::finite(p.speed));
        let age = p.time - self.last_step;
        if self.time == 0. || p.airborne <= 0. || !(0. ..0.18).contains(&age) {
            return draw;
        }
        lerp(
            smoothstep(0., 13., self.ground_speed),
            draw,
            smoothstep(0., 0.18, age),
        )
    }

    // Preserve both translation and shoe heading. Roll the ankle around
    // the captured ball of the foot, then peel away as the knee lifts.
    pub(super) fn hold(
        &self,
        p: &super::Pose,
        m: &super::Motion,
        side: f32,
        ankle: &mut Vec3,
        pitch: &mut f32,
    ) -> f32 {
        let yaw = m.gait.shoe_yaw(side);
        let Some(anchor) = self.feet[usize::from(side > 0.)] else {
            return yaw;
        };
        let age = m.time - anchor.time;
        let phase = (m.stride + if side < 0. { PI } else { 0. }).rem_euclid(TAU);
        let support = phase / (2. * m.gait.midstance());
        if !(0. ..0.65).contains(&age) || support >= 1.34 || m.airborne >= 0.38 {
            return yaw;
        }
        let lag = ((self.time - m.time) / DT).clamp(0., 1.);
        let point = anchor.ball - self.drift * lag;
        let ball = Quat::from_rotation_x(*pitch) * BALL;
        let sole = Quat::from_rotation_y(anchor.heading) * ball;
        let shift = (point - sole - *ankle).with_y(0.);
        let turn = wrap(anchor.heading - p.yaw - yaw);
        let landing = self.touchdown.is_some_and(|(at, _)| at == anchor.time);
        if landing {
            // Keep the ball of the boot in place through the transfer,
            // then peel up before releasing sideways into a hard turn.
            let peel = smoothstep(0.12, 0.30, shift.length())
                * smoothstep(0.14, 0.31, turn.abs())
                * smoothstep(0.033, 0.054, age)
                * (1. - smoothstep(0.095, 0.17, age))
                * (1. - smoothstep(1., 1.34, support));
            *pitch -= 0.40 * peel;
            *ankle += Quat::from_rotation_y(anchor.heading)
                * (ball - Quat::from_rotation_x(*pitch) * BALL)
                + Vec3::Y * (0.074 * peel);
        }
        // Release to a pivot instead of dragging a planted leg through its
        // partner on an abrupt reversal. Never pin to an earlier stair.
        let weight = (1. - smoothstep(0.76, 1.18, support))
            * (1. - smoothstep(0.39, 0.65, age))
            * (1. - smoothstep(0., 0.38, m.airborne))
            * (1. - smoothstep(0.02, 0.13, (point.y - p.feet.y).abs()))
            * (1. - smoothstep(0.36, 1., turn.abs()))
            * (1.
                - smoothstep(
                    if landing { 0.23 } else { 0.10 },
                    if landing { 0.41 } else { 0.27 },
                    shift.length(),
                ));
        *ankle += shift * weight;
        yaw + turn * weight
    }
}

#[derive(Clone, Copy)]
pub(super) struct Gait {
    pub(super) moving: f32,
    pub(super) run: f32,
    length: f32,
    support: f32,
}

// Match the sole edge in draw_leg. The ankle rotates about this point
// just before a step leaves the paving.
pub(super) const BALL: Vec3 = Vec3::new(0., -0.082, -0.085);

impl Gait {
    pub(super) fn new(speed: f32) -> Self {
        let length = stride_length(speed);
        let moving = smoothstep(0., 1.5, speed);
        let run = smoothstep(1.6, 7.2, speed);
        // A walk overlaps the two contacts. As the stride lengthens, the
        // sole still only travels as far as the leg can reach.
        let support = (0.54 * length).min(0.80 - 0.062 * run);
        Self {
            moving,
            run,
            length,
            support,
        }
    }

    pub(super) fn midstance(self) -> f32 {
        PI * self.support / self.length
    }

    pub(super) fn walk(self) -> f32 {
        self.moving * (1. - self.run)
    }

    pub(super) fn shoe_yaw(self, side: f32) -> f32 {
        -side * 0.08 * (1. - self.run)
    }

    pub(super) fn foot(self, side: f32, phase: f32) -> (Vec3, f32) {
        let Self {
            moving,
            run,
            length,
            support,
        } = self;
        let on_ground = 2. * self.midstance();
        let swing = ((phase - on_ground) / (TAU - on_ground)).max(0.);
        let arc = (PI * swing).sin().max(0.);
        let heel_lift = smoothstep(0., 0.11, swing) * (1. - smoothstep(0.12, 0.36, swing));
        let lift = arc.powf(1.45) * lerp(0.099 - 0.024 * swing, 0.45 - 0.19 * swing, run)
            + lerp(0.029, 0.108, run) * heel_lift;
        // While planted, the ankle travels backward in local space by
        // exactly the distance covered over the street. Its recovery curve
        // meets this velocity at both toe-off and the next heel strike.
        let lead = support * lerp(0.5, 0.46, run);
        let recoil = lerp(0.042, 0.11, run) * arc * (TAU * swing).sin();
        let z = length * (phase / TAU - smoothstep(0., 1., swing)) - lead - recoil;
        let point = smoothstep(0., 0.24, swing) * (1. - smoothstep(0.25, 0.71, swing));
        let heel = smoothstep(0.49, 0.8, swing) * (1. - smoothstep(0.8, 1., swing));
        let boot = (lerp(-0.33, -0.88, run) * point + lerp(0.15, 0.23, run) * heel) * moving;
        let ankle = Vec3::new(
            side * (0.115 - 0.02 * run + 0.011 * arc * arc * moving),
            0.085 + lift * moving,
            // Let the arms and heel relax gradually on a slow stick. The
            // ankle must still cover the whole shortened step until rest.
            lerp(0.045 * side, z, smoothstep(0.24, 0.62, length)),
        );
        // Roll onto the ball of the foot before lifting the knee. Let the
        // ankle continue through the same arc into the free swing. In
        // a sprint the shorter, steeper heel lift already leads that arc.
        let push =
            smoothstep(0.71 * on_ground, on_ground, phase) * (1. - smoothstep(0.015, 0.21, swing));
        let roll = -0.282 * self.walk() * push;
        let around_ball = BALL - Quat::from_rotation_x(roll) * BALL;
        let ankle = ankle + Quat::from_rotation_y(self.shoe_yaw(side)) * around_ball;
        (ankle, boot + roll)
    }
}

pub(in crate::flight) fn footfall(p: Pose) -> Vec3 {
    let side = p.stride.cos().signum();
    let gait = Gait::new(p.gait_speed);
    let phase = p.stride + if side < 0. { PI } else { 0. };
    let (ankle, _) = gait.foot(side, phase.rem_euclid(TAU));
    let forward = p.forward();
    p.feet + forward.cross(Vec3::Y) * ankle.x - forward * ankle.z
}
