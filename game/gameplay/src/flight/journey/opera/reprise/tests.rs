use super::*;
use crate::flight::{
    Input, RADIUS,
    journey::{OutingCue::Performance, rehearsal::outing::OutingReel},
};

fn play(reel: OutingReel, end: u16) -> (Journey, Flight) {
    let (mut n, mut g) = reel.start();
    for t in 0..end {
        let (input, strike) = reel.input(t, &n, &g);
        n.step(&mut g, input, strike);
    }
    (n, g)
}

#[test]
fn stopping_in_an_aisle_holds_the_first_verse_until_the_player_returns() {
    for station in [CRADLE, Hall::WING, Hall::SHOAL] {
        let (mut n, mut g) = play(OutingReel::Encore, 670);
        assert_eq!(n.hall.act, Act::East);
        assert!(g.grounded());
        let west = n.hall.pulls[1];
        let opening = n.hall.invitation;
        g.pose.feet = station - Vec3::Y * 1.16;
        n.step(&mut g, Input::default(), false);
        assert_eq!(n.hall.act, Act::Idle, "{station:?}");
        assert_eq!(n.hall.invitation, opening);
        // Coming back on foot can resume on the other side.
        g = Journey::resume(n.progress).1;
        g.pose.feet = Hall::SISTERS.with_y(0.);
        let mut tick = Tick::default();
        step(&mut n, &g, g.pose, true, &mut tick);
        assert_eq!(n.hall.pulls, [None, west]);
        assert_eq!(n.hall.act, Act::East);
        assert_eq!(n.hall.invitation, opening);
    }
}

#[test]
fn a_hover_that_lights_the_cradle_can_reach_the_pearl_horizontally() {
    let mut pose = Pose::default();
    for axis in [Vec3::X, Vec3::Y, Vec3::Z, Vec3::NEG_Z] {
        for i in 0..=48 {
            let point = CRADLE + axis * (i as f32 * 0.05);
            pose.feet = point - Vec3::Y * 1.16;
            let to = (EYE - point).with_y(0.).normalize();
            if at_cradle(pose) {
                assert!((point + to * 10.).distance(EYE) < 1.85, "{point:?}");
            }
        }
    }
}

#[test]
fn a_level_cast_from_the_lit_rim_gets_its_last_step_before_being_judged() {
    let (n, g) = play(OutingReel::SilkSpider, 212);
    for i in 0..12 {
        let (mut n, mut g) = (n.clone(), g.clone());
        let pos = CRADLE + Vec3::Z * (1.63 + i as f32 * 0.01);
        let offset = pos - g.pose.center();
        g.pose.feet += offset;
        for point in &mut g.pose.flock {
            *point += offset;
        }
        g.pose.velocity = Vec3::ZERO;
        assert!(at_cradle(g.pose));
        for t in 0..65 {
            n.step(
                &mut g,
                Input {
                    held: true,
                    hover: true,
                    feint: t == 0,
                    ..Input::default()
                },
                false,
            );
        }
        assert_eq!(n.hall.act, Act::Braced, "{pos:?} {:?}", g.pose.flock[2]);
    }
}

#[test]
fn a_foot_on_the_fringe_counts_but_a_flyby_or_an_early_landing_does_not() {
    let (mut n, mut g) = play(OutingReel::RainGallery, 0);
    for (x, gates, impact, time, success) in [
        (-16. + RADIUS - 0.02, 3, 6., 221, true),
        (-16. + RADIUS + 0.02, 3, 6., 195, false),
        (-17., 3, 0., 191, false),
        (-17., 2, 4., 180, false),
        (-17., 3, 2., 719, false),
        (-17., 3, 3., 277, true),
    ] {
        let mut tick = Tick::default();
        tick.flight.impact = impact;
        g.pose.feet = FINISH.with_x(x);
        race(&mut n, &g, g.pose, &mut tick, gates, time);
        assert_eq!(
            tick.outing == Some(Performance(Beat::Landed(time + 1))),
            success,
            "{x} {time}"
        );
        assert_eq!(n.progress.outing.rain_best, 222);
    }
}

#[test]
fn the_early_call_ends_a_run_before_it_can_make_a_false_promise() {
    let (mut n, mut g) = play(OutingReel::RainGallery, 172);
    assert!(matches!(n.hall.act, Act::Race { gates: 0, .. }));
    let step = n.step(&mut g, Input::default(), false);
    assert!(step.flight.recall);
    assert_eq!(n.hall.act, Act::Idle);
    assert_eq!(step.outing, Some(Performance(Beat::Rail)));
    assert_eq!(n.progress.outing.rain_best, 0);
}

#[test]
fn recalling_before_the_turn_leaves_the_thread_open() {
    for when in [225, 310] {
        let (mut n, mut g) = play(OutingReel::SilkSpider, when);
        assert!(matches!(n.hall.act, Act::Cast | Act::Braced));
        let step = n.step(&mut g, Input::default(), false);
        assert!(step.flight.recall);
        assert_eq!(step.outing, Some(Performance(Beat::Slipped)));
        assert!(!n.progress.outing.silk);
        assert_eq!(n.hall.act, Act::Idle);
    }
}

#[test]
fn a_green_tassel_promises_a_real_crossing_even_with_a_wide_scout() {
    use crate::flight::Species;
    let (sample, flight) = play(OutingReel::SilkSpider, 469);
    assert_eq!(sample.hall.act, Act::Braced);
    let mut edge_misses = 0;
    for scout in [Species::Starling, Species::Beetle] {
        for side in [-1., 1.] {
            for z in [-2.65, -1.3, 0., 1.3, 2.65] {
                let (mut n, mut g) = (sample.clone(), flight.clone());
                n.progress.groups[2] = scout;
                g.groups[2] = scout;
                g.pose.feet += TURN - g.pose.center() + Vec3::Z * z;
                g.pose.velocity = Vec3::ZERO;
                g.pose.yaw = side * std::f32::consts::FRAC_PI_2;
                let yaw = g.pose.yaw;
                n.step(
                    &mut g,
                    Input {
                        held: true,
                        hover: true,
                        yaw,
                        ..Input::default()
                    },
                    false,
                );
                assert!(across(g.pose));
                let ready = n.hall.stitch_ready;
                if z == 0. {
                    assert!(ready);
                }
                for _ in 0..120 {
                    n.step(
                        &mut g,
                        Input {
                            yaw,
                            ..Input::default()
                        },
                        false,
                    );
                }
                assert_eq!(ready, n.progress.outing.silk, "{scout:?} {side} {z}");
                if !ready {
                    edge_misses += 1;
                }
            }
        }
    }
    assert!(edge_misses > 0);
}

#[test]
fn a_missed_fan_keeps_a_turning_circle_until_the_bright_face_is_reachable() {
    let (mut n, mut g) = play(OutingReel::RainGallery, 172);
    for (i, at) in GATES.into_iter().enumerate() {
        let forward = fan_normal(i);
        n.hall.act = Act::Race {
            gates: i as u8,
            ticks: 190,
        };
        for (side, circling) in [
            (1., true),
            (-0.25, true),
            (-1.9, true),
            (-2.5, false),
            (-0.2, false),
        ] {
            g.pose.feet = at - Vec3::Y * 1.16 + forward * side;
            n.hall.forecast(&g, Release::default());
            assert_eq!(
                n.hall.return_side(g.pose),
                circling.then_some(at - forward * 4.)
            );
        }
    }
}

#[test]
fn a_drop_cue_predicts_a_real_landing_with_held_steering_and_a_deadline() {
    let reel = OutingReel::RainGallery;
    let (mut n, mut g) = reel.start();
    use glam::Vec2;
    let mut lines = [0; 2];
    let mut curved = 0;
    for t in 0..reel.ticks() {
        let (input, strike) = reel.input(t, &n, &g);
        n.step(&mut g, input, strike);
        let Act::Race { gates: 3, ticks } = n.hall.act else {
            continue;
        };
        if !g.slipping() {
            assert_eq!(n.hall.landing, Landing::Falling);
            continue;
        }
        assert_eq!(n.hall.landing, landing(&g, ticks, Release::default()));
        assert_eq!(
            landing(&g, RACE_TICKS - 1, Release::default()),
            Landing::Approach
        );
        for (stick, coast, turn) in [
            (Vec2::ZERO, false, 0.),
            (Vec2::ZERO, true, 0.),
            (Vec2::X, false, 0.),
            (Vec2::NEG_X * 0.65, true, 0.),
            (Vec2::Y, false, 3.),
            (Vec2::Y, true, -3.36),
            (Vec2::NEG_X, true, -3.36),
            (Vec2::NEG_X, false, 3.),
            (Vec2::NEG_Y, true, 3.36),
        ] {
            let line = Release {
                turn: turn * crate::flight::DT,
                movement: stick,
                coast,
                ..Release::default()
            };
            let show = landing(&g, ticks, line) == Landing::Drop;
            if turn != 0.
                && !show
                && landing(&g, ticks, Release { turn: 0., ..line }) == Landing::Drop
            {
                curved += 1;
            }
            let (mut trial, mut f) = (n.clone(), g.clone());
            let mut yaw = 0.;
            for dt in 0..120 {
                yaw = crate::flight::wrap(yaw + turn * crate::flight::DT);
                trial.step(
                    &mut f,
                    Input {
                        land: dt == 0,
                        movement: line.movement,
                        yaw,
                        coast,
                        ..Input::default()
                    },
                    false,
                );
                if trial.hall.act == Act::Idle {
                    break;
                }
            }
            assert_eq!(
                trial.progress.outing.rain_best > 0,
                show,
                "tick {t} stick {stick} coast {coast} turn {turn} {:?} -> {:?} {:?}",
                g.pose.feet,
                f.pose.feet,
                trial.hall.act
            );
            lines[usize::from(show)] += 1;
        }
    }
    assert!(curved > 0, "a turn must distinguish the edge of the carpet");
    assert!(lines.iter().all(|count| *count >= 10), "{lines:?}");
}

#[test]
fn only_a_real_sweep_of_the_final_fan_accepts_a_same_tick_call() {
    let (sample, g) = play(OutingReel::RainGallery, 172);
    for (side, valid) in [(1., true), (-1., false), (0., false)] {
        let mut n = sample.clone();
        let mut f = g.clone();
        let forward = fan_normal(2) * side;
        f.pose.feet = GATES[2] - Vec3::Y * 1.16 - forward * 0.04;
        f.pose.velocity = forward * 12.;
        n.hall.act = Act::Race {
            gates: 2,
            ticks: 220,
        };
        let tick = n.step(&mut f, Input::default(), false);
        assert!(tick.flight.recall && !f.slipping());
        assert_eq!(matches!(n.hall.act, Act::Race { gates: 3, .. }), valid);
    }
}

#[test]
fn a_keeper_rematch_is_opt_in_recoverable_and_keeps_all_three_species() {
    use crate::flight::Species;
    let reel = OutingReel::MovingSeam;
    for scout in Species::ALL {
        let (mut n, mut g) = reel.start();
        n.progress.groups[2] = scout;
        g.groups[2] = scout;
        let start = n.progress;
        assert!(start.valid() && start.outing.silk);
        let mut beats = Vec::new();
        let mut stages = Vec::new();
        for t in 0..reel.ticks() {
            let (i, invite) = reel.input(t, &n, &g);
            if invite {
                assert_eq!(
                    invitation(&n, &g),
                    Some(Lead::Silk),
                    "{scout:?} at {t} {:?}",
                    g.pose.center()
                );
                let (mut pass, mut flock) = (n.clone(), g.clone());
                pass.step(&mut flock, Input { feint: true, ..i }, false);
                assert_eq!(pass.hall.act, Act::Idle);
            }
            let tick = n.step(&mut g, i, invite);
            if let Some(Performance(beat)) = tick.outing {
                beats.push(beat);
                if beat == Beat::Slipped {
                    assert_eq!(n.hall.keeper.slip, Some(Slip::Timing), "{scout:?} {t}");
                }
            }
            if n.hall.act == Act::Braced {
                let phase = n.hall.keeper.phase();
                if stages.last() != Some(&phase) {
                    stages.push(phase);
                }
                if n.hall.stitch_ready {
                    assert_eq!(n.hall.keeper.seam(), SEAM);
                    assert!(n.hall.keeper.window() > 0.);
                }
            }
            assert_eq!(n.progress, start);
        }
        use Beat::*;
        assert_eq!(
            beats,
            [
                Challenge, Cast, Braced, Slipped, Challenge, Cast, Braced, Mended
            ],
            "{scout:?}"
        );
        assert!(stages.starts_with(&[
            Pull::Catch,
            Pull::Draw,
            Pull::Shift,
            Pull::Open,
            Pull::Shift
        ]));
        assert!(stages.ends_with(&[Pull::Open, Pull::Shift, Pull::Open]));
        assert_eq!(n.hall.keeper.slip, None);
    }
}

#[test]
fn every_lit_tick_in_both_directions_holds_until_the_scout_comes_back() {
    let reel = OutingReel::MovingSeam;
    let (mut n, mut g) = play(reel, 498);
    let mut openings = Vec::new();
    let mut remaining = 0.;
    let mut high = false;
    let mut low = false;
    for _ in 0..530 {
        let k = n.hall.keeper;
        assert!(k.aligned);
        let ready = n.hall.stitch_ready;
        assert_eq!(ready, k.window() > 0.);
        if ready && remaining == 0. {
            assert_eq!(k.window(), 1.);
            openings.push(0);
        }
        if let Some(count) = openings.last_mut() {
            let (mut copy, mut cast) = (n.clone(), g.clone());
            let tick = copy.step(&mut cast, Input::default(), false);
            if ready {
                *count += 1;
                assert!(remaining == 0. || k.window() < remaining);
                assert!(tick.flight.recall && copy.hall.act == Act::Reel && copy.hall.seam_lit());
                while copy.hall.act == Act::Reel {
                    assert_eq!(copy.hall.keeper.seam(), SEAM);
                    copy.step(&mut cast, Input::default(), false);
                    assert!(cast.ticks < g.ticks + 120);
                }
                assert_eq!(copy.hall.last_result(copy.age), Some(Beat::Mended));
            } else if remaining > 0. {
                assert_eq!(copy.hall.keeper.slip, Some(Slip::Timing));
                if openings.len() == 2 {
                    break;
                }
            }
        }
        high |= k.seam().y > SEAM.y + 2.;
        low |= k.seam().y < SEAM.y - 2.;
        remaining = k.window();
        let (input, _) = reel.input(470, &n, &g);
        n.step(&mut g, input, false);
    }
    assert!(high && low);
    assert_eq!(openings, [78, 78]);
}

#[test]
fn the_challenge_can_be_declined_and_a_miss_explains_the_next_try() {
    let reel = OutingReel::MovingSeam;
    let (n, g) = play(reel, 191);
    assert_eq!(n.hall.act, Act::Challenge);
    for cancel in [
        Input::default(),
        Input {
            held: true,
            movement: glam::Vec2::X,
            ..Input::default()
        },
    ] {
        let (mut left, mut flock) = (n.clone(), g.clone());
        for _ in 0..60 {
            left.step(&mut flock, cancel, false);
        }
        assert_eq!(left.hall.act, Act::Idle);
        assert!(!left.hall.keeper.rematch);
        assert_eq!(left.hall.last_result(left.age), None);
        assert_eq!(left.progress, n.progress);
    }
    for (end, reason) in [(224, Slip::Early), (320, Slip::Short), (498, Slip::Timing)] {
        let (mut call, mut flock) = play(reel, end);
        call.step(&mut flock, Input::default(), false);
        assert_eq!(call.hall.keeper.slip, Some(reason), "{end}");
        assert_eq!(call.hall.last_result(call.age), Some(Beat::Slipped));
        assert_eq!(call.progress, n.progress);
    }
}

#[test]
fn an_accepted_call_holds_the_seam_even_when_steering_changes_on_the_call() {
    use glam::Vec2;
    let (n, g) = play(OutingReel::SilkSpider, 469);
    let mut changed = [false; 2];
    for offset in -26..=26 {
        let (mut n, mut g) = (n.clone(), g.clone());
        g.pose.feet += TURN - g.pose.center() + Vec3::Z * (offset as f32 * 0.1);
        g.pose.velocity = Vec3::ZERO;
        for stick in [Vec2::NEG_Y, Vec2::Y] {
            let sideways = Release {
                movement: stick,
                ..Release::default()
            };
            n.hall.forecast(&g, sideways);
            let prior = n.hall.stitch_ready;
            n.hall.forecast(&g, Release::default());
            if prior == n.hall.stitch_ready {
                continue;
            }
            let still = Release::default();
            for (before, mut after) in [(sideways, still), (still, sideways)] {
                let (mut call, mut flight) = (n.clone(), g.clone());
                call.hall.forecast(&flight, before);
                let was_lit = call.hall.stitch_ready;
                let tick = call.step(&mut flight, after.advance(), false);
                assert!(tick.flight.recall && call.hall.act == Act::Reel);
                assert!(call.hall.seam_lit());
                for _ in 0..100 {
                    call.step(&mut flight, after.advance(), false);
                }
                assert!(!call.hall.seam_lit());
                assert_eq!(call.progress.outing.silk, !was_lit);
                assert_eq!(call.hall.keeper.slip, was_lit.then_some(Slip::Line));
                changed[usize::from(was_lit)] = true;
            }
        }
    }
    assert_eq!(changed, [true; 2]);
}

#[test]
fn an_early_first_call_draws_the_hem_home_during_the_scout_delay() {
    let reel = OutingReel::SilkSpider;
    let (mut n, mut g) = reel.start();
    for t in 0..450 {
        let (i, invite) = reel.input(t, &n, &g);
        n.step(&mut g, i, invite);
        if n.hall.act == Act::Braced && n.hall.keeper.displacement() > 0.98 {
            break;
        }
    }
    assert!(n.hall.keeper.displacement() > 0.98);
    // A player can already be across by the time the keeper pulls.
    g.pose.feet += TURN - g.pose.center();
    g.pose.velocity = Vec3::ZERO;
    let mut previous = n.hall.keeper.seam();
    for _ in 0..=crate::flight::RETURN_DELAYS[2] {
        n.step(&mut g, Input::default(), false);
        assert_eq!(n.hall.act, Act::Reel);
        let now = n.hall.keeper.seam();
        assert!(now.distance(previous) < 0.17, "{previous:?} to {now:?}");
        previous = now;
    }
    assert_eq!(previous, SEAM);
}
