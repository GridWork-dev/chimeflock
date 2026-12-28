//! One moving guardian, two lessons and an unbroken final exchange. All
//! contacts and cues run on the same 120 Hz clock as the mask and flock.
mod body;
pub(super) mod contact;
mod motion;
pub mod rehearsal;
mod sample;
mod tactics;
pub(super) use tactics::Shoulder;
#[cfg(test)]
mod tests;
use super::{DT, Events, Feel, Flight, HZ, Pose, feel};
use contact::Call;
use glam::{Vec3, vec3};
use motion::{END, START};
use std::f32::consts::TAU;

/// Offset in metres from the Ox's center to the planted feet.
pub const PIVOT_RADIUS: f32 = 1.18;
/// Fraction of the pivot at which the middle hoof plants for the sweep.
pub const PLANT_AT: f32 = 0.85;
/// Ground distance in metres for one complete gait cycle.
pub const STRIDE: f32 = 3.8;
/// The rushing ribs occupy the same two metres either side of the spine
/// as the gathered collision body. The lit bronze hangs clear on the outside.
pub const CHARGE_WIDTH: f32 = 2.;
pub const CHARGE_HEIGHT: f32 = 4.1;
pub const CHARGE_FRONT: f32 = 3.;
pub const CHARGE_BACK: f32 = 1.8;

/// Sweep the face back into the shoulders. This outline is also painted on
/// the stones so a pilot can read the clear line from either direction.
pub fn charge_front(across: f32) -> f32 {
    CHARGE_FRONT - 1.22 * super::ease((across.abs() - 0.77) / (CHARGE_WIDTH - 0.77))
}
/// Narrow the trailing edge behind the last pair of hooves.
pub fn charge_back(across: f32) -> f32 {
    CHARGE_BACK - 0.94 * super::ease((across.abs() - 0.86) / (CHARGE_WIDTH - 0.86))
}

pub const SWEEP_RADIUS: f32 = 1.85;
pub const SWEEP_HEIGHT: f32 = 2.85;
pub const CLEAN: f32 = 1.18;
pub const BRUSH: f32 = 1.8;
pub const REACH: f32 = 2.85;
/// The shipped rescue window. A ceremony uses its run's `Feel::ox.rescue`.
pub const RESCUE: f32 = feel::EMBEDDED.ox.rescue;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lesson {
    #[default]
    Charge,
    Sweep,
    Final,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Tell,
    Charge,
    Pivot,
    Sweep,
    Recover,
    Bow,
    Complete,
}

/// One tick of cues. A single ring and the later halt are distinct sounds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Feedback {
    pub ready: bool,
    pub step: bool,
    pub charge: bool,
    pub pivot: bool,
    pub sweep: bool,
    /// A real recall without enough line to play the bell.
    pub short_call: bool,
    pub graze: bool,
    pub ring: bool,
    pub rescue: bool,
    /// A grounded sleeve met a planted step. No bell was played.
    pub check: bool,
    /// The guardian committed to the departing group.
    pub feint: bool,
    pub interrupt: bool,
    pub hit: bool,
    pub crossed: bool,
    pub learned: bool,
    pub missed: bool,
    pub bow: bool,
    pub meet: bool,
    pub complete: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contact {
    /// Actual group or close strike and moving scoring center at contact.
    pub at: Vec3,
    pub target: Vec3,
    pub group: Option<usize>,
    pub exposed: bool,
    pub side: f32,
    pub tick: u64,
}

#[derive(Clone, Debug)]
pub struct Ceremony {
    pub lesson: Lesson,
    pub phase: Phase,
    pub time: f32,
    pub ticks: u64,
    pub lead: f32,
    pub crossed: bool,
    /// Seconds left to rescue a brush, never past the end of the move.
    pub loose: f32,
    pub interrupted: bool,
    pub answered: bool,
    pub rescued: bool,
    pub linked: bool,
    pub misses: u16,
    pub last: Option<Contact>,
    /// Absolute ceremony ticks of each group's return for the current call.
    pub arrivals: [Option<u64>; 3],
    elapsed: u32,
    lag: f32,
    turn_at: Vec3,
    turn_angle: f32,
    // Lateral position beyond the spine when the sweep lesson was won.
    sweep_exit: f32,
    bow_step: f32,
    recover_side: f32,
    handoff: Option<(Phase, f32, f32, f32)>,
    stride: f32,
    speed: f32,
    call: Option<Call>,
    split: Option<Vec3>,
    cue_limit: f32,
    approach_from: Option<Vec3>,
    hit: bool,
    hit_tick: Option<u64>,
    stop_tick: Option<u64>,
    prompt: bool,
    cord_steps: u8,
    safe_exit: f32,
    follow_through: u16,
    rescue_window: f32,
    strike_buffer: u16,
    rematch: bool,
    pub double_turn: bool,
    pub low_stop: bool,
    launched_from_hoof: bool,
    tactics: tactics::Tactics,
    /// The run's tuning, refreshed from the flight on every step.
    feel: Feel,
}

impl Default for Ceremony {
    fn default() -> Self {
        Self::new(Lesson::Charge, 1.)
    }
}

impl Ceremony {
    /// A checkpoint restores a lesson, never a half-scored final exchange.
    pub fn new(lesson: Lesson, lead: f32) -> Self {
        Self {
            lesson,
            phase: if lesson == Lesson::Sweep {
                Phase::Pivot
            } else {
                Phase::Tell
            },
            time: 0.,
            ticks: 0,
            lead: if lead < 0. { -1. } else { 1. },
            crossed: false,
            loose: 0.,
            interrupted: false,
            answered: false,
            rescued: false,
            linked: false,
            misses: 0,
            last: None,
            arrivals: [None; 3],
            elapsed: 0,
            lag: 0.,
            turn_at: vec3(0., 0., END),
            turn_angle: 0.,
            sweep_exit: 0.,
            bow_step: 0.,
            recover_side: 1.,
            handoff: None,
            stride: 0.,
            speed: 0.,
            call: None,
            split: None,
            cue_limit: contact::APPROACH,
            approach_from: None,
            hit: false,
            hit_tick: None,
            stop_tick: None,
            prompt: false,
            cord_steps: 0,
            safe_exit: 0.,
            follow_through: 0,
            rescue_window: RESCUE,
            strike_buffer: 0,
            rematch: false,
            double_turn: false,
            low_stop: false,
            launched_from_hoof: false,
            tactics: tactics::Tactics::default(),
            feel: Feel::default(),
        }
    }
    // An invitation starts a faster version of the same two lessons. A
    // checkpoint never restores an optional dance partway through.
    pub(super) fn encore(lead: f32) -> Self {
        Self {
            rematch: true,
            ..Self::new(Lesson::Charge, lead)
        }
    }
    pub fn double_turn(lead: f32) -> Self {
        Self {
            double_turn: true,
            ..Self::encore(lead)
        }
    }
    /// Time from the second step. Carry the weight of an interrupted
    /// step through the bow without extending the scoring window.
    pub fn double_plant_age(&self) -> Option<f32> {
        if !self.double_turn {
            return None;
        }
        let elapsed = match (self.phase, self.handoff) {
            (Phase::Tell, _) => self.time,
            (Phase::Bow, Some((Phase::Tell, progress, ..))) => {
                progress * self.tell_duration() + self.time
            }
            _ => return None,
        };
        Some(elapsed - self.feel.ox.double_plant)
    }
    pub fn planted(&self) -> bool {
        self.double_turn && self.phase == Phase::Tell && self.time >= self.feel.ox.double_plant
    }
    fn double_recall_open(&self) -> bool {
        self.planted() || self.phase == Phase::Charge
    }
    pub fn rematch(&self) -> bool {
        self.rematch
    }
    /// A clean airborne interrupt can mend the mask in the first rematch.
    /// The double turn offers no repair.
    pub fn mends(&self) -> bool {
        self.rematch && !self.double_turn
    }

    /// A live slip can enter the invitation. Only the line flown after
    /// accepting it can set up the first bell.
    pub(super) fn join_in_flight(&mut self, p: Pose) {
        self.split = Some(p.center());
        self.approach_from = self.split;
        self.cue_limit = contact::APPROACH;
    }

    // An early halt promotes the first lesson to Sweep before the hooves settle.
    fn tell_duration(&self) -> f32 {
        let ox = &self.feel.ox;
        if self.double_turn {
            return ox.double_tell;
        }
        let tell = if self.rematch {
            ox.rematch_tell
        } else {
            ox.tell
        };
        tell[usize::from(self.lesson == Lesson::Final)]
    }
    pub fn duration(&self) -> f32 {
        let ox = &self.feel.ox;
        match self.phase {
            Phase::Tell => self.tell_duration(),
            Phase::Charge => {
                if self.rematch {
                    ox.rematch_charge
                } else {
                    ox.charge
                }
            }
            Phase::Pivot => {
                if self.rematch {
                    ox.rematch_pivot
                } else {
                    ox.pivot
                }
            }
            Phase::Sweep => {
                let base = if self.rematch {
                    ox.rematch_sweep
                } else {
                    ox.sweep
                };
                base + f32::from(self.interrupted)
            }
            Phase::Recover if self.double_turn => ox.double_recover,
            Phase::Recover => ox.recover,
            Phase::Bow => ox.bow,
            Phase::Complete => 0.,
        }
    }
    pub fn active(&self) -> bool {
        matches!(self.phase, Phase::Tell | Phase::Charge | Phase::Sweep)
    }
    fn age(&self, tick: Option<u64>) -> f32 {
        tick.map_or(f32::INFINITY, |t| {
            (self.ticks.saturating_sub(t) as f32 * DT - self.lag).max(0.)
        })
    }
    pub fn ring_age(&self) -> f32 {
        self.age(self.last.map(|c| c.tick))
    }
    pub fn interrupt_age(&self) -> f32 {
        self.age(self.stop_tick)
    }
    pub fn hit_age(&self) -> f32 {
        self.age(self.hit_tick)
    }
    /// The recall is in flight. A second split here would throw away the
    /// attempt before a clean hit or a near miss can be confirmed.
    pub fn awaiting_return(&self) -> bool {
        self.active() && self.call.is_some() && !self.answered && self.loose <= 0.
    }
    /// The flock rang the far bell and the mask can still finish that
    /// approach. A new launch here would cut the current pass short.
    pub fn carrying_sweep(&self) -> bool {
        self.phase == Phase::Sweep
            && self.answered
            && !self.crossed
            && (self.call.is_some() || self.follow_through > 0)
    }
    pub fn can_interrupt(&self) -> bool {
        matches!(self.phase, Phase::Tell | Phase::Charge)
            && self.call.is_some_and(|c| c.clean && !c.landed)
    }
    /// Before Flight::step, install the collision surfaces for the end of
    /// the upcoming tick. Rendering then samples that same center.
    pub fn prepare(&self, game: &mut Flight) {
        game.set_float(Some(
            self.float_at(self.ticks + u64::from(self.phase != Phase::Complete)),
        ));
    }
    fn restart_z(&self) -> f32 {
        if self.lesson == Lesson::Sweep {
            END
        } else {
            START
        }
    }
    /// The pose just left, in order: phase, progress, speed and gait angle.
    pub fn departed(&self) -> Option<(Phase, f32, f32, f32)> {
        self.handoff
    }
    fn enter(&mut self, phase: Phase) {
        self.tactics.enter(phase);
        self.handoff = Some((self.phase, self.progress(), self.speed, self.stride));
        self.phase = phase;
        self.elapsed = 0;
        self.time = 0.;
        self.hit = false;
    }
    fn clear_target(&mut self) {
        self.answered = false;
        self.rescued = false;
        self.crossed = false;
        self.prompt = false;
        self.cord_steps = 0;
        self.call = None;
        self.approach_from = None;
        self.loose = 0.;
        self.safe_exit = 0.;
        self.follow_through = 0;
    }
    fn pivot(&mut self, out: &mut Feedback) {
        self.turn_at = self.origin();
        self.clear_target();
        if self.lesson == Lesson::Charge {
            self.lesson = Lesson::Sweep;
            out.learned = true;
        } else {
            self.linked = true;
        }
        self.enter(Phase::Pivot);
        out.pivot = true;
    }
    fn recover(&mut self, out: &mut Feedback, miss: bool) {
        self.turn_at = self.origin();
        self.turn_angle = self.yaw();
        self.recover_side = self.side();
        if miss {
            self.sweep_exit = 0.;
            self.misses = self.misses.saturating_add(1);
            out.missed = true;
        } else {
            self.lesson = Lesson::Final;
            out.learned = true;
        }
        self.loose = 0.;
        self.linked = false;
        self.call = None;
        self.enter(Phase::Recover);
    }
    fn restart(&mut self, out: &mut Feedback) {
        self.clear_target();
        self.interrupted = false;
        self.launched_from_hoof = false;
        if self.double_turn {
            self.lead = -self.lead;
        }
        self.turn_at = vec3(0., 0., self.restart_z());
        self.turn_angle = 0.;
        if self.lesson == Lesson::Sweep {
            self.enter(Phase::Pivot);
            out.pivot = true;
        } else {
            if self.lesson == Lesson::Final {
                self.lead = -self.lead;
            }
            self.enter(Phase::Tell);
            out.ready = true;
        }
    }

    // The sleeve prompt and the next press must see the same gait. The
    // tell can still pick its future lane, but no rush can change course.
    fn advance_gait(&mut self) {
        let origin = self.origin();
        self.ticks += 1;
        self.elapsed += 1;
        self.time = self.elapsed as f32 * DT;
        let travel = origin.distance(self.origin());
        self.stride = (self.stride + TAU * travel / STRIDE) % TAU;
        self.speed = travel * HZ;
    }

    /// Consume one finished flight tick. Only this step applies knockback.
    pub fn step(
        &mut self,
        game: &mut Flight,
        before: Pose,
        events: Events,
        strike: bool,
    ) -> Feedback {
        let mut out = Feedback::default();
        self.feel = game.feel;
        if self.phase == Phase::Complete {
            return out;
        }
        if self.ticks == 0 {
            out.ready = self.phase == Phase::Tell;
            out.pivot = self.phase == Phase::Pivot;
        }
        let start = self.target();
        self.advance_gait();
        self.safe_exit = (self.safe_exit - DT).max(0.);
        if !self.double_turn {
            self.read_lane(game, events, &mut out);
        }
        let end = self.target();
        out.step = self.hoofbeat();
        self.update_pass(game, before, events, start, end, &mut out);
        let loose = self.loose > 0.;
        if !self.double_turn {
            self.contact(game, before, start, end, strike, &mut out);
        } else if self.double_recall_open() {
            self.double_contact(game, before, events, start, end, &mut out);
        } else {
            self.call = None;
        }
        if strike && !loose && !out.ring && !out.graze && !out.interrupt {
            self.check(game, &mut out);
        }
        self.defend(game, &mut out);
        // Score the actual pass and any hit before the gathered body slides.
        if self.phase != Phase::Bow {
            game.skirt_ox(self.origin(), self.yaw());
        }

        // A direct approach calls the rush early, once both small steps
        // have been shown. At range, let learners read the full tell.
        let closing = !self.double_turn
            && self.phase == Phase::Tell
            && self.time >= self.feel.ox.first_rush
            && (self.cutoff() != 0. || self.close_approach(game.pose, 0.));
        let done = self.elapsed >= (self.duration() * HZ).round() as u32;
        match self.phase {
            Phase::Tell | Phase::Charge if out.interrupt && self.double_turn => {
                self.turn_at = self.origin();
                self.turn_angle = self.yaw();
                self.enter(Phase::Bow);
                out.bow = true;
            }
            Phase::Tell | Phase::Charge if out.interrupt => self.pivot(&mut out),
            Phase::Tell if (done || closing) && self.cutoff_age() >= self.feel.ox.warn => {
                self.tactics.lane = Some(game.pose.feet.x);
                self.enter(Phase::Charge);
                out.charge = true;
            }
            Phase::Charge if done => {
                if self.answered && !self.double_turn {
                    self.pivot(&mut out);
                } else {
                    self.recover(&mut out, true);
                }
            }
            Phase::Pivot if done => {
                self.enter(Phase::Sweep);
                out.sweep = true;
            }
            Phase::Sweep if self.answered && self.crossed => {
                if self.lesson == Lesson::Final && self.linked {
                    self.turn_at = self.origin();
                    self.turn_angle = self.yaw();
                    // A late answer can leave the Saint behind the ribs.
                    // Share the distance to the bow with one backing step.
                    // Allow the Saint a beat to turn out of a running rescue.
                    let retreat = (-game.pose.velocity.z * 0.16).clamp(0., 1.5);
                    self.bow_step =
                        (self.turn_at.z - game.pose.feet.z - 1.6 + retreat).clamp(0., 2.6);
                    self.enter(Phase::Bow);
                    out.bow = true;
                } else {
                    self.sweep_exit = game.pose.feet.x * self.side();
                    self.recover(&mut out, false);
                }
            }
            Phase::Sweep if done => self.recover(&mut out, true),
            Phase::Recover if done => self.restart(&mut out),
            Phase::Bow => {
                out.meet = self.elapsed == (self.feel.ox.meet * HZ).round() as u32;
                if done {
                    self.enter(Phase::Complete);
                    out.complete = true;
                }
            }
            _ => {}
        }
        out
    }
}
