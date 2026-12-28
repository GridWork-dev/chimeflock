//! Reversals at the mouth of a passage are hardest while the airborne
//! mask reforms and its line of sight rises relative to the feet.
use super::{FADE_HEIGHT, View};
use crate::flight::{input::Action, session::Session};
use cf_gameplay::flight::{
    Flight, HZ,
    ceremony::Lesson,
    journey::{CANOPY, Place, Progress},
};
use glam::{Vec2, Vec3, vec2, vec3};
use winit::keyboard::KeyCode as Key;

// Ease a mouse stroke over a fixed number of 120 Hz input samples.
fn ease(i: i32, samples: i32) -> f32 {
    let f = (i as f32 / samples as f32).clamp(0., 1.);
    f * f * (3. - 2. * f)
}

fn stroke(t: i32, samples: i32) -> f32 {
    ease(t + 1, samples) - ease(t, samples)
}

#[derive(Debug, Default)]
struct Peak {
    excess_turn: f32,
    eye: f32,
    mask: f32,
}

fn reverse(
    place: Place,
    pitch_counts: f32,
    yaw_degrees: f32,
    start: i32,
    duration: i32,
    steady: bool,
) -> Result<Peak, &'static str> {
    let mut s = Session::default();
    let won = matches!(place, Place::Garden | Place::Canal);
    s.resume_journey(Progress {
        place,
        fitted: true,
        through: won,
        wins: u16::from(won),
        lesson: if won { Lesson::Final } else { Lesson::Charge },
        ..Progress::default()
    });
    s.options.steady = steady;
    s.key(Key::ShiftLeft, true);
    s.key(Key::ShiftLeft, false);
    let mut prev = None::<(View, Vec2)>;
    let mut peak = Peak::default();
    for t in 0..start + duration + 110 {
        let input = vec2(
            yaw_degrees.to_radians() * stroke(t - start, duration),
            0.00255 * pitch_counts * (stroke(t, 30) - stroke(t - start - duration / 3, 30)),
        );
        s.mouse_look(input, 0.);
        if t == start + 20 {
            s.queue(Action::RightMouse(true), 0.);
            s.queue(Action::RightMouse(false), 0.);
        }
        let (p, v) = s.advance(1. / f64::from(HZ), 1.6, |_, _, _| {});
        if t == start {
            assert!(s.game.slipping(), "turn began before takeoff in {place:?}");
        }
        let mask = p.feet + Vec3::Y * (1.60 - 0.58 * p.scatter);
        let uv = v.project(mask).ok_or("mask behind the camera")?;
        let court = &s.night.as_ref().ok_or("left the district")?.scenery;
        assert!(
            v.matrix().is_finite() && uv.min_element() > 0.15 && uv.max_element() < 0.85,
            "mask at {uv:?} in {place:?} on tick {t}"
        );
        let anchor = p.feet + Vec3::Y * FADE_HEIGHT;
        assert!(v.eye.distance(anchor) >= 1.57);
        assert!(court.camera_limit(anchor, v.eye, 0.18) > 0.999);
        assert!(court.camera_limit(mask, v.eye, 0.13) > 0.999);
        if let Some((last, old)) = prev {
            let turn = (v.aim - v.eye).angle_between(last.aim - last.eye);
            peak.excess_turn = peak.excess_turn.max((turn - input.length()).to_degrees());
            peak.eye = peak.eye.max(v.eye.distance(last.eye));
            peak.mask = peak.mask.max(uv.distance(old));
        }
        prev = Some((v, uv));
    }
    assert!(s.game.grounded() && s.game.home() == 3);
    Ok(peak)
}

#[test]
fn a_bridge_reversal_holds_one_side_until_the_mask_clears() -> Result<(), &'static str> {
    for steady in [false, true] {
        for yaw in [165., -165.] {
            for start in [180, 153, 134] {
                let peak = reverse(Place::Canal, -80., yaw, start, 48, steady)?;
                assert!(
                    peak.excess_turn < 6. && peak.eye < 0.8 && peak.mask < 0.06,
                    "bridge {start}, {steady}, {yaw}, {peak:?}"
                );
            }
        }
    }
    Ok(())
}

#[test]
fn sweeping_past_a_post_does_not_teleport_the_eye() -> Result<(), &'static str> {
    for steady in [false, true] {
        for (place, pitch, yaw, start) in [
            (Place::Garden, -80., 165., 108),
            (Place::Garden, -80., 100., 108),
            (Place::Aviary, -110., 100., 153),
            (Place::Aviary, -80., 165., 224),
        ] {
            let peak = reverse(place, pitch, yaw, start, 48, steady)?;
            assert!(
                peak.excess_turn < 6. && peak.eye < 0.8 && peak.mask < 0.06,
                "{place:?}, {start}, {steady}, {yaw}, {peak:?}"
            );
        }
    }
    Ok(())
}

#[test]
fn a_fast_reversal_leaves_room_for_the_first_stride() -> Result<(), &'static str> {
    for (place, pitch, yaw, start) in [
        (Place::Canal, -80., 165., 122),
        (Place::Garden, -92., -165., 108),
    ] {
        let peak = reverse(place, pitch, yaw, start, 32, false)?;
        assert!(
            peak.excess_turn < 7. && peak.eye < 1.1 && peak.mask < 0.06,
            "{place:?}, {peak:?}"
        );
    }
    Ok(())
}

#[test]
fn a_low_canal_pier_keeps_the_mask_in_view_until_the_arm_clears() {
    use super::{Camera, Pose};
    use std::f32::consts::FRAC_PI_2;

    let court = Place::Canal.court();
    for side in [-1., 1.] {
        for steady in [true, false] {
            // There is too little room between deck and water to go above
            // or below the mask. Only a sideways arm can stay outside it.
            let yaw = side * FRAC_PI_2;
            let mut camera = Camera {
                yaw,
                elevation: 0.,
                ..Camera::default()
            };
            let mut p = Pose {
                feet: vec3(side * 4.77, 0.5, 0.),
                scatter: 1.,
                ..Pose::default()
            };
            let dt = 1. / HZ;
            let mut last = camera.update(p, &court, 1.6, dt, steady);
            super::assert_framed(last, p, &court);
            for t in 0..210 {
                p.velocity.x = if (36..142).contains(&t) {
                    -side * 8.
                } else {
                    0.
                };
                // A small rise and drop past the low ceiling can reopen
                // and close the vertical route before we leave the pier.
                p.velocity.y = match t {
                    8..20 => 3.,
                    20..32 => -3.,
                    _ => 0.,
                };
                p.feet += p.velocity * dt;
                let view = camera.update(p, &court, 1.6, dt, steady);
                super::assert_framed(view, p, &court);
                let turn = (last.aim - last.eye).angle_between(view.aim - view.eye);
                assert!(turn < 0.16, "side {side} at {t}, turn {turn}");
                assert!(view.eye.distance(last.eye) < 0.45, "cut on frame {t}");
                assert_eq!((camera.yaw, camera.elevation), (yaw, 0.));
                last = view;
            }
            assert!((last.aim - last.eye).x * side < -0.99);
            assert!(last.eye.distance(p.center()) > 5.);
        }
    }
}

#[test]
fn the_eye_follows_the_chosen_pitch_when_a_short_arm_fits() {
    use super::{Camera, Pose};
    use glam::Quat;
    use std::f32::consts::PI;

    let court = Place::Canal.court();
    for (height, elevation, start, turn) in [
        (1.8, -0.8, 45., -85.),
        (1.4, 0.8, 180., 85.),
        (1., 0.8, 180., -85.),
    ] {
        let p = Pose {
            feet: vec3(2.25, height, 2.22),
            scatter: 1.,
            ..Pose::default()
        };
        let mut camera = Camera {
            yaw: start * PI / 180.,
            elevation,
            ..Camera::default()
        };
        let mut view = camera.update(p, &court, 1.6, 1. / 60., true);
        for t in 0..102 {
            camera.turn(vec2(turn * PI / 180. * stroke(t, 24), 0.));
            view = camera.update(p, &court, 1.6, 1. / 60., true);
        }
        let dir =
            Quat::from_rotation_y(camera.yaw) * Quat::from_rotation_x(-elevation) * Vec3::NEG_Z;
        let origin = p.feet + Vec3::Y * FADE_HEIGHT;
        assert!(court.camera_limit(origin, origin - dir * 1.7, 0.2) >= 1.);
        let delta = dir.angle_between(view.aim - view.eye).to_degrees();
        assert!(
            delta < 5.,
            "still facing away from the open path by {delta} degrees"
        );
    }
}

#[test]
fn aiming_at_the_high_gate_keeps_it_above_the_cloak_during_a_draw() -> Result<(), &'static str> {
    for distance in [5.18, 3.35, 9.5] {
        for steady in [false, true] {
            let mut s = Session::default();
            s.options.steady = steady;
            s.camera.distance = distance;
            s.start_run(Place::Street);
            let target = s.run.as_ref().ok_or("Lost roof ring")?.target();
            let line = target - s.game.pose.center();
            let pitch = (-line.y).atan2(line.with_y(0.).length());
            s.key(Key::ShiftLeft, true);
            for t in 0..84 {
                s.mouse_look(vec2(0., pitch * stroke(t, 24)), 0.);
                s.advance(1. / f64::from(HZ), 1.6, |_, _, _| {});
            }
            let (p, view) = s.advance(0., 1.6, |_, _, _| {});
            assert!(s.gesture.charging() && s.gesture.wind >= 1.);
            assert!((s.camera.elevation - pitch).abs() < 0.001);
            let height = |at| view.project(at).map(|v| v.y).ok_or("Gate left the view");
            let rim = Vec3::Y * cf_gameplay::flight::HOOP_RADIUS;
            let top = height(target + rim)?;
            let base = height(target - rim)?;
            let crown = height(p.feet + Vec3::Y * 2.)?;
            assert!(
                top > 0. && base + 0.025 < crown,
                "{steady} {distance} m, pitch {pitch}, top {top}, base {base}, crown {crown}, eye {:?}",
                view.eye
            );
            super::assert_framed(view, p, &s.night.as_ref().ok_or("missing court")?.scenery);
            s.key(Key::ShiftLeft, false);
            let mut last = view;
            for _ in 0..60 {
                let (_, next) = s.advance(1. / f64::from(HZ), 1.6, |_, _, _| {});
                let turn = (next.aim - next.eye)
                    .angle_between(last.aim - last.eye)
                    .to_degrees();
                assert!(turn < 3., "view jumped {turn} degrees on launch");
                last = next;
            }
            assert!(s.game.pose.feet.y > 3.);
        }
    }
    Ok(())
}

#[test]
fn the_first_roof_ring_can_be_centered_without_a_vertical_launch() -> Result<(), &'static str> {
    // Guide the mouse by the position on the lens alone, with no knowledge
    // of the route angle or the lift curve used by the pilot.
    for distance in [3.35, 5.18, 9.5] {
        let mut s = Session::default();
        s.camera.distance = distance;
        s.start_run(Place::Street);
        let gate = s.run.as_ref().ok_or("no roof run")?.target();
        s.key(Key::ShiftLeft, true);
        let step = 1. / f64::from(HZ);
        let mut last = s.advance(step, 1.6, |_, _, _| {}).1;
        for _ in 0..100 {
            let offset = last.project(gate).ok_or("roof gate behind the lens")?.y - 0.5;
            s.mouse_look(vec2(0., (offset * 0.17).clamp(-0.032, 0.032)), 0.);
            last = s.advance(step, 1.6, |_, _, _| {}).1;
        }
        let center = last.project(gate).ok_or("lost roof gate")?;
        assert!(
            (center.y - 0.5).abs() < 0.008 && s.camera.elevation > -0.62,
            "ring at {center} on a {distance} m arm, pitch {}",
            s.camera.elevation
        );
        s.key(Key::ShiftLeft, false);
        for tick in 0..60 {
            let (p, v) = s.advance(step, 1.6, |_, _, _| {});
            let turn = (last.aim - last.eye)
                .angle_between(v.aim - v.eye)
                .to_degrees();
            assert!(turn < 3., "{distance} m arm turned {turn}° at {tick}");
            super::assert_framed(v, p, &s.night.as_ref().ok_or("lost street")?.scenery);
            last = v;
        }
        assert!(s.game.pose.horizontal_speed() > 18. && s.game.pose.feet.y > 3.);
    }
    Ok(())
}

fn platforms() -> [(Place, Vec3, f32); 2] {
    [
        (
            Place::Street,
            vec3(CANOPY.center().x, CANOPY.max.y, CANOPY.min.z + 1.8),
            0.,
        ),
        (
            Place::Canal,
            vec3(0., 4.10, 0.),
            std::f32::consts::FRAC_PI_2,
        ),
    ]
}

#[test]
fn drawing_upward_keeps_room_on_the_canopy_and_bridge() {
    for (place, feet, yaw) in platforms() {
        let mut s = Session::default();
        s.start_run(place);
        let court = place.court();
        s.game = Flight::at(feet, yaw, court.clone());
        s.camera.yaw = yaw;
        s.camera.elevation = 0.;
        s.key(Key::ShiftLeft, true);
        for t in 0..90 {
            s.mouse_look(vec2(0., -0.79 * stroke(t, 42)), 0.);
            let (p, v) = s.advance(1. / f64::from(HZ), 1.6, |_, _, _| {});
            let gap = v.eye.distance(p.center());
            assert!(gap > 3.9, "{place:?} draw closed to {gap} m on {t}");
            super::assert_framed(v, p, &court);
            if t > 45 {
                let up = (v.aim - v.eye).y.asin().to_degrees();
                assert!(up > 24., "{place:?} had only {up} degrees of look up");
            }
        }
        assert!(s.gesture.charging() && s.game.grounded());
    }
}

#[test]
fn the_steepest_draw_gives_way_to_flight_without_a_pitch_cut() {
    for (place, feet, yaw) in platforms() {
        for distance in [3.35, 5.18, 9.5] {
            let mut s = Session::default();
            s.start_run(place);
            let court = place.court();
            s.game = Flight::at(feet, yaw, court.clone());
            s.camera.yaw = yaw;
            s.camera.distance = distance;
            s.camera.elevation = -1.11;
            s.key(Key::ShiftLeft, true);
            let step = 1. / f64::from(HZ);
            let mut last = s.advance(step, 1.6, |_, _, _| {}).1;
            for _ in 0..60 {
                last = s.advance(step, 1.6, |_, _, _| {}).1;
            }
            let up = (last.aim - last.eye).y.asin().to_degrees();
            assert!(up > 29., "{place:?} maximum upward draw gave {up}°");
            s.key(Key::ShiftLeft, false);
            for t in 0..75 {
                let (p, v) = s.advance(step, 1.6, |_, _, _| {});
                super::assert_framed(v, p, &court);
                let turn = (last.aim - last.eye)
                    .angle_between(v.aim - v.eye)
                    .to_degrees();
                let jump = v.eye.distance(last.eye);
                assert!(
                    turn < 3. && jump < 0.8,
                    "{place:?} {distance} m arm rotated {turn}° and moved {jump} m on {t}"
                );
                last = v;
            }
        }
    }
}

#[test]
fn leveling_out_of_a_diving_recall_respects_the_landing_surface() -> Result<(), &'static str> {
    for (place, feet, yaw) in platforms() {
        let mut s = Session::default();
        s.start_run(place);
        let court = place.court();
        let from = feet + Vec3::Y * 4. + glam::Quat::from_rotation_y(yaw) * Vec3::Z * 5.1;
        s.game = Flight::at(from, yaw, court.clone());
        s.camera.yaw = yaw;
        s.camera.elevation = 0.86;
        s.key(Key::ShiftLeft, true);
        s.key(Key::ShiftLeft, false);
        let mut called = None;
        let mut last = None::<View>;
        for t in 0..105 {
            if called.is_none() && s.game.pose.feet.y < feet.y + 2.1 {
                assert!(s.game.slipping() && s.game.pose.velocity.y < -9.);
                s.queue(Action::Recall, 0.);
                called = Some(t);
            }
            if let Some(start) = called {
                s.mouse_look(vec2(0., -0.91 * stroke(t - start, 34)), 0.);
            }
            let (p, v) = s.advance(1. / f64::from(HZ), 1.6, |_, _, _| {});
            super::assert_framed(v, p, &court);
            if let Some(prev) = last {
                let motion = v.eye.distance(prev.eye);
                assert!(motion < 0.8, "{place:?} eye jumped {motion} m at {t}");
            }
            let gap = v.eye.distance(p.center());
            assert!(
                gap > 3.9,
                "{place:?} return closed to {gap} m on {t} at {:?}",
                p.feet
            );
            last = Some(v);
        }
        called.ok_or("no recall on approach")?;
        assert!(
            s.game.grounded() && s.game.home() == 3 && (s.game.pose.feet.y - feet.y).abs() < 0.001,
            "{place:?} missed the landing at {:?}",
            s.game.pose.feet
        );
    }
    Ok(())
}

#[test]
fn diving_beside_the_bridge_lamp_does_not_cut_through_the_turn() -> Result<(), &'static str> {
    for side in [-1., 1.] {
        let mut s = Session::default();
        s.resume_journey(Progress {
            place: Place::Canal,
            fitted: true,
            through: true,
            wins: 1,
            lesson: Lesson::Final,
            ..Progress::default()
        });
        s.key(Key::ShiftLeft, true);
        s.key(Key::ShiftLeft, false);
        let mut previous = None::<(View, Vec2)>;
        let mut peak = Peak::default();
        for t in 0..300 {
            // Ease up and out over the rail, pitch down past the post,
            // then recall and keep forward held through the landing.
            let input = vec2(
                side * 0.15 * stroke(t, 32),
                -0.34 * stroke(t, 33) + 1.32 * stroke(t - 178, 22),
            );
            s.mouse_look(input, 0.);
            if t == 206 {
                s.queue(Action::Recall, 0.);
                s.key(Key::KeyW, true);
            }
            let (p, v) = s.advance(1. / f64::from(HZ), 1.6, |_, _, _| {});
            let court = &s.night.as_ref().ok_or("missing canal")?.scenery;
            super::assert_framed(v, p, court);
            let mask = p.feet + Vec3::Y * (1.60 - 0.58 * p.scatter);
            let uv = v.project(mask).ok_or("lost mask")?;
            let anchor = p.feet + Vec3::Y * FADE_HEIGHT;
            assert!(court.camera_limit(anchor, v.eye, 0.18) > 0.999);
            if t == 178 {
                assert!(p.feet.y > 5.8 && p.feet.x.abs() > 6.4 && p.feet.z.abs() < 1.);
            }
            if let Some((last, old)) = previous {
                let turn = (v.aim - v.eye).angle_between(last.aim - last.eye);
                peak.excess_turn = peak.excess_turn.max((turn - input.length()).to_degrees());
                peak.eye = peak.eye.max(v.eye.distance(last.eye));
                peak.mask = peak.mask.max(uv.distance(old));
            }
            previous = Some((v, uv));
        }

        assert!(
            peak.eye < 0.8 && peak.mask < 0.06 && peak.excess_turn < 6.,
            "{side} {peak:?}"
        );
        assert!(s.game.grounded() && s.game.home() == 3 && s.game.pose.horizontal_speed() > 8.);
        assert!((s.camera.elevation - 1.107).abs() < 0.001);
        assert!((s.camera.yaw + 0.15 * side).abs() < 0.001);
    }
    Ok(())
}

fn recover_orbit(
    feet: Vec3,
    elevation: f32,
    start: f32,
    turn: f32,
    finish_pitch: f32,
) -> Result<(), &'static str> {
    use super::{Camera, Pose};
    use glam::Quat;

    let court = Place::Canal.court();
    let p = Pose {
        feet,
        scatter: 1.,
        ..Pose::default()
    };
    let anchor = feet + Vec3::Y * FADE_HEIGHT;
    for steady in [true, false] {
        for (hz, samples) in [(60, 23), (30, 12)] {
            let dt = 1. / hz as f32;
            let scale = 60. * dt;
            let mut camera = Camera {
                yaw: start.to_radians(),
                elevation,
                ..Camera::default()
            };
            let mut last = camera.update(p, &court, 1.6, dt, steady);
            for _ in 0..hz * 11 / 30 {
                last = camera.update(p, &court, 1.6, dt, steady);
            }
            for t in 0..hz * 5 / 4 {
                let motion = vec2(
                    turn.to_radians() * stroke(t, samples),
                    (finish_pitch - elevation) * stroke(t - hz / 2, hz * 3 / 10),
                );
                camera.turn(motion);
                let view = camera.update(p, &court, 1.6, dt, steady);
                super::assert_framed(view, p, &court);
                let mask = |v: View| v.project(p.center()).ok_or("mask behind the eye");
                let shift = mask(view)?.distance(mask(last)?);
                let angle = (view.aim - view.eye).angle_between(last.aim - last.eye);
                // Looking almost vertically down, a tiny change of gaze can
                // still spin the ground across the entire picture.
                let horizon = |v: View| (v.aim - v.eye).cross(Vec3::Y);
                let spin = horizon(last).angle_between(horizon(view));
                assert!(
                    spin < motion.x.abs() + 0.45 * scale,
                    "at {feet:?}, pitch {elevation}, turn {turn}, frame {t}: horizon spun {}°",
                    spin.to_degrees()
                );
                assert!(
                    shift < 0.08 * scale && angle < motion.length() + 0.20 * scale,
                    "at {feet:?}, pitch {elevation}, turn {turn}, frame {t}: mask moved {shift}, eye turned {angle}"
                );
                last = view;
            }
            let dir = Quat::from_rotation_y(camera.yaw)
                * Quat::from_rotation_x(-finish_pitch)
                * Vec3::NEG_Z;
            let eye = anchor - dir * 1.72;
            assert!(court.camera_limit(anchor, eye, 0.2) >= 1.);
            assert!(court.camera_limit(p.center(), eye, 0.18) >= 1.);
            let off = dir.angle_between(last.aim - last.eye).to_degrees();
            assert!(
                off < 5.,
                "at {feet:?}, pitch {elevation}, turn {turn}: view still {off}° off a clear line"
            );
        }
    }
    Ok(())
}

#[test]
fn crossing_steeply_over_the_rail_keeps_a_stable_horizon() -> Result<(), &'static str> {
    for side in [1., -1.] {
        recover_orbit(
            vec3(side * 2.65, 1.8, 2.32),
            1.22,
            side * 90.,
            -side * 155.,
            1.22,
        )?;
    }
    Ok(())
}

#[test]
fn a_steep_dive_clears_the_lip_after_the_heading_opens() -> Result<(), &'static str> {
    recover_orbit(vec3(2.65, 1.8, 2.32), 1.22, 180., 80., 1.22)?;
    recover_orbit(vec3(2.25, 1.5, 2.28), 1.22, 180., -80., 1.22)
}

#[test]
fn a_turn_between_water_and_stone_keeps_the_mask_on_one_side() -> Result<(), &'static str> {
    for elevation in [0., -0.58, 0.58, 1.22] {
        recover_orbit(vec3(4.76, 0.6, 0.), elevation, 90., 155., 0.)?;
    }
    Ok(())
}

#[test]
fn looking_up_past_a_pier_does_not_pin_the_eye_to_the_water() -> Result<(), &'static str> {
    recover_orbit(vec3(4.76, 0.6, 0.), -1.1, 90., -80., -1.1)?;
    recover_orbit(vec3(4.76, 0.6, 0.), -1.1, 90., -155., -1.1)
}

fn cross_step(side: f32, dx: f32, steady: bool, ticks: i32) -> Result<(), &'static str> {
    let mut s = Session::default();
    s.resume_journey(Progress {
        place: Place::Canal,
        fitted: true,
        through: true,
        wins: 1,
        lesson: Lesson::Final,
        ..Progress::default()
    });
    s.options.steady = steady;
    // Aim out over the rail, bank back in and step across the landing.
    // Round the accumulated mouse travel to whole counts.
    let counts = |t| {
        (vec2(side * dx, -116.) * ease(t, 24)
            + vec2(
                -side * 112_f32.to_radians() / 0.00255 * ease(t - 155, 44),
                294. * ease(t - 161, 24),
            ))
        .round()
    };
    let mut last = None::<View>;
    for frame in 0..288 / ticks {
        let t = frame * ticks;
        for k in 0..ticks {
            let at = (f64::from(k) + 0.55) / f64::from(HZ);
            let tick = t + k;
            if tick == 0 {
                s.key_at(Key::ShiftLeft, true, at);
                s.key_at(Key::ShiftLeft, false, at);
            }
            s.mouse_look((counts(tick + 1) - counts(tick)) * 0.00255, at);
            if tick == 181 {
                s.key_at(Key::KeyE, true, at);
                s.key_at(Key::KeyE, false, at);
                s.key_at(if side > 0. { Key::KeyD } else { Key::KeyA }, true, at);
            }
        }
        let (p, v) = s.advance(f64::from(ticks) / f64::from(HZ), 16. / 9., |_, _, _| {});
        let court = &s.night.as_ref().ok_or("missing canal")?.scenery;
        super::assert_framed(v, p, court);
        assert!(court.camera_limit(p.feet + Vec3::Y * FADE_HEIGHT, v.eye, 0.18) > 0.999);
        if let Some(prev) = last {
            let input = (counts(t + ticks) - counts(t)).length() * 0.00255;
            let turn = (v.aim - v.eye).angle_between(prev.aim - prev.eye);
            let extra = (turn - input).to_degrees();
            assert!(
                extra <= 6. * ticks as f32,
                "side {side}, steady {steady}, {ticks} ticks, {dx} counts: {extra}° at {t}"
            );
        }
        last = Some(v);
    }
    assert!(s.game.grounded() && s.game.home() == 3 && s.game.pose.feet.z < -2.);
    Ok(())
}

#[test]
fn a_cross_step_around_the_inner_pier_does_not_snap_at_touchdown() -> Result<(), &'static str> {
    for side in [-1., 1.] {
        for steady in [false, true] {
            for ticks in [1, 2] {
                cross_step(side, 105., steady, ticks)?;
                cross_step(side, 109., steady, ticks)?;
            }
        }
    }
    Ok(())
}

#[test]
fn the_low_arm_clears_the_paving_before_the_boots() {
    let mut s = Session::default();
    s.key(Key::ShiftLeft, true);
    s.key(Key::ShiftLeft, false);
    let mut last = None::<View>;
    for t in 0..225 {
        let motion = vec2(94., -76.) * 0.00255 * stroke(t, 24)
            + vec2(
                175_f32.to_radians() * stroke(t - 135, 39),
                76. * 0.00255 * stroke(t - 141, 24),
            );
        s.mouse_look(motion, 0.);
        if t == 161 {
            s.key(Key::KeyE, true);
            s.key(Key::KeyE, false);
            s.key(Key::KeyW, true);
        }
        let (p, v) = s.advance(1. / f64::from(HZ), 16. / 9., |_, _, _| {});
        super::assert_framed(v, p, &s.game.court);
        if let Some(prev) = last {
            let turn = (v.aim - v.eye).angle_between(prev.aim - prev.eye);
            let extra = (turn - motion.length()).to_degrees();
            assert!(extra <= 6., "view turned an extra {extra}° at tick {t}");
        }
        last = Some(v);
    }
    assert!(s.game.grounded() && s.game.home() == 3);
}
