use super::*;
use crate::flight::Species;
use crate::flight::journey::Journey;
use rehearsal::DuelReel;

#[test]
fn duel_reels_only_drive_inputs_and_replay_the_same_one_distinct_beat() {
    for reel in [DuelReel::Check, DuelReel::Feint] {
        let (checkpoint, ticks) = reel.start();
        assert!(checkpoint.valid());
        let (mut night, mut flight) = Journey::resume(checkpoint);
        let mut replay = Vec::new();
        let (mut checks, mut feints, mut splits, mut recalls, mut wings) = (0, 0, 0, 0, 0);
        for tick in 0..ticks {
            let (input, strike) = reel.input(tick, &night, &flight);
            let feedback = night.step(&mut flight, input, strike);
            checks += u8::from(feedback.bell.check);
            feints += u8::from(feedback.bell.feint);
            splits += u8::from(feedback.flight.split);
            recalls += u8::from(feedback.flight.recall);
            wings += feedback.flight.wings;
            assert!(
                !feedback.bell.ring && !feedback.bell.hit,
                "{reel:?} {tick}, {:?}",
                flight.pose.feet
            );
            replay.push((input, strike, flight.pose, feedback.bell));
        }
        assert_eq!(
            (checks, feints),
            match reel {
                DuelReel::Check => (1, 0),
                DuelReel::Feint => (0, 1),
            },
            "{reel:?}, {:?}",
            flight.pose.feet
        );
        assert_eq!((splits, recalls, wings), (1, 1, 3));
        assert_eq!(flight.home(), 3);
        let (mut night, mut flight) = Journey::resume(checkpoint);
        for (input, strike, pose, beat) in replay {
            let tick = night.step(&mut flight, input, strike);
            assert_eq!(pose, flight.pose);
            assert_eq!(beat, tick.bell);
        }
    }
}

fn parked(x: f32, z: f32, lead: f32, rematch: bool) -> Attempt {
    use crate::flight::journey::Place;
    Attempt {
        game: Flight::at(vec3(x, 0., z), 0., Place::Square.court()),
        ox: if rematch {
            Ceremony::encore(lead)
        } else {
            Ceremony::new(Lesson::Charge, lead)
        },
    }
}

fn wait(a: &mut Attempt, ticks: usize) {
    for _ in 0..ticks {
        a.step(Input::default(), false);
    }
}

fn scout() -> Input {
    Input {
        launch: true,
        held: true,
        hover: true,
        feint: true,
        ..Input::default()
    }
}

#[test]
fn one_actual_group_leaves_the_formation_and_the_same_recall_brings_it_back() {
    for beetle in [false, true] {
        let mut a = parked(3.45, -1.1, 1., false);
        assert!(a.ox.taking_bait());
        a.game.groups[2] = Species::original(beetle);
        let mut control = a.clone();
        let mut fooled = 0;
        let mut arriving = [None; 3];
        let mut combined = Events::default();
        for tick in 0..220 {
            let before = a.game.pose;
            let input = Input {
                launch: tick == 0,
                held: tick < 75,
                yaw: if tick == 0 { 0. } else { 1.4 },
                ..scout()
            };
            a.ox.prepare(&mut a.game);
            let e = a.game.step(input);
            assert_eq!(e.feint, tick == 0);
            combined.combine(e);
            let f = a.ox.step(&mut a.game, before, e, false);
            control.step(
                Input {
                    feint: false,
                    ..input
                },
                false,
            );
            assert!(!f.ring && !f.interrupt && !f.graze);
            fooled += usize::from(f.feint);
            if f.feint {
                assert!(tick > 24 && tick < 45);
                assert!(a.ox.cutoff() > 3.);
                assert!(!a.ox.taking_bait());
            }
            let p = a.game.pose;
            assert_eq!(p.feet, control.game.pose.feet);
            // Once they land, the collar itself closes at a different rate
            // as the third group takes the long way home.
            if !p.home[1] {
                assert_eq!(&p.flock[..2], &control.game.pose.flock[..2]);
            }
            if tick < 75 {
                assert_eq!(a.game.feint_group(), Some(2));
                assert_eq!(a.game.feint_target(), Some(vec3(3.45, 2., -11.1)));
                assert!(!a.game.homing(2));
                if tick > 49 {
                    assert!(p.flock[2].distance(vec3(3.45, 2., -11.1)) < 0.01);
                    assert!(p.flock[2].distance(p.center()) > 9.);
                }
            } else {
                assert_eq!(a.game.feint_group(), None);
                assert_eq!(a.game.feint_target(), None);
                for (i, arrived) in arriving.iter_mut().enumerate() {
                    if p.home[i] && !before.home[i] {
                        assert!(a.game.homing(i));
                        *arrived = Some(tick);
                    }
                }
            }
        }
        assert!(combined.feint && combined.recall && combined.wings == 3);
        assert_eq!(fooled, 1);
        assert!(arriving[0].is_some() && arriving[0] < arriving[1] && arriving[1] < arriving[2]);
        assert_eq!(a.game.home(), 3);
    }
}

#[test]
fn a_scout_cannot_depart_on_foot_on_a_pending_call_or_in_place_of_recall() {
    let mut a = parked(3., 1., 1., false);
    a.step(
        Input {
            launch: false,
            ..scout()
        },
        false,
    );
    assert_eq!(a.game.feint_group(), None);
    a.step(
        Input {
            feint: false,
            ..scout()
        },
        false,
    );
    a.step(
        Input {
            held: false,
            launch: false,
            ..scout()
        },
        false,
    );
    for _ in 0..18 {
        a.step(
            Input {
                launch: false,
                ..scout()
            },
            false,
        );
        assert_eq!(a.game.feint_group(), None);
    }
    wait(&mut a, 100);
    a.step(scout(), false);
    assert_eq!(a.game.feint_group(), Some(2));
    a.step(
        Input {
            land: true,
            ..scout()
        },
        false,
    );
    assert_eq!(a.game.feint_group(), None);
    wait(&mut a, 100);
    assert!(a.ox.feint_age().is_infinite());
}

#[test]
fn a_sleeve_meets_the_matching_sole_then_a_neutral_launch_preserves_the_arc() {
    for lead in [-1., 1.] {
        let mut a = parked(2.55 * lead, -9.45, lead, false);
        wait(&mut a, 90);
        assert!(a.ox.check_open(&a.game));
        let mut reverse = a.clone();
        reverse.game.pose.velocity = Vec3::Z * 7.;
        assert!(
            reverse
                .step(
                    Input {
                        movement: -Vec2::Y,
                        ..Input::default()
                    },
                    true
                )
                .check
        );
        assert_eq!(reverse.ox.check_hand(), lead);
        assert!(reverse.game.pose.velocity.z > 0.);
        let before = a.game.pose.feet;
        let f = a.step(Input::default(), true);
        assert!(f.check && !f.ring && !f.interrupt && !f.rescue);
        assert!(!a.ox.answered && a.ox.last.is_none());
        assert_eq!(a.ox.check_side(), lead);
        assert_eq!(a.ox.check_hand(), -lead);
        let foot = a.ox.origin() + vec3(1.2 * lead, 0., 1.88);
        assert_eq!(a.ox.checked_hoof(), Some(foot));
        assert_eq!(a.game.pose.feet, before);
        let pivot = a.ox.origin() + Vec3::Z * 0.98;
        let start = before - pivot;
        assert!(start.dot(a.game.pose.velocity).abs() < 0.001);
        wait(&mut a, 12);
        let end = a.game.pose.feet - pivot;
        assert!(a.game.grounded() && a.game.pose.velocity.z < -9.);
        assert!(end.z < start.z - 0.95 && (start.length() - end.length()).abs() < 0.08);
        let heading = a.game.pose.velocity.normalize();
        a.step(
            Input {
                launch: true,
                held: true,
                yaw: std::f32::consts::PI,
                ..Input::default()
            },
            false,
        );
        assert!(a.game.slipping() && a.game.pose.velocity.dot(heading) > 11.);
        assert!(!a.ox.check_open(&a.game));
        wait(&mut a, 60);
        assert_eq!(a.ox.check_hand(), 0.);
        assert_eq!(a.ox.checked_hoof(), Some(foot));
    }
}

#[test]
fn an_early_swing_does_not_queue_a_check_and_a_loose_bell_always_takes_priority() {
    let mut a = parked(2.55, -9.45, 1., false);
    wait(&mut a, 90);
    let mut wrong = a.clone();
    wrong.game.pose.feet.x = -2.55;
    assert!(!wrong.ox.check_open(&wrong.game));
    let mut high = a.clone();
    high.step(
        Input {
            jump: true,
            ..Input::default()
        },
        false,
    );
    assert!(!high.ox.check_open(&high.game));
    let mut loose = a.clone();
    loose.ox.loose = 0.24;
    assert!(loose.ox.in_reach(loose.game.pose));
    let f = loose.step(Input::default(), true);
    assert!(f.rescue && f.ring && !f.check);
    assert!(loose.ox.check_age().is_infinite());

    let mut mash = parked(2.55, -9.45, 1., false);
    for t in 0..195 {
        assert!(!mash.step(Input::default(), t % 8 == 0).check);
    }
    assert!(mash.ox.check_age().is_infinite());
    assert!(a.step(Input::default(), true).check);
    // Even re-entering sleeve range during another stride cannot farm
    // momentum from the same charge.
    for _ in 0..250 {
        assert!(a.ox.check_point().is_none());
        a.step(Input::default(), false);
    }
}

#[test]
fn only_the_rematch_remembers_a_repeated_lane_and_the_announced_cut_does_not_retarget() {
    for lead in [-1., 1.] {
        for rematch in [false, true] {
            let mut a = parked(lead * 3.25, 0., lead, rematch);
            let mut rushes = 0;
            let mut hits = 0;
            let mut escaped = None;
            for _ in 0..2300 {
                let f = a.step(Input::default(), false);
                rushes += usize::from(f.charge);
                hits += usize::from(f.hit);
                if f.charge && rushes == 1 {
                    assert_eq!(a.ox.cutoff(), 0.);
                }
                if a.ox.phase == Phase::Tell && a.ox.cutoff() != 0. && escaped.is_none() {
                    assert!(rematch && rushes == 1);
                    assert_eq!(a.ox.cutoff(), 3.25 * lead);
                    escaped = Some(a.clone());
                }
                if f.charge && rushes == 2 && rematch {
                    assert!(a.ox.cutoff_age() >= 0.56);
                    assert_eq!(a.ox.charge_path(1.).x, 3.25 * lead);
                }
                if rushes == 2 && f.missed {
                    break;
                }
            }
            assert_eq!(rushes, 2);
            assert_eq!(hits, usize::from(rematch));
            assert_eq!(escaped.is_some(), rematch);
            if let Some(mut b) = escaped {
                for tick in 0..710 {
                    let input = Input {
                        movement: if tick < 125 {
                            -Vec2::X * lead
                        } else {
                            Vec2::ZERO
                        },
                        ..Input::default()
                    };
                    let f = b.step(input, false);
                    assert_eq!(b.ox.cutoff(), 3.25 * lead);
                    assert!(!f.hit);
                    if b.ox.phase == Phase::Charge {
                        assert_eq!(b.ox.origin(), b.ox.charge_path(b.ox.progress()));
                    }
                    if f.missed {
                        break;
                    }
                }
                assert_eq!(b.ox.phase, Phase::Recover);
            }
        }
    }
}

#[test]
fn retreat_draws_a_cut_only_after_both_steps_and_a_late_scout_cannot_cancel_it() {
    let mut a = parked(-3.5, -5., 1., true);
    wait(&mut a, 78);
    for t in 0..182 {
        let f = a.step(
            Input {
                movement: if t < 16 { -Vec2::Y } else { Vec2::ZERO },
                launch: t == 16,
                feint: t == 16,
                held: t >= 16,
                hover: true,
                yaw: -0.65,
                ..Input::default()
            },
            false,
        );
        if a.ox.phase == Phase::Tell && a.ox.time < 0.73 {
            assert_eq!(a.ox.cutoff(), 0.);
        } else {
            assert!(a.ox.cutoff() < -3.);
        }
        assert!(!f.feint);
        if f.charge {
            assert!(a.ox.cutoff_age() >= 0.56 && t > 73);
            return;
        }
    }
    assert_eq!(a.ox.phase, Phase::Charge);
}

#[test]
fn a_real_return_can_still_stop_either_redirected_shoulder_and_finish_the_ceremony() {
    for lead in [-1., 1.] {
        let mut a = parked(3.45 * lead, -1.1, lead, false);
        for t in 0..60 {
            a.step(
                Input {
                    launch: t == 0,
                    feint: t == 0,
                    ..scout()
                },
                false,
            );
        }
        wait(&mut a, 77);
        assert!(a.ox.feint_age().is_finite());
        assert_eq!(a.ox.phase, Phase::Charge);
        assert_eq!(a.game.home(), 3);
        let mut stopped = false;
        let mut turned = false;
        for _ in 0..4800 {
            let from = a.ox.origin();
            let f = a.play();
            if !turned {
                assert!(!f.missed, "missed redirected lead {lead}");
                stopped |= f.interrupt;
                if f.pivot {
                    assert!(a.ox.origin().x * lead > 0.1);
                    assert!(a.ox.origin().distance(from) < 0.1);
                    turned = true;
                }
            }
            if f.complete {
                break;
            }
        }
        assert!(stopped && turned);
        assert_eq!(a.ox.phase, Phase::Complete);
    }
}

#[test]
fn a_high_or_head_on_group_can_scout_without_steering_the_ox() {
    for (x, lift) in [(3.5, 1.), (0., 0.)] {
        let mut a = parked(x, -1.1, 1., false);
        for tick in 0..122 {
            let f = a.step(
                Input {
                    launch: tick == 0,
                    feint: tick == 0,
                    lift,
                    ..scout()
                },
                false,
            );
            assert!(!f.feint && a.ox.cutoff() == 0.);
            assert_eq!(a.game.feint_group(), Some(2));
        }
    }
}

// Start a real rush with its own stride and float timing. Compare a
// straight rush, the scout's far lane and a read of a wider retreat.
fn moving_charge(lane: f32) -> Attempt {
    let mut a = if lane == 0. {
        parked(3., -5., 1., false)
    } else if lane.abs() > 3.8 {
        repeated_lane(lane)
    } else {
        parked(lane, -1.1, lane.signum(), true)
    };
    for tick in 0..200 {
        let input = if lane == 0. || lane.abs() > 3.8 {
            Input::default()
        } else {
            Input {
                launch: tick == 0,
                feint: tick == 0,
                ..scout()
            }
        };
        if a.step(input, false).charge {
            break;
        }
    }
    assert_eq!(a.ox.phase, Phase::Charge);
    assert_eq!(a.ox.cutoff(), lane);
    // Keep the timeline's observer away from the Ox. Each sample below
    // brings its own gathered Saint to the shoulder before a real step.
    a.game = parked(12., 0., 1., false).game;
    a
}

#[test]
fn the_next_tell_forgets_the_previous_scout_even_when_it_reads_the_same_lane() {
    let mut a = moving_charge(3.8);
    assert!(a.ox.feint_age().is_finite());
    for _ in 0..720 {
        if a.step(Input::default(), false).ready {
            break;
        }
    }
    assert!(a.ox.taking_bait() && a.ox.feint_age().is_infinite());
    a.game = parked(3.8, -1., 1., false).game;
    wait(&mut a, 96);
    assert_eq!(a.ox.cutoff(), 3.8);
    assert!(a.ox.feint_age().is_infinite());
}

// Follow the input beyond the quarter-second carry. The Ox still has
// time to run into a stationary exit if the shoulder path cut too close.
fn exit_clearance(frame: &Attempt, side: f32, launch: Option<u16>) -> f32 {
    let mut exit = frame.clone();
    let mut closest = f32::INFINITY;
    for tick in 1..=160 {
        let mut input = Input::default();
        if let Some(at) = launch {
            input.held = tick >= at;
            if tick == at {
                input.launch = true;
                input.impulse = crate::flight::Impulse::Launch(1.);
            }
        }
        let f = exit.step(input, false);
        let rel = exit.game.pose.feet - exit.ox.origin();
        assert!(
            !f.hit,
            "lane {}, start {:?}, velocity {:?}, launch {launch:?}, hit at {tick} in {rel:?}",
            frame.ox.cutoff(),
            frame.game.pose.feet - frame.ox.origin(),
            frame.game.pose.velocity
        );
        if input.launch {
            assert!(exit.game.slipping());
        }
        if exit.ox.phase != Phase::Charge {
            break;
        }
        // Check actual separation in the second half of the arc, even
        // if a damage grace period would have hidden the collision.
        if (17..=30).contains(&tick) && (-CHARGE_BACK..CHARGE_FRONT).contains(&rel.z) {
            closest = closest.min(rel.x * side - CHARGE_WIDTH);
        }
    }
    closest
}

#[test]
fn a_confirmed_check_clears_the_moving_charge_on_foot_and_into_launch() {
    let mut routes = 0;
    let mut closest = f32::INFINITY;
    for lane in [0., -3.8, 3.8, -5.2, 5.2] {
        let mut a = moving_charge(lane);
        let mut covered = [[false; 3]; 2];
        let mut can_override = [false; 2];
        for step in 1..=300 {
            let before = a.ox.clone();
            a.step(Input::default(), false);
            if a.ox.phase != Phase::Charge {
                break;
            }
            if step % 13 != 0 {
                continue;
            }
            let Some(hoof) = a.ox.check_point() else {
                continue;
            };
            let origin = a.ox.origin();
            let side = (hoof.x - origin.x).signum();
            let flank = usize::from(side > 0.);
            for (x, z) in [
                (2.05, 1.2),
                (2.05, 2.1),
                (2.25, 1.65),
                (2.5, 1.2),
                (2.5, 2.1),
            ] {
                for (i, vz) in [-8.9, 0., 8.9].into_iter().enumerate() {
                    let start = origin + vec3(side * x, 0., z - vz * DT);
                    let mut frame = parked(start.x, start.z, 1., false);
                    frame.ox = before.clone();
                    frame.game.pose.velocity.z = vz;
                    let entry = Input {
                        movement: -Vec2::Y * (vz / 8.9),
                        ..Input::default()
                    };
                    if !frame.step(entry, true).check {
                        continue;
                    }
                    covered[flank][i] = true;
                    // A hard inward steer can still put the Saint under
                    // the ribs even in the first half of the arc.
                    if !can_override[flank] {
                        let mut risk = frame.clone();
                        let inward = Input {
                            movement: -Vec2::X * side,
                            ..Input::default()
                        };
                        can_override[flank] = (0..15).any(|_| risk.step(inward, false).hit);
                    }
                    for launch in [None, Some(1), Some(12), Some(25)] {
                        closest = closest.min(exit_clearance(&frame, side, launch));
                        routes += 1;
                    }
                }
            }
        }
        assert_eq!(covered, [[true; 3]; 2], "{lane}");
        assert_eq!(can_override, [true; 2], "{lane}");
    }
    assert!(routes > 1000);
    assert!(
        closest.is_finite() && closest > 0.20,
        "Closest lateral margin was {closest}"
    );
}

#[test]
fn the_second_hoof_check_can_run_across_the_tell_to_charge_handoff() {
    for side in [-1., 1.] {
        for entry in [88, 95, 102, 107] {
            for vz in [-8.9, 0., 8.9] {
                let mut a = parked(2.05 * side, -9.74, side, false);
                wait(&mut a, entry);
                a.game.pose.velocity.z = vz;
                assert!(a.step(Input::default(), true).check);
                for tick in 1..=42 {
                    let f = a.step(Input::default(), false);
                    assert!(
                        !f.hit,
                        "side {side}, stamp {entry}, approach {vz}, hit {tick}"
                    );
                }
                assert_eq!(a.ox.phase, Phase::Charge);
            }
        }
    }
}

#[test]
fn a_repeated_bluff_has_to_survive_the_second_stamp() {
    for side in [-1., 1.] {
        let mut waiting = moving_charge(3.8 * side);
        assert!((0..720).any(|_| waiting.step(Input::default(), false).ready));
        assert_eq!(waiting.ox.wary_side(), Some(side));
        for (flank, recall) in [(side, 200), (side, 54), (-side, 200)] {
            let mut a = waiting.clone();
            a.game = parked(flank * 3.8, -1.1, 1., true).game;
            let mut fooled = None;
            let mut stamps = 0;
            for tick in 0..200 {
                let e = a.step(
                    Input {
                        launch: tick == 0,
                        feint: tick == 0,
                        held: tick < recall,
                        ..scout()
                    },
                    false,
                );
                stamps += u8::from(e.step);
                if e.feint {
                    assert!(fooled.replace(tick).is_none());
                    if flank == side {
                        assert_eq!(stamps, 2);
                        assert!(e.step);
                    } else {
                        assert!(stamps < 2);
                    }
                }
                if flank == side && stamps < 2 {
                    assert_eq!(a.ox.cutoff(), 0.);
                    assert_eq!(a.ox.wary_side(), Some(side));
                }
                if e.charge {
                    assert!(a.ox.cutoff_age() >= 0.56);
                    break;
                }
            }
            assert_eq!(a.ox.phase, Phase::Charge);
            assert_eq!(a.ox.wary_side(), None);
            assert_eq!(fooled.is_some(), recall == 200);
            // A recalled bluff leaves the repeated lane open to a real read.
            assert_eq!(a.ox.cutoff(), 3.8 * flank);
            if recall == 54 {
                assert!(a.ox.feint_age().is_infinite());
                assert!((0..720).any(|_| a.step(Input::default(), false).ready));
                assert_eq!(a.ox.wary_side(), None);
            }
        }
    }
}

#[test]
fn a_late_bend_moves_the_scout_without_dragging_a_marked_charge() {
    for side in [-1., 1.] {
        let mut a = parked(1.8 * side, -1.1, side, true);
        a.game.allow_bend(true, true);
        let mut marked = None;
        for tick in 0..170 {
            let e = a.step(
                Input {
                    launch: tick == 0,
                    feint: tick == 0,
                    feint_held: tick < 65,
                    movement: Vec2::X * side * f32::from(tick == 45),
                    ..scout()
                },
                false,
            );
            assert!(!e.ring && !e.interrupt);
            if e.feint {
                assert!(tick < 45 && marked.replace(a.ox.cutoff()).is_none());
            }
            if let Some(x) = marked {
                assert_eq!(a.ox.cutoff(), x);
            }
            if e.charge {
                break;
            }
        }
        assert_eq!(a.ox.phase, Phase::Charge);
        assert_eq!(marked, Some(1.8 * side));
        assert!(a.game.feint_bent());
        assert!((a.game.pose.flock[2].x - 4.9 * side).abs() < 0.01);
        assert_eq!(a.ox.charge_path(1.).x, 1.8 * side);
    }
}

// Let the Ox observe a whole unanswered rush, then hold the same position
// through the second stamp of the next invitation.
fn repeated_lane(lane: f32) -> Attempt {
    let mut a = parked(lane, 0., lane.signum(), true);
    let mut rushes = 0;
    for _ in 0..1400 {
        let f = a.step(Input::default(), false);
        assert!(!f.hit);
        rushes += usize::from(f.charge);
        if a.ox.cutoff() != 0. {
            assert!(f.step);
            break;
        }
    }
    assert_eq!((rushes, a.ox.phase), (1, Phase::Tell));
    assert_ne!(a.ox.cutoff(), 0.);
    a
}

#[test]
fn repeating_a_wide_lane_draws_real_pressure_but_one_late_step_escapes() {
    for side in [-1., 1.] {
        for width in [4.9, 5.5, 5.9, 6.2] {
            let lane = side * width;
            let mut a = repeated_lane(lane);
            let aimed = a.ox.cutoff();
            let mut bank = a.clone();
            let mut impacts = [0, 0];
            for t in 0..360 {
                let idle = a.step(Input::default(), false);
                let step = bank.step(
                    Input {
                        // Give the warning 250 ms, then take one sidestep.
                        movement: Vec2::X * side * f32::from((30..74).contains(&t)),
                        ..Input::default()
                    },
                    false,
                );
                assert_eq!(a.ox.cutoff(), aimed);
                assert_eq!(bank.ox.cutoff(), aimed);
                assert_eq!(a.ox.origin(), bank.ox.origin());
                assert_eq!(idle.charge, t == 67);
                assert_eq!(idle.charge, step.charge);
                impacts[0] += usize::from(idle.hit);
                impacts[1] += usize::from(step.hit);
                if idle.missed {
                    assert!(step.missed);
                    break;
                }
            }
            assert_eq!(a.ox.phase, Phase::Recover);
            assert_eq!(impacts, [1, 0], "lane {lane}, cut {aimed}");
        }
    }
}

#[test]
fn a_reverse_check_clears_the_widest_cut_even_after_the_turn_ends() {
    for side in [-1., 1.] {
        let mut a = moving_charge(5.2 * side);
        let mut routes = 0;
        for step in 1..=251 {
            let before = a.ox.clone();
            a.step(Input::default(), false);
            if step % 2 != 0 {
                continue;
            }
            let Some(hoof) = a.ox.check_point() else {
                continue;
            };
            let origin = a.ox.origin();
            if (hoof.x - origin.x) * side < 0. {
                continue;
            }
            // Meet a moving step while running with the charge. Release
            // movement on the check and let the rushing ribs pass behind.
            for x in [2.02, 2.3] {
                for z in [0.6, 1.2, 2.1, 2.8, 3.4, 4.1] {
                    let start = origin + vec3(side * x, 0., z - 8.9 * DT);
                    let mut frame = parked(start.x, start.z, 1., false);
                    frame.ox = before.clone();
                    frame.game.pose.velocity.z = 8.9;
                    let entry = Input {
                        movement: -Vec2::Y,
                        ..Input::default()
                    };
                    if !frame.step(entry, true).check {
                        continue;
                    }
                    routes += 1;
                    exit_clearance(&frame, side, None);
                }
            }
        }
        assert!(routes > 200);
    }
}

#[test]
fn feint_help_accounts_for_the_rush_at_close_range() {
    for lead in [-1., 1.] {
        for (z, send, viable) in [(-5.1, 42, true), (-5.1, 90, false), (-1.1, 90, true)] {
            let mut a = parked(lead * 3.45, z, lead, true);
            let mut fooled = false;
            let mut invitation = None;
            for tick in 0..460 {
                if tick == send {
                    assert!(a.ox.taking_bait());
                    invitation = Some(a.ox.time_for_feint());
                }
                let f = a.step(
                    Input {
                        launch: tick == 0,
                        feint: tick == send,
                        yaw: lead * 0.9,
                        ..scout()
                    },
                    false,
                );
                fooled |= f.feint;
                if f.charge {
                    assert!(a.ox.cutoff_age() >= 0.56);
                    break;
                }
            }
            assert_eq!(a.ox.phase, Phase::Charge);
            assert_eq!(fooled, viable, "{lead} {z} {send}");
            assert_eq!(invitation, Some(viable), "{lead} {z} {send}");
        }
    }
}

#[test]
fn the_last_hoof_prompt_still_accepts_a_press_on_the_next_step() {
    for lead in [-1., 1.] {
        let mut a = parked(-2.55 * lead, -9.45, lead, false);
        wait(&mut a, 66);
        assert!(a.ox.check_open(&a.game));
        assert!(a.clone().step(Input::default(), true).check);
        wait(&mut a, 1);
        assert!(a.ox.stamping_hoof().is_some());
        assert!(!a.ox.check_open(&a.game));
        assert!(!a.step(Input::default(), true).check);
    }
}

#[test]
fn a_stationary_sleeve_can_always_meet_the_advertised_step() {
    for lead in [-1., 1.] {
        for mut a in [
            moving_charge(3.8 * lead),
            moving_charge(5.2 * lead),
            Attempt::new(Lesson::Sweep, lead),
        ] {
            let phase = a.ox.phase;
            let mut seen = 0;
            for _ in 0..320 {
                if a.ox.phase != phase {
                    break;
                }
                if let Some(hoof) = a.ox.check_point() {
                    let delta = hoof - a.ox.origin();
                    let foot = if phase == Phase::Pivot {
                        let side = glam::Quat::from_rotation_y(a.ox.yaw()) * Vec3::X;
                        hoof + side * (lead * 1.1)
                    } else {
                        hoof.with_x(a.ox.origin().x + delta.x.signum() * 2.08)
                    };
                    let mut frame = parked(foot.x, foot.z, lead, false);
                    frame.ox = a.ox.clone();
                    if frame.ox.check_open(&frame.game) {
                        seen += 1;
                        assert!(
                            frame.step(Input::default(), true).check,
                            "lead {lead}, {phase:?}, tick {}",
                            a.ox.ticks
                        );
                    }
                }
                a.step(Input::default(), false);
            }
            assert!(seen >= 20);
        }
    }
}

#[test]
fn a_running_sleeve_sees_the_last_usable_frame_at_the_edge_of_reach() {
    for side in [-1., 1.] {
        let mut trial = parked(3.09 * side, -9.35, -side, false);
        wait(&mut trial, 50);
        for direction in [-side, side] {
            let mut a = trial.clone();
            a.game.pose.velocity = Vec3::X * direction * 8.9;
            let invite = a.ox.check_open(&a.game);
            let f = a.step(
                Input {
                    movement: Vec2::X * direction,
                    ..Input::default()
                },
                true,
            );
            assert_eq!(f.check, direction == -side);
            assert_eq!(invite, f.check);
        }
    }
}
