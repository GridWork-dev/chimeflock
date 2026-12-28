//! Match the wind carp's turn, then bring the whole flock home.
use super::{
    CarpPhase, Flight, Input, Journey, Objective, OutingCue, Place, Pose, Tick, carp::TRIAL_RADIUS,
};
#[cfg(test)]
use crate::flight::Species;
use glam::Vec3;

/// The final pair of lanterns faces the reed in either direction.
pub fn reed(n: &Journey) -> Vec3 {
    n.carp.reed()
}

fn reaches_reed(n: &Journey, game: &Flight, pose: Pose) -> bool {
    game.recalled_bend(pose).is_some_and(|(from, scout)| {
        scout.distance(reed(n)) <= 5.65
            && (scout - from)
                .normalize_or_zero()
                .dot((reed(n) - from).normalize_or_zero())
                > 0.7
    })
}

/// The caller sees the same scout as the next recall tick. A completed
/// arc on the wrong bearing still needs another attempt.
pub fn ready(n: &Journey, game: &Flight) -> bool {
    n.carp.phase() == CarpPhase::Trusted
        && !n.progress.outing.curve
        && game.feint_group().is_some()
        && reaches_reed(n, game, game.pose)
}

pub fn goal(n: &Journey) -> (Vec3, Objective) {
    let target = n.carp.target();
    match n.carp.phase() {
        CarpPhase::Circle => (target, Objective::WatchCarp),
        CarpPhase::Dive => (target, Objective::TurnCarp),
        CarpPhase::Follow => (target, Objective::LeadCarp),
        CarpPhase::Trusted if n.carp.needs_recall => {
            (n.carp.gates()[1], Objective::RecallFirstScout)
        }
        CarpPhase::Trusted if !n.carp.teaching && !n.progress.outing.curve => {
            (n.carp.gates()[1], Objective::ReturnToLamps)
        }
        CarpPhase::Trusted => (reed(n), Objective::BendFromLamps),
    }
}

pub(super) fn prepare(n: &Journey, game: &mut Flight, input: &mut Input) {
    let p = n.progress;
    let open = !n.in_passage()
        && matches!(
            p.place,
            Place::Aviary | Place::Square | Place::Canal | Place::Opera
        );
    input.feint &= open;
    let trial = p.place == Place::Canal
        && n.carp.phase() == CarpPhase::Trusted
        && game.pose.center().distance(n.carp.gates()[1]) <= TRIAL_RADIUS;
    game.allow_bend(
        open && p.opened() && (p.outing.curve || trial),
        p.outing.tight,
    );
}

pub(super) fn learn(n: &mut Journey, game: &Flight, before: Pose, tick: &mut Tick) {
    if n.progress.outing.curve || n.carp.phase() != CarpPhase::Trusted {
        return;
    }
    // Leaving the lamps ends the invitation, but a scout that already
    // reached the reed still earns the lesson on the next recall.
    n.carp.teaching =
        game.pose.center().distance(n.carp.gates()[1]) <= TRIAL_RADIUS || ready(n, game);
    // The demonstration belongs to the outward wing. A recall while
    // choosing a side, in mid-turn, or facing away is just a normal call.
    if tick.flight.recall && reaches_reed(n, game, before) {
        n.progress.outing.curve = true;
        n.carp.teaching = false;
        tick.outing = Some(OutingCue::Curve);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::journey::{CarpCue, CarpReel, Progress};
    use glam::Vec2;
    use std::f32::consts::PI;

    fn crossing(upstream: bool) -> (Journey, Flight) {
        let progress = Progress {
            upstream,
            finished: upstream,
            groups: [
                Species::Starling,
                Species::Starling,
                Species::original(upstream),
            ],
            ..CarpReel::start().0.progress
        };
        assert!(progress.valid());
        let (mut n, mut g) = Journey::resume(progress);
        let mut reel = CarpReel::default();
        let mut shown = false;
        let mut trust = 0;
        for _ in 0..CarpReel::TICKS {
            let input = reel.input(&n, &g);
            let tick = n.step(&mut g, input, false);
            trust += usize::from(tick.carp == Some(CarpCue::Trust));
            shown |= n.carp.position().distance(reed(&n)) < 2.45;
            assert_eq!(n.progress, progress);
        }
        assert_eq!(n.carp.phase(), CarpPhase::Trusted);
        assert!(shown && trust == 1);
        assert_eq!(goal(&n).0, reed(&n));
        (n, g)
    }

    fn send(t: u16, yaw: f32, release: u16, recall: u16) -> Input {
        Input {
            yaw,
            held: t < recall,
            launch: t == 0,
            hover: true,
            movement: Vec2::X * 0.22 * f32::from(t == 10),
            feint: t == 0,
            feint_held: t < release,
            ..Input::default()
        }
    }

    #[test]
    fn either_crossing_teaches_the_real_gesture_once_before_or_after_homecoming() {
        for upstream in [false, true] {
            let (mut n, mut g) = crossing(upstream);
            let yaw = if upstream { PI } else { 0. };
            let mut awards = 0;
            for _ in 0..2 {
                let mut arrivals = 0;
                for t in 0..225 {
                    let tick = n.step(&mut g, send(t, yaw, 26, 82), false);
                    if tick.outing == Some(OutingCue::Curve) {
                        assert!(tick.flight.recall);
                        awards += 1;
                    }
                    if t == 70 {
                        assert!(g.feint_bent());
                    }
                    arrivals += tick.flight.wings;
                }
                assert_eq!((awards, arrivals, g.home()), (1, 3, 3));
                assert!(n.progress.outing.curve && n.progress.valid());
                assert!(!n.progress.outing.tight);
            }
            let (resumed, _) = Journey::resume(n.progress);
            assert_eq!(resumed.carp.phase(), CarpPhase::Circle);
            assert!(resumed.progress.outing.curve);
        }
    }

    #[test]
    fn a_miss_a_tap_and_an_early_recall_leave_the_lesson_available() {
        let (mut n, mut g) = crossing(false);
        for (yaw, release, call) in [(PI, 24, 80), (0., 0, 80), (0., 24, 34)] {
            for t in 0..220 {
                let tick = n.step(&mut g, send(t, yaw, release, call), false);
                assert_ne!(tick.outing, Some(OutingCue::Curve));
            }
            assert!(!n.progress.outing.curve && g.home() == 3);
        }
        for t in 0..160 {
            n.step(&mut g, send(t, 0., 24, 80), false);
        }
        assert!(n.progress.outing.curve);
    }

    #[test]
    fn the_home_post_respects_learning_and_variation_removal() {
        let mut p = Progress {
            place: Place::Aviary,
            ..CarpReel::start().0.progress
        };
        for (curve, tight, reach) in [
            (false, false, 10.),
            (true, false, 8.),
            (true, true, 6.6),
            (true, false, 8.),
        ] {
            p.outing.curve = curve;
            p.outing.tight = tight;
            assert!(p.valid());
            let (mut n, mut g) = Journey::resume(p);
            // Run from the ordinary spawn to a point just outside the post.
            for _ in 0..280 {
                let d = g.pose.feet;
                n.step(
                    &mut g,
                    Input {
                        movement: Vec2::new(-3.25 - d.x, d.z - 8.4).clamp_length_max(1.),
                        ..Input::default()
                    },
                    false,
                );
            }
            let start = g.pose.feet;
            for t in 0..225 {
                let tick = n.step(&mut g, send(t, 0., 65, 110), false);
                assert_ne!(tick.outing, Some(OutingCue::Curve));
                if t == 105 {
                    assert_eq!(g.feint_bent(), curve);
                    assert!((g.pose.flock[2].z - (start.z - reach)).abs() < 0.01);
                }
            }
            assert_eq!(g.home(), 3);
            assert_eq!(n.progress, p);
        }
    }
}
