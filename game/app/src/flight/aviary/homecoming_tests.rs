use super::*;
use cf_gameplay::flight::Species;
use cf_gameplay::flight::{
    Input,
    journey::{CarpReel, Outing, Place, Progress},
};
use glam::Vec2;

fn practice(outing: Outing, beetle: bool) -> (Journey, Flight) {
    let progress = Progress {
        place: Place::Aviary,
        finished: true,
        groups: [
            Species::Starling,
            Species::Starling,
            Species::original(beetle),
        ],
        outing,
        ..CarpReel::start().0.progress
    };
    assert!(progress.valid());
    Journey::resume(progress)
}

fn workshop(n: &Journey, g: &Flight, t: f32) -> Vec<[f32; 3]> {
    super::tests::inspect(
        |m| {
            homecoming(
                m,
                t,
                n,
                g,
                g.pose,
                Visitor {
                    mask: g.pose.center(),
                    wake: &Wake::default(),
                    reply: Default::default(),
                },
            )
        },
        2400,
    )
}

#[test]
fn a_marked_left_send_fans_the_fish_before_the_birds_return() {
    for beetle in [false, true] {
        for (tight, release, side, hit) in [
            (false, 0, 0., false),
            (false, 30, -1., true),
            (false, 30, 1., false),
            (true, 30, -1., true),
            (true, 61, -1., false),
        ] {
            let (mut n, mut g) = practice(
                Outing {
                    curve: true,
                    tight,
                    ..Outing::default()
                },
                beetle,
            );
            let saved = n.progress;
            for _ in 0..300 {
                let delta = PRACTICE - g.pose.feet;
                let movement = Vec2::new(delta.x, -delta.z).clamp_length_max(1.);
                n.step(
                    &mut g,
                    Input {
                        movement,
                        ..Input::default()
                    },
                    false,
                );
            }
            assert!(g.pose.feet.distance(PRACTICE) < 0.03);
            assert!(!n.at_perch(g.pose));
            // After a regular catch, bank past the post and call the
            // waiting scout across the inner strip. Keep the other
            // launches on the mark for a stationary comparison.
            let pass = hit && !tight;
            let recall = if pass { 175 } else { 110 };
            let mut recalled = false;
            for i in 0..recall + 156 {
                let bank = pass && (64..recall).contains(&i);
                let movement = if bank {
                    if i < 79 { Vec2::NEG_X } else { Vec2::Y }
                } else {
                    Vec2::X * side * 0.22 * f32::from(i == 12)
                };
                let tick = n.step(
                    &mut g,
                    Input {
                        launch: i == 0,
                        held: i < recall,
                        hover: !bank,
                        feint: i == 5,
                        feint_held: (5..release).contains(&i),
                        movement,
                        ..Input::default()
                    },
                    false,
                );
                let signal = post::sample(&g, g.pose);
                recalled |= tick.flight.recall;
                if i == 105 {
                    assert_eq!(g.feint_group(), Some(2));
                    assert_eq!(g.feint_bent(), side != 0.);
                    assert_eq!(
                        signal.fan,
                        f32::from(hit),
                        "{tight} {side} {beetle} {:?} {signal:?}",
                        g.pose.flock[2]
                    );
                    assert_eq!(signal.nod > 0.75, side == 0.);
                    if !hit {
                        assert_eq!(signal.turn.is_sign_negative(), tight && release > 60);
                    }
                }
                if i < 15 {
                    assert_eq!((signal.nod, signal.fan), (0., 0.));
                }
                if recalled {
                    assert_eq!((signal.nod, signal.fan, signal.turn), (0., 0., 0.));
                }
                if !recalled {
                    assert_eq!(n.flick, [0.; 2]);
                }
            }
            assert!(recalled);
            assert_eq!(n.brushed, [pass.then_some(2), None], "beetle {beetle}");
            assert_eq!((g.home(), n.progress), (3, saved));
        }
    }
}

#[test]
fn keepsakes_change_the_workbench_without_filling_the_aisle() {
    let mut seen = Vec::new();
    for (curve, tight, fish) in [
        (false, false, false),
        (true, false, false),
        (true, true, false),
        (false, false, true),
        (true, true, true),
    ] {
        let (n, g) = practice(
            Outing {
                curve,
                tight,
                fish,
                ..Outing::default()
            },
            true,
        );
        let shape = workshop(&n, &g, 0.25);
        assert!(shape == workshop(&n, &g, 0.25));
        for &[x, y, z] in &shape {
            assert!(x.abs() > 1.2 || z < 1.1 || y < 0.04, "{x} {y} {z}");
        }
        let table: Vec<_> = shape.into_iter().filter(|p| p[2] > 15.).collect();
        assert!(seen.iter().all(|p| p != &table));
        if curve || fish {
            assert!(
                workshop(&n, &g, 0.76)
                    .into_iter()
                    .filter(|p| p[2] > 15.)
                    .ne(table.iter().copied())
            );
        }
        seen.push(table);
    }
}

#[test]
fn only_the_waiting_cup_turns_toward_the_sleeve() {
    let (mut n, _) = practice(Outing::default(), false);
    let mut g = Flight::at(BOWL + Vec3::Z * 2., 0., Place::Aviary.court());
    let idle = workshop(&n, &g, 0.);
    n.step(
        &mut g,
        Input {
            held: true,
            launch: true,
            hover: true,
            ..Input::default()
        },
        true,
    );
    assert_eq!(n.pending_group(), Some(n.group));
    assert!(idle != workshop(&n, &g, 0.));
    for _ in 0..160 {
        n.step(&mut g, Input::default(), false);
    }
    assert_eq!(n.pending_group(), None);
    assert!(n.progress.groups[n.group] == Species::Beetle);
    // The hinge has settled. The new shell on the rim is the only lasting
    // difference from the starling cup. It stays put if the Saint moves.
    let (fitted, _) = practice(Outing::default(), true);
    let new_rim = workshop(&fitted, &g, 0.);
    assert!(new_rim != idle);
    assert!(new_rim == workshop(&n, &g, 0.));
    g.pose.feet = BOWL - Vec3::X;
    assert!(new_rim == workshop(&n, &g, 0.));
}
