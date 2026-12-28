//! Contact uses only groups that travelled home this tick. Flight owns their
//! routes, including deflections by the moving opening and the beetles' arc.
use super::{
    BRUSH, CHARGE_HEIGHT, CHARGE_WIDTH, CLEAN, Ceremony, Contact, Feedback, Phase, REACH,
    SWEEP_HEIGHT, SWEEP_RADIUS, charge_back, charge_front,
};
use crate::flight::Species;
use crate::flight::{BODY, DT, Events, Flight, Form, Impulse, Pose, seconds};
use glam::{Vec3, vec3};

const PASS_SPEED: f32 = 2.2;
const PASS_LINE: f32 = 2.75;
const DRAW_STEPS: u8 = 8;
pub(super) const APPROACH: f32 = 5.05;

/// Use the same last playable step in the square and in bell practice.
/// Subtracting 1/120 s from the nominal 1.15 s leaves a tiny positive tail.
pub(in crate::flight) fn remaining_rescue(loose: f32) -> f32 {
    let remaining = loose - DT;
    if remaining < DT * 0.5 { 0. } else { remaining }
}

/// Same opening for the planted shoulder and moving Ox. Distance is
/// measured in three dimensions from this split. A tap still flies and
/// calls the flock. The forced launch alone cannot play a bell.
pub fn bell_line(split: Option<Vec3>, p: Pose) -> bool {
    const TRAIL: f32 = 1.35;
    let Some(from) = split else { return false };
    let mask = p.center();
    let delta = mask - from;
    let speed = p.velocity.length();
    speed >= PASS_SPEED
        && delta.length_squared() >= PASS_LINE * PASS_LINE
        && p.flock.iter().any(|&group| {
            let tail = mask - group;
            // During a climb the flock fans out below the mask. Count
            // that spread, but require a trailing component as well.
            tail.length_squared() >= TRAIL * TRAIL && tail.dot(p.velocity) >= 0.35 * speed
        })
}

fn closest(a: Vec3, b: Vec3) -> f32 {
    let travel = b - a;
    (-a.dot(travel) / travel.length_squared().max(f32::EPSILON)).clamp(0., 1.)
}

/// Sweep one homing group relative to the moving bell. Return whether
/// the rim was touched and, for a clean hit, when it rang in this step.
/// A group already leaving the rim when it heard the call only grazes it.
pub fn sweep_group(a: Vec3, b: Vec3, clean: f32, brush: f32) -> (bool, Option<f32>) {
    let t = closest(a, b);
    let d = a.lerp(b, t).length();
    (d <= brush, (t > 0. && d <= clean).then_some(t))
}

/// One deliberate sleeve press can arrive up to 100 ms before the pass.
/// Test reach against the moving waist, including between the two poses.
pub(in crate::flight) fn sleeve_contact(
    buffer: &mut u16,
    strike: bool,
    before: Pose,
    after: Pose,
    start: Vec3,
    end: Vec3,
) -> Option<(Vec3, Vec3)> {
    if strike {
        *buffer = seconds(0.1);
    }
    *buffer = buffer.checked_sub(1)?;
    let t = closest(before.center() - start, after.center() - end);
    let at = before.center().lerp(after.center(), t);
    let target = start.lerp(end, t);
    (at.distance(target) <= REACH).then_some((at, target))
}

#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Call {
    pub(super) landed: bool,
    brushed: bool,
    pub(super) clean: bool,
}

impl Ceremony {
    /// During a slip, could this release send a group through the bronze?
    /// Scoring still requires the actual homing group to reach it.
    pub fn is_set_up(&self, p: Pose) -> bool {
        bell_line(self.split, p)
    }

    /// Show the cue a short reaction time ahead of the waist. The crossing
    /// and the flock still have to reach it through the actual flight step.
    pub fn release_now(&self) -> bool {
        self.prompt
            && self.active()
            && (!self.double_turn || self.double_recall_open())
            && !self.answered
            && self.loose <= 0.
    }

    /// Tension on the far shoulder. This is a visual lead-in to the
    /// actual prompt. A press during the opening can still cost a chip.
    pub fn cord_draw(&self) -> f32 {
        if self.phase != Phase::Sweep || self.answered || self.loose > 0. {
            return 0.;
        }
        f32::from(self.cord_steps) / f32::from(DRAW_STEPS)
    }

    /// Coming back in from the run-up puts the ribs behind the lit bell.
    pub fn side_approach(&self, p: Pose) -> bool {
        matches!(self.phase, Phase::Tell | Phase::Charge)
            && p.velocity.x * self.lead < -p.horizontal_speed() * 0.8
    }

    /// The close strike and the controller hint share a single range.
    pub fn in_reach(&self, p: Pose) -> bool {
        self.loose > 0. && p.center().distance(self.target()) <= REACH
    }

    /// A tap is buffered for 100 ms. Light the sleeve just before a
    /// closing pass enters that window, never on the way out. The actual
    /// score still requires contact in the moving three-dimensional reach.
    pub fn strike_now(&self, p: Pose) -> bool {
        if self.loose <= 0. || self.in_reach(p) {
            return self.loose > 0.;
        }
        let ahead = 0.075_f32.min(self.loose).min(self.duration() - self.time);
        if ahead <= DT {
            return false;
        }
        let mut bell = self.clone();
        bell.time += ahead;
        bell.ticks += u64::from(seconds(ahead));
        (p.center() + p.velocity * ahead).distance(bell.target()) < REACH - 0.03
    }

    pub fn rescue_fraction(&self) -> f32 {
        // A last-moment graze starts with only the time left on the move.
        self.loose / self.rescue_window
    }

    // Measure the last approach to the moving waist. A mask can pass
    // its closest point just before crossing this plane. Use the same
    // direction test for the dodge so that last fraction stays protected.
    fn advancing_side(&self, p: Pose, target: Vec3) -> Option<f32> {
        let axis = (target - self.approach_from?).try_normalize()?;
        let forward = p.velocity.normalize_or_zero().dot(axis) > 0.7;
        forward.then(|| (p.center() - target).dot(axis))
    }

    // The closer rematch has two different approaches. The first group
    // can take the wide beetle line while the charging bell rushes towards
    // it. Call that group sooner. On the high turn, stay in the slip a
    // little longer so the climbing mask clears the receding waist even
    // when the player lets the stick go with the trigger.
    fn cue_distance(&self, game: &Flight) -> f32 {
        let speed = game.pose.horizontal_speed();
        let lead = if self.rematch
            && matches!(self.phase, Phase::Tell | Phase::Charge)
            && game.groups[0] == Species::Beetle
        {
            speed.min(game.feel.motion.fly) * 0.4
        } else if self.high_sweep() {
            speed.min(game.feel.motion.fly) * 0.2
        } else if self.phase == Phase::Tell && self.side_approach(game.pose) {
            // On the run back in from the flank, the ribs are just
            // beyond the bell. Start the call as the flock opens.
            (speed * 0.4).min(8.4)
        } else {
            (speed * 0.26).min(self.cue_limit)
        };
        lead.max(0.45)
    }

    pub(super) fn update_pass(
        &mut self,
        game: &Flight,
        before: Pose,
        events: Events,
        start: Vec3,
        end: Vec3,
        out: &mut Feedback,
    ) {
        if events.split {
            self.split = Some(before.center());
            self.cue_limit = match game.pulse() {
                // Call sooner during a strong downstroke on the sweep.
                Some((Impulse::Launch(wind), _))
                    if matches!(self.phase, Phase::Pivot | Phase::Sweep) =>
                {
                    3.52 + wind * 1.35
                }
                // A moving wind-up uses some of the next crossing. Leave
                // that much extra room beyond the first shoulder.
                Some((Impulse::Launch(wind), _)) => {
                    APPROACH - wind * 0.8 * before.horizontal_speed().min(1.)
                }
                _ => APPROACH,
            };
            self.approach_from = self.split;
            self.call = None;
        }
        let p = game.pose;
        let travel = p.velocity;
        let dir = travel.normalize_or_zero();
        let a = before.center() - start;
        let b = p.center() - end;
        let moving = travel.length_squared() >= PASS_SPEED * PASS_SPEED;
        // The last bird can reach the mask a few steps before the mask
        // clears the bronze. Only the same airborne approach can continue.
        if self.follow_through > 0 {
            self.follow_through = if events.split
                || game.grounded()
                || !moving
                || self.advancing_side(p, end).is_none()
            {
                0
            } else {
                self.follow_through - 1
            };
        }
        let approach = -b.dot(dir);
        // The split always measures the earned line. Outside the waist
        // each fresh stretch of that length can establish a new bearing.
        // Hold the bearing through contact so a bank cannot flip the plane.
        if self.phase == Phase::Sweep
            && a.length_squared() >= PASS_LINE * PASS_LINE
            && self
                .approach_from
                .is_none_or(|from| from.distance_squared(before.center()) >= PASS_LINE * PASS_LINE)
        {
            self.approach_from = Some(before.center());
        }
        // The bronze can travel across a good-looking line. Project the
        // relative movement. On the sweep, the mask must also enter the
        // band, where a brush can still lead to a sleeve rescue.
        let opening = if self.phase == Phase::Sweep {
            BRUSH
        } else {
            CLEAN
        };
        let relative = travel - (end - start) / DT;
        let on_line = || {
            relative
                .try_normalize()
                .is_some_and(|axis| b.cross(axis).length() <= opening)
        };
        self.prompt = matches!(game.form, Form::Slip(t) if t > seconds(game.feel.motion.open_time))
            && !game.recall_pending
            && self.is_set_up(p)
            // A shallow takeoff can briefly point at the raised bell
            // even though the mask will level out underneath it.
            && (!self.high_sweep() || b.y.abs() <= BRUSH)
            && (self.prompt || approach > 0.25)
            && (-2.65..=self.cue_distance(game)).contains(&approach)
            && on_line();
        // A full draw reaches the low far bell just as the flock opens.
        // Project only the coming stretch and bearing, never a contact.
        // An early call or a bank out of the lane releases the tension.
        let ahead = DT * f32::from(DRAW_STEPS);
        let loading = self.phase == Phase::Sweep
            && self.linked
            && !self.rematch
            && !self.answered
            && self.loose <= 0.
            && !self.crossed
            && !self.prompt
            && !game.recall_pending
            && matches!(game.pulse(), Some((Impulse::Launch(wind), _)) if wind >= 1.)
            && approach > 0.25
            && approach - relative.dot(dir) * ahead <= self.cue_distance(game)
            && on_line()
            && self
                .split
                .is_some_and(|from| from.distance(p.center() + travel * ahead) >= PASS_LINE);
        self.cord_steps = if loading {
            (self.cord_steps + 1).min(DRAW_STEPS)
        } else {
            self.cord_steps.saturating_sub(1)
        };
        // Sample the last pose the pilot could see before release. A fresh
        // return or early landing has already moved both mask and flock.
        if events.recall && self.active() && !self.answered {
            if !events.short_slip && self.is_set_up(before) {
                self.call = Some(Call::default());
                self.arrivals = [None; 3];
            } else {
                out.short_call = self.loose <= 0.;
            }
        }
        if self.phase == Phase::Sweep
            && !self.crossed
            && moving
            && ((game.slipping() && !game.recall_pending && self.is_set_up(p))
                || self.call.is_some()
                || self.follow_through > 0)
            && self
                .approach_from
                .is_some_and(|from| a.dot(start - from) <= 0.)
            && self.advancing_side(p, end).is_some_and(|d| d > 0.)
            && {
                let near = a.lerp(b, closest(a, b));
                near.length() <= 2.1 && near.with_y(0.).length() < SWEEP_RADIUS
            }
        {
            self.crossed = true;
            out.crossed = true;
            self.safe_exit = 0.38;
        }
        if self.call.is_some() {
            for (i, arrived) in self.arrivals.iter_mut().enumerate() {
                if !before.home[i] && p.home[i] {
                    *arrived = Some(self.ticks);
                }
            }
        }
    }

    fn ring(
        &mut self,
        at: Vec3,
        target: Vec3,
        group: Option<usize>,
        exposed: bool,
        out: &mut Feedback,
    ) {
        self.last = Some(Contact {
            at,
            target,
            group,
            exposed,
            side: self.side(),
            tick: self.ticks,
        });
        self.answered = true;
        self.rescued = group.is_none();
        self.loose = 0.;
        out.ring = true;
        out.rescue = self.rescued;
    }

    /// Seconds after meeting the hoof in which a launch still counts.
    /// Silk spiders hold the corner and lengthen it.
    pub fn launch_window(game: &Flight) -> f32 {
        if game.groups.contains(&Species::Spider) {
            game.feel.ox.hoof_launch_silk
        } else {
            game.feel.ox.hoof_launch
        }
    }

    pub(super) fn double_contact(
        &mut self,
        game: &Flight,
        before: Pose,
        events: Events,
        start: Vec3,
        end: Vec3,
        out: &mut Feedback,
    ) {
        let p = game.pose;
        if events.split {
            self.launched_from_hoof =
                self.check_age() < Self::launch_window(game) && self.check_side() == self.lead;
        }
        let local = p.center() - self.origin();
        if self.launched_from_hoof
            && game.slipping()
            && self.check_age() < game.feel.ox.hoof_carry
            && (1.65..4.45).contains(&(local.x * self.lead))
            && local.z.abs() < 1.28
            && local.y < 2.75
            && p.velocity.z < -2.
        {
            self.ring(p.center(), end, None, true, out);
            self.rescued = false;
            out.rescue = false;
            self.low_stop = true;
            self.interrupted = true;
            self.stop_tick = Some(self.ticks);
            out.interrupt = true;
        } else {
            self.contact(game, before, start, end, false, out);
            // The raised bell catches the first exposed returning group.
            // Later groups can still be coming around the far shoulder.
            if out.ring && self.last.is_some_and(|c| c.exposed && c.group.is_some()) {
                self.interrupted = true;
                self.stop_tick = Some(self.ticks);
                out.interrupt = true;
            }
            // A brush is not a third interrupt. Leave the remaining
            // charge open for another deliberate approach.
            self.loose = 0.;
            out.graze = false;
            if self.call.is_none() && !out.interrupt {
                self.answered = false;
            }
        }
    }
    pub(super) fn contact(
        &mut self,
        game: &Flight,
        before: Pose,
        start: Vec3,
        end: Vec3,
        strike: bool,
        out: &mut Feedback,
    ) {
        if !self.active() {
            return;
        }
        let p = game.pose;
        if self.loose > 0. {
            // Buffer a single deliberate press on the way in. A new split or
            // recall during the dart must not cancel a still-live loose bell.
            if let Some((at, target)) =
                sleeve_contact(&mut self.strike_buffer, strike, before, p, start, end)
            {
                self.ring(at, target, None, false, out);
            }
            self.loose = remaining_rescue(self.loose);
        }
        let Some(mut call) = self.call.take() else {
            return;
        };
        call.landed |= game.grounded() || p.feet.y <= 0.;
        for i in 0..3 {
            if (self.double_turn && call.landed)
                || !game.homing(i)
                || self.answered
                || before.home[i]
                || before.flock[i] == p.flock[i]
            {
                continue;
            }
            let a = before.flock[i] - start;
            let b = p.flock[i] - end;
            let clean = if self.double_turn && game.groups[i] == Species::Starling {
                CLEAN + game.feel.ox.starling_room
            } else {
                CLEAN
            };
            let (brushed, ring) = sweep_group(a, b, clean, BRUSH);
            call.brushed |= brushed;
            if let Some(t) = ring {
                self.ring(
                    before.flock[i].lerp(p.flock[i], t),
                    start.lerp(end, t),
                    Some(i),
                    !call.landed,
                    out,
                );
                call.clean = true;
            }
        }
        if !p.home.into_iter().all(|g| g) {
            self.call = Some(call);
            return;
        }
        if self.phase == Phase::Sweep
            && !self.crossed
            && !call.landed
            && call.brushed
            && p.center().distance(end) <= BRUSH
            && self.advancing_side(p, end).is_some_and(|d| d <= 0.)
        {
            self.follow_through = seconds(0.1);
        }
        if call.clean && !call.landed && matches!(self.phase, Phase::Tell | Phase::Charge) {
            self.interrupted = true;
            self.stop_tick = Some(self.ticks);
            out.interrupt = true;
        } else if call.brushed && !self.answered && self.loose <= 0. {
            // The last wing can confirm a graze several metres after the
            // mask passed the waist. Allow up to one short slip back, while
            // leaving close grazes and the actual strike range unchanged.
            let line = end - p.center();
            let away = ((end - start) / DT - p.velocity).dot(line.normalize_or_zero());
            let gap = (line.length() - REACH).max(0.);
            // If the charge is carrying the bell away, budget the turn
            // and approach at the relative speed of a fresh slip.
            let receding = (away / 5.).clamp(0., 1.);
            let fly = self.feel.motion.fly;
            let travel = (gap / (fly - away.clamp(0., fly * 0.56))
                + 0.22 * receding * (gap / 3.).min(1.))
            .min(0.5);
            self.rescue_window = self.feel.ox.rescue + travel;
            self.loose = if self.phase == Phase::Tell {
                self.rescue_window
            } else {
                self.rescue_window
                    .min((self.duration() - self.time).max(0.))
            };
            self.strike_buffer = 0;
            out.graze = self.loose > 0.;
            if self.phase == Phase::Sweep && self.crossed && self.in_reach(p) {
                // Give the player a beat to respond to the actual rattle.
                // Parking in front of the crossing still leaves the mask open.
                self.safe_exit = self.safe_exit.max(0.27);
            }
        }
    }

    /// The charging body is dangerous down the lane, the swinging bronze
    /// occupies a lower band. A moving slip can pass the bronze and clear it.
    pub(super) fn defend(&mut self, game: &mut Flight, out: &mut Feedback) {
        if self.hit
            || out.interrupt
            || (self.phase == Phase::Sweep && self.crossed && self.answered)
        {
            return;
        }
        let p = game.pose;
        let rel = p.feet - self.origin();
        let (caught, from) = match self.phase {
            Phase::Charge => (
                rel.x.abs() < CHARGE_WIDTH
                    && rel.y < CHARGE_HEIGHT
                    && (-charge_back(rel.x)..charge_front(rel.x)).contains(&rel.z),
                self.origin(),
            ),
            Phase::Sweep => {
                let target = self.target();
                let lift = self.sweep_lift();
                let in_band = p.feet.y + BODY > lift && p.feet.y < lift + SWEEP_HEIGHT;
                let near = (p.feet - target).with_y(0.).length() < SWEEP_RADIUS;
                let sliding = (self.call.is_some() || self.follow_through > 0)
                    && !game.grounded()
                    && self.advancing_side(p, target).is_some_and(|d| d <= 0.);
                let dodge = (game.slipping() || sliding) && p.velocity.length() > PASS_SPEED;
                (near && in_band && !dodge && self.safe_exit <= 0., target)
            }
            _ => return,
        };
        if caught {
            game.shoulder = super::Shoulder::default();
            self.hit = true;
            self.hit_tick = Some(self.ticks);
            out.hit = true;
            let away = (p.feet - from).with_y(0.).normalize_or(Vec3::Z);
            game.pose.velocity = p.velocity * vec3(0.35, 1., 0.35) + away * 13.;
        }
    }
}
