use super::{tests::sample, *};
use cf_gameplay::flight::{DT, Flight, Input};
use glam::Vec2;

fn walking() -> Input {
    Input {
        movement: Vec2::Y * 0.18,
        ..Input::default()
    }
}

#[test]
fn a_walking_boot_pushes_off_its_planted_ball() -> Result<(), &'static str> {
    let speed = 1.6;
    let length = cf_gameplay::flight::stride_length(speed);
    let support = 2. * Gait::new(speed).midstance();
    for (leg, start) in [(0, PI), (1, 0.)] {
        let mut contact = None;
        for tick in 0..=40 {
            let phase = support * tick as f32 / 40.;
            let pose = Pose {
                feet: Vec3::NEG_Z * (phase * length / TAU),
                stride: start + phase,
                speed,
                ..sample()
            };
            let motion = Motion::from_pose(&pose);
            let rig = build_rig(&pose, &motion);
            let mut shoe = Mesh::default();
            draw_leg(&mut shoe, &rig, &motion, rig.legs[leg]);
            // Locate the actual forward contact along the gilt sole. The
            // whole heel should lift away without dragging that edge.
            let edge = shoe
                .vertices
                .iter()
                .map(|v| Vec3::from(v.position))
                .filter(|v| v.y < 0.0031)
                .min_by(|a, b| a.z.total_cmp(&b.z))
                .ok_or("both the ball and the heel lifted during stance")?;
            let stone = *contact.get_or_insert(edge);
            assert!(
                edge.distance(stone) < 0.0002,
                "moving toe at {tick}: {edge}"
            );
            if tick == 40 {
                assert!(rig.legs[leg].pitch < -0.22);
                let mut sole = shoe.vertices.iter().filter(|v| v.position[1] < 0.025);
                assert!(sole.all(|v| v.position[2] - stone.z < 0.045));
            }
        }
    }
    Ok(())
}

#[test]
fn a_full_draw_twists_the_shoulders_under_a_level_mask() {
    let pose = Pose {
        speed: 0.,
        ..sample()
    };
    let rig = build_rig(&pose, &Motion::prepared(&pose, 1., None));
    assert!(rig.mask.dir(Vec3::NEG_Z).z < -0.97);
    assert!((rig.arms[0].shoulder.z - rig.arms[1].shoulder.z).abs() > 0.06);
    assert!((rig.arms[0].wrist.y - rig.arms[1].wrist.y).abs() > 0.13);
    assert!(rig.pelvis.origin.x.abs() > 0.03);
}

#[test]
fn a_prepared_takeoff_loads_both_knees_and_unfurls_the_arms() {
    let p = Pose {
        speed: 0.,
        ..sample()
    };
    let idle = build_rig(&p, &Motion::from_pose(&p));
    let mut last = idle;
    let mut mesh = Mesh::default();
    for tick in 0..=50 {
        let wind = tick as f32 / 50.;
        let rig = build_rig(&p, &Motion::prepared(&p, wind, None));
        assert!(last.mask.origin.distance(rig.mask.origin) < 0.009);
        for (leg, planted) in rig.legs.into_iter().zip(idle.legs) {
            assert!(leg.ankle.distance(planted.ankle) < 0.001);
        }
        mesh.vertices.clear();
        draw_prepared(&mut mesh, &p, wind, None);
        assert!(mesh.vertices.iter().all(|v| v.position[1] >= 0.));
        last = rig;
    }
    assert!(idle.pelvis.origin.y - last.pelvis.origin.y > 0.1);
    assert!(last.arms[1].wrist.x - idle.arms[1].wrist.x > 0.19);
}

#[test]
fn a_charged_takeoff_unfolds_without_first_snapping_back_to_standing() {
    let mut game = Flight::default();
    let p = costume(&game);
    let mut mask = build_rig(&p, &Motion::prepared(&p, 1., None)).mask.origin - p.feet;
    for tick in 0..40 {
        let first = tick == 0;
        game.step(Input {
            launch: first,
            held: true,
            movement: Vec2::Y,
            impulse: if first {
                Impulse::Launch(1.)
            } else {
                Impulse::None
            },
            ..Input::default()
        });
        let p = costume(&game);
        let wind = (1. - tick as f32 * DT / 0.1).max(0.);
        let motion = Motion::prepared(&p, wind, game.pulse());
        let next = build_rig(&p, &motion).mask.origin - p.feet;
        let delta = mask.distance(next);
        assert!(delta < 0.08, "mask moved {delta} m at launch tick {tick}");
        mask = next;
    }
    assert!(game.slipping() && mask.y < 1.06);
}

#[test]
fn a_pulse_sweeps_the_outer_feathers_without_tugging_the_mask() {
    let p = Pose {
        speed: 19.,
        airborne: 1.,
        scatter: 1.,
        ..sample()
    };
    let rig = build_rig(&p, &Motion::from_pose(&p));
    let tip = |pulse| {
        let mot = Motion::prepared(&p, 0., pulse);
        let moved = build_rig(&p, &mot);
        assert_eq!(moved.mask.origin, rig.mask.origin);
        Wing {
            mot: &mot,
            frame: moved.mantle,
            side: 1.,
        }
        .point(1., 0., 0.)
    };
    let resting = tip(None);
    for (pulse, seconds) in [(Impulse::Beat, 0.30), (Impulse::Launch(1.), 0.45)] {
        let offset = |t: f32| tip(Some((pulse, t * seconds))) - resting;
        assert!(offset(0.).length() < 0.001);
        assert!(offset(0.22).y > 0.09);
        assert!(offset(0.52).y < -0.24);
        assert!(offset(1.).length() < 0.001);
    }
    assert_eq!(tip(Some((Impulse::Carry, 0.11))), resting);
}

#[test]
fn a_partial_stick_shortens_the_step_instead_of_dragging_the_boot() {
    let mut game = Flight::default();
    let slow = Input {
        movement: Vec2::Y * 0.09,
        ..Input::default()
    };
    let mut planted = None;
    for tick in 0..360 {
        let e = game.step(slow);
        let p = costume(&game);
        let rig = build_rig(&p, &Motion::from_pose(&p));
        if tick > 120 && e.step {
            let i = usize::from(p.stride.cos() > 0.);
            planted = Some((tick, i, rig.legs[i].ankle));
        }
        if let Some((start, side, ankle)) = planted
            && tick - start < 32
        {
            let slide = ankle.distance(rig.legs[side].ankle);
            assert!(slide < 0.002, "partial stick slipped {slide} m");
        }
    }
    assert!(planted.is_some());
}

fn costume(g: &Flight) -> Pose {
    let p = g.pose;
    Pose {
        feet: p.feet,
        yaw: p.yaw,
        pitch: p.pitch,
        bank: p.bank,
        settled: p.home,
        home: g.home(),
        stride: p.stride,
        speed: p.gait_speed,
        airborne: p.airborne,
        scatter: p.scatter,
        landing: p.landing,
        time: p.time,
        ..sample()
    }
}

#[test]
fn a_walking_foot_stays_on_its_stone_as_the_other_one_passes() {
    let mut game = Flight::default();
    let mut last_step = None;
    let mut last_contact = None;
    let mut high = 0_f32;
    let mut steps = 0;
    for tick in 0..420 {
        let events = game.step(walking());
        if tick < 96 {
            continue;
        }
        let p = costume(&game);
        let rig = build_rig(&p, &Motion::from_pose(&p));
        if events.step {
            let support = usize::from(p.stride.cos() > 0.);
            if let Some(previous) = last_contact {
                let travel = p.feet.distance(previous);
                assert!((0.67..0.73).contains(&travel), "walking step {travel} m");
            }
            last_contact = Some(p.feet);
            last_step = Some((tick, support, rig.legs[support].ankle));
            steps += 1;
        }
        let Some((start, leg, stone)) = last_step else {
            continue;
        };
        if tick - start < 40 {
            let slide = rig.legs[leg].ankle.distance(stone);
            assert!(slide < 0.002, "foot slipped by {slide} m at tick {tick}");
        }
        high = high.max(rig.legs[1 - leg].ankle.y - stone.y);
        if tick - start == 28 {
            let lift = rig.legs[1 - leg].ankle.y - stone.y;
            assert!((0.07..0.20).contains(&lift), "walking heel lift {lift}");
            let side = if leg == 1 { 1. } else { -1. };
            assert!((rig.pelvis.origin.x - p.feet.x) * side > 0.025);
        }
    }
    assert!(steps >= 4);
    assert!((0.07..0.10).contains(&high), "walking heel lifted {high} m");
}

#[test]
fn walking_arms_oppose_the_heel_strike_and_the_head_stays_level() {
    let mut game = Flight::default();
    let mut sample_count = 0;
    let mut low = f32::INFINITY;
    let mut high = f32::NEG_INFINITY;
    for tick in 0..300 {
        let events = game.step(walking());
        if tick < 96 {
            continue;
        }
        let p = costume(&game);
        let rig = build_rig(&p, &Motion::from_pose(&p));
        low = low.min(rig.mask.origin.y);
        high = high.max(rig.mask.origin.y);
        if events.step {
            let leg = usize::from(p.stride.cos() > 0.);
            let swing = rig.arms[leg].wrist.z - rig.arms[1 - leg].wrist.z;
            assert!(swing > 0.20, "arm counter-swing {swing} m");
            sample_count += 1;
        }
    }
    assert!(sample_count >= 3 && high - low < 0.069);
}

#[test]
fn a_standing_start_and_a_stop_keep_the_knees_with_the_boots() {
    let mut game = Flight::default();
    let mut prior = None::<Rig>;
    for tick in 0..245 {
        let movement = match tick {
            0..=58 => Vec2::Y,
            59..=103 => walking().movement,
            104..=170 => Vec2::Y,
            _ => Vec2::ZERO,
        };
        let e = game.step(Input {
            movement,
            ..Input::default()
        });
        let mut p = costume(&game);
        // Compare only the motion relative to the moving body.
        p.feet = Vec3::ZERO;
        let rig = build_rig(&p, &Motion::from_pose(&p));
        if e.step {
            let i = usize::from(p.stride.cos() > 0.);
            let wet = footfall(game.pose) - game.pose.feet;
            assert!(wet.distance(rig.legs[i].ankle.with_y(0.)) < 0.001);
        }
        for (i, leg) in rig.legs.into_iter().enumerate() {
            if let Some(last) = prior {
                let boot = last.legs[i].ankle.distance(leg.ankle);
                let knee = last.legs[i].knee.distance(leg.knee);
                assert!(
                    boot < 0.112 && knee < 0.108,
                    "at {tick} boot {boot} knee {knee}"
                );
            }
            assert!((leg.knee.distance(leg.ankle) - 0.452).abs() < 0.002);
            if tick == 244 {
                assert!((leg.ankle.y - 0.085).abs() < 0.001);
            }
        }
        prior = Some(rig);
    }
}

#[test]
fn the_coat_opens_a_clear_sightline_to_the_moving_feet() {
    use crate::flight::camera::Camera;
    use cf_gameplay::flight::{Court, Pose as FlightPose};
    let mut cloth = Mesh::default();
    for speed in [1.60, 8.9] {
        let pose = FlightPose {
            velocity: Vec3::NEG_Z * speed,
            ..FlightPose::default()
        };
        let eye = Camera::default()
            .update(pose, &Court::default(), 16. / 9., DT, false)
            .eye
            - pose.feet;
        let mut visible = 0;
        for tick in 0..32 {
            let p = Pose {
                stride: tick as f32 / 32. * TAU,
                time: tick as f32 / 32. * cf_gameplay::flight::stride_length(speed) / speed,
                speed,
                ..sample()
            };
            let mot = Motion::from_pose(&p);
            let rig = build_rig(&p, &mot);
            cloth.vertices.clear();
            draw_layered_skirt(&mut cloth, &rig, &mot);
            draw_cloak(&mut cloth, &rig, &mot);
            for leg in rig.legs {
                // Intersect the view segment to the gilt cuff with each
                // triangle. A narrow rear gap must stay open as the cloth moves.
                let ankle = leg.ankle.lerp(leg.knee, 0.06);
                visible += usize::from(in_sight(eye, ankle, &cloth));
            }
        }
        assert!(
            visible >= 56,
            "only {visible}/64 clear views at {speed} m/s"
        );
    }
}

pub(super) fn in_sight(eye: Vec3, point: Vec3, mesh: &Mesh) -> bool {
    let ray = eye - point;
    !mesh.vertices.chunks_exact(3).any(|tri| {
        let [a, b, c] = [0, 1, 2].map(|i| Vec3::from(tri[i].position) - point);
        let normal = (b - a).cross(c - a);
        let t = normal.dot(a) / normal.dot(ray);
        if !(0. ..1.).contains(&t) {
            return false;
        }
        let side = |a: Vec3, b: Vec3| normal.dot((b - a).cross(ray * t - a));
        side(a, b) >= 0. && side(b, c) >= 0. && side(c, a) >= 0.
    })
}

#[test]
fn the_nape_and_three_lamps_remain_visible_as_the_flock_banks() {
    use crate::flight::camera::Camera;
    use cf_gameplay::flight::{Court, Pose as FlightPose};
    let mut cloak = Mesh::default();
    for pitch in [0., -0.5, 0.5] {
        for bank in [-0.68, 0., 0.68] {
            let state = FlightPose {
                feet: Vec3::new(0., 3., 5.),
                velocity: Vec3::NEG_Z * 17.,
                airborne: 1.,
                scatter: 1.,
                pitch,
                bank,
                ..FlightPose::default()
            };
            let mut camera = Camera::default();
            camera.elevation = -pitch;
            let eye = camera
                .update(state, &Court::default(), 16. / 9., DT, false)
                .eye;
            let mut clear = [0; 4];
            for i in 0..16 {
                let pose = Pose {
                    feet: state.feet,
                    speed: 17.,
                    pitch,
                    bank,
                    time: i as f32 / 16.,
                    scatter: 1.,
                    airborne: 1.,
                    ..sample()
                };
                let mot = Motion::from_pose(&pose);
                let rig = build_rig(&pose, &mot);
                cloak.vertices.clear();
                draw_cloak(&mut cloak, &rig, &mot);
                let nape = rig.mask.point(Vec3::Z * 0.131);
                clear[3] += usize::from(in_sight(eye, nape, &cloak));
                for (index, angle) in LAMP_ANGLES.into_iter().enumerate() {
                    clear[index] +=
                        usize::from(in_sight(eye, lamp_center(rig.mask, &mot, angle), &cloak));
                }
            }
            assert!(
                clear.iter().all(|&n| n >= 14),
                "at {pitch} pitch and {bank} bank: {clear:?} of 16"
            );
        }
    }
}

#[test]
fn the_outer_hem_covers_the_folding_boot_then_yields_to_the_running_step() {
    let mut cloth = Mesh::default();
    for stride in [0., PI] {
        for scatter in [0.50, 0.62, 0.70, 0.] {
            let pose = Pose {
                stride,
                feet: Vec3::Y * scatter,
                scatter,
                airborne: scatter,
                ..sample()
            };
            let mot = Motion::from_pose(&pose);
            let rig = build_rig(&pose, &mot);
            cloth.vertices.clear();
            draw_cloak(&mut cloth, &rig, &mot);
            let eye = pose.feet + Vec3::new(0., 2.15, 5.14);
            for leg in rig.legs {
                let clear = in_sight(eye, leg.ankle, &cloth);
                assert_eq!(
                    clear,
                    scatter == 0.,
                    "at {scatter} with ankle {}",
                    leg.ankle
                );
            }
        }
    }
}

#[test]
fn a_diving_return_keeps_the_wrists_and_tail_on_one_arc() {
    use cf_gameplay::flight::Court;
    // One early landing and one recall as the mask reaches the paving.
    for (yaw, lift, recall, early) in [(-2.3, 0.5, 43, true), (2.8, 1., 61, false)] {
        let mut g = Flight::at(22. * Vec3::Z, 0., Court { solids: vec![] });
        let mut last = Mesh::default();
        let mut mesh = Mesh::default();
        let mut previous = None::<Rig>;
        let mut checked = 0;
        for _ in 0..16 {
            g.step(walking());
        }
        for tick in 0..=recall + 12 {
            g.step(Input {
                movement: Vec2::Y,
                yaw: if (4..39).contains(&tick) { yaw } else { 0. },
                lift: match tick {
                    0..=20 => lift,
                    21..=37 => 0.,
                    _ => -lift,
                },
                launch: tick == 0,
                impulse: if tick == 0 {
                    Impulse::Launch(1.)
                } else {
                    Impulse::None
                },
                held: tick < recall,
                land: early && tick == recall,
                ..Input::default()
            });
            if tick + 1 < recall {
                continue;
            }
            let mut pose = costume(&g);
            // Ignore travel over the stones. Keep the full vertical drop.
            pose.feet = Vec3::Y * pose.feet.y;
            let motion = Motion::from_pose(&pose);
            let rig = build_rig(&pose, &motion);
            mesh.vertices.clear();
            plumage::train(&mut mesh, &rig, &motion);
            if let Some(prior) = previous {
                for (a, b) in rig.arms.into_iter().zip(prior.arms) {
                    let jump = a.wrist.distance(b.wrist);
                    assert!(jump < 0.30, "wrist jumped {jump} m at {tick}");
                }
                for (a, b) in mesh.vertices.iter().zip(&last.vertices) {
                    let jump = Vec3::from(a.position).distance(Vec3::from(b.position));
                    assert!(jump < 0.55, "tail jumped {jump} m at {tick}");
                    checked += 1;
                }
            }
            previous = Some(rig);
            std::mem::swap(&mut mesh, &mut last);
        }
        assert!(g.grounded() && checked > 0);
    }
}
