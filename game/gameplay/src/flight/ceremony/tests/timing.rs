//! Input-only passes, including the few steps between the final arrival
//! and the mask clearing the moving bell.
use super::*;
use crate::flight::seconds;

#[test]
fn a_moving_mask_can_clear_the_plane_just_after_the_last_wing() {
    for lead in [-1., 1.] {
        let mut base = Attempt::new(Lesson::Sweep, lead);
        let at = base.ox.sweep_point(0.06);
        base.game = Flight::at(at.with_y(0.) - Vec3::Z * 9., 0., base.game.court);
        for _ in 0..seconds(base.ox.duration()) {
            base.step(Input::default(), false);
        }
        assert_eq!(base.ox.phase, Phase::Sweep);

        // Call five ticks after the cue. Keep most of the stick forward,
        // slow to half speed, stop or reverse on the same release.
        for steer in [0.8, 0.5, 0., -1.] {
            let mut a = base.clone();
            let (mut ring, mut home, mut crossing, mut hit) = (None, None, None, None);
            for t in 0..144 {
                if t == 29 {
                    assert!(a.ox.release_now());
                }
                let input = Input {
                    movement: -Vec2::Y * if t < 34 { 1. } else { steer },
                    ..slip(t, 34)
                };
                let f = a.step(input, false);
                if f.ring {
                    assert!(ring.replace(t).is_none());
                }
                assert_eq!(a.ox.carrying_sweep(), ring.is_some() && !f.crossed);
                if a.game.home() == 3 {
                    home.get_or_insert(t);
                }
                if f.hit {
                    assert!(hit.replace(t).is_none());
                }
                if f.crossed {
                    assert!(f.learned);
                    crossing = Some(t);
                    break;
                }
            }
            if steer == 0.8 {
                assert!(
                    matches!((ring, home, crossing), (Some(r), Some(h), Some(c))
                    if r < h && h < c && c - h < 12),
                    "lead {lead}: {ring:?}, {home:?}, {crossing:?}"
                );
                assert_eq!(hit, None);
            } else {
                assert_eq!((ring, crossing), (None, None), "lead {lead}, stick {steer}");
                if steer == 0.5 {
                    // A graze while still closing has a bounded exit. Slowing
                    // too much leaves the mask inside the sweep.
                    assert!(matches!((home, hit), (Some(h), Some(t)) if t == h + 12));
                }
            }
        }
    }
}

#[test]
fn one_call_per_shoulder_carries_the_same_line_into_the_final_bow() {
    for lead in [-1., 1.] {
        for rematch in [false, true] {
            let mut a = Attempt::new(Lesson::Final, lead);
            a.ox.rematch = rematch;
            let mut rings = 0;
            for _ in 0..1800 {
                let f = a.play();
                assert!(!f.hit && !f.missed);
                rings += u8::from(f.ring);
                if f.sweep {
                    break;
                }
            }
            assert!(a.ox.linked && a.ox.phase == Phase::Sweep);
            assert!(a.ox.last.is_some_and(|c| c.side == lead));
            // Reverse the approach for the second bell. The same immediate
            // call with a four-fifths stick must work low and on the climb.
            let mut called = false;
            for t in 0..160 {
                called |= a.ox.release_now();
                let f = a.step(
                    Input {
                        launch: t == 0,
                        held: !called,
                        movement: -Vec2::Y * if called { 0.8 } else { 1. },
                        lift: f32::from(rematch && t < 24),
                        ..Input::default()
                    },
                    false,
                );
                assert!(!f.hit && !f.missed && !f.graze);
                rings += u8::from(f.ring);
                if f.bow {
                    assert!(f.crossed);
                    assert!(!a.ox.carrying_sweep());
                    assert_eq!(a.game.home() == 3, !rematch);
                    break;
                }
            }
            assert_eq!((rings, a.ox.phase), (2, Phase::Bow));
            assert!(
                a.ox.last
                    .is_some_and(|c| c.side == -lead && c.group.is_some())
            );
        }
    }
}

fn brush(lead: f32) -> Attempt {
    let mut a = Attempt::new(Lesson::Charge, lead);
    for t in 0..214 {
        let f = a.step(
            Input {
                land: t == 170,
                ..slip(t, 170)
            },
            false,
        );
        assert_eq!(f.graze, t == 213);
    }
    assert_eq!(a.ox.loose, RESCUE);
    a
}

#[test]
fn another_brush_preserves_the_live_deadline_and_waiting_sleeve() {
    for lead in [-1., 1.] {
        let mut a = brush(lead);
        // Reverse immediately. The second call brushes too. Tap four ticks
        // before its last group comes home, still out of reach.
        for t in 0..=70 {
            let f = a.step(
                Input {
                    movement: -Vec2::Y,
                    ..slip(t, 23)
                },
                t == 67,
            );
            assert!(!f.ring && !f.interrupt && !f.graze);
        }
        assert_eq!(a.game.home(), 3);
        assert!((a.ox.loose - (RESCUE - 71. * DT)).abs() < 1e-5);
        assert_eq!(a.ox.strike_buffer, 8);
    }
}

#[test]
fn a_sleeve_can_use_the_last_tick_but_never_an_extra_one() {
    for lead in [-1., 1.] {
        let mut a = brush(lead);
        for _ in 1..seconds(RESCUE) {
            let delta = a.ox.target() - a.game.pose.feet;
            let aim = Vec2::new(delta.x, -delta.z).clamp_length_max(1.);
            let f = a.step(
                Input {
                    movement: aim,
                    ..Default::default()
                },
                false,
            );
            assert!(!f.ring && !f.graze);
        }
        assert!(a.ox.in_reach(a.game.pose));
        assert!(a.clone().step(Input::default(), true).rescue);
        a.step(Input::default(), false);
        assert_eq!(a.ox.loose, 0.);
        assert!(!a.step(Input::default(), true).rescue);
    }
}

#[test]
fn the_charged_final_sweep_loads_before_the_call_on_either_lead() -> Result<(), &'static str> {
    use crate::flight::Impulse;
    for lead in [-1., 1.] {
        let mut base = Attempt::new(Lesson::Final, lead);
        for _ in 0..1800 {
            if base.play().sweep {
                break;
            }
        }
        assert!(base.ox.linked && base.ox.phase == Phase::Sweep);
        let bell = base.ox.target().with_y(0.);
        for (wind, offset, span) in [(0., 0., 5.5), (1., 5., 5.5), (1., 0., 5.5), (1., 0., 6.3)] {
            let mut a = base.clone();
            a.game = Flight::at(
                bell + vec3(offset * lead, 0., -span),
                std::f32::consts::PI,
                a.game.court,
            );
            let (mut draw, mut call) = (None, None);
            for t in 1..=52 {
                a.step(
                    Input {
                        movement: Vec2::Y,
                        held: true,
                        launch: t == 1,
                        yaw: std::f32::consts::PI,
                        impulse: Impulse::Launch(wind),
                        ..Input::default()
                    },
                    false,
                );
                if a.ox.release_now() {
                    call = Some((t, a.clone()));
                    break;
                }
                if a.ox.cord_draw() > 0. {
                    draw.get_or_insert_with(|| (t, a.clone()));
                }
            }
            if offset != 0. || wind == 0. {
                assert!(draw.is_none());
                assert_eq!(call.is_some(), offset == 0.);
                continue;
            }
            let (first, start) = draw.ok_or("No preparation on the charged final sweep")?;
            let (lit, ready) = call.ok_or("Missing call")?;
            assert!((6..=8).contains(&(lit - first)), "draw={first}, lit={lit}");
            assert_eq!(lit, 17);
            for (mut pass, success) in [(start, false), (ready, true)] {
                let mut damage = false;
                for _ in 0..96 {
                    let out = pass.step(
                        Input {
                            coast: true,
                            movement: if pass.game.opening() {
                                Vec2::Y
                            } else {
                                Vec2::ZERO
                            },
                            yaw: std::f32::consts::PI,
                            ..Input::default()
                        },
                        false,
                    );
                    damage |= out.hit;
                }
                assert_eq!(pass.ox.phase == Phase::Bow, success, "span {span}");
                assert_ne!(
                    damage, success,
                    "lead={lead}, span={span}, draw={first}, call={lit}"
                );
            }
        }
    }
    Ok(())
}
