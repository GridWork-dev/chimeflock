use super::super::{arc, smooth};
use super::{Place, Progress, Session, Vec3};
use crate::flight::camera::View;
use glam::vec3;

#[test]
fn a_reverse_view_cannot_cut_through_the_shared_bow() {
    let aim = vec3(0., 2.12, 3.05);
    let end = View {
        eye: aim + vec3(-9.1, 0.96, 6.15),
        aim,
        fov: 42f32.to_radians(),
        aspect: 1.6,
    };
    let start = View {
        eye: aim + vec3(9.1, 0.96, -6.15),
        aim,
        fov: 55f32.to_radians(),
        aspect: 1.6,
    };
    let mut last = start;
    for t in 0..150 {
        let v = arc(start, end, smooth(t as f32 / 120. / 0.92));
        let gaze = (v.aim - v.eye).normalize();
        assert!(
            v.matrix().is_finite() && v.eye.distance(v.aim) > 9.,
            "crossed the yoke at {t}"
        );
        assert!(gaze.dot(Vec3::Y).abs() < 0.23);
        assert!(
            gaze.dot((last.aim - last.eye).normalize()) > 0.9984,
            "snapped at {t}"
        );
        last = v;
    }
    assert!(last.eye.distance(aim + vec3(-9.1, 0.96, 6.15)) < 0.001);
}

#[test]
fn damage_has_a_short_optical_response_without_changing_mouse_aim() -> Result<(), &'static str> {
    let mut s = Session::default();
    s.resume_journey(Progress::default());
    let base = View {
        eye: vec3(0., 2., 6.),
        aim: Vec3::Y,
        fov: 55f32.to_radians(),
        aspect: 1.78,
    };
    for steady in [false, true] {
        s.options.steady = steady;
        for age in [0., 0.044, 0.23, 0.5] {
            s.night.as_mut().ok_or("Missing night")?.hurt = 1.7 - age;
            let v = s.story_view(base, Vec3::ZERO);
            assert_eq!(v.eye, base.eye);
            assert_eq!(v.aim, base.aim);
            if !steady && age == 0.044 {
                assert!((0.6..1.9).contains(&(v.fov - base.fov).to_degrees()));
            } else {
                assert_eq!(v.fov, base.fov);
            }
        }
    }
    Ok(())
}

#[test]
fn landing_stays_inside_the_bow_shot_from_either_shoulder() -> Result<(), &'static str> {
    use cf_gameplay::flight::ceremony::{Lesson, rehearsal};

    for side in 0..12 {
        let mut s = Session::default();
        s.resume_journey(Progress {
            place: Place::Square,
            fitted: true,
            through: true,
            lesson: Lesson::Final,
            ..Progress::default()
        });
        s.camera.yaw = side as f32 * std::f32::consts::TAU / 12.;
        (s.camera.distance, s.camera.elevation) = match side % 3 {
            0 => (3.35, -1.11),
            1 => (9.5, 1.31),
            _ => (5.18, 0.16),
        };
        let mut seen = 0;
        let mut previous = None;
        for _ in 0..3400 {
            let o = s
                .night
                .as_ref()
                .and_then(|n| n.ox.as_ref())
                .ok_or("Missing Ox")?;
            let (input, tap) = rehearsal::pilot(o, &s.game);
            s.travel(input, tap, false, &mut |_, _, _| {});
            let n = s.night.as_ref().ok_or("Missing night")?;
            let bowing = n.in_bow();
            let pose = s.game.interpolated(0.);
            let live = s.camera.update(pose, &n.scenery, 4. / 3., 1. / 120., false);
            let v = s.story_view(live, pose.center());
            let uv = v.project(pose.center()).ok_or("Lost mask")?;
            if bowing {
                assert!(v.eye.y > 0.15, "camera under the stones");
                assert!(
                    uv.min_element() > 0.06 && uv.max_element() < 0.94,
                    "lost mask {uv:?} from {side} at {seen}"
                );
                let (last, mark): (View, _) = previous.ok_or("No approach")?;
                assert!(
                    uv.distance(mark) < 0.025,
                    "skipped a step from {side} at {seen}"
                );
                let turn = (v.aim - v.eye)
                    .normalize()
                    .dot((last.aim - last.eye).normalize());
                assert!(turn > 0.9984, "snapped from {side} at {seen}");
                seen += 1;
                if seen == 140 {
                    break;
                }
            }
            previous = Some((v, uv));
        }
        assert_eq!(seen, 140);
    }
    Ok(())
}

#[test]
fn drawing_and_releasing_gives_weight_to_the_lens_without_steering() {
    use winit::keyboard::KeyCode as Key;
    for steady in [true, false] {
        let mut s = Session::default();
        s.options.steady = steady;
        s.key(Key::ShiftLeft, true);
        let mut last = 55.;
        for i in 0..110 {
            if i == 54 {
                s.key(Key::ShiftLeft, false);
            }
            let (pose, lens) = s.advance(1. / 120., 1.6, |_, _, _| {});
            let f = lens.fov.to_degrees();
            assert!((f - last).abs() < 0.48, "{i} FOV {f} from {last}");
            assert!(lens.matrix().is_finite());
            if steady {
                assert!((f - 55.).abs() < 1e-4);
            } else if i == 53 {
                assert!(f < 54.35 && f > 53.7, "no draw response: {f}");
            } else if i == 75 {
                assert!(f > 58.4 && f < 61., "no release response: {f}");
            }
            if i < 54 {
                assert!(pose.velocity.length() < 1e-3);
            }
            assert_eq!((s.camera.yaw, s.camera.elevation), (0., 0.127));
            last = f;
        }
    }
}

#[test]
fn a_requested_turn_during_a_climb_preserves_vertical_aim() {
    use winit::keyboard::KeyCode as Key;
    let mut s = Session::default();
    s.start_run(Place::Street);
    s.key(Key::ShiftLeft, true);
    s.key(Key::ShiftLeft, false);
    s.mouse_look(glam::vec2(0.27, -0.51), 0.);
    s.advance(0.08, 1.6, |_, _, _| {});
    let old = (s.camera.yaw, s.camera.elevation);
    s.face_target();
    for _ in 0..8 {
        s.advance(0.05, 1.6, |_, _, _| {});
    }
    assert!((s.camera.yaw - old.0).abs() > 0.12);
    assert!(
        (s.camera.elevation - old.1).abs() < 0.001,
        "lost pitch from {old:?} to {}",
        s.camera.elevation
    );
}

fn check_opening(s: &Session, center: Vec3, normal: Vec3, radius: f32) -> Result<(), &'static str> {
    let view = s.presented.ok_or("missing Focus view")?;
    let side = normal.cross(Vec3::Y);
    for i in 0..24 {
        let (sin, cos) = (std::f32::consts::TAU * i as f32 / 24.).sin_cos();
        // Include the painted rim outside the scoring plane.
        let at = center + (side * cos + Vec3::Y * sin) * (radius + 0.25);
        let uv = view.project(at).ok_or("opening behind the lens")?;
        assert!(
            uv.min_element() > 0.09 && uv.max_element() < 0.91,
            "opening {center:?}, rim {i} projected to {uv:?}"
        );
    }
    Ok(())
}

#[test]
fn focus_frames_the_rain_fan_without_aiming_the_launch() -> Result<(), &'static str> {
    use super::{Key, advance, step, tap};
    use cf_gameplay::flight::journey::{opera::reprise, rehearsal::outing::OutingReel};
    let reel = OutingReel::RainGallery;
    let (mut night, mut flight) = reel.start();
    // Walk up and accept the invitation. Stop the recording before takeoff.
    for tick in 0..130 {
        let (input, strike) = reel.input(tick, &night, &flight);
        night.step(&mut flight, input, strike);
    }
    let mut s = Session::default();
    s.enter_scene(night, flight);
    let gate = reprise::GATES[0];
    assert_eq!(s.focus_point(), Some(gate));
    let intent = s.camera.elevation;
    tap(&mut s, Key::Tab);
    advance(&mut s, 80);
    s.key(Key::ShiftLeft, true);
    advance(&mut s, 54);
    assert!(s.gesture.charging());
    check_opening(&s, gate, reprise::fan_normal(0), reprise::CLEAR)?;
    s.key(Key::ShiftLeft, false);
    for _ in 0..15 {
        step(&mut s);
        check_opening(&s, gate, reprise::fan_normal(0), reprise::CLEAR)?;
        assert_eq!((s.camera.elevation, s.aim_lift), (intent, 0.));
    }
    assert!(s.game.slipping());
    Ok(())
}

#[test]
fn focus_does_not_pull_back_between_input_packets() -> Result<(), &'static str> {
    use super::{Action, Key, advance, tap, vec2};
    use gilrs::Axis;
    let gaze = |v: View| (v.aim - v.eye).normalize().y.asin();
    for rate in [60, 30, 120, 240] {
        for device in ["mouse", "stick", "arrows"] {
            let mut s = Session::default();
            s.start_run(Place::Street);
            s.options.steady = true;
            tap(&mut s, Key::Tab);
            advance(&mut s, 100);
            let before = gaze(s.presented.ok_or("missing opening")?);
            let intent = s.camera.elevation;
            match device {
                "mouse" => s.mouse_look(vec2(0., -0.02), 0.),
                "stick" => s.queue(Action::Axis(Axis::RightStickY, 1.), 0.),
                _ => s.key(Key::ArrowUp, true),
            }
            let dt = 1. / f64::from(rate);
            let mut last = before;
            for frame in 0..=rate / 10 {
                if frame == 1 + i32::from(rate > 120) {
                    s.queue(Action::Axis(Axis::RightStickY, 0.), 0.);
                    s.key(Key::ArrowUp, false);
                }
                let (_, view) = s.advance(dt, 16. / 9., |_, _, _| {});
                let angle = gaze(view);
                assert!(
                    angle >= last - 0.0001,
                    "{device} at {rate} Hz, frame {frame}: {last} -> {angle}"
                );
                last = angle;
            }
            assert!(
                last > before && s.camera.elevation < intent,
                "{device} at {rate}"
            );
            advance(&mut s, 100);
            let after = gaze(s.presented.ok_or("missing manual view")?);
            assert!((after + s.camera.elevation).abs() < 0.1);
        }
    }
    Ok(())
}

#[test]
fn focus_frames_a_climb_and_a_dive_and_gives_the_mouse_back() -> Result<(), &'static str> {
    use super::{Key, advance, launch, step, tap, vec2};
    use cf_gameplay::flight::{Flight, HOOP_RADIUS};
    for place in [Place::Street, Place::Canal] {
        let mut s = Session::default();
        s.start_run(place);
        s.options.steady = true;
        let ring = s
            .run
            .as_ref()
            .and_then(|run| run.gate(0))
            .ok_or("missing ring")?;
        if place == Place::Canal {
            s.game = Flight::at(vec3(0., 10., 22.), 0., place.court());
            s.key(Key::AltLeft, true);
            launch(&mut s);
            advance(&mut s, 72);
            assert!(s.game.slipping());
            s.mouse_look(vec2(0., -0.55), 0.);
            step(&mut s);
        }
        let intent = s.camera.elevation;
        tap(&mut s, Key::Tab);
        advance(&mut s, 100);
        check_opening(&s, ring.center, ring.normal, HOOP_RADIUS)?;
        assert_eq!(s.camera.elevation, intent);
        // Even a small motion toward the proposed line must move the
        // image the same way while taking full effect on the command.
        let gaze = |v: View| (v.aim - v.eye).y.asin();
        let before = gaze(s.presented.ok_or("missing pan")?);
        let dy = if place == Place::Canal { 0.02 } else { -0.02 };
        s.mouse_look(vec2(0.19, dy), 0.);
        step(&mut s);
        let yaw = s.camera.yaw;
        let after = gaze(s.presented.ok_or("missing takeover")?);
        assert!((before - after) * dy > 0.);
        assert!((yaw + 0.19).abs() < 0.002);
        assert!((s.camera.elevation - intent - dy).abs() < 0.001);
        advance(&mut s, 100);
        assert_eq!(s.camera.yaw, yaw);
        let pitch = gaze(s.presented.ok_or("missing manual view")?);
        assert!(
            (pitch + s.camera.elevation).abs() < 0.1,
            "stale Focus tilt {pitch}"
        );
    }
    Ok(())
}

#[test]
fn focus_frames_the_carpet_from_a_level_hover_after_the_last_fan() -> Result<(), &'static str> {
    use super::{Key, advance, launch, tap};
    use cf_gameplay::flight::{
        Flight,
        journey::{
            opera::{Act, reprise},
            rehearsal::outing::OutingReel,
        },
    };
    let (night, _) = OutingReel::RainGallery.start();
    let mut s = Session::default();
    let p = reprise::GATES[2] - Vec3::Y;
    s.enter_scene(night, Flight::at(p, 0., Place::Opera.court()));
    s.key(Key::AltLeft, true);
    launch(&mut s);
    advance(&mut s, 72);
    let intent = s.camera.elevation;
    s.night.as_mut().ok_or("missing hall")?.hall.act = Act::Race {
        gates: 3,
        ticks: 180,
    };
    let carpet = reprise::FINISH;
    assert_eq!(s.focus_point(), Some(carpet + Vec3::Y));
    tap(&mut s, Key::Tab);
    advance(&mut s, 94);
    assert!(s.game.slipping());
    assert_eq!(s.camera.elevation, intent);
    let view = s.presented.ok_or("missing carpet")?;
    for z in [-2.5, 2.5] {
        let uv = view
            .project(carpet + vec3(1.3, 0., z))
            .ok_or("carpet behind the lens")?;
        assert!(
            (0.1..0.9).contains(&uv.x) && (0.2..0.79).contains(&uv.y),
            "{uv:?}"
        );
    }
    s.key(Key::AltLeft, false);
    for _ in 0..90 {
        if s.night
            .as_ref()
            .is_some_and(|n| n.hall.landing == reprise::Landing::Drop)
        {
            break;
        }
        super::step(&mut s);
    }
    tap(&mut s, Key::KeyE);
    advance(&mut s, 160);
    assert!(s.game.grounded());
    assert!(
        s.checkpoint.is_some_and(|p| p.outing.rain_best > 0),
        "{:?}",
        s.game.pose.feet
    );
    let after = s.presented.ok_or("missing landing")?;
    // Collision and the shoulder offset can change the rendered angle.
    // Compare against a fresh camera standing on the same boards.
    assert_eq!(s.camera.elevation, intent);
    let mut chase = crate::flight::camera::Camera::default();
    chase.yaw = s.camera.yaw;
    chase.elevation = intent;
    let plain = chase.update(
        s.game.pose,
        &s.night.as_ref().ok_or("missing hall")?.scenery,
        after.aspect,
        1.,
        false,
    );
    let pitch = |v: View| -(v.aim - v.eye).normalize().y.asin();
    assert!(
        (pitch(after) - pitch(plain)).abs() < 0.02,
        "held pitch {}, wanted {}",
        pitch(after),
        pitch(plain)
    );
    Ok(())
}
