use super::*;

fn tick(game: &mut Flight, input: Input, n: usize) -> Events {
    let mut events = Events::default();
    for i in 0..n {
        let mut frame = input;
        if i > 0 {
            frame.jump = false;
            frame.launch = false;
            frame.land = false;
        }
        let e = game.step(frame);
        events.combine(e);
    }
    events
}
fn run() -> Input {
    Input {
        movement: Vec2::Y,
        ..Input::default()
    }
}
fn fly(lift: f32) -> Input {
    Input {
        launch: true,
        held: true,
        lift,
        ..run()
    }
}

#[test]
fn a_cruising_line_matches_the_requested_grade_in_both_directions() {
    for grade in [2. / 13., -2. / 13., 0.4, -0.4] {
        let mut g = Flight::at(vec3(0., 8., 25.), 0., Court { solids: Vec::new() });
        tick(&mut g, fly(cruising_lift(grade)), 100);
        let actual = g.pose.velocity.y / g.pose.horizontal_speed();
        assert!((grade - actual).abs() < 0.01, "{grade} vs {actual}");
    }
    assert_eq!(cruising_lift(3.), 1.);
    assert_eq!(cruising_lift(-10.), -1.);
}

#[test]
fn a_short_stride_paces_the_walk_and_steps_stop_at_rest() {
    let mut game = Flight::default();
    let walk = Input {
        movement: Vec2::Y * 0.18,
        ..Input::default()
    };
    let mut steps = Vec::new();
    for t in 0..600 {
        if game.step(walk).step {
            steps.push(t);
        }
    }
    assert!(
        (9..=11).contains(&steps.len()),
        "footfalls in five seconds {steps:?}"
    );
    for w in steps.windows(2).skip(1) {
        assert!((51..=63).contains(&(w[1] - w[0])), "uneven walk {steps:?}");
    }
    tick(&mut game, Input::default(), 40);
    assert!(!tick(&mut game, Input::default(), 60).step);
    assert!(game.pose.horizontal_speed() < 0.001);
}

#[test]
fn free_climb_hover_dive_and_continuous_touchdown() {
    let mut g = Flight::default();
    let early = tick(&mut g, fly(1.), 75);
    assert!(early.split && g.pose.feet.y > 5.);
    let h = g.pose.feet.y;
    tick(
        &mut g,
        Input {
            held: true,
            ..Input::default()
        },
        70,
    );
    assert!((g.pose.feet.y - h).abs() < 1.5);
    let z = g.pose.feet.z;
    tick(&mut g, fly(-1.), 42);
    assert!(g.pose.feet.y < h && g.pose.velocity.y < -9.);
    let result = tick(&mut g, run(), 65);
    assert!(result.recall && result.impact > 0.);
    assert!(g.grounded() && g.pose.feet.z < z - 6.);
    assert!(g.pose.velocity.z < -7.);
    let z = g.pose.feet.z;
    g.step(run());
    assert!(g.pose.feet.z < z);
}

#[test]
fn short_bank_starts_on_the_first_tick_and_held_slip_never_times_out() {
    let mut g = Flight::default();
    tick(&mut g, fly(0.), 40);
    let right = Input {
        movement: Vec2::X,
        held: true,
        ..Input::default()
    };
    let start = g.pose.feet;
    g.step(right);
    assert!(g.pose.feet.x > start.x && g.pose.feet.z < start.z);
    tick(&mut g, right, 22);
    assert!(g.pose.velocity.x > 14. && g.pose.velocity.z.abs() < 1.5);
    tick(
        &mut g,
        Input {
            held: true,
            ..Input::default()
        },
        1800,
    );
    assert!(g.slipping() && g.pose.feet.y > 0.);
}

#[test]
fn one_call_brings_back_three_groups_even_when_landing_early() {
    let mut g = Flight::default();
    tick(&mut g, fly(0.), 60);
    let e = g.step(Input {
        land: true,
        ..run()
    });
    assert!(e.recall);
    let mut n = 0;
    let mut early = false;
    for _ in 0..110 {
        let step = g.step(run());
        if step.impact > 0. {
            early = g.home() < 3;
        }
        n += step.wings;
    }
    assert!(early);
    assert_eq!(n, 3);
    assert_eq!(g.home(), 3);
    assert!(g.grounded());
}

#[test]
fn bridge_has_two_routes_and_a_solid_underside() {
    let mut low = Flight::default();
    tick(&mut low, fly(0.), 145);
    assert!(low.pose.feet.z < -1. && low.pose.feet.z > -3.5);
    tick(
        &mut low,
        Input {
            held: true,
            lift: 1.,
            ..Input::default()
        },
        80,
    );
    assert!(low.pose.feet.y < 3.0);
    let mut high = Flight::default();
    tick(&mut high, fly(1.), 88);
    tick(&mut high, fly(0.), 56);
    assert!(high.pose.feet.y > 6.);
    assert!(high.pose.feet.z < -1. && high.pose.feet.z > -3.5);
    tick(
        &mut high,
        Input {
            land: true,
            ..Input::default()
        },
        120,
    );
    assert!(high.grounded());
    assert!((high.pose.feet.y - DECK_TOP).abs() < 0.01);
}

#[test]
fn reset_and_replay_match_with_extra_draws() {
    let mut a = Flight::default();
    let mut b = a.clone();
    for i in 0..2400 {
        let input = Input {
            yaw: i as f32 * 0.013,
            movement: Vec2::new(0.45, 1.),
            launch: i % 200 == 50,
            held: i % 200 >= 50 && i % 200 < 181,
            lift: if i % 120 < 52 { 1. } else { -1. },
            jump: i % 350 == 10,
            ..Input::default()
        };
        assert_eq!(a.step(input), b.step(input));
        assert!(a.pose.feet.is_finite() && a.pose.velocity.is_finite());
        assert!(
            a.pose.feet.y >= 0.
                && a.pose.feet.y <= CEILING
                && a.pose.feet.x.abs() <= 24.
                && a.pose.feet.z.abs() <= 31.
        );
        for p in [0., 0.12, 0.8, 1.] {
            let _ = a.interpolated(p);
        }
        assert_eq!(a.pose, b.pose);
    }
}

#[test]
fn jump_then_split_and_recall_use_independent_edges() {
    let mut g = Flight::default();
    assert!(
        g.step(Input {
            jump: true,
            ..run()
        })
        .jump
    );
    tick(&mut g, run(), 18);
    assert!(g.pose.feet.y > 0.5);
    assert!(g.step(fly(1.)).split);
    assert!(tick(&mut g, run(), 24).recall);
    assert!(!g.slipping());
    assert!(tick(&mut g, fly(0.), 24).split);
}

#[test]
fn all_chimes_require_passing_through_the_opening() {
    for ring in CHIMES {
        assert!(!ring.crossed(ring.center + ring.normal, ring.center + ring.normal * 2.));
        assert!(ring.crossed(ring.center + ring.normal, ring.center - ring.normal));
        assert!(!ring.crossed(
            ring.center + ring.normal + Vec3::Y * 3.,
            ring.center - ring.normal + Vec3::Y * 3.
        ));
    }
}

#[test]
fn letting_go_of_vertical_input_coasts_less_than_half_a_body() {
    for lift in [1., -1.] {
        let mut g = Flight::default();
        g.pose.feet.y = if lift > 0. { 2. } else { 14. };
        tick(&mut g, fly(lift), 45);
        assert!(g.pose.velocity.y * lift > 12.);
        let y = g.pose.feet.y;
        tick(&mut g, fly(0.), 60);
        let coast = (g.pose.feet.y - y) * lift;
        assert!(
            (0.25..0.9).contains(&coast),
            "after {lift}, coast {coast} m"
        );
        assert!(g.pose.velocity.y.abs() < 0.01);
    }
}

#[test]
fn an_early_release_and_repress_finish_one_return_before_the_next_slip() {
    // Cover a one-tick tap, a quick double press and a press on the first
    // possible recall tick. The second grip must survive both minimum times.
    for (release, press) in [(0, 1), (5, 11), (5, 14), (15, 16)] {
        let mut g = Flight::default();
        let mut splits = Vec::new();
        let mut recalls = Vec::new();
        for tick in 0..65 {
            let e = g.step(Input {
                launch: tick == 0 || tick == press,
                held: tick < release || tick >= press,
                ..run()
            });
            if e.split {
                splits.push(tick);
            }
            if e.recall {
                recalls.push(tick);
            }
        }
        let first = release.max(14);
        assert_eq!(recalls, [first], "release {release}, press {press}");
        assert_eq!(splits, [0, first + 10], "release {release}, press {press}");
        assert!(g.slipping());
    }
}

#[test]
fn an_early_landing_cancels_a_buffered_launch_but_allows_the_next_press() {
    for land in 1..=10 {
        let mut g = Flight::default();
        tick(&mut g, fly(0.), 48);
        assert!(g.step(run()).recall);
        for t in 1..=120 {
            let e = g.step(Input {
                launch: t == 1,
                held: true,
                land: t == land,
                ..run()
            });
            assert!(!e.split, "land at {land} relaunched on step {t}");
        }
        assert!(g.grounded() && g.home() == 3);
        g.step(run());
        assert!(g.step(fly(0.)).split);
    }
}

#[test]
fn a_second_slip_can_be_buffered_on_the_first_landing() {
    let mut g = Flight::default();
    tick(&mut g, fly(0.), 48);
    let e = g.step(Input {
        land: true,
        ..run()
    });
    assert!(e.recall);
    let press = g.step(fly(1.));
    assert!(!press.split);
    let e = tick(
        &mut g,
        Input {
            held: true,
            lift: 1.,
            ..run()
        },
        14,
    );
    assert!(e.split && e.impact > 0.);
    assert!(g.slipping() && !g.grounded());
    assert!(g.pose.velocity.y > 3.);
}

#[test]
fn a_staircase_uses_one_continuous_stride_without_impact_cues() {
    let mut g = Flight::default();
    g.pose.feet = vec3(12., 0., 12.);
    for (i, side) in [1., -1.].into_iter().enumerate() {
        let e = tick(
            &mut g,
            Input {
                movement: Vec2::X * side,
                ..Input::default()
            },
            102,
        );
        assert!(e.step && e.impact == 0. && g.grounded());
        assert!((g.pose.feet.y - [1.68, 0.][i]).abs() < 0.01);
        assert!(g.pose.velocity.x * side > 8.);
    }
}

#[test]
fn a_released_dive_floats_above_the_span_like_the_square() {
    let mut g = Flight::default();
    g.pose.feet = vec3(0., DECK_TOP + 1.4, 1.6);
    let mut input = fly(-1.);
    input.movement = Vec2::ZERO;
    tick(&mut g, input, 28);
    assert_eq!(g.pose.feet.y, DECK_TOP);
    tick(
        &mut g,
        Input {
            held: true,
            ..Input::default()
        },
        90,
    );
    assert!(
        (g.pose.feet.y - DECK_TOP - 0.68).abs() < 0.06,
        "height {}",
        g.pose.feet.y
    );
    assert!(g.slipping());
}

#[test]
fn hover_braking_has_no_steering_cliff_at_small_stick_deflections() {
    // Compare neighbouring inputs after a single tick and after a short hold,
    // both in the takeoff impulse and at cruising speed.
    for (age, impulse) in [
        (13, Impulse::Launch(1.)),
        (6, Impulse::None),
        (50, Impulse::None),
    ] {
        let mut g = Flight::default();
        tick(&mut g, Input { impulse, ..fly(0.) }, age);
        for axis in [Vec2::X, -Vec2::Y] {
            for steps in [1, 8] {
                let velocity = |i: usize| {
                    let mut turn = g.clone();
                    let stick = Input {
                        movement: axis * (i as f32 / 1000.),
                        held: true,
                        hover: true,
                        ..Input::default()
                    };
                    tick(&mut turn, stick, steps);
                    turn.pose.velocity
                };
                let mut last = velocity(0);
                for i in 1..=220 {
                    let next = velocity(i);
                    assert!(
                        last.distance(next) < 0.15,
                        "{impulse:?} at tick {age}, {axis:?} * {i}/1000 for {steps} ticks: {last:?} -> {next:?}"
                    );
                    last = next;
                }
            }
        }
    }
}

#[test]
fn pitching_straight_up_keeps_the_takeoff_response() {
    let mut g = Flight::default();
    tick(&mut g, fly(0.), 6);
    let speed = g.pose.horizontal_speed();
    let response = |power: f32| {
        let mut climb = g.clone();
        climb.step(Input {
            movement: Vec2::Y * power,
            launch: false,
            ..fly(1.)
        });
        (climb.pose.horizontal_speed() - speed) / (FLY * power - speed)
    };
    // At full pitch the horizontal component falls to 18% even on a full stick.
    assert!((response(0.18) - response(1.)).abs() < 0.00001);
}

#[test]
fn reversing_the_stick_reverses_flight_even_at_partial_power() {
    for power in [0.22, 0.55, 0.64, 0.66, 1.] {
        let mut g = Flight::default();
        tick(&mut g, fly(0.), 55);
        let turn = Input {
            launch: false,
            movement: -Vec2::Y * power,
            ..fly(0.)
        };
        let start = g.pose.feet;
        tick(&mut g, turn, 42);
        assert!(
            g.pose.velocity.z > FLY * power * 0.9 && g.pose.feet.z > start.z,
            "reverse throttle {power} left velocity {:?} and travel {:?}",
            g.pose.velocity,
            g.pose.feet - start
        );
    }
}

#[test]
fn banking_response_has_no_speed_cliff_between_adjacent_stick_angles() {
    let mut g = Flight::default();
    tick(&mut g, fly(0.), 50);
    let mut last = g.pose.velocity;
    for deg in 0..=180 {
        let mut turn = g.clone();
        turn.step(Input {
            held: true,
            yaw: (deg as f32).to_radians(),
            ..run()
        });
        assert!(
            last.distance(turn.pose.velocity) < 0.17,
            "discontinuity at {deg} degrees"
        );
        last = turn.pose.velocity;
    }
}

#[test]
fn neutral_launch_follows_the_view_but_a_vertical_launch_can_hover() {
    let mut g = Flight::default();
    tick(
        &mut g,
        Input {
            movement: Vec2::ZERO,
            yaw: PI / 2.,
            ..fly(0.)
        },
        18,
    );
    let offset = g.pose.feet - SPAWN;
    assert!(offset.x < -1. && offset.z.abs() < 0.02, "{offset:?}");
    let mut g = Flight::default();
    tick(
        &mut g,
        Input {
            movement: Vec2::ZERO,
            ..fly(1.)
        },
        45,
    );
    let offset = g.pose.feet - SPAWN;
    assert!(
        offset.y > 3.5 && offset.with_y(0.).length() < 0.12,
        "{offset:?}"
    );
}

#[test]
fn split_and_recall_carry_momentum_without_a_single_frame_kick() {
    let mut g = Flight::default();
    tick(&mut g, run(), 28);
    let v = g.pose.velocity;
    g.step(fly(1.));
    assert!(
        g.pose.velocity.distance(v) < 4.2,
        "launch {:?}",
        g.pose.velocity
    );
    tick(&mut g, fly(1.), 48);
    let previous = g.pose.velocity;
    g.step(run());
    assert!(
        g.pose.velocity.distance(previous) < 2.2,
        "release {:?}",
        g.pose.velocity
    );
    let y = g.pose.feet.y;
    tick(&mut g, run(), 24);
    assert!(g.pose.feet.y < y + 1.);
    assert!(g.pose.velocity.y < 1.);
}

#[test]
fn touchdown_sets_the_stride_and_gives_weight_time_to_settle() {
    for sprint in [14, 28, 35, 56] {
        let mut g = Flight::default();
        tick(&mut g, run(), sprint);
        tick(&mut g, fly(0.), 60);
        let mut impact_tick = None;
        let mut maximum_compression = 0.0_f32;
        let mut footfalls = 0;
        for i in 0..50 {
            let e = g.step(Input {
                land: i == 0,
                ..run()
            });
            if e.impact > 0. {
                assert!(impact_tick.is_none());
                impact_tick = Some(i);
                assert!(g.pose.airborne < 0.25, "floating stance at contact");
                assert!(
                    g.pose.stride.sin().abs() < 0.05,
                    "foot out of phase at impact"
                );
                assert!(g.pose.landing < 0.15, "compression peaked at contact");
            }
            if let Some(start) = impact_tick {
                assert!(
                    g.pose.horizontal_speed() >= RUN * 0.97,
                    "lost running speed"
                );
                if e.step {
                    assert!(
                        i - start > 10,
                        "double step after landing at {start} then {i}"
                    );
                    footfalls += 1;
                }
                maximum_compression = maximum_compression.max(g.pose.landing);
            }
        }
        assert!(impact_tick.is_some() && footfalls > 0);
        assert!(maximum_compression > 0.35 && g.pose.landing < 0.01);
    }
}

#[test]
fn a_level_slip_skims_a_low_lintel_without_entering_the_stone() {
    use journey::Place;
    for side in [-1., 1.] {
        for excess in [0.02, 0.12, 0.22] {
            let mut g = Flight::at(
                vec3(0., 1.45 + excess, 10. * side),
                0.,
                Place::Canal.court(),
            );
            for i in 0..103 {
                let before = g.pose.feet;
                let e = g.step(Input {
                    launch: i == 0,
                    movement: Vec2::Y * side,
                    ..fly(0.)
                });
                let p = g.pose.feet;
                assert!(g.court.solids.iter().all(|s| !s.blocks(p, BODY)));
                assert!(e.wall.is_none(), "caught the lintel at {p:?}");
                assert!((p.y - before.y).abs() < 0.03, "dropped at {p:?}");
                if p.z * side < 2.2 {
                    assert!(g.pose.horizontal_speed() > 19.);
                    assert!((1.27..=1.45).contains(&p.y), "{p:?}");
                }
            }
            assert!(g.pose.feet.z * side < -4.);
        }
    }
}

#[test]
fn a_climb_or_a_blocked_line_does_not_get_pulled_below_the_bridge() {
    use journey::Place;
    for (x, y, lift) in [(0., 1.8, 0.), (0., 1.5, 0.12), (6., 1.55, 0.)] {
        let mut g = Flight::at(vec3(x, y, 9.), 0., Place::Canal.court());
        let e = tick(&mut g, fly(lift), 70);
        assert!(e.wall.is_some());
        assert!(g.pose.feet.z >= 2.19);
        assert!(g.pose.feet.y >= y);
    }
}
