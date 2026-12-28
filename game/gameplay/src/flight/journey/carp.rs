//! A visiting wind carp. It never owns a collision volume, a gate to the next
//! district or a checkpoint. All of its responses follow the real flock and mask.
use super::{Flight, Input, Journey, Lesson, Place, Progress};
use crate::flight::{DT, Impulse, ease, wrap};
use glam::{Vec3, vec2, vec3};
use std::f32::consts::{PI, TAU};

// Work looking downstream. Entering from home rotates the entire encounter by
// half a turn, including the lead through the bridge and the returning escort.
use crate::flight::layout::{GARDEN, v};
const SHOAL: Vec3 = v(GARDEN.place.shoal);
const GATES: [Vec3; 2] = [v(GARDEN.place.carp_gates[0]), v(GARDEN.place.carp_gates[1])];
const REED: Vec3 = v(GARDEN.place.reed);
pub(super) const TRIAL_RADIUS: f32 = 6.4;
const CIRCUIT: u16 = 312;
const DIVE: u16 = 176;
const PATIENCE: u16 = 1200;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CarpPhase {
    Circle,
    Dive,
    Follow,
    Trusted,
}

/// One edge per change. The last lantern resolves directly to Trust.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CarpCue {
    Dive,
    Turn,
    Lantern,
    Lost,
    Trust,
}

#[derive(Clone, Copy, Debug)]
struct Swim {
    at: Vec3,
    yaw: f32,
    pitch: f32,
    bank: f32,
}

#[derive(Clone, Debug)]
pub struct WindCarp {
    axes: Vec3,
    phase: CarpPhase,
    age: u16,
    previous: Swim,
    now: Swim,
    velocity: Vec3,
    inviting: bool,
    scout_out: bool,
    listening: bool,
    led: bool,
    missed: bool,
    passed: usize,
    pub(super) teaching: bool,
    pub(super) needs_recall: bool,
}

impl Default for WindCarp {
    fn default() -> Self {
        Self::new(false)
    }
}

fn high(tick: u16) -> Vec3 {
    let a = PI * f32::from(tick) / f32::from(CIRCUIT);
    vec3(
        -4.85 * a.cos(),
        5.7 + 0.92 * a.sin(),
        10.45 - 2.85 * a.sin(),
    )
}

fn low(tick: u16) -> Vec3 {
    let a = PI * f32::from(tick) / f32::from(DIVE);
    let c = a.cos();
    SHOAL + vec3(4.85 * c, 3.73 * c * c, 1.4 * (a.sin() - 1.))
}

impl WindCarp {
    /// The opening circuit is already in progress when the player arrives.
    pub fn new(upstream: bool) -> Self {
        let age = CIRCUIT - 88;
        let now = Swim {
            at: high(age),
            yaw: 0.85,
            pitch: -0.15,
            bank: 0.,
        };
        Self {
            axes: if upstream {
                vec3(-1., 1., -1.)
            } else {
                Vec3::ONE
            },
            phase: CarpPhase::Circle,
            age,
            previous: now,
            now,
            velocity: (high(age + 1) - high(age)) / DT,
            inviting: true,
            scout_out: false,
            listening: false,
            led: false,
            missed: false,
            passed: 0,
            teaching: false,
            needs_recall: false,
        }
    }

    pub fn phase(&self) -> CarpPhase {
        self.phase
    }

    pub fn teaching(&self) -> bool {
        self.teaching
    }

    pub fn phase_age(&self) -> f32 {
        f32::from(self.age) * DT
    }

    pub fn inviting(&self) -> bool {
        self.inviting && matches!(self.phase, CarpPhase::Circle | CarpPhase::Dive)
    }

    /// Only a fresh group sent on the current dive can draw a turn. A
    /// hovering group can stay out across a miss but must be recalled first.
    pub fn tracking_scout(&self) -> bool {
        self.scout_out && self.listening
    }

    pub fn passed(&self) -> usize {
        self.passed
    }

    /// A valid crossing is held until the fish swims through on its own beat.
    pub fn waiting_for_carp(&self) -> bool {
        self.phase == CarpPhase::Follow && self.led
    }

    /// After passing outside a lamp, first make room on the entry side.
    /// A backwards crossing alone can never lead the carp.
    pub fn retry_lamps(&self) -> Option<Vec3> {
        self.missed
            .then(|| self.target() + Vec3::Z * (self.axes.z * 3.6))
    }

    pub fn position(&self) -> Vec3 {
        self.now.at * self.axes
    }

    pub fn gates(&self) -> [Vec3; 2] {
        GATES.map(|point| point * self.axes)
    }

    pub(super) fn reed(&self) -> Vec3 {
        REED * self.axes
    }

    /// Half the opening between the two glowing paper lamps.
    pub const HALF_WIDTH: f32 = 2.05;

    pub fn target(&self) -> Vec3 {
        match self.phase {
            CarpPhase::Circle | CarpPhase::Dive => SHOAL * self.axes,
            CarpPhase::Follow => GATES[self.passed] * self.axes,
            CarpPhase::Trusted => self.position(),
        }
    }

    /// World centre, swimming direction and roll for an interpolated display frame.
    pub fn sample(&self, blend: f32) -> (Vec3, Vec3, f32) {
        let u = blend.clamp(0., 1.);
        let (a, b) = (self.previous, self.now);
        let (s, c) = (a.yaw + wrap(b.yaw - a.yaw) * u).sin_cos();
        let (rise, flat) = (a.pitch + (b.pitch - a.pitch) * u).sin_cos();
        (
            a.at.lerp(b.at, u) * self.axes,
            vec3(s * flat, rise, c * flat) * self.axes,
            a.bank + (b.bank - a.bank) * u,
        )
    }

    fn swim(&mut self, mut goal: Vec3) {
        // The carp takes the central arch even when its guide vaults the roof.
        // Pick a point inside the mouth before turning out across the far bank.
        let p = self.now.at;
        if p.z * goal.z < 0. && p.z.abs() > 3.5 {
            goal = vec3(0., 1.85, 2.4 * p.z.signum());
        }
        let desired = ((goal - p) * 11.).clamp_length_max(22.);
        self.velocity = self.velocity.lerp(desired, 0.123);
        let mut at = p + self.velocity * DT;
        let open = ease((at.z.abs() - 4.) / 3.75);
        let width = 2.6 + 5.4 * open;
        at.x = at.x.clamp(-width, width);
        at.y = at.y.clamp(1.35, 2.05 + 5.1 * open);
        at.z = at.z.clamp(-21., 21.);
        let delta = (at - p) / DT;
        let speed = delta.with_y(0.).length();
        let turn = if speed > 0.9 {
            wrap(delta.x.atan2(delta.z) - self.now.yaw).clamp(-0.068, 0.068)
        } else {
            0.
        };
        self.now.at = at;
        self.now.yaw = wrap(self.now.yaw + turn);
        // Leave room for the long forked tail. Level out under the arch and
        // let the fins, rather than a nose-up stall, carry the low-speed bob.
        let limit = 0.04 + 0.74 * open;
        let rise = ((at.y - 1.15) / 2.7).min(limit);
        self.now.pitch += (delta.y.atan2(speed.max(2.5)) - self.now.pitch) * 0.115;
        self.now.pitch = self.now.pitch.clamp(-limit, rise);
        self.now.bank += (-turn * 8. - self.now.bank) * 0.095;
        self.now.bank = self.now.bank.clamp(-limit, limit);
    }

    fn enter(&mut self, phase: CarpPhase) {
        self.phase = phase;
        self.age = 0;
        self.led = false;
        self.missed = false;
        self.listening = false;
    }

    fn crossed(gate: Vec3, before: Vec3, after: Vec3) -> bool {
        if before.z <= gate.z || after.z > gate.z {
            return false;
        }
        let fraction = (before.z - gate.z) / (before.z - after.z);
        let d = before.lerp(after, fraction) - gate;
        d.x.abs() <= Self::HALF_WIDTH && d.y.abs() <= 1.55
    }

    fn lead(&mut self, before: Vec3, mask: Vec3, time: f32) -> Option<CarpCue> {
        let gate = GATES[self.passed];
        // Neither crossing the opening alone nor parking the carp in front
        // counts. One valid mask crossing draws it through on its own beat.
        self.led |= Self::crossed(gate, before, mask);
        // Do not flip the marker as the mask backs across the plane. Give
        // the pilot enough space to turn before aiming through the lamps.
        self.missed = !self.led && (mask.z <= gate.z || self.missed && mask.z < gate.z + 2.6);
        let goal = if self.led {
            // If the turn carried us wide, come back upstream before passing.
            gate + Vec3::Z * if self.now.at.z <= gate.z { 1.2 } else { -0.95 }
        } else {
            let p = mask + vec3(-1.95, 1.05 + 0.19 * (time * 3.6).sin(), -0.75);
            p.with_z(p.z.max(gate.z + 1.2)).with_y(p.y.min(4.1))
        };
        self.swim(goal);
        if self.led && Self::crossed(gate, self.previous.at, self.now.at) {
            self.passed += 1;
            if self.passed == GATES.len() {
                self.needs_recall = self.scout_out;
                self.enter(CarpPhase::Trusted);
                return Some(CarpCue::Trust);
            }
            self.enter(CarpPhase::Follow);
            return Some(CarpCue::Lantern);
        }
        if self.age >= PATIENCE || mask.distance_squared(self.now.at) > 14. * 14. {
            self.passed = 0;
            self.enter(CarpPhase::Circle);
            return Some(CarpCue::Lost);
        }
        None
    }

    pub(super) fn step(&mut self, game: &Flight, paper_fish: Option<Vec3>) -> Option<CarpCue> {
        self.previous = self.now;
        self.age = self.age.saturating_add(1);
        let mask = game.pose.center() * self.axes;
        let time = game.pose.time;
        self.inviting = mask.z > 8. && mask.x.abs() < 9. && mask.y < 8.;
        let scout = game.feint_group().map(|i| game.pose.flock[i] * self.axes);
        // A scout left hovering from a previous circuit cannot earn a turn.
        // A short anticipation allowance keeps the downward tell forgiving.
        if scout.is_none() {
            self.listening = false;
            self.needs_recall = false;
        } else if !self.scout_out {
            self.listening = self.phase == CarpPhase::Dive
                || (self.phase == CarpPhase::Circle && self.age + 15 >= CIRCUIT);
        }
        self.scout_out = scout.is_some();
        match self.phase {
            CarpPhase::Circle => {
                self.swim(high(self.age));
                if self.age >= CIRCUIT {
                    self.phase = CarpPhase::Dive;
                    self.age = 0;
                    return self.inviting.then_some(CarpCue::Dive);
                }
            }
            CarpPhase::Dive => {
                self.swim(low(self.age));
                if self.listening
                    && self.now.at.y < 4.45
                    && scout.is_some_and(|bird| bird.distance_squared(self.now.at) <= 2.85 * 2.85)
                {
                    self.enter(CarpPhase::Follow);
                    return Some(CarpCue::Turn);
                }
                if self.age >= DIVE {
                    self.enter(CarpPhase::Circle);
                }
            }
            CarpPhase::Follow => return self.lead(game.previous.center() * self.axes, mask, time),
            CarpPhase::Trusted if self.teaching => {
                // Draw the route with the actual teacher. Turn beside the
                // reed, show the gold fin and loop back outside the send.
                // Leaving the lamps immediately frees the carp to escort.
                let beat = (self.phase_age() / 3.6).fract();
                let send = ease(beat / 0.42);
                let curl = ease((beat - 0.25) / 0.18);
                let back = ease((beat - 0.54) / 0.42);
                let tip = GATES[1].lerp(REED, send) + Vec3::X * (2. * curl);
                let loop_out = (PI * back).sin();
                let goal = tip.lerp(GATES[1], back)
                    + vec3(2.8 * loop_out, 1.25 * (PI * send).sin() + loop_out, 0.);
                self.swim(goal);
            }
            CarpPhase::Trusted => {
                // A single breaching spiral, then the carp swims ahead of the
                // mask. It stays with the player until they leave this district.
                let a = TAU * ease(self.phase_age() / 1.65);
                let mut goal = mask
                    + vec3(
                        2.25 * a.cos(),
                        1.05 + 1.8 * (0.5 * a).sin() + 0.26 * (2.8 * time).sin(),
                        2.6 * a.sin() - 1.5,
                    );
                // The escort changes sides with the route. The child's
                // steps stay on one bank. Guide the carp in for a low pass
                // there, leaving the catch to its actual swimming position.
                if let Some(at) = paper_fish {
                    let target = at * self.axes;
                    let pull = ease((4. - mask.distance(target)) / 2.5);
                    goal = goal.lerp(target, pull);
                }
                self.swim(goal.with_y(goal.y.min(5.4)));
            }
        }
        None
    }
}

/// The viewer uses exactly the same input and court as a player. No cue,
/// position, trust or flock route is set by the recording.
#[derive(Clone, Debug, Default)]
pub struct CarpReel {
    tick: u16,
}

impl CarpReel {
    pub const TICKS: u16 = 840;

    pub fn start() -> (Journey, Flight) {
        Journey::resume(Progress {
            place: Place::Canal,
            fitted: true,
            through: true,
            wins: 1,
            lesson: Lesson::Final,
            trusted: true,
            ..Progress::default()
        })
    }

    pub fn input(&mut self, night: &Journey, game: &Flight) -> Input {
        let tick = self.tick;
        self.tick = tick.saturating_add(1);
        let yaw = if night.progress.upstream { PI } else { 0. };
        let p = game.pose.feet * night.carp.axes;
        let to = if p.z > 5. {
            vec3(1.7, 0., 4.25)
        } else if p.z > -2.5 {
            vec3(-0.65, 0., -3.6)
        } else {
            vec3(-4.45, 0., -16.75)
        };
        let d = to - p;
        let pace = if tick < 106 {
            0.
        } else if tick < 193 {
            0.61
        } else {
            0.92
        };
        Input {
            movement: (vec2(d.x, -d.z) * 0.48).clamp_length_max(pace),
            yaw,
            held: (106..193).contains(&tick),
            launch: tick == 106,
            impulse: if tick == 106 {
                Impulse::Launch(0.42)
            } else {
                Impulse::None
            },
            feint: tick == 113,
            ..Input::default()
        }
    }
}

#[cfg(test)]
mod tests;
