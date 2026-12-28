//! The last dance. Once the sisters are home, everyone the Saint helped
//! waits in Festival Square. Take two steps and the square repeats them.
//! Launch, call the flock home and it answers again. Nothing here can hurt
//! the Saint, run out of time or close an arch.
use super::{DT, Flight, Journey, Lesson, Place, Pose, Progress, Tick, outing::Chapter};
use glam::{Vec3, vec3};

/// The Ox waits before the north arch, facing the ring.
pub const STAGE: Vec3 = vec3(0., 0., -7.6);
/// The lit ring where the Saint joins in, clear of both Ox invitations.
pub const DANCE_MARK: Vec3 = vec3(0., 1.1, 2.8);
const JOIN_REACH: f32 = 3.;
/// A won rematch ends here, south of the ring and facing the Ox.
pub(super) const RETURN: Vec3 = vec3(0., 0., 9.4);
/// Steps the children taught in Lantern Street.
pub const STEPS: u8 = 2;
/// First the Ox and the children answer, then the whole square.
pub const ROUNDS: u8 = 2;
/// Four beats of the festival score at 112 BPM.
pub const ECHO: f32 = 4. * 60. / 112.;
/// The shared bow and the closing card. Control stays with the player.
pub const CLOSE: f32 = 9.;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Act {
    /// The square is gathered. Strike in the ring to join.
    #[default]
    Waiting,
    /// Take two steps on foot, at any pace.
    Steps,
    /// The square repeats them.
    Echo,
    /// Everyone looks up. Launch when ready.
    Leap,
    /// The flock is out. Bring all three groups home.
    Air,
    /// The square bows together under the closing card.
    Close,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DanceCue {
    Join,
    /// One or two, on the sole that lands.
    Step(u8),
    /// The square starts its answer to round zero or one.
    Echo(u8),
    Leap(u8),
    /// All three groups are home in round zero or one.
    Home(u8),
    Close,
    /// The Ox turns back to the procession.
    End,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Finale {
    pub act: Act,
    /// Seconds in this act.
    pub age: f32,
    /// Seconds since the square gathered, for idle motion.
    pub clock: f32,
    pub round: u8,
    pub steps: u8,
    /// How long the last two steps took. Someone who lands running takes
    /// both before the guests have settled from the round before.
    pub walked: f32,
}

impl Finale {
    pub(super) fn gather(p: Progress) -> Option<Self> {
        (p.place == Place::Square
            && p.opened()
            && p.outing.chapter == Chapter::Home
            && !p.outing.danced)
            .then(Self::default)
    }
    fn turn(&mut self, act: Act) {
        self.act = act;
        self.age = 0.;
    }
    /// Join is accepted. The Ox invitations rest until the dance is over.
    pub fn dancing(&self) -> bool {
        self.act != Act::Waiting
    }
    /// How much of the square has joined, from nobody to everybody.
    pub fn joined(&self) -> f32 {
        let answered = match self.act {
            Act::Waiting | Act::Steps => 0.,
            Act::Echo => (self.age / ECHO).min(1.),
            _ => 1.,
        };
        ((f32::from(self.round) + answered) / f32::from(ROUNDS)).min(1.)
    }
}

impl Journey {
    pub fn dancing(&self) -> bool {
        self.finale.is_some_and(|f| f.dancing())
    }
    /// A strike here joins the waiting square.
    pub fn dance_invitation(&self, game: &Flight, p: Pose) -> bool {
        self.finale.is_some_and(|f| !f.dancing())
            && !self.in_passage()
            && game.home() == 3
            && !game.slipping()
            && p.center().distance(DANCE_MARK) < JOIN_REACH
    }

    pub(super) fn dance(&mut self, game: &Flight, strike: bool, tick: &mut Tick) {
        let invited = self.dance_invitation(game, game.pose);
        let Some(f) = &mut self.finale else { return };
        f.age += DT;
        f.clock += DT;
        let flight = tick.flight;
        tick.dance = match f.act {
            Act::Waiting if strike && invited => {
                f.turn(Act::Steps);
                Some(DanceCue::Join)
            }
            Act::Steps if flight.step && game.grounded() && !game.slipping() => {
                f.steps += 1;
                let step = f.steps;
                if step == STEPS {
                    f.walked = f.age;
                    f.turn(Act::Echo);
                }
                Some(DanceCue::Step(step))
            }
            Act::Echo if f.age <= DT => Some(DanceCue::Echo(f.round)),
            // An early launch still counts once the square has answered.
            Act::Echo if f.age >= ECHO => {
                f.turn(Act::Leap);
                None
            }
            Act::Leap if flight.split || game.slipping() => {
                f.turn(Act::Air);
                Some(DanceCue::Leap(f.round))
            }
            Act::Air if game.home() == 3 && !game.slipping() => {
                let round = f.round;
                f.round += 1;
                f.steps = 0;
                if f.round < ROUNDS {
                    f.turn(Act::Steps);
                } else {
                    // The dance is done. Leaving under the card keeps it.
                    f.turn(Act::Close);
                    self.progress.outing.danced = true;
                }
                Some(DanceCue::Home(round))
            }
            Act::Close if f.age <= DT => Some(DanceCue::Close),
            Act::Close if f.age >= CLOSE => {
                self.finale = None;
                self.progress.lesson = Lesson::Final;
                // The Ox walks from the stage back into the procession. The
                // lantern cart and the crowd at the arch never stopped.
                self.from_stage = Some(self.opened_for);
                Some(DanceCue::End)
            }
            _ => None,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::{Input, journey::Outing};
    use glam::Vec2;

    fn progress(chapter: Chapter) -> Progress {
        Progress {
            place: Place::Square,
            fitted: true,
            through: true,
            wins: 2,
            lesson: Lesson::Final,
            trusted: true,
            finished: true,
            outing: Outing {
                chapter,
                ..Outing::default()
            },
            ..Progress::default()
        }
    }

    fn act(n: &Journey) -> Option<Act> {
        n.finale.map(|f| f.act)
    }

    /// Walk, launch and call from ordinary input. Returns every cue in order.
    fn perform(n: &mut Journey, g: &mut Flight, ticks: usize) -> Vec<DanceCue> {
        let mut heard = Vec::new();
        for _ in 0..ticks {
            let mut input = Input::default();
            let mut strike = false;
            match act(n) {
                Some(Act::Waiting) => strike = n.dance_invitation(g, g.pose),
                // Pace gently back and forth beneath the lanterns.
                Some(Act::Steps) => {
                    let north = g.pose.feet.z > 4.;
                    input.movement = Vec2::Y * if north { 0.4 } else { -0.4 };
                }
                Some(Act::Leap) => {
                    input.launch = g.grounded();
                    input.held = true;
                }
                // Letting go of the grip calls the flock home.
                Some(Act::Air) => input.held = n.finale.is_some_and(|f| f.age < 0.35),
                _ => {}
            }
            if let Some(cue) = n.step(g, input, strike).dance {
                heard.push(cue);
            }
        }
        heard
    }

    fn ready() -> (Journey, Flight) {
        let (n, mut g) = Journey::resume(progress(Chapter::Home));
        g.pose.feet = DANCE_MARK.with_y(0.);
        g.previous = g.pose;
        (n, g)
    }

    #[test]
    fn the_square_answers_two_steps_and_a_return_twice_and_then_closes() {
        use DanceCue::*;
        let (mut n, mut g) = ready();
        let heard = perform(&mut n, &mut g, 5000);
        assert_eq!(
            heard,
            [
                Join,
                Step(1),
                Step(2),
                Echo(0),
                Leap(0),
                Home(0),
                Step(1),
                Step(2),
                Echo(1),
                Leap(1),
                Home(1),
                Close,
                End
            ]
        );
        assert!(n.progress.outing.danced && n.progress.valid());
        assert!(n.finale.is_none() && n.mask == 3 && n.ox.is_none());
    }

    #[test]
    fn the_gathering_waits_for_the_sisters_and_happens_once() {
        for chapter in Chapter::ALL {
            let (n, _) = Journey::resume(progress(chapter));
            assert_eq!(n.finale.is_some(), chapter == Chapter::Home);
        }
        let mut done = progress(Chapter::Home);
        done.outing.danced = true;
        assert!(done.valid() && Journey::resume(done).0.finale.is_none());
        let mut early = progress(Chapter::Moon);
        early.outing.danced = true;
        assert!(!early.valid());
        for place in [Place::Aviary, Place::Canal, Place::Garden] {
            let p = Progress {
                place,
                ..progress(Chapter::Home)
            };
            assert!(Journey::resume(p).0.finale.is_none());
        }
    }

    #[test]
    fn standing_still_never_advances_or_fails_the_dance() {
        let (mut n, mut g) = ready();
        n.step(&mut g, Input::default(), true);
        for _ in 0..7200 {
            assert!(n.step(&mut g, Input::default(), false).dance.is_none());
        }
        assert_eq!(act(&n), Some(Act::Steps));
        assert_eq!(n.mask, 3);
    }

    #[test]
    fn only_a_player_who_tracks_the_ox_can_start_a_rematch_before_the_dance() {
        // The gold circle lies on the way to the ring. A strike there must
        // not turn the walk to the dance into a fight.
        let (mut n, mut g) = Journey::resume(progress(Chapter::Home));
        g.pose.feet = super::super::REPLAY.with_y(0.);
        assert!(!n.invitation(g.pose));
        n.step(&mut g, Input::default(), true);
        assert!(n.ox.is_none() && act(&n) == Some(Act::Waiting));

        let mut tracked = progress(Chapter::Home);
        tracked.wins = 1;
        tracked.outing.pin = super::super::Lead::Ox;
        assert!(tracked.valid());
        let (mut n, mut g) = Journey::resume(tracked);
        g.pose.feet = super::super::REPLAY.with_y(0.);
        assert!(n.invitation(g.pose));
        n.step(&mut g, Input::default(), true);
        assert!(n.ox.is_some() && n.finale.is_none());

        // After the dance both circles come back for everyone.
        let mut done = progress(Chapter::Home);
        done.outing.danced = true;
        let (n, mut g) = Journey::resume(done);
        g.pose.feet = super::super::REPLAY.with_y(0.);
        assert!(n.invitation(g.pose));
    }

    #[test]
    fn a_won_rematch_leaves_the_player_facing_the_waiting_ring() {
        let mut tracked = progress(Chapter::Home);
        tracked.wins = 1;
        tracked.outing.pin = super::super::Lead::Ox;
        let (mut n, mut g) = Journey::resume(tracked);
        g.pose.feet = super::super::REPLAY.with_y(0.);
        n.step(&mut g, Input::default(), true);
        assert!(n.ox.is_some());
        let mut tour = super::super::rehearsal::Tour::default();
        for _ in 0..6000 {
            let (input, strike) = tour.input(&n, &g);
            if n.step(&mut g, input, strike).moment == Some(super::super::Moment::JoinParade) {
                break;
            }
        }
        assert!(n.progress.wins == 2 && act(&n) == Some(Act::Waiting));
        // The Ox already holds the stage. Nobody starts inside it.
        let start = g.pose.feet;
        let ring = DANCE_MARK.with_y(0.) - start;
        assert!(g.pose.forward().dot(ring.normalize()) > 0.99, "{start}");
        assert!(!n.dance_invitation(&g, g.pose) && ring.length() < 8.);
        for _ in 0..240 {
            n.step(&mut g, Input::default(), false);
        }
        assert!(
            g.pose.feet.distance(start) < 0.01,
            "{start} {}",
            g.pose.feet
        );
    }

    #[test]
    fn the_player_can_leave_a_dance_and_the_square_gathers_again() {
        let (mut n, mut g) = ready();
        n.step(&mut g, Input::default(), true);
        g.pose.feet = super::super::REPLAY.with_y(0.);
        assert!(!n.invitation(g.pose) && !n.double_invitation(g.pose));
        n.step(&mut g, Input::default(), true);
        assert!(n.ox.is_none() && n.dancing());
        // Leaving is always possible, and the square gathers again.
        g.pose.feet = super::super::GATE.with_y(0.);
        for _ in 0..60 {
            n.step(&mut g, Input::default(), false);
        }
        assert_eq!(n.progress.place, Place::Garden);
        assert!(!n.progress.outing.danced);
    }

    #[test]
    fn leaving_under_the_closing_card_keeps_the_finished_dance() {
        let (mut n, mut g) = ready();
        while act(&n) != Some(Act::Close) {
            assert!(!n.progress.outing.danced);
            perform(&mut n, &mut g, 1);
        }
        assert!(n.progress.outing.danced && n.progress.valid());
        // Every arch stays open under the card. A retry starts here too.
        assert!(Journey::resume(n.progress).0.finale.is_none());
        g.pose.feet = super::super::GATE.with_y(0.);
        for _ in 0..60 {
            n.step(&mut g, Input::default(), false);
        }
        assert_eq!(n.progress.place, Place::Garden);
        assert!(n.progress.outing.danced);
    }

    #[test]
    fn the_ox_holds_the_stage_and_walks_off_without_a_jump() {
        let (mut n, mut g) = ready();
        let mut last = n.parade();
        let mut roof = g.float_center();
        assert_eq!(last, STAGE);
        let mut left = 0.;
        for tick in 0..6200 {
            let cue = {
                let done = n.finale.is_none();
                if done {
                    n.step(&mut g, Input::default(), false).dance
                } else {
                    perform(&mut n, &mut g, 1).pop()
                }
            };
            let now = n.parade();
            assert!(now.distance(last) < 0.08, "jumped at {tick}: {last} {now}");
            // The lantern cart keeps rolling. Someone may be on its roof.
            let cart = g.float_center();
            let rolled = roof.zip(cart).map(|(a, b)| a.distance(b));
            assert!(rolled.is_some_and(|d| d < 0.02), "{tick}: {rolled:?}");
            assert_eq!(cart, Some(n.sampled_parade(1.).cart));
            roof = cart;
            if n.finale.is_some() {
                assert_eq!(now, STAGE);
            } else {
                left += now.distance(last);
            }
            assert!(cue != Some(DanceCue::Join) || tick == 0);
            last = now;
        }
        assert!(left > 12., "the Ox never rejoined the procession");
    }

    #[test]
    fn more_of_the_square_joins_as_the_dance_goes_on() {
        let (mut n, mut g) = ready();
        let mut last = 0.;
        while let Some(f) = n.finale {
            assert!(f.joined() >= last - 1e-4 && f.joined() <= 1.);
            last = f.joined();
            perform(&mut n, &mut g, 1);
        }
        assert_eq!(last, 1.);
    }
}
