//! Rehearse contacts on the same fixed ticks and interpolated redraws as play.
use super::{tests::sample, *};
use cf_gameplay::flight::{
    Court, DT, FLOAT_HEIGHT, Flight, Impulse, Input, Pose as State, ceremony::rehearsal::DuelReel,
    journey::Journey,
};
use glam::{Vec2, vec3};

fn costume(p: State, stance: Stance) -> Pose {
    Pose {
        feet: p.feet,
        yaw: p.yaw,
        pitch: p.pitch,
        bank: p.bank,
        stride: p.stride,
        speed: p.gait_speed,
        airborne: p.airborne,
        landing: p.landing,
        scatter: p.scatter,
        time: p.time,
        stance,
        ..sample()
    }
}

fn rig(p: Pose) -> Rig {
    build_rig(&p, &Motion::from_pose(&p))
}

fn ball(p: Pose, leg: Leg) -> Vec3 {
    leg.ankle
        + Quat::from_rotation_y(p.yaw + leg.yaw) * Quat::from_rotation_x(leg.pitch) * gait::BALL
}

#[test]
fn the_boot_stays_on_one_tile_through_a_turn_and_a_change_of_pace() {
    let mut game = Flight::default();
    let mut stance = Stance::default();
    let mut plant = None;
    let mut samples = 0;
    for tick in 0..310 {
        let turn = plant.is_some();
        let e = game.step(Input {
            movement: Vec2::Y * if turn { 0.45 } else { 0.18 },
            yaw: if turn { 0.21 } else { 0. },
            ..Input::default()
        });
        stance.observe(game.pose, e);
        let p = costume(game.pose, stance);
        if e.step && tick > 120 && !turn {
            let i = usize::from(p.stride.cos() > 0.);
            let shoe = rig(p).legs[i];
            plant = Some((tick, i, ball(p, shoe), shoe.ankle));
        }
        if let Some((start, i, toe, heel)) = plant {
            if tick - start > 10 {
                break;
            }
            let leg = rig(p).legs[i];
            let slip = ball(p, leg).distance(toe).max(leg.ankle.distance(heel));
            assert!(
                slip < 0.003,
                "slide {slip} m, {} ticks after planting",
                tick - start
            );
            samples += 1;
        }
    }
    assert_eq!(samples, 11);
}

#[test]
fn a_moving_float_carries_the_planted_boot_between_redraws() {
    let mut game = Flight::at(
        vec3(-2., FLOAT_HEIGHT, 0.),
        -PI * 0.5,
        Court { solids: vec![] },
    );
    let mut stance = Stance::default();
    let mut plant = None;
    let mut samples = 0;
    for tick in 0..240 {
        let drift = Vec3::X * 1.5 * DT;
        let platform = drift * tick as f32;
        game.set_float(Some(platform));
        let e = game.step(Input {
            movement: Vec2::X * 0.18,
            ..Input::default()
        });
        stance.observe(game.pose, e);
        if tick > 80 && e.step && plant.is_none() {
            let p = costume(game.pose, stance);
            let i = usize::from(p.stride.cos() > 0.);
            plant = Some((tick, i, ball(p, rig(p).legs[i]) - platform));
        }
        if let Some((start, i, at)) = plant {
            if tick == start {
                continue;
            }
            if tick - start > 24 {
                break;
            }
            for alpha in [0., 0.25, 0.6, 1.] {
                let p = costume(game.interpolated(alpha), stance);
                let actual = ball(p, rig(p).legs[i]);
                let platform = platform - drift * (1. - alpha);
                let slip = (actual - platform).distance(at);
                assert!(slip < 0.003, "deck drift {slip} at tick {tick} + {alpha}");
                samples += 1;
            }
        }
    }
    assert_eq!(samples, 96);
}

#[test]
fn knees_keep_their_flex_and_boots_clear_the_ground_through_a_banked_sprint() {
    for bank in [-0.25, 0., 0.25] {
        for velocity in 0..=50 {
            let speed = velocity as f32 * 0.2;
            for step in 0..120 {
                let p = Pose {
                    speed,
                    bank,
                    stride: step as f32 * TAU / 120.,
                    ..sample()
                };
                for leg in rig(p).legs {
                    let length = leg.ankle.distance(leg.knee);
                    assert!(
                        (length - 0.452).abs() < 0.001,
                        "calf {length} at {speed} m/s, step {step}"
                    );
                    let boot = Quat::from_rotation_x(leg.pitch);
                    for edge in [
                        gait::BALL,
                        vec3(0., -0.082, 0.062),
                        vec3(0., -0.052, -0.175),
                    ] {
                        let clearance = leg.ankle.y + (boot * edge).y;
                        assert!(
                            clearance > 0.0001,
                            "sole {clearance} at {speed} m/s, step {step}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn a_planted_leg_releases_continuously_on_takeoff() {
    for delay in 0..=60 {
        let mut game = Flight::default();
        let mut stance = Stance::default();
        let mut prior = None::<Rig>;
        for n in 0..delay + 36 {
            let e = game.step(Input {
                launch: n == delay,
                held: n >= delay,
                movement: Vec2::Y,
                impulse: if n == delay {
                    Impulse::Launch(1.)
                } else {
                    Impulse::None
                },
                ..Input::default()
            });
            stance.observe(game.pose, e);
            let p = costume(game.pose, stance);
            let wind = (1. - (n - delay).max(0) as f32 * DT / 0.1).max(0.);
            let rig = build_rig(&p, &Motion::prepared(&p, wind, game.pulse()));
            let size = rig.pelvis.scale;
            if size > 0.1 {
                for (i, leg) in rig.legs.into_iter().enumerate() {
                    let length = leg.knee.distance(leg.ankle) / size;
                    assert!(
                        (length - 0.452).abs() < 0.002,
                        "calf {length} at {n}, launch {delay}"
                    );
                    if let Some(last) = prior {
                        let ankle = leg.ankle - p.feet;
                        let before = last.legs[i].ankle - last.yaw_frame.origin;
                        let jump = ankle.distance(before);
                        assert!(jump < 0.19, "ankle jump {jump} at {n}, launch {delay}");
                    }
                }
            }
            prior = Some(rig);
        }
    }
}

#[test]
fn a_quick_launch_draws_out_the_silk_without_snapping_the_tips() {
    let mut game = Flight::default();
    let mut stance = Stance::default();
    let mut previous = Mesh::default();
    let mut now = Mesh::default();
    for n in 0..50 {
        let e = game.step(Input {
            launch: n == 4,
            held: n >= 4,
            movement: if n >= 4 { Vec2::Y } else { Vec2::ZERO },
            impulse: if n == 4 {
                Impulse::Launch(0.)
            } else {
                Impulse::None
            },
            ..Input::default()
        });
        stance.observe(game.pose, e);
        let p = costume(game.pose, stance);
        let m = Motion::prepared(&p, 0., game.pulse());
        let r = build_rig(&p, &m);
        now.vertices.clear();
        for side in [-1., 1.] {
            let root = Wing {
                frame: r.mantle,
                side,
                mot: &m,
            }
            .clasp();
            silk(&mut now, &r, &m, root, side, true);
        }
        assert!(!now.vertices.is_empty());
        if n > 0 {
            assert_eq!(now.vertices.len(), previous.vertices.len());
        }
        for v in &mut now.vertices {
            let local = Vec3::from(v.position) - r.mask.origin;
            v.position = local.into();
        }
        let jump = now
            .vertices
            .iter()
            .zip(&previous.vertices)
            .map(|(a, b)| Vec3::from(a.position).distance(Vec3::from(b.position)))
            .fold(0., f32::max);
        assert!(jump < 0.32, "silk tip jumped {jump} at {n}");
        std::mem::swap(&mut now, &mut previous);
    }
}

#[test]
fn mask_and_coat_follow_the_transfer_of_weight() {
    let step = |stride| {
        rig(Pose {
            speed: 1.59,
            stride,
            ..sample()
        })
    };
    let a = step(0.5);
    let b = step(0.5 + PI);
    assert!(a.mask.rot.angle_between(b.mask.rot) > 0.016);
    assert!((a.mantle.dir(Vec3::X).y - b.mantle.dir(Vec3::X).y).abs() > 0.03);
}

#[test]
fn a_confirmed_check_drops_the_near_cuff_and_carries_it_into_the_next_launch() {
    let (progress, ticks) = DuelReel::Check.start();
    let (mut night, mut game) = Journey::resume(progress);
    let mut stance = Stance::default();
    let mut contacts = 0;
    let mut poses = 0;
    let mut carried = false;
    for tick in 0..ticks {
        let (input, strike) = DuelReel::Check.input(tick, &night, &game);
        let result = night.step(&mut game, input, strike);
        stance.observe(game.pose, result.flight);
        contacts += u8::from(result.bell.check);
        let response = Response::from_journey(Some(&night));
        if result.flight.split {
            carried = response.cast(-1.).max(response.cast(1.)) > 0.7;
        }
        let age = night.ox.as_ref().map_or(f32::INFINITY, |ox| ox.check_age());
        if (0.075..0.095).contains(&age) {
            let hand = night.ox.as_ref().map_or(0., |ox| ox.check_hand());
            assert!(
                response.cast(hand) > 0.65 && response.cast(-hand) == 0.,
                "tick {tick} {response:?}"
            );
            let p = costume(game.pose, stance);
            let plain = rig(p);
            let cast = rig(Pose { response, ..p });
            let arm = cast.arms[usize::from(hand > 0.)];
            assert!(cast.pelvis.origin.y < plain.pelvis.origin.y - 0.068);
            assert!(arm.wrist.y < arm.shoulder.y - 0.145);
            assert!(arm.wrist.distance(arm.shoulder) > 0.48);
            for (a, b) in cast.legs.into_iter().zip(plain.legs) {
                assert!(a.ankle.distance(b.ankle) < 0.001);
            }
            poses += 1;
        } else if contacts == 0 || age > 0.4 {
            assert_eq!(response, Response::default());
        }
    }
    assert_eq!(contacts, 1);
    assert!(poses >= 2);
    assert!(carried);
}

#[cfg(feature = "dev-viewer")]
#[test]
fn seeking_back_rebuilds_the_same_stance_and_sleeve() -> Result<(), &'static str> {
    #[cfg(feature = "dev-viewer")]
    use crate::flight::inspect::Subject;
    use crate::flight::session::Session;
    use winit::keyboard::KeyCode;
    let mut host = Session::default();
    host.key(KeyCode::KeyI, true);
    let viewer = host.inspect.as_mut().ok_or("missing viewer")?;
    viewer.select(Subject::Sleeve);
    let mut frame = |tick| -> Result<_, &'static str> {
        viewer.seek(tick);
        let replay = viewer.replay().ok_or("missing sleeve study")?;
        let p = Pose {
            response: Response::from_journey(replay.night.as_ref()),
            ..costume(viewer.pose(), replay.wake.stance)
        };
        let r = rig(p);
        Ok((
            r.legs.map(|leg| ball(p, leg)),
            r.arms.map(|arm| arm.wrist),
            r.mask.origin,
        ))
    };
    let stride = frame(131)?;
    let strike = frame(196)?;
    let flight = frame(207)?;
    assert_ne!(strike, flight);
    assert_eq!(frame(131)?, stride);
    assert_eq!(frame(196)?, strike);
    assert_eq!(frame(207)?, flight);
    Ok(())
}

#[test]
fn a_side_exit_turns_the_hips_and_lifts_the_planted_boot_before_it_slides() {
    for early in [true, false] {
        for side in [-1., 1.] {
            let mut game = Flight::default();
            let mut stance = Stance::default();
            let contact = if early { 59 } else { 104 };
            let mut plant = Vec3::ZERO;
            for t in 0..=contact + 9 {
                let e = game.step(Input {
                    launch: t == 0,
                    held: t < 54,
                    land: early && t == 54,
                    movement: if t < contact { Vec2::Y } else { Vec2::X * side },
                    ..Input::default()
                });
                stance.observe(game.pose, e);
                if t < contact {
                    continue;
                }
                let p = costume(game.pose, stance);
                let body = rig(p);
                let shoe = ball(p, body.legs[1]);
                if t == contact {
                    assert!(e.impact > 0. && shoe.y < 0.004);
                    plant = shoe;
                }
                if t <= contact + 4 || shoe.y < 0.006 {
                    let slip = shoe.distance(plant);
                    assert!(
                        slip < 0.009,
                        "boot slipped {slip} m after {} steps",
                        t - contact
                    );
                }
                if t == contact + 6 {
                    let exit = body.yaw_frame.dir(Vec3::X) * side;
                    let lead = body.pelvis.dir(Vec3::NEG_Z).dot(exit);
                    let drag = body.mantle.dir(Vec3::NEG_Z).dot(exit);
                    assert!(
                        lead > 0.05 && drag < -0.015,
                        "hip {lead}, cloth {drag} on side {side}"
                    );
                }
            }
        }
    }
}

#[test]
fn a_heavy_landing_lifts_the_hem_after_the_knees_take_the_weight() {
    let mut stance = Stance::default();
    stance.observe(
        State {
            time: 1.,
            ..State::default()
        },
        cf_gameplay::flight::Events {
            impact: 1.,
            ..Default::default()
        },
    );
    let hem = |age: f32, landing| {
        let at = |stance, landing| {
            let p = Pose {
                time: 1. + age,
                stance,
                landing,
                ..sample()
            };
            let mot = Motion::from_pose(&p);
            Wing {
                mot: &mot,
                frame: Frame::new(Vec3::Y * 1.4, Quat::IDENTITY),
                side: 1.,
            }
            .point(0.6, 1., 0.)
        };
        at(stance, landing) - at(Stance::default(), 0.)
    };
    let load = hem(0.05, 1.);
    let trail = hem(0.11, 0.76);
    assert!(
        trail.y > load.y + 0.05 && trail.z > 0.055,
        "load {load}, trail {trail}"
    );
    assert!(hem(0.32, 0.).length() < 0.001);
}
