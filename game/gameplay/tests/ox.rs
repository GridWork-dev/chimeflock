//! Controller inputs on the same court, float and checkpoints as the first night.
use cf_gameplay::flight::Species;
use cf_gameplay::flight::{
    FLOAT_WIDTH, Flight, Input, RADIUS,
    ceremony::{Lesson, Phase, REACH, RESCUE, rehearsal},
    journey::{Journey, Moment, Place, Progress, REPLAY},
};
use glam::Vec2;

fn square(wins: u16, groups: u8) -> (Journey, Flight) {
    Journey::resume(Progress {
        fitted: true,
        through: true,
        place: Place::Square,
        lesson: if wins > 0 {
            Lesson::Final
        } else {
            Lesson::Charge
        },
        wins,
        trusted: wins > 0,
        groups: std::array::from_fn(|i| Species::original(groups & (1 << i) != 0)),
        ..Progress::default()
    })
}

#[test]
fn a_late_graze_has_time_for_a_turn_and_one_deliberate_strike() {
    let (mut night, mut saint) = square(0, 0);
    // Release just beyond the cue. The first birds brush the bell, but the
    // last group still has to get home before we know it was only a graze.
    let mut loose = false;
    for t in 0..300 {
        let input = Input {
            movement: Vec2::Y,
            launch: t == 0,
            held: t < 220,
            ..Input::default()
        };
        let e = night.step(&mut saint, input, false);
        if e.bell.graze {
            assert!(night.ox.as_ref().is_some_and(|o| {
                !o.rematch()
                    && !o.in_reach(saint.pose)
                    && o.loose > RESCUE
                    && o.rescue_fraction() == 1.
            }));
            loose = true;
            break;
        }
    }
    assert!(loose);
    for strike in [true, false] {
        let (mut n, mut g) = (night.clone(), saint.clone());
        let mut pressed = false;
        let mut saved = false;
        for t in 0..200 {
            // Spend 300 ms going forward before reversing with a fresh slip.
            let input = Input {
                movement: if t < 36 { Vec2::Y } else { -Vec2::Y },
                launch: t == 36,
                held: t >= 36,
                ..Input::default()
            };
            let near =
                n.ox.as_ref()
                    .is_some_and(|o| g.pose.center().distance(o.target()) < REACH + 0.8);
            let press = strike && near && !pressed;
            if press {
                assert!(
                    n.ox.as_ref()
                        .is_some_and(|o| o.loose > 0. && !o.in_reach(g.pose))
                );
            }
            let e = n.step(&mut g, input, press);
            pressed |= press;
            assert!(!e.bell.interrupt);
            if e.bell.ring {
                assert!(e.bell.rescue && !saved);
                saved = true;
                assert!(
                    n.ox.as_ref()
                        .and_then(|o| o.last)
                        .is_some_and(|c| c.at.distance(c.target) <= REACH)
                );
            }
        }
        assert_eq!((pressed, saved), (strike, strike));
    }
}

#[test]
fn a_graze_in_the_last_beat_only_offers_the_remaining_time() {
    let (mut n, mut g) = square(0, 0);
    let mut grazed = false;
    let mut missed = false;
    for t in 0..950 {
        // Let the float complete its first turn, then leave on the same
        // direct line. This brush resolves during the very end of the rush.
        let i = Input {
            movement: if t < 651 { Vec2::ZERO } else { Vec2::Y },
            launch: t == 651,
            held: (651..823).contains(&t),
            ..Input::default()
        };
        let e = n.step(&mut g, i, false);
        let Some(o) = &n.ox else { break };
        if e.bell.graze {
            grazed = true;
            assert!((0.0..0.25).contains(&o.rescue_fraction()));
            assert!((o.loose - (o.duration() - o.time)).abs() < 0.001);
        }
        if e.bell.missed {
            assert!(o.loose == 0. && !o.in_reach(g.pose));
            missed = true;
            break;
        }
    }
    assert!(grazed && missed);
}

fn invite(wins: u16, groups: u8) -> (Journey, Flight) {
    let (mut n, mut g) = square(wins, groups);
    for t in 0..200 {
        let movement = if t < 149 { Vec2::Y } else { Vec2::ZERO };
        let e = n.step(
            &mut g,
            Input {
                movement,
                ..Input::default()
            },
            false,
        );
        assert!(!e.bell.ready && n.ox.is_none());
    }
    assert!(n.invitation(g.pose));
    assert_eq!(
        n.step(&mut g, Input::default(), true).moment,
        Some(Moment::Rematch)
    );
    (n, g)
}

// Read only the route marker and cue after the first pivot. Space for
// 200 ms clears the high line. Skimming the same path cannot solve it.
#[derive(Clone, Copy, PartialEq)]
enum Line {
    Climb,
    Wait,
    Skim,
}

fn cross(mut n: Journey, mut g: Flight, line: Line) {
    let mut launched = 0;
    let mut movement = Vec2::ZERO;
    let mut release = None;
    let mut passed = false;
    let mut crossed = false;
    for t in 0..660 {
        let Some(o) = &n.ox else { break };
        if o.phase != Phase::Sweep {
            break;
        }
        if launched == 0 && (line != Line::Wait || o.progress() >= 0.62) {
            let delta = o.sweep_point(0.78) - g.pose.feet;
            movement = if line == Line::Wait {
                Vec2::new(delta.x, -delta.z).normalize_or_zero()
            } else {
                -Vec2::Y
            };
        }
        if movement != Vec2::ZERO {
            launched += 1;
        }
        if o.release_now() {
            assert!(
                line != Line::Skim,
                "a low skim was invited to release under the raised bell"
            );
            release.get_or_insert(t + 24);
        }
        let held = if line == Line::Skim {
            launched < 46
        } else {
            release.is_none_or(|tick| t < tick)
        };
        let i = Input {
            movement,
            launch: launched == 1,
            held: launched > 0 && held,
            lift: f32::from(line == Line::Climb && launched <= 24),
            ..Input::default()
        };
        let e = n.step(&mut g, i, false);
        crossed |= e.bell.crossed;
        if e.bell.learned {
            assert!(release.is_some() && !e.bell.rescue && n.mask == 3);
            assert!(n.ox.as_ref().and_then(|o| o.last).is_some_and(|c| {
                c.group.is_some()
                    && if line == Line::Climb {
                        c.target.y > 3.9
                    } else {
                        c.target.y < 2.1
                    }
            }));
            passed = true;
        }
    }
    assert_eq!((crossed, passed), (line != Line::Skim, line != Line::Skim));
}

fn opening_sweep(wins: u16) -> (Journey, Flight) {
    let (mut n, mut g) = invite(wins, 0);
    let mut opening = None;
    for _ in 0..1800 {
        let Some(o) = &n.ox else { break };
        if o.phase == Phase::Pivot {
            assert!(o.rematch() && o.high_sweep());
            opening.get_or_insert(o.sweep_point(0.));
        }
        if o.phase == Phase::Sweep {
            assert!(opening.is_some_and(|at| at.y > 3.9 && at.distance(o.target()) < 0.001));
            assert!(o.sweep_point(0.8).y < 2.1);
            break;
        }
        let (i, j) = rehearsal::pilot(o, &g);
        n.step(&mut g, i, j);
    }
    assert!(n.ox.as_ref().is_some_and(|o| o.phase == Phase::Sweep));
    (n, g)
}

#[test]
fn inviting_the_ox_offers_a_high_pass_and_a_late_low_line() {
    for wins in [1, 2] {
        let (n, g) = opening_sweep(wins);
        for line in [Line::Climb, Line::Wait, Line::Skim] {
            cross(n.clone(), g.clone(), line);
        }
    }
}

#[test]
fn the_raised_bell_clears_a_runner_but_catches_a_jump() {
    for wins in [1, 2] {
        let (n, g) = opening_sweep(wins);
        for jump in [true, false] {
            let (mut n, mut g) = (n.clone(), g.clone());
            for t in 0..160 {
                let i = Input {
                    movement: -Vec2::Y,
                    jump: jump && t == 109,
                    ..Input::default()
                };
                let e = n.step(&mut g, i, false);
                assert!(!e.bell.crossed && !e.bell.ring);
            }
            assert_eq!(n.mask, if jump { 2 } else { 3 });
        }
    }
}

#[test]
fn both_shoulders_accept_every_colony_and_preserve_the_first_bow() {
    for wins in [1, 2] {
        for groups in 0..8 {
            let (mut n, mut g) = invite(wins, groups);
            let prior = n.progress;
            assert!(prior.valid());
            let mut meetings = 0;
            let mut high = 0;
            for _ in 0..7200 {
                let Some(o) = &n.ox else { break };
                assert_eq!(n.progress, prior);
                let (i, j) = rehearsal::pilot(o, &g);
                let raised = o.high_sweep();
                let before = [o.bell(-1.), o.bell(1.)];
                let e = n.step(&mut g, i, j);
                if let Some(next) = &n.ox {
                    for (at, side) in before.into_iter().zip([-1., 1.]) {
                        assert!(
                            at.distance(next.bell(side)) < 0.15,
                            "discontinuous handoff to {:?}",
                            next.phase
                        );
                    }
                }
                high += u8::from(raised && e.bell.crossed);
                meetings += u8::from(e.bell.meet);
                if e.bell.complete {
                    break;
                }
            }
            assert!(
                high >= 2 && meetings == 1 && n.ox.is_none(),
                "wins {wins}, colony {groups}"
            );
            assert_eq!(
                n.progress,
                Progress {
                    wins: wins + 1,
                    ..prior
                }
            );
        }
    }
}

#[test]
fn a_rematch_cannot_drop_a_float_on_the_invitation() -> Result<(), &'static str> {
    // Give the player both small steps and a moment to face the new
    // shoulder. The rendered deck and real panels share the same beat.
    let (mut n, mut g) = invite(1, 4);
    for _ in 0..150 {
        let o = n.ox.as_ref().ok_or("lost the rematch")?;
        let at = o.float();
        assert_eq!(g.float_center(), Some(at));
        let clearance = (at.x - REPLAY.x).abs() - FLOAT_WIDTH * 0.5 - RADIUS;
        assert!(clearance > 6., "float over the invitation at {at}");
        n.step(&mut g, Input::default(), false);
    }
    Ok(())
}

// Only take the bearing once. A tap of focus from rest lines up this
// bearing but does not continue tracking during the slip.
fn fly_by_cue(n: &mut Journey, g: &mut Flight, bearing: Vec2, lag: usize, climb: bool, run: bool) {
    let mut release = None;
    for t in 0..380 {
        if n.ox.as_ref().is_some_and(|o| o.release_now()) {
            release.get_or_insert(t + lag);
        }
        let held = release.is_none_or(|end| t < end);
        let input = Input {
            movement: if held || run { bearing } else { Vec2::ZERO },
            lift: f32::from(climb && t < 24),
            launch: t == 0,
            held,
            ..Input::default()
        };
        let event = n.step(g, input, false);
        assert!(!event.bell.hit && event.flight.wall.is_none());
        if event.bell.pivot || event.bell.learned || event.bell.missed {
            break;
        }
    }
    assert!(release.is_some());
}

fn bearing(to: glam::Vec3) -> Vec2 {
    Vec2::new(to.x, -to.z).normalize_or_zero()
}

fn line_up(wins: u16, groups: u8) -> Result<(Journey, Flight, Vec2), &'static str> {
    let (mut n, mut g) = invite(wins, groups);
    for _ in 0..72 {
        n.step(&mut g, Input::default(), false);
    }
    let heading = bearing(n.ox.as_ref().ok_or("lost the lead")?.target() - g.pose.feet);
    Ok((n, g, heading))
}

#[test]
fn the_rematch_release_cue_accounts_for_the_leading_group() -> Result<(), &'static str> {
    for wins in [1, 2] {
        for groups in 0..8 {
            let (n, g, heading) = line_up(wins, groups)?;
            for lag in [22, 30] {
                for run in [false, true] {
                    let (mut n, mut g) = (n.clone(), g.clone());
                    fly_by_cue(&mut n, &mut g, heading, lag, false, run);
                    let o = n.ox.as_ref().ok_or("lost the answer")?;
                    assert!(
                        o.phase == Phase::Pivot && o.last.is_some_and(|hit| hit.group.is_some()),
                        "opening {wins} groups {groups:03b} delay {lag} run {run}"
                    );
                }
            }
        }
    }
    Ok(())
}

#[test]
fn coasting_through_the_raised_waist_gives_the_mask_time_to_cross() -> Result<(), &'static str> {
    for wins in [1, 2] {
        for groups in [0, 4] {
            let (mut n, mut g, heading) = line_up(wins, groups)?;
            fly_by_cue(&mut n, &mut g, heading, 24, false, false);
            // During the turn, look to the raised shoulder. Launch a
            // fifth of a second after its pulse and release on the cue.
            let o = n.ox.as_ref().ok_or("lost the turn")?;
            assert_eq!(o.phase, Phase::Pivot);
            let heading = bearing(o.sweep_point(0.) - g.pose.feet);
            for _ in 0..220 {
                if n.step(&mut g, Input::default(), false).bell.sweep {
                    break;
                }
            }
            for _ in 0..24 {
                n.step(&mut g, Input::default(), false);
            }
            for lag in [22, 30] {
                for run in [false, true] {
                    let (mut n, mut g) = (n.clone(), g.clone());
                    fly_by_cue(&mut n, &mut g, heading, lag, true, run);
                    let o = n.ox.as_ref().ok_or("lost the high pass")?;
                    assert!(
                        o.lesson == Lesson::Final
                            && o.crossed
                            && o.last.is_some_and(|hit| hit.target.y > 3.9),
                        "high {wins} groups {groups:03b} delay {lag} run {run}"
                    );
                }
            }
        }
    }
    Ok(())
}

#[test]
fn one_deliberate_strike_can_salvage_the_far_bell_in_either_turn() {
    // Travel one beat past the bell before calling. On the return journey
    // spend the loose window doubling back, then strike once within reach.
    for (wins, groups, call, inside) in [
        (0, 0, 68, true),
        (1, 3, 54, true),
        (2, 3, 54, true),
        (1, 5, 75, false),
    ] {
        let (mut n, mut g) = if wins == 0 {
            square(0, 0)
        } else {
            invite(wins, groups)
        };
        let (mut elapsed, mut grazed, mut struck, mut met) = (0, false, false, false);
        for _ in 0..7200 {
            let Some(ox) = &n.ox else { break };
            let (mut input, mut tap) = rehearsal::pilot(ox, &g);
            let final_sweep = ox.lesson == Lesson::Final && ox.phase == Phase::Sweep;
            if final_sweep {
                assert_eq!(ox.interrupted, inside);
                input.held = elapsed < call;
                elapsed += 1;
                tap = grazed && !struck && ox.in_reach(g.pose);
                if tap {
                    assert!(ox.crossed && g.grounded());
                    let idle = n.clone().step(&mut g.clone(), input, false);
                    assert!(!idle.bell.ring && !idle.bell.bow);
                    struck = true;
                }
            }
            let e = n.step(&mut g, input, tap);
            if final_sweep {
                assert!(!e.bell.missed && !e.bell.interrupt && !e.bell.hit);
                if e.bell.graze {
                    assert!(!grazed && !tap);
                    grazed = true;
                }
                assert_eq!((e.bell.rescue, e.bell.ring, e.bell.bow), (tap, tap, tap));
            }
            if e.bell.meet {
                assert!(g.grounded() && g.home() == 3 && n.mask == 3);
                assert!(g.pose.velocity.length() < 0.3);
                assert!(n.ox.as_ref().is_some_and(|o| {
                    let to_ox = o.origin() - g.pose.feet;
                    (5.9..6.3).contains(&to_ox.length())
                        && g.pose.forward().dot(to_ox.normalize()) > 0.98
                }));
                met = true;
                break;
            }
        }
        assert!(grazed && struck && met);
    }
}

#[test]
fn the_winning_return_flies_home_and_lands_before_the_shared_bow() {
    // Include the late low pass and both directions of the raised sweep.
    // Start the checks on the scoring step itself.
    for (wins, groups, late) in [
        (0, 0, false),
        (1, 3, true),
        (2, 3, true),
        (1, 5, true),
        (2, 5, true),
        (1, 0, false),
        (2, 7, false),
        (2, 3, false),
    ] {
        let (mut n, mut g) = if wins == 0 {
            square(0, 0)
        } else {
            invite(wins, groups)
        };
        let mut met = false;
        let mut landings = 0;
        let mut airborne = false;
        for _ in 0..7200 {
            let Some(ox) = &n.ox else { break };
            let (mut input, tap) = rehearsal::pilot(ox, &g);
            if late && ox.phase == Phase::Sweep && ox.lesson == Lesson::Final {
                if ox.progress() < 0.62 {
                    input = Input::default();
                }
                input.lift = 0.;
            }
            let before = g.pose;
            let in_air = !g.grounded();
            let away = 3 - g.home();
            let e = n.step(&mut g, input, tap);
            if !n.in_bow() {
                continue;
            }
            if e.bell.bow {
                airborne = in_air;
            }
            let arrivals = usize::from(e.flight.wings);
            assert_eq!(
                g.home(),
                3 - away + arrivals,
                "a group vanished on the final pass"
            );
            landings += usize::from(e.flight.impact > 0.);
            let travel = before.feet.distance(g.pose.feet);
            if !e.bell.bow {
                assert!(before.forward().dot(g.pose.forward()) > 0.99, "turn jumped");
            }
            assert!(travel < 0.19, "slid {travel} m in one step");
            if e.bell.meet {
                let Some(partner) = &n.ox else { break };
                let to_ox = partner.origin() - g.pose.feet;
                assert!(
                    g.grounded() && g.pose.velocity.length() < 0.3,
                    "{:?}",
                    g.pose
                );
                assert_eq!(landings, usize::from(airborne));
                assert_eq!(g.home(), 3);
                assert!(
                    g.pose.forward().dot(to_ox.normalize()) > 0.98,
                    "{:?}",
                    g.pose
                );
                assert!((5.9..6.3).contains(&to_ox.length()));
                met = true;
                break;
            }
        }
        assert!(met, "{wins} wins, colony {groups}, late {late}");
    }
}
