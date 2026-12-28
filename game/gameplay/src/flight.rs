//! Fixed steps in metres. All timers, cues and contacts belong to the simulation.
//! Rendering can sample interpolated poses without advancing a single bird.
pub mod ceremony;
mod colony;
mod course;
pub mod drill;
pub mod feel;
mod impulse;
pub mod journey;
pub mod lantern;
pub mod layout;
pub mod rival;

pub use colony::{FLOAT_DEPTH, FLOAT_HEIGHT, FLOAT_LINTEL, FLOAT_OPENING, FLOAT_WIDTH};
pub use course::*;
pub use feel::Feel;
use glam::{Quat, Vec2, Vec3, vec3};
pub use impulse::Impulse;
use std::f32::consts::{PI, TAU};
pub const HZ: f32 = 120.;
pub const DT: f32 = 1. / HZ;
// Shipped values from content/tuning/flight.toml. A run reads its own copy
// in `Flight::feel`. These serve tests and helpers that have no run.
#[cfg(test)]
const RUN: f32 = feel::EMBEDDED.motion.run;
#[cfg(test)]
const FLY: f32 = feel::EMBEDDED.motion.fly;
#[cfg(test)]
const OPEN_TIME: f32 = feel::EMBEDDED.motion.open_time;
pub(crate) const BODY: f32 = 1.85;
const RETURN_DELAYS: [u16; 3] = feel::EMBEDDED.motion.return_delays;

/// The three group slots have a fixed order, independent of who flies in them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Species {
    #[default]
    Starling,
    Beetle,
    Spider,
}

impl Species {
    pub const ALL: [Self; 3] = [Self::Starling, Self::Beetle, Self::Spider];

    /// The first two species were recorded as a single bit per group.
    pub fn original(beetle: bool) -> Self {
        if beetle { Self::Beetle } else { Self::Starling }
    }
}

/// Metres from one right heel strike to the next. About 1.4 m at a
/// walking pace and 4 m at a run. The rig uses the same distance to keep
/// a planted foot still while the body moves over it.
pub fn stride_length(gait_speed: f32) -> f32 {
    let short = 0.24 + 0.78 * gait_speed;
    short.min(0.68 + 0.45 * gait_speed).clamp(0.24, 4.)
}

fn ease(t: f32) -> f32 {
    let u = t.clamp(0., 1.);
    u * u * (3. - 2. * u)
}

/// Lift input to hold a slope in open air at cruise speed, using the
/// shipped tuning. A run can ask `flight.feel.motion.cruising_lift`.
pub fn cruising_lift(slope: f32) -> f32 {
    feel::EMBEDDED.motion.cruising_lift(slope)
}

/// Steering that continues through an early landing or recall. Keep
/// one-shot gestures and the pilot's automatic glide out of predictions.
#[derive(Clone, Copy, Debug, Default)]
pub struct Release {
    pub movement: Vec2,
    pub yaw: f32,
    /// Change in yaw per simulation tick from a held camera control.
    pub turn: f32,
    pub coast: bool,
}

impl Release {
    fn advance(&mut self) -> Input {
        if self.turn != 0. {
            self.yaw = wrap(self.yaw + self.turn);
        }
        Input {
            movement: self.movement,
            yaw: self.yaw,
            coast: self.coast,
            ..Input::default()
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    /// Local X right, Y forward, length clamped to one.
    pub movement: Vec2,
    /// Yaw in radians about world Y. Positive turns left.
    pub yaw: f32,
    pub lift: f32,
    pub held: bool,
    /// Send one group ahead on this tick. Only accepted during a held slip.
    pub feint: bool,
    /// Physical group grip, independent of its one-shot edge.
    pub feint_held: bool,
    /// A deliberate stationary takeoff suppresses the neutral grip's glide.
    pub hover: bool,
    /// Keep existing momentum for a short, hands-off Launch recall.
    /// Releasing this permission brakes immediately.
    pub coast: bool,
    pub launch: bool,
    /// An explicit second recall retracts a queued grip without forcing a dive.
    pub cancel_launch: bool,
    /// Optional one-step motion request for the flight comparison.
    pub impulse: Impulse,
    pub jump: bool,
    pub land: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Events {
    pub step: bool,
    pub jump: bool,
    pub split: bool,
    /// A group actually left formation. The guardian may or may not bite.
    pub feint: bool,
    /// One sound marks the corner even if all three groups anchor at once.
    pub anchored: bool,
    pub recall: bool,
    /// The grip was released within the minimum opening arc. These wings
    /// still return and can be steered, but have no committed bell line.
    pub short_slip: bool,
    pub wings: u8,
    pub impact: f32,
    /// Centre of the strongest obstructing solid and speed into its normal.
    pub wall: Option<(Vec3, f32)>,
    pub rings: u8,
    pub complete: bool,
}
impl Events {
    fn contact(&mut self, at: Vec3, speed: f32) {
        if self.wall.is_none_or(|(_, v)| v < speed) {
            self.wall = Some((at, speed));
        }
    }
    pub fn combine(&mut self, other: Self) {
        self.step |= other.step;
        self.jump |= other.jump;
        self.split |= other.split;
        self.feint |= other.feint;
        self.anchored |= other.anchored;
        self.recall |= other.recall;
        self.short_slip |= other.short_slip;
        self.wings += other.wings;
        self.impact = self.impact.max(other.impact);
        if let Some((at, speed)) = other.wall {
            self.contact(at, speed);
        }
        self.rings |= other.rings;
        self.complete |= other.complete;
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub feet: Vec3,
    pub velocity: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub bank: f32,
    pub stride: f32,
    /// Pace of the legs and trailing cloth. This never steers the hull.
    pub gait_speed: f32,
    pub scatter: f32,
    pub airborne: f32,
    pub landing: f32,
    pub flock: [Vec3; 3],
    pub home: [bool; 3],
    pub time: f32,
}
impl Default for Pose {
    fn default() -> Self {
        Self {
            feet: SPAWN,
            velocity: Vec3::ZERO,
            yaw: 0.,
            pitch: 0.,
            bank: 0.,
            stride: 0.,
            gait_speed: 0.,
            scatter: 0.,
            airborne: 0.,
            landing: 0.,
            flock: [SPAWN + Vec3::Y; 3],
            home: [true; 3],
            time: 0.,
        }
    }
}
impl Pose {
    pub fn center(self) -> Vec3 {
        self.feet + Vec3::Y * (1.16 - self.scatter * 0.14)
    }
    pub fn forward(self) -> Vec3 {
        Quat::from_rotation_y(self.yaw) * Vec3::NEG_Z
    }
    pub fn horizontal_speed(self) -> f32 {
        self.velocity.with_y(0.).length()
    }
    /// Every channel part of the way to a later pose. Yaw takes the short way.
    fn between(self, b: Self, fraction: f32) -> Self {
        let t = fraction.clamp(0., 1.);
        let a = self;
        let blend = |a: f32, b: f32| a + (b - a) * t;
        Self {
            feet: a.feet.lerp(b.feet, t),
            velocity: a.velocity.lerp(b.velocity, t),
            yaw: a.yaw + wrap(b.yaw - a.yaw) * t,
            pitch: blend(a.pitch, b.pitch),
            bank: blend(a.bank, b.bank),
            stride: blend(a.stride, b.stride),
            gait_speed: blend(a.gait_speed, b.gait_speed),
            scatter: blend(a.scatter, b.scatter),
            airborne: blend(a.airborne, b.airborne),
            landing: blend(a.landing, b.landing),
            flock: std::array::from_fn(|i| a.flock[i].lerp(b.flock[i], t)),
            home: b.home,
            time: blend(a.time, b.time),
        }
    }
}

pub fn wrap(angle: f32) -> f32 {
    (angle + PI).rem_euclid(TAU) - PI
}
fn damp(rate: f32) -> f32 {
    1. - (-rate * DT).exp()
}
fn approach(a: f32, b: f32, rate: f32) -> f32 {
    a + (b - a) * damp(rate)
}
fn seconds(n: f32) -> u16 {
    (n * HZ).round() as u16
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Form {
    Gathered,
    Slip(u16),
    Returning(u16),
}

/// A level return keeps its original timing. A change of surface eases
/// the descent, even just before the last wing arrives.
#[derive(Clone, Debug)]
struct Descent {
    release: f32,
    floor: f32,
    gravity: f32,
    dive: f32,
    crossed: bool,
    /// Ordinary and returning gravity from the run's tuning.
    light: f32,
    heavy: f32,
}

impl Descent {
    fn pull(&self, drop: f32, limit: f32) -> f32 {
        let soft = (drop * 11.2).clamp(6., limit);
        soft + (self.heavy - soft) * self.dive
    }

    fn begin(feet: Vec3, court: &Court, vertical: f32, m: &feel::Motion) -> Option<Self> {
        // Ease a shallow dip into a dive. One mouse count at the release
        // must not switch the whole descent from a float to free fall.
        let dive = ease(-vertical - 0.5);
        if dive >= 1. {
            return None;
        }
        let floor = court.floor(feet, RADIUS, 0.);
        let mut fall = Self {
            release: feet.y,
            floor,
            gravity: 0.,
            dive,
            crossed: false,
            light: m.gravity,
            heavy: m.return_gravity,
        };
        fall.gravity = fall.pull(feet.y - floor, fall.heavy);
        Some(fall)
    }

    fn step(&mut self, feet: Vec3, court: &Court, returning: bool) -> f32 {
        let target = if returning {
            let floor = court.floor(feet, RADIUS, 0.);
            self.crossed |= floor != self.floor;
            let limit = if floor < self.floor {
                self.light
            } else {
                self.heavy
            };
            self.pull(self.release - floor, limit)
        } else if self.crossed {
            self.light
        } else {
            return self.light;
        };
        self.gravity = approach(self.gravity, target, 22.);
        self.gravity
    }
}

#[derive(Clone, Debug)]
pub struct Flight {
    pub court: Court,
    /// One choice per group. Changing the flock does not change the mask.
    pub groups: [Species; 3],
    routes: colony::Routes,
    pulse: impulse::Pulse,
    shoulder: ceremony::Shoulder,
    pub pose: Pose,
    previous: Pose,
    flock_drift: [Vec3; 3],
    form: Form,
    grounded: bool,
    diving: bool,
    early_exit: bool,
    initial_glide: Vec3,
    descent: Option<Descent>,
    landing_stride: f32,
    impact: f32,
    settled: u16,
    spread: f32,
    jumps: u16,
    grace: u16,
    launches: u16,
    recall_pending: bool,
    pub chimes: u8,
    pub last_chime: Option<usize>,
    pub resonance: f32,
    pub ticks: u64,
    /// Rules tuning for this run. Set it before the first step and leave it.
    pub feel: Feel,
    /// The district collision this run was started with. Arches rebuild the
    /// next court from it, so an edited layout file waits for the next run.
    pub layout: layout::Layout,
}
impl Default for Flight {
    fn default() -> Self {
        Self {
            court: Court::default(),
            groups: [Species::Starling; 3],
            routes: colony::Routes::default(),
            pulse: impulse::Pulse::default(),
            shoulder: ceremony::Shoulder::default(),
            pose: Pose::default(),
            previous: Pose::default(),
            flock_drift: [Vec3::ZERO; 3],
            form: Form::Gathered,
            grounded: true,
            diving: false,
            early_exit: false,
            initial_glide: Vec3::ZERO,
            descent: None,
            landing_stride: 0.,
            impact: 0.,
            settled: 0,
            spread: 0.,
            jumps: 0,
            grace: 0,
            launches: 0,
            recall_pending: false,
            chimes: 0,
            last_chime: None,
            resonance: 0.,
            ticks: 0,
            feel: Feel::default(),
            layout: layout::EMBEDDED,
        }
    }
}
impl Flight {
    // Wind and silk can unseat the mask. Preserve real group travel and
    // let the next simulation tick issue the normal recall event.
    pub(super) fn spill(&mut self) {
        self.early_exit = false;
        self.launches = 0;
        self.jumps = 0;
        self.recall_pending = self.slipping();
        if !self.grounded {
            self.diving = true;
            self.pose.velocity.y = self.pose.velocity.y.min(-4.3);
        }
    }

    pub fn grounded(&self) -> bool {
        self.grounded
    }
    /// While the sleeve is carrying momentum, a neutral stick means follow
    /// the planted turn. Clients must distinguish this from forward input.
    pub fn rounding_shoulder(&self) -> bool {
        self.shoulder.active()
    }
    pub fn slipping(&self) -> bool {
        matches!(self.form, Form::Slip(_))
    }
    /// During the first ten return steps a new grip can be buffered,
    /// but it cannot drive the mask until the next slip actually starts.
    pub fn settling_return(&self) -> bool {
        matches!(self.form, Form::Returning(t) if t < 10)
    }
    /// A tap commits to the same short opening arc even if the grip was
    /// released between two updates. Aim can still change along this arc.
    pub fn opening(&self) -> bool {
        matches!(self.form, Form::Slip(t) if t < seconds(self.feel.motion.open_time))
    }
    pub fn home(&self) -> usize {
        self.pose.home.iter().filter(|h| **h).count()
    }
    pub fn interpolated(&self, fraction: f32) -> Pose {
        self.previous.between(self.pose, fraction)
    }

    fn transitions(&mut self, c: Input, direction: Vec3, e: &mut Events) {
        let m = self.feel.motion;
        if self.grounded {
            self.grace = seconds(m.ground_grace);
            self.descent = None;
        }
        if c.jump && !self.slipping() {
            self.jumps = seconds(m.jump_buffer);
        }
        // A deliberate landing or cancellation takes precedence over a
        // buffered grip. A released Carry tap alone is still a real press.
        if c.land || c.cancel_launch {
            self.launches = 0;
        } else if c.launch && (!self.slipping() || self.recall_pending) {
            self.launches = seconds(m.launch_buffer);
        }
        if self.launches > 0 && !self.slipping() && !self.settling_return() {
            self.launches = 0;
            self.jumps = 0;
            self.grace = 0;
            self.grounded = false;
            self.diving = false;
            self.recall_pending = false;
            self.form = Form::Slip(0);
            // A still launch follows the direction the player is looking.
            // A vertical takeoff stays over the same stone. Once the player
            // steers, releasing movement always brakes toward a hover.
            self.initial_glide = if direction.length_squared() < 0.0004 {
                match self.shoulder.takeoff(self.pose.velocity) {
                    Some(turn) => turn,
                    None if c.lift <= 0. => Quat::from_rotation_y(c.yaw) * Vec3::NEG_Z,
                    None => Vec3::ZERO,
                }
            } else {
                Vec3::ZERO
            };
            self.pose.home = [false; 3];
            e.split = true;
        } else if self.grace > 0 && self.jumps > 0 {
            self.pose.velocity.y = m.jump_speed;
            self.jumps = 0;
            self.grace = 0;
            self.grounded = false;
            e.jump = true;
        }
        if c.hover {
            self.initial_glide = Vec3::ZERO;
        }
        if let Form::Slip(t) = self.form {
            // A short tap must still call the flock if the next grip starts
            // before the wings have opened. Early landing remains immediate.
            self.recall_pending |= !c.held;
            if (self.recall_pending && t >= seconds(m.open_time)) || c.land {
                self.recall_pending = false;
                self.form = Form::Returning(0);
                e.recall = true;
                e.short_slip = t <= seconds(m.open_time);
                // The last feather has time to catch a low, level pass.
                // Diving through the release keeps the existing descent.
                self.descent =
                    Descent::begin(self.pose.feet, &self.court, self.pose.velocity.y, &m);
            } else {
                self.form = Form::Slip(t.saturating_add(1));
            }
        }
        if c.land && !self.grounded {
            self.diving = true;
            self.early_exit = true;
        } else if !self.diving && (!self.grounded || self.settled > seconds(0.1)) {
            self.early_exit = false;
        }
        self.grace = self.grace.saturating_sub(1);
        self.jumps = self.jumps.saturating_sub(1);
        // Count the next launch's buffer from recall, not from the tap
        // during the minimum slip. Even a first-tick tap can chain this way.
        if !self.slipping() {
            self.launches = self.launches.saturating_sub(1);
        }
    }

    fn steer(&mut self, direction: Vec3, input: Input) {
        let m = self.feel.motion;
        let lift = input.lift;
        let air = self.slipping();
        let thrust = self.pulse.thrust(&self.feel.launch);
        let returning = self.routes.carry.map_or_else(
            || matches!(self.form, Form::Returning(_)),
            |remaining| remaining > 0,
        );
        let p = &mut self.pose;
        let v = p.velocity.with_y(0.);
        let speed = v.length();
        let direction = if air && input.coast && !input.hover && direction == Vec3::ZERO {
            self.shoulder.exit(v, input.yaw)
        } else {
            direction
        };
        let active = direction.length_squared() > 0.0004;
        // A small correction while braking rotates only some of the remaining
        // momentum. Reach full authority before a held hover strafe.
        let authority = ease((direction.length() - 0.02) / 0.16);
        let (target, rate) = if air {
            let rounding = self.shoulder.active();
            if active || (lift > 0. && !rounding) {
                self.initial_glide = Vec3::ZERO;
            }
            let kick = matches!(self.form, Form::Slip(0..=18));
            let glide = (kick || rounding) && self.initial_glide != Vec3::ZERO;
            let desired = if glide && rounding {
                v.normalize_or(self.initial_glide)
            } else if glide {
                self.initial_glide
            } else {
                direction
            };
            // Spread the launch impulse across the first few physics steps.
            // Reversing against momentum brakes through zero, even with a
            // partially tilted stick. Keep the neutral takeoff at full power.
            let axis = v.normalize_or_zero().dot(desired.normalize_or_zero());
            let mut full_rate = if active {
                m.air_turn + m.air_reverse * ease(-axis)
            } else {
                m.air_neutral
            };
            let headroom = m.fly * m.launch_boost - speed;
            if kick && headroom > 0. {
                // A gentle correction can brake back across the boost limit.
                // Count lift so steep climbs and dives retain their full kick.
                let fade = m.fly * (0.22 - desired.with_y(lift).length());
                full_rate = if headroom >= fade {
                    m.launch_rate
                } else {
                    full_rate + (m.launch_rate - full_rate) * ease(headroom / fade)
                };
            }
            let rate = if glide || authority >= 1. {
                full_rate
            } else {
                m.air_neutral + (full_rate - m.air_neutral) * authority
            };
            let dive = (-lift).clamp(0., 1.);
            (
                desired * (m.fly + dive * m.dive_gain + thrust * (1. - 0.45 * dive)),
                rate,
            )
        } else if self.grounded {
            // Give a hands-off launch one footfall to become a run. A
            // small stick correction takes over gradually, as in the air.
            let released = if returning && input.coast && !input.hover && self.impact > 0. {
                8. + 16. * ease((f32::from(self.settled) * DT - 0.055) / 0.09)
            } else {
                m.run_rate
            };
            // Let the running stride take over as excess speed runs out,
            // or as steering turns across the landing. Reversals brake now.
            let alignment = v.normalize_or_zero().dot(direction.normalize_or_zero());
            let carry = ease((speed - m.run) / 0.5) * ease(alignment / 0.18);
            let held = 25. - 17. * carry;
            (direction * m.run, released + (held - released) * authority)
        } else {
            let carry = if returning { m.return_glide } else { m.run };
            let target = self.pulse.glide(direction, v, direction * carry, m.fly);
            let rate = if active {
                11.8
            } else if self.diving {
                15.
            } else {
                8.
            };
            // Follow the last velocity, even if the player looks back at
            // the bell. There is no new thrust and no target attraction.
            let weight = self.pulse.coast_weight() * (1. - authority);
            (
                target.lerp(v.clamp_length_max(carry), weight),
                rate + (11.8 - rate) * weight,
            )
        };
        // A short bank rotates momentum along the arc. Blend toward a
        // braking turn as the input approaches a true reversal, without a
        // discontinuity in speed or a hard choice of left versus right.
        let response = damp(rate);
        let mut horizontal = v.lerp(target, response);
        if air && active && speed > 1. {
            let from = v / speed;
            let to = direction.normalize_or_zero();
            let cosine = from.dot(to);
            let bank = ease((cosine + 0.98) / 1.11) * ease((speed - 1.) / 4.) * authority;
            let angle = from.cross(to).y.atan2(cosine);
            let arc = Quat::from_rotation_y(angle * response) * from;
            horizontal = horizontal.lerp(arc * approach(speed, target.length(), rate), bank);
        }
        if self.grounded && self.early_exit {
            // A committed sidestep can still be carrying a full launch down
            // the street. Shed only the excess across the chosen first step.
            let side = ease((input.movement.clamp_length_max(1.).x.abs() - 0.72) / 0.28);
            let excess = ease((speed - m.run) / 1.8);
            let plant = ease((0.10 - f32::from(self.settled) * DT) / 0.04);
            let axis = direction.normalize_or_zero();
            let across = horizontal - axis * horizontal.dot(axis);
            horizontal -= across * (damp(13.) * side * excess * plant);
        }
        horizontal = self.shoulder.carry(p.feet, horizontal, direction);
        let vertical = if air {
            let lift = lift.clamp(-1., 1.);
            let y = p.feet.y;
            let climb = if lift > 0. {
                lift * (m.climb + thrust * 0.5) * ((CEILING - y) * 0.5).clamp(0., 1.)
            } else if lift < 0. {
                lift * (m.dive + thrust * 0.5)
            } else {
                0.
            };
            // The same low skim applies to the stones, a step and a roof.
            let above = y - self.court.floor(p.feet, RADIUS - 0.0001, 0.);
            // Relax the skim continuously as the pilot pitches down. Small
            // aim changes graze the paving. A deliberate dive can still hit
            // it at full speed, including on rooftops and the canal steps.
            let dive = (-lift).max(0.);
            let skim = (0.68 - 3.45 * dive * dive - above) * 7.2;
            // A level pass can brush under a low beam. Approach through
            // vertical velocity so the hull and camera stay continuous.
            let climb = if active
                && lift <= 0.
                && horizontal.dot(direction) > 0.
                && let Some(excess) = self.court.skim_lintel(p.feet, horizontal)
            {
                climb.min(-0.36 - 18. * excess)
            } else {
                climb
            };
            // Arrest a dive within half a body when the pilot levels out.
            let response = 22. - 8. * ease(lift.abs() / 0.18);
            approach(p.velocity.y, climb.max(skim), response)
        } else if self.diving {
            approach(p.velocity.y, -m.dive_fall, m.dive_rate)
        } else {
            let gravity = match &mut self.descent {
                Some(fall) => fall.step(p.feet, &self.court, returning),
                None if returning => m.return_gravity,
                None => m.gravity,
            };
            let up = if returning && p.velocity.y > 0. {
                approach(p.velocity.y, 0., 12.)
            } else {
                p.velocity.y
            };
            (up - gravity * self.pulse.gravity_scale(p.velocity) * DT).max(-m.fall_limit)
        };
        p.velocity = horizontal + Vec3::Y * vertical;
        let mut turn = 0.;
        if horizontal.length_squared() > 0.72 {
            let heading = (-horizontal.x).atan2(-horizontal.z);
            turn = wrap(heading - p.yaw);
            p.yaw = wrap(p.yaw + turn * damp(if air { m.yaw_air } else { m.yaw_ground }));
        }
        let pitch = if air {
            vertical
                .atan2(horizontal.length().max(7.5))
                .clamp(m.pitch_min, m.pitch_max)
        } else {
            0.
        };
        p.pitch = approach(p.pitch, pitch, m.pitch_rate);
        p.bank = approach(
            p.bank,
            (turn * m.bank_gain).clamp(-m.bank_limit, m.bank_limit)
                * if air { 1. } else { m.bank_ground },
            m.bank_rate,
        );
    }

    fn displace(&mut self, e: &mut Events) {
        let air = self.slipping();
        let p = &mut self.pose;
        // Only foot travel relative to the ground drives stride and steps.
        // A moving float may have carried or nudged the whole body first.
        let start = p.feet;
        let was_grounded = self.grounded;
        let step = if was_grounded {
            course::STEP_HEIGHT
        } else {
            0.
        };
        // The base remains large enough to reassemble anywhere the mask fits.
        // At maximum speed a tick covers < 0.24 m, smaller than the hull radius.
        for axis in [0usize, 2] {
            let mut next = p.feet;
            next[axis] += p.velocity[axis] * DT;
            let limit = if axis == 0 { HALF_WIDTH } else { HALF_DEPTH } - RADIUS;
            let bounded = next[axis].clamp(-limit, limit);
            if bounded != next[axis] {
                p.velocity[axis] = 0.;
                next[axis] = bounded;
            }
            match self.court.step_over(next, start.y, was_grounded) {
                Ok(clear) => p.feet = clear,
                Err(s) => {
                    e.contact(s.center(), p.velocity[axis].abs());
                    p.velocity[axis] = 0.;
                }
            }
        }
        // Upward steps were checked for headroom above. The remaining
        // tolerance only keeps a running foot on a descending stair.
        let floor = self.court.floor(p.feet, RADIUS - 0.0001, 0.);
        let mut y = (p.feet.y + p.velocity.y * DT).min(CEILING);
        if y >= CEILING {
            p.velocity.y = p.velocity.y.min(0.);
        }
        for &s in &self.court.solids {
            if s.over(p.feet, RADIUS - 0.0001)
                && p.feet.y + BODY <= s.min.y + 0.0001
                && y + BODY >= s.min.y
            {
                y = s.min.y - BODY;
                p.velocity.y = p.velocity.y.min(0.);
            }
        }
        self.grounded = false;
        if y <= floor + step && p.velocity.y <= 0. {
            y = floor;
            if !air {
                self.grounded = true;
                self.diving = false;
                if !was_grounded {
                    self.pulse.finish();
                    e.impact = (-p.velocity.y / 22.).clamp(0.18, 1.);
                    self.impact = e.impact;
                    self.settled = 0;
                }
            }
            p.velocity.y = 0.;
        }
        p.feet.y = y;
        let travel = (p.feet - start).with_y(0.).length();
        // A key press accelerates the body immediately. Start with a short
        // step, then open the stride. Let the knees settle even if a wall
        // stops the body in one tick. Only real travel earns another step.
        let speed = p.horizontal_speed();
        p.gait_speed = if self.grounded {
            let rate = if speed > p.gait_speed { 8. } else { 12. };
            approach(p.gait_speed, speed.min(2. + 2. * p.gait_speed), rate)
        } else {
            approach(p.gait_speed, speed, 24.)
        };
        if !self.grounded {
            if e.split || e.jump || was_grounded {
                self.landing_stride = (p.stride / PI).ceil() * PI;
            }
            p.stride = approach(p.stride, self.landing_stride, 15.);
        } else if e.impact > 0. {
            // Contact itself is the first footfall. The opposite foot earns
            // its sound by travelling half a stride over the paving.
            p.stride = self.landing_stride;
        } else {
            let last = p.stride;
            // On acceleration plan the next contact from actual speed.
            // Counting a sprint as tiny steps during the opening weight
            // transfer would hurry both feet through the air at once.
            p.stride += travel * TAU / stride_length(p.gait_speed.max(speed));
            e.step = (last / PI + 0.00001).floor() != (p.stride / PI + 0.00001).floor();
        }
    }

    fn pose_blends(&mut self) {
        let air = self.slipping();
        let outstanding = (3 - self.home()) as f32 / 3.;
        let p = &mut self.pose;
        // Reach for the floor before contact. A grounded foot is ready for
        // the next stride, even if the late group is still returning.
        let h = (p.feet.y - self.court.floor(p.feet, RADIUS - 0.0001, 0.)).max(0.);
        let remaining = if self.grounded {
            0.
        } else if air || p.velocity.y > 0. {
            1.
        } else {
            h / (-p.velocity.y).max(0.75)
        };
        let extend = ease(remaining / 0.14);
        p.airborne = approach(p.airborne, 1., 20.).min(extend);
        let target = if air { 1. } else { outstanding };
        self.spread = approach(self.spread, target, if air { 13. } else { 18. });
        // A natural release reforms in the order of the three arrivals.
        // On a fast early landing the body can form before the last group.
        let open = ease(self.spread);
        let floor_limit = ease(remaining / 0.082);
        let next = open.min(floor_limit);
        p.scatter = next.clamp(p.scatter - 0.195, p.scatter + 0.15);
        let elapsed = f32::from(self.settled) * DT;
        p.landing = self.impact * ease(elapsed / 0.05) * (1. - ease((elapsed - 0.05) / 0.19));
        self.settled = self.settled.saturating_add(1);
    }

    pub fn step(&mut self, c: Input) -> Events {
        let mut e = Events::default();
        self.ticks += 1;
        self.previous = self.pose;
        self.move_with_cart();
        self.pose.time = self.ticks as f32 * DT;
        self.resonance = (self.resonance - DT).max(0.);
        let stick = c.movement.clamp_length_max(1.);
        let direction = Quat::from_rotation_y(c.yaw) * vec3(stick.x, 0., -stick.y);
        self.transitions(c, direction, &mut e);
        self.update_pulse(c, e);
        self.routes.update_carry(e);
        self.steer(direction, c);
        self.displace(&mut e);
        self.send_feint(c, &mut e);
        self.flock(&mut e);
        self.pose_blends();
        for (i, ring) in CHIMES.iter().enumerate() {
            let bit = 1 << i;
            if self.chimes & bit == 0 && ring.crossed(self.previous.center(), self.pose.center()) {
                self.chimes |= bit;
                self.resonance = 1.;
                self.last_chime = Some(i);
                e.rings |= bit;
                e.complete = self.chimes.count_ones() == CHIMES.len() as u32;
            }
        }
        e
    }
}

#[cfg(test)]
mod continuity;
#[cfg(test)]
mod tests;
