//! Share one current destination between the prompt, world marker and
//! player-requested camera turn. These queries never change the simulation.
use cf_gameplay::flight::Species;
pub(super) mod lens;
pub(super) mod level;
pub(super) mod outing;
pub(super) mod prompt;
pub(super) mod waymark;
pub(super) use level::Level;
pub(super) use waymark::Waymark;
#[cfg(test)]
mod audit;
#[cfg(test)]
mod routes;
use super::session::Session;
use cf_gameplay::flight::{
    Kind, Pose, RADIUS,
    ceremony::{Ceremony, Lesson, Phase},
    journey::{
        BRIDGE, CarpPhase, DOCK, FERRY, GATE, Journey, KITE, LANDING, PERCH, Place, REPLAY,
        SIDE_GATE, SILL, STRIPS, TOY, cart, gate_clearance, lotus, waters::quay,
    },
};
use glam::Vec3;

/// Help recedes only after successful play on this input device. Never
/// stored in a checkpoint, and never trained by watching a recording.
#[derive(Clone, Copy, Default)]
pub(super) struct Coach {
    pad: bool,
    calls: u8,
    returning: bool,
    quiet: f32,
    route: RouteHelp,
    turn: Option<QuayTurn>,
}

#[derive(Clone, Copy, Default)]
struct RouteHelp {
    hover_grace: u8,
    pad: Option<bool>,
    reminder: f32,
}

#[derive(Clone, Copy)]
struct QuayTurn {
    corner: Vec3,
    goal: Vec3,
    expires: f32,
    brake_held: bool,
    second: bool,
}

impl Coach {
    /// A changed binding or steering mode starts learning again and
    /// restores full words and route marks for one reminder. A route with
    /// an earned best then recedes to its floor as before.
    pub(super) fn rebound(&mut self) {
        *self = Self::default();
        self.remind();
    }

    // A fresh look at the target, hesitation or a missed line temporarily
    // restores the full fold, including on a route with a previous best.
    pub(super) fn remind(&mut self) {
        self.route.reminder = 2.25;
    }
    pub(super) fn route_step(&mut self, pad: bool, focus: bool) {
        let previous = self.route.pad.replace(pad);
        if focus || previous.is_some_and(|was| was != pad) {
            self.remind();
        } else {
            self.route.reminder = (self.route.reminder - cf_gameplay::flight::DT).max(0.);
        }
    }

    // A release and a Focus tap can straddle a redraw. Only the two
    // level turns at the pearl accept four intervening ticks. Record the
    // grip after steering so aim on the final held tick keeps the grace.
    pub(super) fn note_hover(&mut self, held: bool) {
        self.route.hover_grace = if held {
            5
        } else {
            self.route.hover_grace.saturating_sub(1)
        };
    }

    pub(super) fn just_hovered(&self) -> bool {
        self.route.hover_grace != 0
    }

    pub(super) fn cancel_quay_turn(&mut self) {
        // A manual pan cancels the bend around a pier. It cannot change
        // when the player last held Hover before asking for a fresh Focus.
        self.turn = None;
    }

    pub(super) fn reset_focus(&mut self) {
        self.route.hover_grace = 0;
        self.cancel_quay_turn();
    }

    pub fn observe(&mut self, tick: cf_gameplay::flight::journey::Tick, home: usize, pad: bool) {
        if self.pad != pad {
            // Focus itself can be the first input from the new device.
            *self = Self {
                pad,
                turn: self.turn,
                route: self.route,
                ..Self::default()
            };
        }
        if tick.entered || tick.spilled || tick.flight.wall.is_some() {
            self.reset_focus();
        }
        use cf_gameplay::flight::journey::{CarpCue, OutingCue, opera::Beat};
        if tick.spilled
            || tick.carp == Some(CarpCue::Lost)
            || matches!(
                tick.outing,
                Some(
                    OutingCue::Miss
                        | OutingCue::Performance(Beat::Time | Beat::Rail | Beat::Slipped)
                )
            )
        {
            self.remind();
        }
        if tick.flight.split {
            self.returning = false;
        }
        if tick.flight.recall {
            self.returning = !tick.flight.short_slip;
        }
        if self.returning && home == 3 {
            self.calls = self.calls.saturating_add(1);
            self.returning = false;
        }
        if tick.entered
            || tick.flight.wall.is_some()
            || tick.bell.missed
            || tick.bell.short_call
            || tick.moment.is_some()
            || tick.carp.is_some()
            || tick.outing.is_some()
            || tick.dance.is_some()
        {
            self.quiet = 0.;
        } else if self.calls >= 2 {
            self.quiet = (self.quiet + cf_gameplay::flight::DT).min(4.);
        }
    }

    pub fn strength(&self, s: &Session, n: &Journey, pose: Pose) -> f32 {
        // A changed binding, fresh lesson, local interaction or hesitation
        // always gets the full prompt. Only familiar travel gets quieter.
        if self.pad != s.pad
            || s.idle > 1.65
            || s.gesture.charging()
            || n.ox.is_some()
            || n.dancing()
            || n.pending_group().is_some()
            || n.at_perch(pose)
            || n.double_invitation(pose)
            || n.invitation(pose)
            || outing::action(s, n, pose).is_some()
            || outing::practice(n, pose)
            || n.progress.place == Place::Opera
            || n.progress.place == Place::Canal
                && outing::active_lead(n) != cf_gameplay::flight::journey::Lead::Story
            || n.progress.place == Place::Garden && !n.progress.trusted
            || n.progress.place == Place::Canal
                && (n.carp.inviting() || n.carp.phase() == CarpPhase::Follow)
            || n.progress.place == Place::Aviary && !n.progress.finished
        {
            return 1.;
        }
        1. - ((self.quiet - 2.4) / 0.65).clamp(0., 1.)
    }
}

impl Session {
    // Focus, the edge marker and the height cue share this distinction.
    // A post on the ground or a moving bell needs its own instructions.
    pub(super) fn flight_opening(&self, at: Vec3) -> bool {
        use cf_gameplay::flight::journey::{
            AWNING, Hall,
            opera::{Act, reprise},
            waters,
        };
        match (&self.run, &self.night) {
            (Some(run), _) => !run.landing(),
            (_, None) => self.practice.is_none(),
            (_, Some(n)) if n.ox.is_some() => false,
            (_, Some(n)) => match n.progress.place {
                _ if at == GATE || at == SIDE_GATE => true,
                Place::Aviary => at == KITE,
                Place::Street => !n.progress.through || at == AWNING,
                Place::Canal => {
                    n.carp.phase() == CarpPhase::Follow && n.carp.gates().contains(&at)
                        || [
                            BRIDGE,
                            waters::PAPER,
                            waters::EDGE,
                            waters::SIGN,
                            waters::BALCONY,
                            waters::CROWN + Vec3::Y,
                        ]
                        .contains(&at)
                }
                Place::Opera => {
                    matches!(n.hall.act, Act::Ready | Act::Race { gates: 0..=2, .. })
                        || [
                            reprise::CRADLE,
                            reprise::EYE,
                            reprise::TURN,
                            Hall::EAST,
                            Hall::WEST,
                        ]
                        .contains(&at)
                }
                _ => false,
            },
        }
    }

    /// The one visibility policy. The level decides which cues may show.
    /// Familiar play lets the words and the route marks recede at their
    /// own pace. Hesitation, Focus, a miss or a new device restores both.
    pub(in crate::flight) fn fade(&self, p: Pose) -> Fade {
        let level = self.options.guidance;
        let fresh = self.idle > 1.65 || self.coach.route.reminder > 0.;
        Fade {
            words: match &self.night {
                _ if !level.words() => 0.,
                _ if fresh => 1.,
                Some(n) => self.coach.strength(self, n, p),
                None => 1.,
            },
            route: match () {
                _ if !level.marks() => 0.,
                _ if self.idle > 1.65 => 1.,
                _ => self.route_strength(),
            },
        }
    }

    /// Route memory is local to the exercise, except for personal bests
    /// the player has already earned. The active rim never fades with it.
    fn route_strength(&self) -> f32 {
        use cf_gameplay::flight::journey::opera::Act;
        let progress = if let Some(run) = &self.run {
            if self.prior_best.is_some() {
                4
            } else {
                run.next
            }
        } else if let Some(n) = &self.night {
            match n.progress.place {
                Place::Opera
                    if n.progress.outing.rain_best > 0
                        && matches!(n.hall.act, Act::Ready | Act::Race { .. }) =>
                {
                    4
                }
                Place::Opera => match n.hall.act {
                    Act::Race { gates, .. } => usize::from(gates),
                    Act::Braced if n.hall.keeper.rematch => 4,
                    _ => 0,
                },
                Place::Canal => n.carp.passed(),
                _ => usize::from(self.coach.calls),
            }
        } else {
            self.game.chimes.count_ones() as usize
        };
        let learned = progress.min(4) as f32 * 0.16;
        1. - learned * (1. - (self.coach.route.reminder / 0.45).min(1.))
    }
}

/// Words fade to nothing on familiar travel. Route marks keep a floor so
/// the active rim and arc never vanish while guidance is on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::flight) struct Fade {
    pub words: f32,
    pub route: f32,
}

pub(super) struct Direction {
    pub action: &'static str,
    pub target: Option<Vec3>,
    pub sub: &'static str,
}
fn offer(action: &'static str, at: Vec3, sub: &'static str) -> Direction {
    Direction {
        action,
        target: Some(at),
        sub,
    }
}
fn rest(action: &'static str, sub: &'static str) -> Direction {
    Direction {
        action,
        target: None,
        sub,
    }
}

// A local shoulder can be on either side of the screen after a pass.
// Avoid a directional call when one bell is hidden or their rims overlap.
fn lead_label(view: Option<super::camera::View>, o: &Ceremony) -> &'static str {
    let separation = view.and_then(|v| {
        let visible = |p| {
            v.project(p)
                .filter(|q| q.min_element() > 0.045 && q.max_element() < 0.955)
        };
        Some(visible(o.target())?.x - visible(o.bell(-o.side()))?.x)
    });
    match separation {
        Some(dx) if dx > 0.04 => "Answer the right bell",
        Some(dx) if dx < -0.04 => "Answer the left bell",
        _ => "Answer the lit bell",
    }
}

/// One reading of the Bell Ox exchange, in priority order. The title, the
/// sub-line and the control strip all map from this single step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::flight) enum Step {
    /// The far bell rang from the near side. The sweep stays live until
    /// the mask flies across it, even in Compare.
    Cross,
    /// Compare waits for the first pass.
    Waiting,
    Loose,
    Release,
    Return,
    Hold,
    Meet,
    Rounding,
    Lane,
    RunUp(Vec3),
    Crowded,
    Recover,
    Pivot,
    Sweep,
    Answered,
    Lead,
}

pub(in crate::flight) fn step(s: &Session, o: &Ceremony, p: Pose) -> Step {
    if o.phase == Phase::Sweep && o.answered && !o.crossed {
        return Step::Cross;
    }
    // A loose bell takes priority, even while Compare waits.
    if o.loose > 0. {
        return Step::Loose;
    }
    if s.comparison.as_ref().is_some_and(|trial| trial.waiting) {
        return Step::Waiting;
    }
    if o.release_now() {
        return Step::Release;
    }
    if o.awaiting_return() {
        return Step::Return;
    }
    if o.can_interrupt() {
        return Step::Hold;
    }
    if o.check_open(&s.game) && !s.gesture.charging() {
        return Step::Meet;
    }
    if s.game.rounding_shoulder() && !s.game.slipping() {
        return Step::Rounding;
    }
    if o.phase == Phase::Tell && o.cutoff() != 0. {
        return Step::Lane;
    }
    if let Some(mark) = o.run_up(p) {
        return Step::RunUp(mark);
    }
    if o.active()
        && !o.answered
        && s.game.slipping()
        && !s.game.opening()
        && !o.is_set_up(p)
        && p.velocity.length() < 2.2
    {
        return Step::Crowded;
    }
    match o.phase {
        Phase::Recover => Step::Recover,
        Phase::Pivot => Step::Pivot,
        Phase::Sweep => Step::Sweep,
        _ if o.answered => Step::Answered,
        _ => Step::Lead,
    }
}

fn bell(s: &Session, o: &Ceremony, p: Pose) -> Direction {
    let target = o.target();
    if o.double_turn {
        if s.comparison.as_ref().is_some_and(|c| c.waiting) {
            return offer(
                "Bell Ox encore",
                target,
                "Move to start. Watch for the second step.",
            );
        }
        if o.phase == Phase::Recover {
            return rest("Regroup", "The other shoulder leads next");
        }
        if o.phase == Phase::Bow {
            return rest("Charge stopped", "");
        }
        if o.phase == Phase::Tell && !o.planted() {
            return offer(
                "Watch the false turn",
                target,
                "Climb for the bell or meet the hoof",
            );
        }
        if o.check_age() < Ceremony::launch_window(&s.game) && !s.game.slipping() {
            return offer("Launch low", target, "Slip under the raised bell");
        }
        if o.check_open(&s.game) {
            return rest("Meet the hoof", "Strike, then launch low");
        }
        if o.release_now() {
            return offer(
                "Recall now",
                target,
                "Bring the flock through the high bell",
            );
        }
        if o.phase == Phase::Charge {
            return offer("Charge", target, "Recall through the raised bell");
        }
        return offer(
            "Second line",
            target,
            "Recall high or strike the planted hoof",
        );
    }
    match step(s, o, p) {
        Step::Cross => offer("Cross the sweep", target, "Carry the mask past the bell"),
        Step::Waiting => offer(
            lead_label(s.presented, o),
            target,
            "Fly through the moving gap. Call at the bell.",
        ),
        // The lens announces the strike. Once it shows, in either stage,
        // the title stays true for that stage and the sub-line goes quiet.
        Step::Loose if lens::strike(s).is_some() => offer("Catch the loose bell", target, ""),
        Step::Loose
            if p.velocity
                .normalize_or_zero()
                .dot((target - p.center()).normalize_or_zero())
                > 0.7
                || s.presented
                    .and_then(|v| v.project(target))
                    .is_some_and(|q| q.min_element() > 0.25 && q.max_element() < 0.75) =>
        {
            offer(
                "Close on the loose bell",
                target,
                if s.options.guidance.marks() {
                    "Watch for coral wings at the rim"
                } else {
                    "Bring your sleeve level with the rim"
                },
            )
        }
        Step::Loose => offer(
            "Turn back to the bell",
            target,
            "Slip close, then strike as you pass",
        ),
        Step::Release => offer(
            if s.separate_call() {
                "Recall now"
            } else {
                "Release now"
            },
            target,
            if o.side_approach(p) {
                "Call near the rim. Bank clear of the ribs"
            } else {
                "Keep moving as the flock returns"
            },
        ),
        Step::Return => rest(
            "Watch the return",
            "Steer the last wings through the bronze",
        ),
        Step::Hold => rest("Hold the line", "Let the last wings arrive before you land"),
        Step::Meet => rest("Meet the step", "Strike the planted hoof to swing past"),
        Step::Rounding => rest(
            "Round the shoulder",
            if s.style() == super::gesture::Style::Launch {
                "Tap to launch out of the turn"
            } else {
                "Fly out of the turn"
            },
        ),
        Step::Lane => offer(
            if o.feint_age().is_finite() {
                "Bank away"
            } else {
                "Change lanes"
            },
            target,
            if o.feint_age().is_finite() {
                "The Ox follows the flock. Circle to the bell"
            } else {
                "It read your line. Leave the marked path"
            },
        ),
        Step::RunUp(mark) => offer(
            "Make room for the pass",
            mark,
            "Run clear of the shoulder before you turn",
        ),
        Step::Crowded => offer(
            "Keep moving",
            target,
            "Give the flock room to trail behind you",
        ),
        Step::Recover => offer(
            if o.lesson == Lesson::Final {
                "Read the next shoulder"
            } else {
                "Find a new line"
            },
            o.origin(),
            "Watch which shoulder takes the next step",
        ),
        Step::Pivot => offer(
            if o.high_sweep() {
                "Watch the high bell"
            } else {
                "Turn to the far bell"
            },
            o.sweep_point(0.),
            if o.high_sweep() {
                "At the pulse, rise or wait for the drop"
            } else if s.style() == super::gesture::Style::Launch && !s.game.slipping() {
                "Wind up now. Release on the pulse"
            } else {
                "Wait for the pulse before you slip"
            },
        ),
        Step::Sweep if o.answered => {
            offer("Cross the sweep", target, "Carry the mask past the bell")
        }
        Step::Sweep if o.high_sweep() && !o.crossed => offer(
            "Climb to the far bell",
            target,
            "Rise now or skim through as the bell drops",
        ),
        Step::Sweep => offer(
            if o.crossed {
                "Ring the far bell"
            } else if o.time < 1. && p.home == [true; 3] {
                "Slip across now"
            } else {
                "Cross the sweep"
            },
            target,
            if o.linked {
                "Finish the pass through the far bell"
            } else {
                "Keep moving past the bell as you recall"
            },
        ),
        Step::Answered => rest("Clear the charge", "Watch for the turn"),
        Step::Lead => offer(
            lead_label(s.presented, o),
            target,
            if s.separate_call() {
                "Fly past the lit bell, then call the flock home"
            } else {
                "Slip past the lit bell, then release"
            },
        ),
    }
}

/// Where every marker points and what Focus frames.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(in crate::flight) struct Goal {
    pub at: Option<Vec3>,
    /// The local destination before a pier or post turn replaced it.
    /// The quay turn bends towards this one.
    pub route: Option<Vec3>,
}

impl Goal {
    fn at(at: Option<Vec3>) -> Self {
        Self { at, route: at }
    }
}

/// One decision per pose: the words for the HUD and the goal that the
/// markers, Focus and the quay turn share.
pub(in crate::flight) struct Plan {
    pub direction: Direction,
    pub goal: Goal,
}

pub(super) fn objective(s: &Session, n: &Journey, p: Pose) -> Direction {
    plan(s, n, p).direction
}

pub(in crate::flight) fn plan(s: &Session, n: &Journey, p: Pose) -> Plan {
    let local = outing::direction(s, n, p);
    let route = local.as_ref().and_then(|d| d.target);
    let direction = decide(s, n, p, local);
    let at = if let Some(o) = &n.ox {
        // Line up with the open shoulder, then with the first part of its
        // arc. The launch and the return take time to cross. A live graze
        // still needs a turn to the actual loose bell.
        o.run_up(p).or(match o.phase {
            Phase::Tell if !o.answered && o.loose <= 0. => Some(o.charge_lane()),
            Phase::Pivot => Some(o.sweep_point(0.18)),
            Phase::Recover => Some(o.origin()),
            Phase::Sweep | Phase::Tell | Phase::Charge => Some(o.target()),
            _ => None,
        })
    } else if n.progress.place == Place::Garden
        && !n.progress.trusted
        && n.progress.outing.pin == cf_gameplay::flight::journey::Lead::Story
    {
        // Lead the beetle's path rather than its body.
        Some(n.trust.guide())
    } else {
        direction.target
    };
    Plan {
        goal: Goal { at, route },
        direction,
    }
}

fn decide(s: &Session, n: &Journey, p: Pose, local: Option<Direction>) -> Direction {
    if let Some(group) = n.pending_group() {
        return if s.game.slipping() {
            rest(
                "Recall to exchange",
                "The group will trade places when everyone is home",
            )
        } else {
            rest(
                "Wait for the last wings",
                [
                    "First group ready to trade",
                    "Second group ready to trade",
                    "Third group ready to trade",
                ][group],
            )
        };
    }
    let d = local.unwrap_or_else(|| next_action(s, n, p));
    if let Some(to) = d.target
        && let Some(turn) = approach(n, p, to)
    {
        return turn;
    }
    if let Some(gate) = d.target
        && (gate == GATE || gate == SIDE_GATE)
        && (p.feet.x - gate.x).abs() < 6.
        && p.feet.z < gate.z + 13.
        && p.feet.y > gate_clearance(&n.scenery, gate)
    {
        if n.progress.place == Place::Square {
            return offer(
                "Drop to the gold sill",
                gate,
                "Skim across the stones into the gardens",
            );
        }
        if p.feet.z < gate.z + 1.5 {
            return rest("Drop below the eaves", "Dive to the paving under the arch");
        }
        return offer(
            "Dive beneath the arch",
            gate,
            "Aim between the two gold posts",
        );
    }
    d
}

impl Session {
    /// The single goal. A timed route aims at its next gate and the free
    /// exercises at their next chime or bell.
    pub(in crate::flight) fn goal(&self, p: Pose) -> Goal {
        if let Some(run) = &self.run {
            return Goal::at((!run.complete()).then(|| run.target()));
        }
        match &self.night {
            Some(n) => plan(self, n, p).goal,
            None => Goal::at(self.exercise_marker(p)),
        }
    }
}

/// The scene lights the same chime that the markers and Focus use.
pub(in crate::flight) fn next_chime(rung: u8) -> usize {
    rung.trailing_ones() as usize
}

// A single requested pan can round a side pier to the same seat or boat.
// Bridge crossings remain a choice. Any manual turn cancels the continuation.
impl Session {
    pub(super) fn begin_quay_turn(&mut self) {
        self.coach.reset_focus();
        let Some(n) = &self.night else { return };
        if n.progress.place != Place::Canal {
            return;
        }
        let p = self.game.pose;
        if let Some(goal) = plan(self, n, p).goal.route
            && (goal == DOCK || goal == LANDING || goal == FERRY)
            && let Some(quay::Turn::Pier(corner)) = quay::turn(n, p, goal)
        {
            self.coach.turn = Some(QuayTurn {
                corner,
                goal,
                expires: p.time + 4.,
                brake_held: self.controls.slow(),
                second: false,
            });
        }
    }

    pub(super) fn finish_quay_turn(&mut self, input: cf_gameplay::flight::Input) {
        let Some(mut turn) = self.coach.turn else {
            return;
        };
        let p = self.game.pose;
        // A held hover can be the starting point for Focus. A fresh
        // brake, a deliberate strafe or a backward step ends the pan.
        if input.movement.x.abs() > input.movement.y * 0.15
            || input.land
            || input.hover && !turn.brake_held
            || p.time >= turn.expires
        {
            self.coach.reset_focus();
            return;
        }
        turn.brake_held &= self.controls.slow();
        // Expire a forgotten turn while idle, never an ongoing slow walk.
        if turn.brake_held || input.movement.y > 0. && p.horizontal_speed() > 0.1 {
            turn.expires = p.time + 4.;
        }
        let goal = self.goal(p);
        let target = goal.at;
        if target == Some(turn.corner) {
            self.coach.turn = Some(turn);
            return;
        }
        self.coach.reset_focus();
        if input.movement.y <= 0. {
            return;
        }
        if target == Some(turn.goal) {
            self.camera.center(p, target, true);
        } else if !turn.second
            && let Some(n) = &self.night
            && goal.route == Some(turn.goal)
            && let Some(quay::Turn::Pier(corner)) = quay::turn(n, p, turn.goal)
            && target == Some(corner)
        {
            self.coach.turn = Some(QuayTurn {
                corner,
                second: true,
                ..turn
            });
            self.camera.center(p, target, true);
        }
    }
}

fn approach(n: &Journey, p: Pose, to: Vec3) -> Option<Direction> {
    if n.progress.place == Place::Canal {
        return Some(match quay::turn(n, p, to)? {
            quay::Turn::Bridge(mark) => offer(
                "Line up with the bridge",
                mark,
                "Take the middle arch or fly over the crown",
            ),
            quay::Turn::Pier(mark) => offer(
                "Round the pier",
                mark,
                if to == DOCK || to == FERRY {
                    "Follow the bend to the square lamp"
                } else if to == LANDING {
                    "Follow the bend to the seat"
                } else {
                    "Bank clear of the stone"
                },
            ),
        });
    }
    if n.progress.place != Place::Aviary || to != GATE || p.feet.z <= 0. {
        return None;
    }
    let room = RADIUS + 0.65;
    n.scenery
        .solids
        .iter()
        .any(|wall| {
            wall.kind == Kind::Pier
                && wall.over(Vec3::ZERO, 0.)
                && p.feet.y < wall.max.y
                && wall.clearance(
                    p.center(),
                    to,
                    if wall.over(p.feet, room) {
                        RADIUS
                    } else {
                        room
                    },
                ) < 1.
        })
        .then(|| {
            offer(
                "Pass the practice post",
                Vec3::new(4.5 * p.feet.x.signum(), 1.8, -1.8),
                "Bank around the post towards the gold arch",
            )
        })
}

// A nearby object just to the side need not be on the return. Leave a
// quarter second to react at speed, and wait for a close hover otherwise.
fn on_return(p: Pose, at: Vec3, reach: f32) -> bool {
    let line = at - p.center();
    let direction = p.velocity.normalize_or_zero();
    let approach = line.dot(direction);
    let offset = line - direction * approach;
    let lead = (p.velocity.length() * 0.26).clamp(0.75, 5.1);
    offset.length() < reach && (-1.55..=lead).contains(&approach)
}

/// First-night story travel sometimes doubles back through the entrance.
/// The south bank leads to the beetle, the north bank to the tailor.
pub(in crate::flight) fn canal_turn_back(n: &Journey) -> bool {
    let state = n.progress;
    state.place == Place::Canal
        && !state.finished
        && state.outing.pin == cf_gameplay::flight::journey::Lead::Story
        && state.upstream == state.trusted
}

fn canal_exit(trusted: bool) -> Direction {
    if trusted {
        offer(
            "Return to the Aviary",
            GATE,
            "Follow the lights to the tailor's windows",
        )
    } else {
        offer(
            "Return to the gardens",
            GATE.with_z(25.),
            "Head south past the boat to find the beetle",
        )
    }
}

fn next_action(s: &Session, n: &Journey, p: Pose) -> Direction {
    let state = n.progress;
    match state.place {
        Place::Aviary if !state.fitted => {
            if n.stray_ready() {
                rest("Call the stray home", "Recall to gather the cloak")
            } else {
                offer(
                    "Fly past the stray",
                    SILL,
                    "The tailor asks, \"Are you all here?\"",
                )
            }
        }
        Place::Aviary if state.trusted && !state.finished => {
            if state.mixed() {
                if n.brushed.iter().any(Option::is_some) && s.game.home() < 3 {
                    return rest(
                        "Two paths, one call",
                        "Watch the last group fold into the cloak",
                    );
                }
                let near = if p.feet.x < -4.2 {
                    STRIPS[1]
                } else {
                    STRIPS[0]
                };
                if s.game.slipping() && on_return(p, near, 1.55) {
                    rest(
                        "Recall by the ribbon",
                        "Watch the birds cut in and the beetles swing wide",
                    )
                } else {
                    offer(
                        "Brush a hanging ribbon",
                        near,
                        "Slip close enough for the flock to catch the paper",
                    )
                }
            } else if state.groups == [Species::Beetle; 3] {
                offer(
                    "Invite the starlings",
                    PERCH,
                    if n.at_perch(p) {
                        "Bring starlings and beetles past one ribbon"
                    } else {
                        "Trade one beetle group at the low perch"
                    },
                )
            } else if n.at_perch(p) {
                offer(
                    "Invite the beetles",
                    PERCH,
                    "Keep a group of each species in the cloak",
                )
            } else {
                offer("Visit the low perch", PERCH, "Trade one group as you pass")
            }
        }
        Place::Aviary if state.opened() && !state.trusted => offer(
            "Find the gardens",
            SIDE_GATE,
            "The east arch leads upstream",
        ),
        Place::Aviary if state.finished && n.at_perch(p) => offer(
            "Change the colony",
            PERCH,
            "Exchange one group without stopping",
        ),
        Place::Aviary if state.opened() && p.feet.x > 8. => {
            offer("Take the canal", SIDE_GATE, "Skim beneath the green arch")
        }
        Place::Aviary
            if n.kite_out()
                && n.favors.kite.is_none()
                && n.ending <= 0.
                && (!state.finished || p.center().distance(KITE) < 3.)
                && (KITE.z - 1.75..=15.8).contains(&p.feet.z)
                && p.feet.x < 1.4
                && (!s.records.kite || p.feet.x < -1.8 && p.feet.z < 5.) =>
        {
            offer(
                "Free the paper swallow",
                KITE,
                if p.center().y > KITE.y + 1.25 {
                    "Dip through its tail or fly on to the arch"
                } else {
                    "Climb through its tail or take the gold arch"
                },
            )
        }
        Place::Aviary if state.finished => offer(
            "Revisit Festival Square",
            GATE,
            "Invite the Ox again or pause for the Journal",
        ),
        Place::Aviary => offer(
            "Leave for Lantern Street",
            GATE,
            if p.feet.z > 0. {
                "Pass either side of the post, then fly low"
            } else {
                "Fly low beneath the gold arch"
            },
        ),
        Place::Street if !state.through => {
            let at = cart(n.age) + Vec3::Y * 1.5;
            if p.feet.z < at.z && p.forward().z < 0.2 {
                offer(
                    "Turn back to the float",
                    at,
                    "Face the opening before you slip",
                )
            } else {
                offer(
                    "Slip through the float",
                    at,
                    "Stay low between the lanterns",
                )
            }
        }
        Place::Street => {
            use cf_gameplay::flight::journey::{AWNING, CANOPY};
            let high = p.feet.x > 1.6 || p.feet.y > 2.3;
            let over = p.feet.y >= CANOPY.max.y;
            let approaching = p.feet.z > AWNING.z && (over || p.feet.z > CANOPY.max.z);
            let beetles = state.groups.contains(&Species::Beetle);
            if !state.toy && s.game.slipping() && on_return(p, TOY, 1.85) {
                rest(
                    "Recall by the paper ox",
                    "Catch the folded toy on the return",
                )
            } else if n.street.jade.is_none() && approaching && (high || state.toy) {
                offer(
                    "Sweep the jade chimes",
                    AWNING,
                    if beetles {
                        "Call beside the jade to brush the white chime"
                    } else if !state.toy && !over {
                        "Climb over the awning or skim left for the toy"
                    } else {
                        "Fly over the awning, then dive for the arch"
                    },
                )
            } else if !state.toy
                && n.street.jade.is_none()
                && (-16. ..=5.).contains(&p.feet.z)
                && !high
            {
                offer(
                    "A child dropped an ox",
                    TOY,
                    if p.feet.z > -4. {
                        "Skim left for the toy or climb right for chimes"
                    } else {
                        "Recall through the paper, or go on ahead"
                    },
                )
            } else {
                offer(
                    "Enter Festival Square",
                    GATE,
                    if over {
                        "Drop from the awning and dive beneath the arch"
                    } else if state.outing.pin == cf_gameplay::flight::journey::Lead::Ox {
                        "The gold circle offers a rematch with the Ox"
                    } else if state.outing.pin == cf_gameplay::flight::journey::Lead::Story
                        && super::folio::dance_due(state)
                    {
                        "Everyone is gathering beyond the gold arch"
                    } else if state.finished {
                        "Fly through the gold arch toward the gardens"
                    } else {
                        "Follow the children's two small steps"
                    },
                )
            }
        }
        Place::Square => {
            if let Some(o) = &n.ox {
                return bell(s, o, p);
            }
            if n.double_invitation(p) {
                offer(
                    "Bell Ox encore",
                    cf_gameplay::flight::journey::DOUBLE_MARK,
                    "Stop the second line high or low",
                )
            } else if n.invitation(p) {
                offer(
                    "Try the high sweep",
                    REPLAY,
                    "Dance a faster rematch, or leave for the gardens",
                )
            } else if n.favors.salute.is_none() && (n.beside_ox(p) || n.opened_for < 7.) {
                let at = if !n.beside_ox(p) {
                    n.parade() + Vec3::X * 4.2
                } else {
                    // The arch may lie across the animal or behind it.
                    // Lead the player along their current flank instead.
                    let forward = n.parade_forward();
                    let flank = Vec3::Y.cross(forward);
                    let side = (p.feet - n.parade()).dot(flank);
                    let lead = p.feet + forward * 4. + flank * (side.signum() * 3.5 - side);
                    lead.with_y(1.2)
                };
                offer(
                    "Walk beside the Ox",
                    at,
                    "Match its stride for three steps or take the arch",
                )
            } else if n.opened_for >= 12. && p.feet.z > 14. {
                offer(
                    "Return to the procession",
                    REPLAY,
                    "Step into the gold circle to invite the Ox",
                )
            } else {
                offer("Enter the gardens", GATE, "Cross the north sill")
            }
        }
        Place::Garden if !state.trusted => {
            if n.trust.closed > 0. {
                offer(
                    "Wait for the shell to open",
                    n.trust.guide(),
                    "Recall and run beside it at the last bend",
                )
            } else if !n.trust.following {
                offer(
                    "Meet the porcelain beetle",
                    n.trust.guide(),
                    "Stay low by the bank, or leave through the arch",
                )
            } else {
                offer(
                    "Follow the outer bank",
                    n.beetle(p),
                    if s.game.slipping() {
                        "Recall to slow down beside the beetle"
                    } else {
                        "Run along the jade trail around the crack"
                    },
                )
            }
        }
        Place::Garden if state.finished => offer(
            "Follow the river",
            GATE,
            "Cross Silk Canal to return to the Aviary",
        ),
        Place::Garden => offer(
            "Bring the beetles home",
            GATE,
            "Pass under the arch to the canal",
        ),
        Place::Opera => {
            let (at, goal) = cf_gameplay::flight::journey::opera_goal(n, state.outing.pin);
            let (action, sub) = super::wording::words(goal);
            offer(action, at, sub)
        }
        Place::Canal if n.carp.phase() == CarpPhase::Follow => offer(
            if n.carp.passed() == 0 {
                "Lead the wind carp"
            } else {
                "One more crossing"
            },
            n.carp.target(),
            "Pass low between the lit lanterns. Stay close",
        ),
        Place::Canal if n.carp.inviting() && n.carp.tracking_scout() => offer(
            "Watch the turn",
            n.carp.target(),
            "Let it reach the flock before you recall",
        ),
        Place::Canal if n.carp.inviting() && s.game.feint_group().is_some() => offer(
            "Bring the flock back",
            n.carp.target(),
            "Recall and try again as it dives",
        ),
        Place::Canal if canal_turn_back(n) => canal_exit(state.trusted),
        Place::Canal if n.carp.inviting() && n.carp.phase() == CarpPhase::Dive => offer(
            "Turn the dive",
            n.carp.target(),
            "Fly low and send one group toward the carp",
        ),
        Place::Canal if n.carp.inviting() => offer(
            "Watch the wind carp",
            n.carp.target(),
            "Fly as it dives or continue under the bridge",
        ),
        Place::Canal
            if n.favors.lotus.is_none()
                && n.river_echo
                && p.feet.y < 4.
                && p.feet.x.abs() < 5.5
                && p.feet.z * lotus(state.upstream).z.signum() < 8.9 =>
        {
            let at = lotus(state.upstream);
            if s.game.slipping() && on_return(p, at, 1.95) {
                rest(
                    "Recall by the lotus",
                    "Let the returning flock open the petals",
                )
            } else if s.game.home() < 3 && !s.game.slipping() {
                rest("Watch the lantern", "A returning group can wake the river")
            } else {
                offer(
                    "Light the lotus",
                    at,
                    "Recall through the flower or follow the arch",
                )
            }
        }
        Place::Canal if !n.river_echo => offer(
            "Thread the bridge",
            BRIDGE,
            if !s.records.lotus && p.feet.z.abs() < 13. && p.feet.y < 2.8 {
                "Slip low and recall at the flower on the far side"
            } else {
                "Slip under the span or climb over it"
            },
        ),
        Place::Canal => canal_exit(state.trusted),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cf_gameplay::flight::journey::Progress;

    fn revisit(place: Place, finished: bool) -> (Journey, Session) {
        let (n, game) = Journey::resume(Progress {
            place,
            fitted: true,
            through: true,
            lesson: Lesson::Final,
            wins: 1,
            trusted: true,
            groups: [Species::Beetle; 3],
            finished,
            ..Progress::default()
        });
        let mut s = Session::default();
        s.game = game;
        (n, s)
    }

    #[test]
    fn first_night_canal_markers_lead_to_the_correct_exit_from_either_entrance() {
        use cf_gameplay::flight::Input;
        for trusted in [false, true] {
            for upstream in [false, true] {
                let progress = Progress {
                    place: Place::Canal,
                    fitted: true,
                    through: true,
                    lesson: Lesson::Final,
                    wins: 1,
                    trusted,
                    upstream,
                    ..Progress::default()
                };
                assert!(progress.valid());
                let (mut n, game) = Journey::resume(progress);
                let mut s = Session::default();
                s.game = game;
                let (exit, destination) = if trusted {
                    (GATE, Place::Aviary)
                } else {
                    (GATE.with_z(25.), Place::Garden)
                };
                // On the near bank, turn back through the nearby gate.
                // From the opposite bank, cross the bridge first.
                let direct = trusted == upstream;
                let mut directed = false;
                for _ in 0..900 {
                    if !directed && (direct || n.river_echo && s.game.pose.feet.z.abs() > 17.) {
                        let goal = objective(&s, &n, s.game.pose);
                        assert_eq!(
                            goal.target,
                            Some(exit),
                            "{trusted} {upstream}: {}",
                            goal.action
                        );
                        directed = true;
                    }
                    let input = Input {
                        movement: glam::Vec2::Y,
                        yaw: if trusted { 0. } else { std::f32::consts::PI },
                        ..Input::default()
                    };
                    if n.step(&mut s.game, input, false).entered {
                        break;
                    }
                }
                assert!(directed);
                assert_eq!(n.progress.place, destination);
            }
        }
    }

    #[test]
    fn travel_help_recedes_only_on_full_returns_and_returns_after_a_rebind() {
        use crate::flight::panel::Panel;
        use cf_gameplay::flight::journey::Tick;
        use winit::keyboard::KeyCode as Key;
        let (n, mut s) = revisit(Place::Street, false);
        s.idle = 0.;
        let train = |coach: &mut Coach, short| {
            let mut tick = Tick::default();
            tick.flight.recall = true;
            tick.flight.short_slip = short;
            coach.observe(tick, 0, false);
            for _ in 0..480 {
                coach.observe(Tick::default(), 3, false);
            }
        };
        let strength = |s: &Session| s.coach.strength(s, &n, s.game.pose);
        train(&mut s.coach, true);
        train(&mut s.coach, false);
        assert_eq!(strength(&s), 1.);
        train(&mut s.coach, false);
        assert_eq!(strength(&s), 0.);
        s.idle = 2.;
        assert_eq!(strength(&s), 1.);
        s.idle = 0.;
        s.pad = true;
        assert_eq!(strength(&s), 1.);
        s.pad = false;
        assert_eq!(strength(&s), 0.);
        s.panel = Panel::Keys;
        s.binding = Some(4);
        s.key(Key::KeyG, true);
        assert_eq!(strength(&s), 1.);
    }

    #[test]
    fn the_last_starling_group_can_be_found_from_the_door() {
        let (mut n, s) = revisit(Place::Aviary, false);
        let mut p = s.game.pose;
        let door = objective(&s, &n, p);
        assert_eq!(door.target, Some(PERCH));
        assert!(door.action.contains("starling"), "{}", door.action);
        p.feet = PERCH.with_y(0.);
        let perch = objective(&s, &n, p);
        assert_eq!(perch.action, "Invite the starlings");
        assert!(perch.sub.contains("ribbon"));
        n.progress.groups[1] = Species::Starling;
        assert_eq!(objective(&s, &n, p).target, Some(STRIPS[1]));
    }

    #[test]
    fn the_finished_night_points_to_the_changed_square_and_optional_stamps() {
        let (n, s) = revisit(Place::Aviary, true);
        let mut p = s.game.pose;
        p.feet = STRIPS[0].with_y(0.);
        let goal = objective(&s, &n, p);
        assert_eq!(goal.target, Some(SIDE_GATE));
        assert!(goal.sub.contains("ferryman"));
        let (mut n, s) = revisit(Place::Aviary, true);
        n.progress.outing.pin = cf_gameplay::flight::journey::Lead::Ox;
        assert_eq!(objective(&s, &n, p).target, Some(GATE));
        p.feet = PERCH.with_y(0.);
        assert_eq!(objective(&s, &n, p).target, Some(PERCH));
        let (mut n, s) = revisit(Place::Street, true);
        p.feet = GATE + Vec3::Z * 5.;
        let arch = objective(&s, &n, p);
        assert_eq!(arch.target, Some(GATE));
        assert!(!arch.sub.contains("rematch"));
        n.progress.outing.pin = cf_gameplay::flight::journey::Lead::Ox;
        assert!(objective(&s, &n, p).sub.contains("rematch"));
        let (n, s) = revisit(Place::Garden, true);
        assert_ne!(
            objective(&s, &n, s.game.pose).action,
            "Bring the beetles home"
        );
    }

    #[test]
    fn street_detours_still_appear_between_the_gate_markers_on_a_return_trip() {
        use cf_gameplay::flight::journey::{AWNING, CANOPY, Lead};
        for pin in [Lead::Story, Lead::Song, Lead::Ox] {
            let (mut n, s) = revisit(Place::Street, true);
            n.progress.outing.pin = pin;
            let mut p = s.game.pose;
            p.feet = Vec3::ZERO;
            assert_eq!(objective(&s, &n, p).target, Some(TOY));
            p.feet = AWNING + Vec3::Z * 4.;
            let chimes = objective(&s, &n, p);
            assert_eq!(chimes.target, Some(AWNING));
            assert!(chimes.sub.contains("white chime"));
            p.feet = CANOPY.max - Vec3::Z * 7.;
            let drop = objective(&s, &n, p);
            assert_eq!(drop.target, Some(GATE));
            assert!(drop.sub.contains("awning"));
        }
    }

    #[test]
    fn the_walking_marker_leads_either_flank_on_both_laps() {
        use std::f32::consts::{FRAC_PI_2, PI};
        let (mut n, s) = revisit(Place::Square, true);
        let mut p = s.game.pose;
        for (elapsed, yaw) in [(1.4, PI + 0.53), (12. + FRAC_PI_2 / 0.21, 0.)] {
            n.opened_for = elapsed;
            n.parade_yaw = yaw;
            let forward = n.parade_forward();
            let flank = Vec3::Y.cross(forward);
            for offset in [-3.5, 3.5] {
                p.feet = n.parade() + flank * offset;
                let goal = objective(&s, &n, p);
                assert!(
                    goal.target.is_some_and(|to| {
                        let path = to - p.feet;
                        path.dot(forward) > path.dot(flank).abs()
                    }),
                    "Wrong way at {elapsed}, offset {offset}"
                );
            }
        }
    }

    #[test]
    fn focus_restores_the_words_and_the_route_together() {
        use cf_gameplay::flight::journey::Tick;
        let (n, mut s) = revisit(Place::Street, false);
        s.night = Some(n);
        s.idle = 0.;
        for _ in 0..3 {
            let mut tick = Tick::default();
            tick.flight.recall = true;
            s.coach.observe(tick, 0, false);
            for _ in 0..480 {
                s.coach.observe(Tick::default(), 3, false);
                s.coach.route_step(false, false);
            }
        }
        let quiet = s.fade(s.game.pose);
        assert_eq!(quiet.words, 0.);
        assert!(quiet.route < 1.);
        s.coach.route_step(false, true);
        assert_eq!(
            s.fade(s.game.pose),
            Fade {
                words: 1.,
                route: 1.
            }
        );
        s.options.guidance = Level::Light;
        assert_eq!(
            s.fade(s.game.pose),
            Fade {
                words: 0.,
                route: 1.
            }
        );
        s.options.guidance = Level::Off;
        assert_eq!(
            s.fade(s.game.pose),
            Fade {
                words: 0.,
                route: 0.
            }
        );
    }

    #[test]
    fn the_end_of_the_dance_brings_back_the_words_for_the_road() {
        use cf_gameplay::flight::journey::{Tick, finale::DanceCue};
        let (n, mut s) = revisit(Place::Street, false);
        s.night = Some(n);
        s.idle = 0.;
        // Two recalls in the dance are enough to earn a quieter screen.
        for _ in 0..2 {
            let mut tick = Tick::default();
            tick.flight.recall = true;
            s.coach.observe(tick, 0, false);
            for _ in 0..480 {
                s.coach.observe(Tick::default(), 3, false);
            }
        }
        assert_eq!(s.fade(s.game.pose).words, 0.);
        let end = Tick {
            dance: Some(DanceCue::End),
            ..Tick::default()
        };
        s.coach.observe(end, 3, false);
        assert_eq!(s.fade(s.game.pose).words, 1.);
    }

    #[test]
    fn a_rebinding_restores_full_help_then_an_earned_route_recedes_again() {
        use crate::flight::panel::Panel;
        use winit::keyboard::KeyCode as Key;
        let mut s = Session::default();
        s.start_run(Place::Canal);
        s.prior_best = Some(620);
        s.idle = 0.;
        let quiet = s.fade(s.game.pose).route;
        assert!(quiet < 0.5);
        s.panel = Panel::Keys;
        s.binding = Some(4);
        s.key(Key::KeyG, true);
        assert_eq!(
            s.fade(s.game.pose),
            Fade {
                words: 1.,
                route: 1.
            }
        );
        for _ in 0..300 {
            s.coach.route_step(false, false);
        }
        assert_eq!(s.fade(s.game.pose).route, quiet);
    }
}
