//! One optional Bell Ox exchange. The native flight simulation remains the
//! source of every group position, arrival and landing.
use super::{
    DT, Events, Feel, Flight, OX, Pose, RADIUS, Vec3,
    ceremony::{REACH, contact},
    feel, vec3,
};

mod cue;
pub use super::ceremony::RESCUE;
pub use cue::ReturnCue;

/// Shipped seconds per phase, for presentation. A drill steps with
/// `Drill::feel`, which the client copies from the practice flight.
pub const WINDUP: f32 = feel::EMBEDDED.drill.windup;
pub const PULSE: f32 = feel::EMBEDDED.drill.pulse;
pub const RECOVER: f32 = feel::EMBEDDED.drill.recover;

// Keep a tighter flock target on the planted shoulder. The clean and
// grazed practice lines would both ring on the moving Ox's wider rim.
// Once the bell is loose the sleeve has the same reach in both scenes.
const CLEAN: f32 = 0.91;
const BRUSH: f32 = 1.46;
#[cfg(test)]
const SPEED: f32 = feel::EMBEDDED.drill.wave_speed;
pub const CREST: f32 = 0.43;

/// Clip the step to the part below the crest. Checking only the final
/// height lets a late jump erase a hit or catches a landing behind the wave.
fn wave_contact(before: Vec3, after: Vec3, start: f32, end: f32) -> bool {
    if before.y.min(after.y) >= CREST {
        return false;
    }
    let gap = |t| (before.lerp(after, t) - OX).with_y(0.).length() - (start + t * (end - start));
    let at_crest = || (CREST - before.y) / (after.y - before.y);
    let a = gap(if before.y >= CREST { at_crest() } else { 0. });
    let b = gap(if after.y >= CREST { at_crest() } else { 1. });
    a.min(b) <= RADIUS && a.max(b) >= -RADIUS
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Windup,
    Pulse,
    Recover,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    None,
    Loose,
    Ring,
    Rescue,
    Interrupt,
}

/// One-shot cues from a single fixed step. The ring can sound before the
/// last group reaches the mask and earns an interrupt.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Feedback {
    /// A real recall without enough line to play the bell.
    pub short_call: bool,
    pub graze: bool,
    pub ring: bool,
    pub rescue: bool,
    pub interrupt: bool,
    pub pulse: bool,
    pub hit: bool,
    pub ready: bool,
}

impl Feedback {
    /// Apply once after the step. Steer out immediately, even on a hit.
    pub fn apply_hit(&self, game: &mut Flight) {
        if self.hit {
            let away = (game.pose.feet - OX).with_y(0.).normalize_or_zero();
            game.pose.velocity = game.pose.velocity * vec3(0.28, 1., 0.28) + away * 11.;
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Recall {
    age: u16,
    landed: bool,
    brushed: bool,
}

#[derive(Clone, Debug)]
pub struct Drill {
    pub phase: Phase,
    /// Elapsed seconds in the current phase.
    pub time: f32,
    /// Leading shoulder, signed along world X.
    pub side: f32,
    pub radius: f32,
    pub answer: Answer,
    /// Seconds left for a close strike.
    pub loose: f32,
    pub hit: bool,
    /// Elapsed windup when the Ox stopped, for easing the raised hoof down.
    pub interrupted_at: f32,
    split: Option<Vec3>,
    recall: Option<Recall>,
    strike_buffer: u16,
    /// Rules tuning for this exercise. Set it from the flight before stepping.
    pub feel: Feel,
}

impl Default for Drill {
    fn default() -> Self {
        Self {
            phase: Phase::Windup,
            time: 0.,
            side: 1.,
            radius: 0.,
            answer: Answer::None,
            loose: 0.,
            hit: false,
            interrupted_at: 0.,
            split: None,
            recall: None,
            strike_buffer: 0,
            feel: Feel::default(),
        }
    }
}

/// The first lane faces down -Z with the nearest group on the inside.
pub fn practice_flight() -> Flight {
    let feet = OX + vec3(3.8, 0., 14.);
    let pose = Pose {
        feet,
        flock: [feet + Vec3::Y * 1.16; 3],
        ..Pose::default()
    };
    Flight {
        pose,
        previous: pose,
        ..Flight::default()
    }
}

impl Drill {
    /// The same opening line as the moving ceremony.
    pub fn is_set_up(&self, p: Pose) -> bool {
        contact::bell_line(self.split, p)
    }

    /// Bell waist at the given pose time, including the outward swing.
    pub fn target(&self, time: f32) -> Vec3 {
        let angle = 0.65 + 0.17 * (time * 3.2).sin();
        let (s, c) = angle.sin_cos();
        OX + vec3(self.side * (2.5 + 1.12 * s), 3.2 - 1.12 * c, -0.25)
    }

    /// The invitation and the scored sleeve both use this same reach.
    pub fn in_reach(&self, p: Pose) -> bool {
        self.answer == Answer::Loose && p.center().distance(self.target(p.time)) <= REACH
    }

    /// The bell has rung, but contact is still provisional while the last
    /// groups are out. A footfall ends the chance to cancel this wave.
    pub fn can_interrupt(&self) -> bool {
        self.phase == Phase::Windup
            && self.answer == Answer::Ring
            && self.recall.is_some_and(|call| !call.landed)
    }

    fn enter(&mut self, phase: Phase) {
        self.phase = phase;
        self.time = 0.;
        self.radius = 0.;
    }

    fn contact(&mut self, before: Pose, after: Pose, events: Events, out: &mut Feedback) {
        if events.split {
            // A fresh launch cancels the previous return, even if land was
            // pressed on this same tick. No new group has flown out yet.
            self.recall = None;
            self.split = Some(before.center());
            return;
        }
        if events.recall {
            let ready = self.is_set_up(before);
            self.split = None;
            if self.phase != Phase::Windup || !matches!(self.answer, Answer::None | Answer::Loose) {
                return;
            }
            if events.short_slip || !ready {
                out.short_call = self.answer == Answer::None;
                return;
            }
            // A second return can still earn a clean answer. Until then
            // the loose bell and any deliberate sleeve press stay live.
            self.recall = Some(Recall::default());
        }
        let Some(mut call) = self.recall.take() else {
            return;
        };
        call.landed |= events.impact > 0. || after.feet.y <= 0.;
        let start = self.target(before.time);
        let end = self.target(after.time);
        for (i, delay) in self.feel.motion.return_delays.into_iter().enumerate() {
            // Ignore decorative flight, drift before a group hears the call
            // and the movement of a group already carried by the mask.
            if before.home[i] || call.age < delay || before.flock[i] == after.flock[i] {
                continue;
            }
            let (brushed, ring) =
                contact::sweep_group(before.flock[i] - start, after.flock[i] - end, CLEAN, BRUSH);
            call.brushed |= brushed;
            if ring.is_some() && matches!(self.answer, Answer::None | Answer::Loose) {
                self.answer = Answer::Ring;
                self.loose = 0.;
                out.ring = true;
            }
        }
        if !after.home.iter().all(|&home| home) {
            call.age = call.age.saturating_add(1);
            self.recall = Some(call);
        } else if self.answer == Answer::Ring && !call.landed && self.phase == Phase::Windup {
            self.answer = Answer::Interrupt;
            out.interrupt = true;
        } else if call.brushed && self.answer == Answer::None {
            // A clean path also passes the outer rim. Wait until all groups
            // are in before offering a rescue on a genuine near miss.
            self.answer = Answer::Loose;
            self.loose = self.feel.ox.rescue;
            self.strike_buffer = 0;
            out.graze = true;
        }
    }

    /// Advance after one flight tick. Strike is a press edge. A recall begun
    /// during the windup can still ring after the wave leaves the Ox.
    pub fn step(&mut self, before: Pose, after: Pose, events: Events, strike: bool) -> Feedback {
        let mut out = Feedback::default();
        if self.answer == Answer::Loose {
            self.loose = contact::remaining_rescue(self.loose);
            let start = self.target(before.time);
            let end = self.target(after.time);
            if contact::sleeve_contact(&mut self.strike_buffer, strike, before, after, start, end)
                .is_some()
            {
                self.answer = Answer::Rescue;
                self.loose = 0.;
                out.rescue = true;
                out.ring = true;
            } else if self.loose == 0. {
                self.answer = Answer::None;
            }
        }
        self.contact(before, after, events, &mut out);

        self.time += DT;
        // Compare at the nearest tick so accumulated fractions of a second
        // cannot give one phase an extra step.
        let elapsed = self.time + DT * 0.5;
        match self.phase {
            Phase::Windup if out.interrupt => {
                self.interrupted_at = self.time;
                self.enter(Phase::Recover);
            }
            Phase::Windup if elapsed >= self.feel.drill.windup => {
                self.enter(Phase::Pulse);
                out.pulse = true;
            }
            Phase::Pulse => {
                let start = self.radius;
                self.radius = self.feel.drill.wave_speed * self.time;
                if !self.hit && wave_contact(before.feet, after.feet, start, self.radius) {
                    self.hit = true;
                    out.hit = true;
                }
                if elapsed >= self.feel.drill.pulse {
                    self.enter(Phase::Recover);
                }
            }
            Phase::Recover if elapsed >= self.feel.drill.recover => {
                *self = Self {
                    side: -self.side,
                    split: self.split,
                    feel: self.feel,
                    ..Self::default()
                };
                out.ready = true;
            }
            _ => {}
        }
        out
    }
}

#[cfg(test)]
mod tests {
    mod rescue;
    use super::*;
    use crate::flight::{FLY, Input, OPEN_TIME, seconds};
    use glam::Vec2;

    #[derive(Clone)]
    struct Pass {
        game: Flight,
        drill: Drill,
    }

    impl Pass {
        fn new() -> Self {
            Self {
                game: practice_flight(),
                drill: Drill::default(),
            }
        }

        fn step(&mut self, input: Input, strike: bool) -> Feedback {
            let before = self.game.pose;
            let events = self.game.step(input);
            let feedback = self.drill.step(before, self.game.pose, events, strike);
            feedback.apply_hit(&mut self.game);
            feedback
        }

        fn fly(&mut self, ticks: usize) {
            for i in 0..ticks {
                let feedback = self.step(
                    Input {
                        movement: Vec2::Y,
                        launch: i == 0,
                        held: true,
                        ..Input::default()
                    },
                    false,
                );
                assert_eq!(feedback, Feedback::default());
            }
        }
    }

    fn steer(movement: Vec2) -> Input {
        Input {
            movement,
            ..Input::default()
        }
    }

    #[test]
    fn a_low_pass_can_interrupt_on_each_shoulder() {
        let mut pass = Pass::new();
        assert_eq!(pass.game.interpolated(0.), pass.game.pose);
        pass.fly(96);
        assert!(pass.game.pose.feet.z < pass.drill.target(pass.game.pose.time).z);
        let mut rings = 0;
        let mut interrupts = 0;
        for _ in 0..100 {
            let feedback = pass.step(steer(Vec2::Y), false);
            assert!(!feedback.graze);
            rings += u8::from(feedback.ring);
            if feedback.interrupt {
                assert_eq!(pass.game.home(), 3);
                assert!(!pass.game.grounded());
                interrupts += 1;
            }
        }
        assert_eq!((rings, interrupts), (1, 1));
        assert_eq!(pass.drill.answer, Answer::Interrupt);
        assert_eq!(pass.drill.phase, Phase::Recover);
        assert!((0.8..WINDUP).contains(&pass.drill.interrupted_at));
        // Strafe around the back of the Ox and take the opposite shoulder
        // on the way out, without restarting or moving the player by hand.
        for i in 0..seconds(RECOVER) {
            let input = if i < 102 {
                steer(-Vec2::X)
            } else {
                Input::default()
            };
            let feedback = pass.step(input, false);
            assert!(!feedback.pulse && !feedback.hit);
            if feedback.ready {
                break;
            }
        }
        assert_eq!(pass.drill.side, -1.);
        assert_eq!(pass.drill.interrupted_at, 0.);
        assert_eq!(pass.drill.answer, Answer::None);
        for i in 0..120 {
            let p = pass.game.pose;
            if p.feet.z > pass.drill.target(p.time).z + 0.7 {
                break;
            }
            pass.step(
                Input {
                    launch: i == 0,
                    held: true,
                    ..steer(-Vec2::Y)
                },
                false,
            );
        }
        for _ in 0..80 {
            pass.step(steer(-Vec2::Y), false);
        }
        assert_eq!(pass.drill.answer, Answer::Interrupt);
    }

    #[test]
    fn a_late_ring_on_foot_cannot_stop_the_wave() {
        // Starting later puts the crossing just *after* pulse emission.
        for delay in [0, 500] {
            let mut pass = Pass::new();
            for _ in 0..delay {
                pass.step(Input::default(), false);
            }
            pass.fly(84);
            let mut rings = 0;
            let mut pulses = 0;
            for i in 0..seconds(WINDUP) {
                let grounded = pass.game.grounded();
                let input = Input {
                    land: i == 0,
                    ..steer(Vec2::Y)
                };
                let feedback = pass.step(input, false);
                if feedback.ring {
                    assert!(grounded);
                    assert_eq!(pulses, usize::from(delay > 0));
                    rings += 1;
                }
                assert!(!feedback.interrupt && !feedback.graze);
                pulses += usize::from(feedback.pulse);
                if pass.drill.phase == Phase::Recover {
                    break;
                }
            }
            assert_eq!((rings, pulses), (1, 1));
            assert_eq!(pass.drill.answer, Answer::Ring);
        }
    }

    #[test]
    fn a_brush_gives_one_short_close_strike() {
        let mut pass = Pass::new();
        pass.fly(84);
        let mut grazes = 0;
        for i in 0..60 {
            let feedback = pass.step(
                Input {
                    land: i == 0,
                    ..Input::default()
                },
                i == 0,
            );
            assert!(!feedback.ring);
            grazes += u8::from(feedback.graze);
        }
        assert_eq!(grazes, 1);
        assert_eq!(pass.drill.answer, Answer::Loose);
        assert!(pass.drill.loose > 0.);
        let mut far = pass.clone();
        let mut late = pass.clone();
        // A short slip back to the loose bell neither answers it nor
        // spends the rescue the player already earned.
        let mut dart = pass.clone();
        for t in 0..=seconds(OPEN_TIME) {
            let feedback = dart.step(
                Input {
                    launch: t == 0,
                    held: t == 0,
                    ..steer(Vec2::Y)
                },
                false,
            );
            assert_eq!(feedback, Feedback::default());
        }
        assert_eq!(dart.drill.answer, Answer::Loose);
        assert!(dart.step(Input::default(), true).rescue);

        let feedback = pass.step(Input::default(), true);
        assert!(feedback.rescue && feedback.ring && !feedback.interrupt);
        assert_eq!(pass.drill.answer, Answer::Rescue);
        assert_eq!(pass.drill.loose, 0.);
        assert_eq!(pass.step(Input::default(), true), Feedback::default());

        for _ in 0..50 {
            far.step(steer(Vec2::Y), false);
        }
        assert!(!far.step(Input::default(), true).ring);
        assert!(far.drill.loose > 0.);

        for _ in 0..seconds(RESCUE) {
            late.step(Input::default(), false);
        }
        assert!(!late.step(Input::default(), true).ring);
        assert_eq!(late.drill.answer, Answer::None);
    }

    #[test]
    fn flying_through_and_then_missing_cannot_arm_a_strike() {
        let mut pass = Pass::new();
        pass.fly(120);
        let mut close = false;
        for _ in 0..100 {
            let feedback = pass.step(steer(-Vec2::Y), true);
            assert_eq!(feedback, Feedback::default());
            let p = pass.game.pose;
            close |= p.center().distance(pass.drill.target(p.time)) < REACH;
        }
        assert!(close && pass.game.home() == 3);
        assert_eq!(pass.drill.answer, Answer::None);
    }

    #[test]
    fn feet_and_wave_must_meet_in_the_same_part_of_the_step() {
        for side in [-1., 1.] {
            // The wave moves about 12 cm per tick. Leave the crest while
            // jumping, or descend through it just behind the moving edge.
            for (rise, gap, caught) in [
                (true, RADIUS + 0.025, true),
                (true, RADIUS + 0.1, false),
                (false, -RADIUS + 0.025, false),
                (false, -RADIUS + 0.1, true),
            ] {
                let mut drill = Drill {
                    phase: Phase::Pulse,
                    time: 0.5,
                    radius: SPEED * 0.5,
                    ..Drill::default()
                };
                let at = OX + Vec3::X * side * (drill.radius + gap);
                let pose = |high| Pose {
                    feet: at.with_y(if high { CREST + 0.04 } else { CREST - 0.025 }),
                    ..Pose::default()
                };
                let f = drill.step(pose(!rise), pose(rise), Events::default(), false);
                assert_eq!(f.hit, caught, "side {side}, rise {rise}, gap {gap}");
            }
        }
    }

    #[test]
    fn pulse_hits_once_and_can_be_jumped_or_flown_over() {
        let mut pass = Pass::new();
        for _ in 0..seconds(WINDUP) - 1 {
            assert!(!pass.step(Input::default(), false).pulse);
        }
        assert!(pass.step(Input::default(), false).pulse);
        let mut jumper = pass.clone();
        let mut flyer = pass.clone();
        let mut hits = 0;
        for tick in 0..seconds(PULSE) {
            let feedback = pass.step(Input::default(), false);
            if feedback.hit {
                hits += 1;
                assert!(pass.game.pose.velocity.z > 0.);
            }
            let jump = Input {
                jump: tick == seconds(0.75),
                ..Input::default()
            };
            let fly = Input {
                launch: tick == 0,
                held: true,
                ..Input::default()
            };
            assert!(!jumper.step(jump, false).hit);
            assert!(!flyer.step(fly, false).hit);
        }
        assert_eq!(hits, 1);
        assert!(pass.drill.hit && !jumper.drill.hit && !flyer.drill.hit);
        assert_eq!(pass.drill.phase, Phase::Recover);
    }

    #[test]
    fn sweep_only_counts_a_homing_group_at_the_leading_bell() {
        // A deliberately fast segment has both endpoints outside the brush.
        // The second group drifts for ten ticks and ignores this crossing.
        let sweep = |side, group: usize, events, home| {
            let bell = Drill {
                side,
                ..Drill::default()
            };
            // Start on the far side of a completed slip. The first swept
            // segment can cross the bell even if no endpoint is inside it.
            let at = bell.target(0.);
            let mut drill = Drill {
                split: Some(at + Vec3::X * 2.),
                ..Drill::default()
            };
            let mut a = Pose {
                feet: at - Vec3::X * 2. - Vec3::Y * 1.16,
                velocity: -Vec3::X * FLY,
                flock: [at - Vec3::X * 2.; 3],
                ..Pose::default()
            };
            let mut b = Pose { time: DT, ..a };
            a.home[group] = home;
            a.flock[group] = bell.target(a.time) + Vec3::X * 2.;
            b.flock[group] = bell.target(b.time) - Vec3::X * 2.;
            drill.step(a, b, events, false)
        };
        let recall = Events {
            recall: true,
            ..Events::default()
        };
        let relaunch = Events {
            split: true,
            ..recall
        };
        assert!(sweep(1., 0, recall, false).ring);
        assert!(!sweep(-1., 0, recall, false).ring);
        assert!(!sweep(1., 0, Events::default(), false).ring);
        assert!(!sweep(1., 0, recall, true).ring);
        assert!(!sweep(1., 1, recall, false).ring);
        assert!(!sweep(1., 0, relaunch, false).ring);
    }
}
