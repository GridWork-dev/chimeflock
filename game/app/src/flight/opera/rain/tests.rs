use super::*;
use crate::flight::guidance::Level;

// A route strength of 0 stands for guidance off, as the session sets it.
fn level(help: f32) -> Waymark {
    let level = if help > 0. { Level::Full } else { Level::Off };
    Waymark::new(level, false, 0.).at_route(help)
}

#[test]
fn the_paper_spars_and_thread_leave_the_whole_scoring_circle_open() {
    let mut m = Mesh::default();
    for motion in [Motion::Full, Motion::NoParticles, Motion::Reduced] {
        for stage in 0..=6 {
            for (i, gate) in GATES.into_iter().enumerate() {
                for t in [0., 0.67, 1.95, 3.45, 5.86] {
                    m.vertices.clear();
                    fan(
                        &mut m,
                        Air::new(t, motion),
                        i,
                        gate,
                        Cue::of(i, stage),
                        Waymark::default().timed(t),
                    );
                    // For each face, find the closest point on each of
                    // the projected chords, including their endpoints.
                    let normal = fan_normal(i);
                    if Cue::of(i, stage) == Cue::Next {
                        let to = GATES.get(i + 1).copied().unwrap_or(FINISH);
                        wayfinding::vane(&mut m, gate, normal, CLEAR, to, Waymark::default());
                    }
                    let project = |p: Vec3| {
                        let delta = p - gate;
                        delta - normal * normal.dot(delta)
                    };
                    for face in m.vertices.chunks_exact(3) {
                        let points = [0, 1, 2].map(|k| project(Vec3::from_array(face[k].position)));
                        let mut signs = [0.; 3];
                        for k in 0..3 {
                            let a = points[k];
                            let b = points[(k + 1) % 3];
                            let d = b - a;
                            let best = (-a.dot(d) / d.length_squared().max(1e-12)).clamp(0., 1.);
                            let distance = (a + d * best).length();
                            assert!(
                                distance >= CLEAR,
                                "Fan {i} at {t}, stage {stage}: {distance} m, {points:?}"
                            );
                            signs[k] = normal.dot(a.cross(b));
                        }
                        assert!(
                            !signs.iter().all(|&v| v > 0.) && !signs.iter().all(|&v| v < 0.),
                            "paper spans the gate"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn the_gallery_and_boat_stay_finite_at_every_stage() {
    let mut m = Mesh::default();
    let mut peak = 0;
    for stage in 0..=6 {
        for motion in [Motion::Full, Motion::NoParticles, Motion::Reduced] {
            for (t, p) in [(0., 0.), (1.67, 0.3), (3.7, 0.61), (6., 1.)] {
                m.material = Material::Timber;
                m.vertices.clear();
                draw(&mut m, t, motion, stage, p, Waymark::default(), stage == 4);
                super::super::tests::check(&m, 5400);
                peak = peak.max(m.vertices.len() / 3);
            }
        }
    }
    eprintln!("Rain gallery and boat peak {peak} triangles.");
}

#[test]
fn the_crane_hands_off_to_the_lower_left_before_the_deck_takes_over() {
    for stage in 0..=6 {
        let count = |cue| {
            (0..GATES.len())
                .filter(|&i| Cue::of(i, stage) == cue)
                .count()
        };
        assert_eq!(count(Cue::Next), usize::from(stage <= 3));
        assert_eq!(count(Cue::Scored), usize::from((2..=4).contains(&stage)));
    }
    let mut m = Mesh::default();
    course(&mut m, 3, level(1.), false);
    let near = |point: Vec3, radius: f32| {
        m.vertices
            .iter()
            .any(|v| Vec3::from_array(v.position).distance(point) < radius)
    };
    // First the fold under the crane, then its end on the descent.
    assert!(near(GATES[1] - Vec3::Y * 0.68, 1.2));
    assert!(near(GATES[1].lerp(GATES[2], 0.68), 0.85));
    // The raised pennant stays on the far corner while the pearl is active.
    assert!(near(FINISH + vec3(1.97, 3.87, -1.78), 0.8));
    m.vertices.clear();
    course(&mut m, 3, level(0.), false);
    assert!(m.vertices.is_empty());
    course(&mut m, 4, level(0.), false);
    assert!(m.vertices.iter().any(|v| v.position[1] > FINISH.y + 3.5));
    assert!(
        m.vertices
            .iter()
            .all(|v| v.position[0] < GATES[2].x - CLEAR)
    );
}

#[test]
fn with_guidance_off_the_flag_marks_the_carpet_but_never_times_the_drop() {
    let flag = |help: f32, ready: bool| {
        let mut m = Mesh::default();
        draw(&mut m, 1.3, Motion::Full, 4, f32::NAN, level(help), ready);
        bytemuck::cast_slice::<_, u8>(&m.vertices).to_vec()
    };
    assert_ne!(flag(1., true), flag(1., false));
    assert_ne!(flag(0.36, true), flag(0.36, false));
    assert_eq!(flag(0., true), flag(0., false));
    assert!(!flag(0., false).is_empty());
}

#[test]
fn with_guidance_off_the_launch_pad_stays_but_never_calls() {
    let bytes = |m: &Mesh| bytemuck::cast_slice::<_, u8>(&m.vertices).to_vec();
    let call = |level, t| {
        let mut m = Mesh::default();
        let air = Air::new(t, Motion::Full);
        launch(
            &mut m,
            air,
            START,
            GATES[0],
            true,
            Waymark::new(level, false, t),
        );
        bytes(&m)
    };
    let mut plain = Mesh::default();
    pad(&mut plain, START, GATES[0], 0.57);
    let plain = bytes(&plain);
    // Off draws only the still, plain pad, at any time.
    assert_eq!(call(Level::Off, 0.3), plain);
    assert_eq!(call(Level::Off, 1.1), plain);
    assert!(call(Level::Light, 0.3).len() > plain.len());
    assert_ne!(call(Level::Light, 0.3), call(Level::Light, 1.1));
    // The idle invitation before a run asks the same mark.
    let idle = |level| {
        let mut m = Mesh::default();
        invitation(&mut m, 1.3, Motion::Full, Waymark::new(level, false, 0.));
        bytes(&m).len()
    };
    assert_eq!(
        idle(Level::Light) - idle(Level::Off),
        call(Level::Light, 0.3).len() - plain.len()
    );
}

#[test]
fn with_guidance_off_the_live_fan_keeps_its_wind_but_stops_pulsing() {
    let fan_at = |mark: Waymark, t: f32| {
        let mut m = Mesh::default();
        let air = Air::new(t, Motion::Full);
        fan(&mut m, air, 0, GATES[0], Cue::Next, mark.timed(t));
        bytemuck::cast_slice::<_, u8>(&m.vertices).to_vec()
    };
    let place = |t| {
        let mut m = Mesh::default();
        fan(
            &mut m,
            Air::new(t, Motion::Full),
            0,
            GATES[0],
            Cue::Next,
            Waymark::new(Level::Off, false, t),
        );
        m.vertices.iter().map(|v| v.position).collect::<Vec<_>>()
    };
    let off = Waymark::new(Level::Off, false, 0.);
    let resting = Waymark::new(Level::Light, true, 0.);
    let live = Waymark::new(Level::Light, false, 0.);
    // The wind is scenery and keeps moving at Off.
    assert_ne!(place(0.4), place(1.1));
    for t in [0.4, 1.1] {
        // Off differs from a live fan only by the resting beat.
        assert_eq!(fan_at(off, t), fan_at(resting, t));
        assert_ne!(fan_at(live, t), fan_at(resting, t));
    }
    for t in [0.2, 0.9, 1.7] {
        assert_eq!(beat(Waymark::new(Level::Off, false, t), 2.), 0.5);
        assert_eq!(beat(Waymark::new(Level::Light, true, t), 2.), 0.5);
    }
}
