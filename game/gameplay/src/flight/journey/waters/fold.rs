//! One second between taps. A sleeve goes underneath the far hem while
//! the spider is braced. A real, newly sent group can change which hem.
use super::{Flight, Goal, Journey, Objective, OutingCue, Pose, Tick};
use crate::flight::{DT, ceremony::Shoulder, ease};
use glam::{Vec3, vec3};

pub const LOOM: Vec3 = crate::flight::layout::v(crate::flight::layout::CANAL.place.loom);
const TAP: u16 = 120;
const OPEN: u16 = TAP + 180;
const RESET: u16 = OPEN + 78;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Answer {
    #[default]
    Waiting,
    Sleeve,
    Scout(usize),
    Spilled,
}

#[derive(Clone, Debug, Default)]
pub struct Weaver {
    beat: u16,
    left: bool,
    listening: bool,
    answer: Answer,
    through: bool,
    called: bool,
    retry: u16,
    airborne: bool,
}

impl Weaver {
    pub fn time(&self) -> f32 {
        f32::from(self.beat) * DT
    }

    pub fn side(&self) -> f32 {
        if self.left { -1. } else { 1. }
    }

    pub fn exposed(&self) -> bool {
        (TAP..OPEN).contains(&self.beat) && self.answer != Answer::Spilled
    }

    pub fn planted(&self) -> bool {
        self.planted_at(self.beat)
    }

    fn planted_at(&self, beat: u16) -> bool {
        (TAP..TAP + 36).contains(&beat) && self.answer == Answer::Waiting
    }

    fn in_reach(&self, game: &Flight) -> bool {
        game.pose.feet.distance(self.foot()) <= 1.85
    }

    /// The next step advances the beat and retry timer before it reads a
    /// strike. The planted animation can outlast a missed input window.
    pub fn can_meet(&self, game: &Flight) -> bool {
        self.retry <= 1
            && self.planted_at(self.beat + 1)
            && game.grounded()
            && game.home() == 3
            && self.in_reach(game)
    }

    pub fn drawn(&self) -> bool {
        matches!(self.answer, Answer::Scout(_))
    }

    pub fn checked(&self) -> bool {
        self.answer == Answer::Sleeve
    }

    pub fn spilled(&self) -> bool {
        self.answer == Answer::Spilled
    }

    pub fn through(&self) -> bool {
        self.through
    }

    pub fn foot(&self) -> Vec3 {
        LOOM + vec3(self.side() * 1.93, -1.85, -2.14)
    }

    pub fn loose_post(&self) -> Vec3 {
        LOOM - Vec3::X * (self.side() * 3.16)
    }

    pub fn knot(&self) -> Vec3 {
        LOOM - Vec3::X * (self.side() * 0.46)
    }

    pub fn opening(&self) -> Vec3 {
        LOOM - Vec3::X * (self.side() * 1.56)
    }

    pub fn lift(&self) -> f32 {
        if self.spilled() {
            return 0.;
        }
        let t = self.time();
        ease((t - 0.95) * 8.) * ease((2.6 - t) * 9.)
    }

    pub(super) fn goal(&self) -> Goal {
        if self.spilled() || self.beat >= OPEN {
            (self.foot(), Objective::GatherOnWalk)
        } else if self.through {
            (self.knot(), Objective::CallThroughKnot)
        } else if self.checked() {
            (self.opening(), Objective::LaunchUnderHem)
        } else if self.drawn() {
            if self.exposed() {
                (self.opening(), Objective::TakeOpenSide)
            } else {
                (self.opening(), Objective::WaitForSnap)
            }
        } else if self.airborne && (1..TAP).contains(&self.beat) {
            (self.loose_post(), Objective::FeintToPost)
        } else if self.planted_at(self.beat + 1) && self.retry <= 1 {
            (self.foot() + Vec3::Y * 0.37, Objective::MeetFoot)
        } else {
            (self.foot() + Vec3::Y * 0.37, Objective::WatchWeaver)
        }
    }

    fn spill(&mut self, game: &mut Flight, tick: &mut Tick) {
        self.answer = Answer::Spilled;
        self.through = false;
        self.called = false;
        tick.spill(game);
        game.pose.velocity.z = -9.;
    }

    fn check(&mut self, game: &mut Flight, tick: &mut Tick) {
        if self.retry > 0 || !game.grounded() || game.home() != 3 {
            return;
        }
        self.retry = 36;
        let feet = game.pose.feet;
        if !self.planted() || !self.in_reach(game) {
            return;
        }
        // Use the very same carry as the Ox. The tangent points across the
        // knot on contact. A neutral launch keeps it and steering releases it.
        let aim = (self.opening() - feet).with_y(0.).normalize_or_zero();
        let pivot = feet + Vec3::Y.cross(aim) * self.side() * 8.;
        game.shoulder = Shoulder::around(pivot, self.side());
        game.pose.velocity = aim * 12.;
        self.answer = Answer::Sleeve;
        tick.hint(OutingCue::Thread);
    }

    pub(super) fn step(
        &mut self,
        game: &mut Flight,
        before: Pose,
        strike: bool,
        tick: &mut Tick,
    ) -> bool {
        let p = game.pose;
        let d = p.center() - LOOM;
        self.airborne = game.slipping();
        let near = d.x.abs() < 5.25 && d.z.abs() < 10.8 && p.center().y < 4.25;
        if self.beat >= RESET || !near && !self.called {
            *self = Self {
                left: self.left ^ (self.beat >= RESET),
                airborne: self.airborne,
                ..Self::default()
            };
        }
        if !near && !self.called {
            return false;
        }
        self.beat += 1;
        self.retry = self.retry.saturating_sub(1);
        if self.spilled() {
            return false;
        }
        if self.beat == 1 || self.beat == TAP {
            tick.hint(OutingCue::Fold);
        }
        if self.beat < TAP && !self.drawn() {
            self.listening |= tick.flight.feint;
            if self.listening
                && let Some(i) = game.feint_group()
            {
                let scout = p.flock[i];
                if scout.distance(self.loose_post()) < 1.85 && scout.distance(p.center()) > 2.6 {
                    self.left = !self.left;
                    self.answer = Answer::Scout(i);
                    tick.hint(OutingCue::Thread);
                }
            }
        }
        if strike {
            self.check(game, tick);
        }
        let below = d.x.abs() < 3.6 && d.y.abs() < 1.46;
        let in_fold = below && d.z.abs() < 1.56;
        let opening = in_fold && d.x * self.side() < -0.12;
        // A lifted hem admits the whole mask. Only an answered tap arms
        // the knot. The straight flight through, or an orbit above, cannot.
        if self.exposed()
            && (self.checked() || self.drawn())
            && opening
            && game.slipping()
            && p.horizontal_speed() > 2.3
        {
            self.through = true;
        }
        let hit = below
            && ((before.center().z - LOOM.z) * d.z <= 0. && before.center().z != p.center().z
                || self.beat == TAP && in_fold);
        if game.slipping() && hit && !(self.exposed() && opening) {
            self.spill(game, tick);
            return false;
        }
        if tick.flight.recall && (self.drawn() || self.checked() || below && d.z.abs() < 2.5) {
            if !self.exposed() || !self.through || tick.flight.short_slip {
                self.spill(game, tick);
                return false;
            }
            self.called = true;
        }
        if self.called {
            if self.exposed()
                && Journey::brushes(game, before, self.knot(), 1.26)
                    .any(|i| self.checked() || self.answer == Answer::Scout(i))
            {
                return true;
            }
            if !self.exposed() || game.home() == 3 || tick.flight.split {
                self.spill(game, tick);
            }
        }
        false
    }
}
