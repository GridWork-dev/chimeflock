use super::*;
use crate::flight::Species;

#[test]
fn either_crossing_can_earn_trust_from_inputs_alone() {
    for (upstream, trusted) in [(false, true), (true, true), (false, false)] {
        let (n, _) = CarpReel::start();
        let start = Progress {
            upstream,
            trusted,
            groups: [
                Species::Starling,
                Species::Starling,
                Species::original(trusted),
            ],
            ..n.progress
        };
        assert!(start.valid());
        let (mut n, mut g) = Journey::resume(start);
        let mut reel = CarpReel::default();
        let mut cues = Vec::new();
        let mut last = 0;
        for t in 0..CarpReel::TICKS {
            let input = reel.input(&n, &g);
            let prev = n.carp.position();
            let tick = n.step(&mut g, input, false);
            let (at, direction, bank) = n.carp.sample(0.5);
            assert!(n.carp.sample(0.).0.abs_diff_eq(prev, 0.0001));
            assert!(n.carp.sample(1.).0.abs_diff_eq(n.carp.position(), 0.0001));
            assert!(at.is_finite() && direction.is_normalized() && bank.is_finite());
            assert!(prev.distance(n.carp.position()) < 0.24);
            if at.z.abs() < 3.5 {
                assert!(at.x.abs() < 2.61 && at.y <= 2.05);
            }
            if let Some(cue) = tick.carp {
                cues.push(cue);
                last = t;
                match cue {
                    CarpCue::Dive => assert!(n.carp.inviting()),
                    CarpCue::Turn => assert!(g.feint_group().is_some()),
                    CarpCue::Lantern | CarpCue::Trust => {
                        let gate = n.carp.gates()[n.carp.passed() - 1];
                        assert!(n.carp.position().distance(gate) < 1.5);
                        assert!(g.pose.center().distance(gate) < 2.);
                    }
                    CarpCue::Lost => {}
                }
            }
        }
        assert_eq!(
            cues,
            [
                CarpCue::Dive,
                CarpCue::Turn,
                CarpCue::Lantern,
                CarpCue::Trust
            ]
        );
        assert!(last + 120 < CarpReel::TICKS);
        assert_eq!(n.carp.phase(), CarpPhase::Trusted);
        assert_eq!(n.carp.passed(), 2);
        assert_eq!(n.progress, start);
        assert_eq!(
            Journey::resume(n.progress).0.carp.phase(),
            CarpPhase::Circle
        );
    }
}

#[test]
fn an_early_parked_scout_a_miss_and_an_immediate_recall_cannot_turn_it() {
    for (sent, yaw, return_at) in [(1, 0., 850), (118, 1.4, 850), (118, 0., 134)] {
        let (mut n, mut g) = CarpReel::start();
        let mut calls = 0;
        let mut dives = 0;
        for t in 0..850 {
            let input = Input {
                yaw,
                launch: t == sent,
                held: (sent..return_at).contains(&t),
                feint: t == sent,
                hover: true,
                ..Input::default()
            };
            let tick = n.step(&mut g, input, false);
            calls += usize::from(tick.flight.feint);
            dives += usize::from(tick.carp == Some(CarpCue::Dive));
            assert_ne!(tick.carp, Some(CarpCue::Turn));
        }
        assert_eq!((calls, dives), (1, 2));
        assert_eq!(n.carp.passed(), 0);
    }
}

#[test]
fn going_straight_misses_the_far_lantern_but_repeating_the_crossing_works() {
    let (mut n, mut g) = CarpReel::start();
    let mut reel = CarpReel::default();
    for _ in 0..355 {
        let input = reel.input(&n, &g);
        n.step(&mut g, input, false);
    }
    assert_eq!(n.carp.passed(), 1);
    // Cross its plane on the wrong side of the lamps, come back through
    // the opening backwards, then lead the fish through the right way.
    for (target, count) in [
        (vec2(0., -14.), 1),
        (vec2(-3.6, -14.), 1),
        (vec2(-3.6, -9.), 1),
        (vec2(-3.6, -14.), 2),
    ] {
        for _ in 0..235 {
            let p = g.pose.feet;
            let input = Input {
                movement: (vec2(target.x - p.x, p.z - target.y) * 0.57).clamp_length_max(1.),
                ..Input::default()
            };
            n.step(&mut g, input, false);
        }
        assert_eq!(n.carp.passed(), count, "{target:?} {:?}", g.pose.feet);
    }
    assert_eq!(n.carp.phase(), CarpPhase::Trusted);
}

#[test]
fn a_stalled_escort_returns_to_the_shoal_and_accepts_a_new_call() {
    let (mut n, mut g) = CarpReel::start();
    let mut reel = CarpReel::default();
    for _ in 0..166 {
        let input = reel.input(&n, &g);
        n.step(&mut g, input, false);
    }
    assert_eq!(n.carp.phase(), CarpPhase::Follow);
    let mut lost = 0;
    for _ in 0..PATIENCE + 80 {
        let p = g.pose.feet;
        let i = Input {
            movement: vec2(-p.x, p.z - 22.).clamp_length_max(1.),
            ..Input::default()
        };
        lost += usize::from(n.step(&mut g, i, false).carp == Some(CarpCue::Lost));
    }
    assert_eq!(lost, 1);
    assert_eq!(n.carp.phase(), CarpPhase::Circle);
    assert_eq!(n.carp.passed(), 0);
    for _ in 0..CIRCUIT {
        if n.step(&mut g, Input::default(), false).carp == Some(CarpCue::Dive) {
            break;
        }
    }
    assert_eq!(n.carp.phase(), CarpPhase::Dive);
    let mut replay = CarpReel { tick: 88 };
    for _ in replay.tick..CarpReel::TICKS {
        let input = replay.input(&n, &g);
        n.step(&mut g, input, false);
    }
    assert_eq!(n.carp.phase(), CarpPhase::Trusted);
}

#[test]
fn the_normal_route_stays_open_in_both_directions() {
    for upstream in [false, true] {
        let (n, _) = CarpReel::start();
        let (mut n, mut g) = Journey::resume(Progress {
            upstream,
            ..n.progress
        });
        let i = Input {
            movement: vec2(0., 1.),
            yaw: if upstream { PI } else { 0. },
            ..Input::default()
        };
        for _ in 0..1050 {
            let tick = n.step(&mut g, i, false);
            assert!(matches!(tick.carp, None | Some(CarpCue::Dive)));
            if tick.entered {
                break;
            }
        }
        assert_eq!(
            n.progress.place,
            if upstream {
                Place::Garden
            } else {
                Place::Aviary
            }
        );
        assert_eq!(n.carp.passed(), 0);
    }
}

#[test]
fn a_fast_pass_near_the_edge_still_brings_the_fish_between_the_lights() {
    let (mut n, mut g) = CarpReel::start();
    for t in 0..500 {
        let p = g.pose.feet;
        let target = if p.z > 4.5 {
            vec2(-0.3, 3.7)
        } else {
            vec2(-5.8, -17.2)
        };
        let input = Input {
            movement: if t < 106 {
                vec2(0., 0.)
            } else {
                (vec2(target.x - p.x, p.z - target.y) * 0.45).clamp_length_max(1.)
            },
            launch: t == 106,
            impulse: if t == 106 {
                Impulse::Launch(1.)
            } else {
                Impulse::None
            },
            held: (106..368).contains(&t),
            feint: t == 113,
            ..Input::default()
        };
        let prev = n.carp.position();
        let cue = n.step(&mut g, input, false).carp;
        if matches!(cue, Some(CarpCue::Lantern | CarpCue::Trust)) {
            let gate = n.carp.gates()[n.carp.passed() - 1];
            let at = n.carp.position();
            assert!(
                prev.z > gate.z && at.z <= gate.z,
                "gate {gate:?}, {prev:?} -> {at:?}"
            );
            let crossing = prev.lerp(at, (prev.z - gate.z) / (prev.z - at.z));
            assert!((crossing.x - gate.x).abs() <= WindCarp::HALF_WIDTH);
        }
    }
    assert_eq!(n.carp.phase(), CarpPhase::Trusted);
}

#[test]
fn drifting_beyond_the_lamps_is_not_a_crossing() {
    let gate = GATES[0];
    let mut carp = WindCarp::default();
    carp.enter(CarpPhase::Follow);
    // A tight reversal can carry the fish past the plane outside the opening.
    // Even if the Saint leads now, it must come back to make a proper pass.
    carp.now.at = gate - Vec3::Z * 0.26;
    carp.previous = carp.now;
    carp.velocity = Vec3::ZERO;
    assert_eq!(carp.lead(gate + Vec3::Z, gate - Vec3::Z, 0.), None);
    for _ in 0..120 {
        carp.previous = carp.now;
        if let Some(cue) = carp.lead(gate - Vec3::Z, gate - Vec3::Z, 0.) {
            assert_eq!(cue, CarpCue::Lantern);
            assert!(carp.previous.at.z > gate.z && carp.now.at.z <= gate.z);
            break;
        }
    }
    assert_eq!(carp.passed(), 1);
}
