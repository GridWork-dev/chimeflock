use super::*;

type Draw = fn(&mut Mesh, Vec3, f32, Option<f32>, bool);
const KITE: Vec3 = cf_gameplay::flight::journey::KITE;
const DOWN: Vec3 = cf_gameplay::flight::journey::lotus(false);
const UP: Vec3 = cf_gameplay::flight::journey::lotus(true);
const SUBJECTS: [(Draw, Vec3); 3] = [(kite, KITE), (lotus, DOWN), (lotus, UP)];

#[test]
fn both_favors_start_at_their_playable_height_without_a_pop() {
    for (draw, at) in SUBJECTS {
        for time in [0., 0.7, 4.6, 19.4] {
            let mut m = Mesh::default();
            draw(&mut m, at, time, None, false);
            let tied = std::mem::take(&mut m.vertices);
            assert!(
                tied.iter()
                    .filter(|v| Vec3::from(v.position).distance(at) < 0.45)
                    .count()
                    > 30
            );
            draw(&mut m, at, time, Some(0.), false);
            assert_eq!(m.vertices.len(), tied.len());
            for (a, b) in m.vertices.iter().zip(tied) {
                assert_eq!(a.position, b.position);
            }
        }
    }
}

#[test]
fn the_wind_and_fleet_clear_the_playing_line_in_both_directions() {
    let mut m = Mesh::default();
    for (draw, at) in SUBJECTS {
        for quiet in [true, false] {
            for j in 0..91 {
                let age = j as f32 * 0.17;
                m.vertices.clear();
                draw(&mut m, at, age + 1.2, Some(age), quiet);
                let count = m.vertices.len() / 3;
                assert!((100..=3500).contains(&count), "triangles {count} at {age}");
                assert!(m.material == Material::Timber);
                for v in &m.vertices {
                    let p = Vec3::from(v.position);
                    assert!(
                        p.is_finite()
                            && p.y > 0.
                            && p.y < 17.
                            && p.x.abs() < 20.
                            && p.z.abs() < 21.,
                        "{p:?} age {age}"
                    );
                    if age > 5. {
                        assert!(p.y > 5. || p.x.abs() > 3., "{p:?} blocks aim");
                    }
                }
            }
        }
    }
}

#[test]
fn the_procession_clears_the_bridge_lamp_roofs() {
    use cf_gameplay::flight::journey::CORNER_LAMP;
    let mut m = Mesh::default();
    for at in [DOWN, UP] {
        // The first few lights round the corners at different heights,
        // depending on the time at which the player calls the flock.
        for t in [0., 3., 9., 17., 30., 71.] {
            for j in 0..20 {
                let age = 2.4 + j as f32 * 0.12;
                m.vertices.clear();
                lotus(&mut m, at, t + age, Some(age), true);
                for v in &m.vertices {
                    let p = Vec3::from(v.position);
                    let d = p.abs() - CORNER_LAMP;
                    if d.x.abs() < 0.81 && d.z.abs() < 0.81 {
                        assert!(d.y > 3.32, "lamp at {p:?} when age {age}");
                    }
                }
            }
        }
    }
}

#[test]
fn quiet_mode_keeps_the_release_and_the_dance_on_later_visits() {
    for (draw, at) in SUBJECTS {
        let sample = |time, age, quiet| {
            let mut m = Mesh::default();
            draw(&mut m, at, time, Some(age), quiet);
            m.vertices
                .into_iter()
                .map(|v| v.position)
                .collect::<Vec<_>>()
        };
        assert!(sample(1., 0.6, true).len() < sample(1., 0.6, false).len());
        let home = sample(0., 10., true);
        assert!(home == sample(0., 10., false));
        assert!(home != sample(1., 10., true));
    }
}

#[test]
fn the_swallow_revisits_the_workshop_and_the_silk_gallery() {
    let mut centers = (0..100).map(|j| Swallow::pose(KITE, 0.12 * j as f32, 10.).center);
    assert!(centers.clone().any(|p| p.x < -9.5 && p.z > 5.5 && p.y > 9.));
    assert!(centers.any(|p| (p - KITE).with_y(0.).length() < 2.5));
}

#[test]
fn the_swallow_clears_the_chase_lens_and_the_lamps_lead_a_runner() {
    // A typical release has already carried the mask a metre past the kite.
    // Swing the paper left while it's still in front of the eye.
    for time in [1., 6., 9., 16.] {
        let free = Swallow::pose(KITE, time, 0.2).center;
        assert!(
            free.x < KITE.x - 1.2 && free.z < KITE.z - 1.5,
            "kite hangs over mask at {free:?}"
        );
        for at in [DOWN, UP] {
            let mut m = Mesh::default();
            lotus(&mut m, at, time, Some(0.94), true);
            for side in [-1., 1.] {
                let lit = m
                    .vertices
                    .iter()
                    .filter(|v| {
                        let p = Vec3::from(v.position);
                        p.x * side > 2.5
                            && p.x.abs() < 6.
                            && p.z * at.z.signum() > 15.
                            && p.y > 0.27
                    })
                    .count();
                assert!(lit > 50, "nothing ahead on side {side}");
            }
        }
    }
}
