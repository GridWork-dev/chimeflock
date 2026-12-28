//! Second-outing studies. Even the approach before the first frame uses
//! ordinary controls. A replay never edits a pose, a cue or a running save.
mod reprise;
use super::walk;
use crate::flight::{
    Flight, HZ, Impulse, Input,
    ceremony::{Lesson, Phase, rehearsal::pilot},
    journey::{
        BOW_MARK, CarpCue, CarpReel, Chapter, Hall, Journey, Outing, Place, Progress, REPLAY,
        finale::{Act, DANCE_MARK, STAGE},
    },
};
use glam::{Vec2, Vec3, vec2, vec3};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutingReel {
    RiverBend,
    AwningWeaver,
    Opera,
    MoonRopes,
    RainGallery,
    SilkSpider,
    MovingSeam,
    Encore,
    Mend,
    LastDance,
}

impl OutingReel {
    pub fn ticks(self) -> u16 {
        match self {
            Self::RiverBend => 455,
            Self::AwningWeaver | Self::Opera => 355,
            Self::MoonRopes => 905,
            Self::RainGallery => 760,
            Self::SilkSpider => 695,
            Self::MovingSeam => 1500,
            Self::Encore => 1260,
            Self::Mend => 3250,
            Self::LastDance => 3600,
        }
    }

    pub fn start(self) -> (Journey, Flight) {
        let place = match self {
            Self::RiverBend | Self::AwningWeaver => Place::Canal,
            Self::Opera
            | Self::MoonRopes
            | Self::RainGallery
            | Self::SilkSpider
            | Self::MovingSeam
            | Self::Encore => Place::Opera,
            Self::Mend | Self::LastDance => Place::Square,
        };
        let chapter = if matches!(
            self,
            Self::RainGallery
                | Self::SilkSpider
                | Self::MovingSeam
                | Self::Encore
                | Self::LastDance
        ) {
            Chapter::Home
        } else if place == Place::Opera {
            Chapter::Landing
        } else {
            Chapter::Start
        };
        let (mut n, mut g) = Journey::resume(Progress {
            place,
            upstream: self == Self::AwningWeaver,
            fitted: true,
            through: true,
            lesson: Lesson::Final,
            wins: 1,
            trusted: true,
            finished: true,
            groups: if self == Self::MovingSeam {
                use crate::flight::Species::*;
                [Starling, Beetle, Spider]
            } else {
                Progress::default().groups
            },
            outing: Outing {
                chapter,
                silk: self == Self::MovingSeam,
                ..Outing::default()
            },
            ..Progress::default()
        });
        match self {
            Self::RiverBend => {
                let mut carp = CarpReel::default();
                for _ in 0..CarpReel::TICKS {
                    let input = carp.input(&n, &g);
                    if n.step(&mut g, input, false).carp == Some(CarpCue::Trust) {
                        break;
                    }
                }
            }
            Self::AwningWeaver => {
                let lead = n.waters.weaver.foot().with_z(-15.5);
                for _ in 0..250 {
                    let input = walk(g.pose.feet, lead, 1.);
                    n.step(&mut g, input, false);
                }
            }
            Self::Opera
            | Self::RainGallery
            | Self::SilkSpider
            | Self::MovingSeam
            | Self::Encore
            | Self::LastDance => {}
            Self::MoonRopes => {
                for tick in 0..Self::Opera.ticks() {
                    let (input, strike) = Self::Opera.input(tick, &n, &g);
                    n.step(&mut g, input, strike);
                }
            }
            Self::Mend => {
                for _ in 0..180 {
                    let input = walk(g.pose.feet, REPLAY, 1.);
                    n.step(&mut g, input, false);
                }
                n.step(&mut g, Input::default(), true);
            }
        }
        (n, g)
    }

    pub fn input(self, tick: u16, n: &Journey, g: &Flight) -> (Input, bool) {
        match self {
            Self::RiverBend => {
                let input = if tick < 165 {
                    walk(g.pose.feet, n.carp.gates()[1], 0.65)
                } else {
                    Input {
                        held: (195..290).contains(&tick),
                        launch: tick == 195,
                        hover: true,
                        movement: Vec2::X * 0.22 * f32::from((215..218).contains(&tick)),
                        feint: tick == 202,
                        feint_held: (202..236).contains(&tick),
                        ..Input::default()
                    }
                };
                (input, false)
            }
            Self::AwningWeaver => {
                let beat = (n.waters.weaver.time() * HZ).round() as u16;
                if beat < 119 {
                    (walk(g.pose.feet, n.waters.weaver.foot(), 1.), false)
                } else {
                    let launch = beat == 129;
                    (
                        Input {
                            launch,
                            impulse: if launch {
                                Impulse::Launch(0.)
                            } else {
                                Impulse::None
                            },
                            held: (129..149).contains(&beat),
                            ..Input::default()
                        },
                        beat == 123,
                    )
                }
            }
            Self::Opera => {
                let target = Hall::SISTERS + Vec3::Z * 1.55;
                let approach = if tick < 210 {
                    walk(g.pose.feet, target, 1.)
                } else {
                    Input::default()
                };
                (
                    Input {
                        launch: tick == 12,
                        held: (12..140).contains(&tick),
                        lift: 0.6 * f32::from((12..30).contains(&tick)),
                        ..approach
                    },
                    tick == 225,
                )
            }
            Self::MoonRopes => {
                let input = if tick < 345 {
                    pull(tick, g, Hall::EAST)
                } else {
                    pull(tick - 345, g, Hall::WEST)
                };
                (input, false)
            }
            Self::RainGallery => reprise::race(tick, n, g),
            Self::SilkSpider => (reprise::spider(tick, n, g), false),
            Self::MovingSeam => reprise::rematch(tick, n, g),
            Self::Encore => reprise::encore(tick, n, g),
            Self::Mend => rematch(n, g),
            Self::LastDance => last_dance(n, g),
        }
    }
}

/// Face the stage five metres short of the silk and send the third group
/// through it. Only its return from the far side can move the rope.
pub fn pull(tick: u16, game: &Flight, at: Vec3) -> Input {
    if tick >= 248 {
        return Input::default();
    }
    let delta = at + Vec3::Z * 5. - game.pose.center();
    Input {
        movement: vec2(delta.x, -delta.z) * 0.45,
        lift: 0.68 * delta.y,
        launch: tick == 0,
        held: true,
        hover: true,
        feint: tick == 174,
        ..Input::default()
    }
}

/// Walk in under the lanterns, join in the ring and take the dance at an
/// easy pace. Each round leaves on the other shoulder and flies one wide
/// ring above the paving before the call. The rules time every act.
fn last_dance(n: &Journey, g: &Flight) -> (Input, bool) {
    let still = Input::default();
    let Some(f) = n.finale else {
        return (still, false);
    };
    let p = g.pose.feet;
    let ring = DANCE_MARK.with_y(0.);
    let side = if f.round == 0 { -1. } else { 1. };
    let input = match f.act {
        Act::Waiting => {
            let there = p.distance(ring) < 0.3 && g.pose.horizontal_speed() < 0.35;
            return (walk(p, ring, 0.62), there && f.age > 4.7);
        }
        // A breath, then one step out and one step back.
        Act::Steps if f.age > 0.7 => {
            let lead = if f.steps == 0 { side } else { -side };
            Input {
                movement: vec2(0.36 * lead, 0.1),
                ..still
            }
        }
        Act::Leap => Input {
            launch: f.age > 0.8,
            held: f.age > 0.8,
            ..still
        },
        Act::Air => {
            let turn = 2.25 * f.age;
            Input {
                movement: vec2(side * turn.cos(), -turn.sin()),
                lift: f32::from(f.age < 0.45),
                held: f.age < 2.4,
                ..still
            }
        }
        // The card leaves the controls alone. Walk up to the Ox and stop
        // where every ceremony ends, a bow's length from its forehooves.
        Act::Close if f.age > 3.4 => walk(p, STAGE + BOW_MARK, 0.3),
        _ => still,
    };
    (input, false)
}

fn rematch(n: &Journey, g: &Flight) -> (Input, bool) {
    let Some(ox) = &n.ox else {
        return (Input::default(), false);
    };
    // Stay in the opening lane to chip the mask. Try the next charge
    // cleanly, then meet a later sweep on foot to show the spent mend.
    let toward = match (ox.lesson, ox.phase, ox.misses) {
        (Lesson::Charge, Phase::Tell | Phase::Charge, 0) => vec3(0., 0., -5.6),
        (Lesson::Sweep, Phase::Pivot | Phase::Sweep, 1) => ox.sweep_point(0.5),
        _ => return pilot(ox, g),
    };
    (walk(g.pose.feet, toward, 1.), false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::journey::OutingCue::{
        self, Audience, Curve, East, Fold, Moon, Thread, Weaver,
    };

    #[test]
    fn the_visible_part_of_every_study_earns_its_answer() {
        use OutingReel::*;
        for (reel, expected) in [
            (RiverBend, &[Curve][..]),
            (AwningWeaver, &[Fold, Fold, Thread, Weaver]),
            (Opera, &[Audience]),
            (MoonRopes, &[East, Moon]),
        ] {
            let (mut n, mut g) = reel.start();
            let start = n.progress;
            let mut cues = Vec::new();
            assert!(start.valid());
            for t in 0..reel.ticks() {
                let arrived = g.feint_arrived() && n.carp.teaching();
                let (input, strike) = reel.input(t, &n, &g);
                let tick = n.step(&mut g, input, strike);
                if let Some(cue) = tick.outing {
                    match cue {
                        Curve => assert!(arrived && tick.flight.recall),
                        East | Moon => assert!(g.homing(2)),
                        Weaver => assert!(n.waters.weaver.through() && n.waters.weaver.checked()),
                        Audience => assert!(strike),
                        _ => {}
                    }
                    cues.push(cue);
                }
            }
            assert_eq!(cues, expected, "{reel:?}");
            assert_ne!(start, n.progress);
            assert!(n.progress.valid() && g.grounded() && g.home() == 3);
        }
    }

    #[test]
    fn one_mend_cannot_revive_a_broken_mask_or_skip_the_first_night() {
        let reel = OutingReel::Mend;
        for (finished, initial) in [(true, 1), (false, 3)] {
            let (mut n, mut g) = reel.start();
            n.progress.finished = finished;
            n.mask = initial;
            assert!(n.progress.valid());
            let mut opportunities = 0;
            for t in 0..reel.ticks() {
                let (input, strike) = reel.input(t, &n, &g);
                let tick = n.step(&mut g, input, strike);
                opportunities += u8::from(tick.bell.interrupt);
                assert_ne!(tick.outing, Some(OutingCue::Mend));
                assert!(!n.mended());
            }
            assert_eq!(n.broken(), initial == 1);
            assert_eq!(opportunities, if finished { 0 } else { 2 });
        }
    }

    #[test]
    fn a_clean_return_at_full_health_leaves_the_mend_for_the_later_exchange() {
        let reel = OutingReel::Mend;
        let (mut n, mut g) = reel.start();
        let mut answered = Vec::new();
        for t in 0..reel.ticks() {
            // Preserve the miss that opens the second lane while removing
            // its damage. The player's route and the Ox stay identical.
            if answered.is_empty() {
                n.mask = 3;
            }
            let (input, strike) = reel.input(t, &n, &g);
            let tick = n.step(&mut g, input, strike);
            if tick.bell.interrupt {
                answered.push((n.mask, n.mended(), tick.outing));
            }
        }
        assert_eq!(
            answered,
            [(3, false, None), (3, true, Some(OutingCue::Mend))]
        );
    }

    #[test]
    fn two_airborne_interrupts_in_one_dance_mend_just_the_first_chip() {
        let reel = OutingReel::Mend;
        let (mut n, mut g) = reel.start();
        assert!(n.ox.as_ref().is_some_and(|o| o.rematch()));
        assert_eq!((n.mask, n.mended()), (3, false));
        let mut answers = Vec::new();
        for t in 0..reel.ticks() {
            let (input, strike) = reel.input(t, &n, &g);
            let tick = n.step(&mut g, input, strike);
            if tick.outing == Some(OutingCue::Mend) {
                assert_eq!(n.repair(), Some((2, 0.)));
                assert_eq!(n.hurt, 0.);
            }
            if tick.bell.hit || tick.bell.interrupt {
                answers.push((tick.bell.interrupt, tick.outing, n.mask));
            }
        }
        assert_eq!(
            answers,
            [
                (false, None, 2),
                (true, Some(OutingCue::Mend), 3),
                (false, None, 2),
                (true, None, 2),
            ]
        );
        assert!(n.mended() && n.progress.valid());
        assert_eq!(n.repair(), None);
        assert!(n.ox.as_ref().is_some_and(|o| o.phase == Phase::Bow));
    }

    #[test]
    fn the_last_dance_takes_two_easy_rounds_and_leaves_the_player_free() {
        use crate::flight::journey::DanceCue::{self, *};
        let reel = OutingReel::LastDance;
        let (mut n, mut g) = reel.start();
        assert!(n.progress.valid() && n.finale.is_some() && !n.progress.outing.danced);
        let mut heard: Vec<(u16, DanceCue)> = Vec::new();
        let mut presses = 0;
        let mut walked = 0.;
        for t in 0..reel.ticks() {
            let (input, strike) = reel.input(t, &n, &g);
            presses += u8::from(strike);
            let before = g.pose.feet;
            let tick = n.step(&mut g, input, strike);
            assert!(tick.flight.wall.is_none(), "{t}: {:?}", g.pose.feet);
            if n.finale.is_some_and(|f| f.act == Act::Close) && g.grounded() {
                walked += g.pose.feet.distance(before);
            }
            heard.extend(tick.dance.map(|cue| (t, cue)));
        }
        let cues: Vec<_> = heard.iter().map(|&(_, cue)| cue).collect();
        assert_eq!(
            cues,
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
        // One press joins. Nobody presses anything within half a second
        // of the cue before it, and the bow leaves room to walk about.
        assert_eq!(presses, 1);
        for pair in heard.windows(2) {
            if let [(from, _), (at, Join | Step(1) | Leap(_))] = pair {
                assert!(f32::from(at - from) > HZ * 0.5, "{pair:?}");
            }
        }
        assert!(walked > 1.5, "only {walked} m under the card");
        // The take runs on for a breath after the Ox turns away.
        let end = heard.last().map_or(0, |&(t, _)| t);
        assert!((1.5..4.).contains(&(f32::from(reel.ticks() - end) / HZ)));
        assert!(n.progress.valid() && n.progress.outing.danced && n.finale.is_none());
        assert!(g.grounded() && g.home() == 3 && n.mask == 3);
    }
}
