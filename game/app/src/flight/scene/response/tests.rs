use super::Imprints;
use crate::flight::{camera::Camera, ink::Material, mesh::Mesh};
use cf_gameplay::flight::{
    DT, FLOAT_DEPTH, FLOAT_LINTEL, FLOAT_OPENING, HZ, Pose,
    ceremony::Lesson,
    journey::{Journey, Moment, Place, Progress, Tick, cart, rehearsal::Tour},
};
use glam::Vec3;

fn sample(imprints: &Imprints, n: &Journey, p: Pose, quiet: bool) -> Vec<Vec3> {
    let mut m = Mesh::default();
    imprints.draw(&mut m, n, p, quiet);
    assert!(m.material == Material::Timber);
    assert!(m.vertices.len() < 1_500);
    m.vertices
        .into_iter()
        .map(|v| {
            let point = Vec3::from_array(v.position);
            assert!(point.is_finite() && point.y > 0., "{point:?}");
            point
        })
        .collect()
}

#[test]
fn each_contact_enters_the_chase_lens_on_the_outbound_and_return_visits() {
    for (place, home, expected) in [
        (Place::Aviary, false, 1),  // a fitting
        (Place::Street, false, 2),  // the gap and the toy
        (Place::Garden, false, 12), // one mark per step, ending with the join
        (Place::Canal, false, 1),   // the bridge
        (Place::Aviary, true, 2),   // each ribbon
    ] {
        let after_bow = home || matches!(place, Place::Garden | Place::Canal);
        let progress = Progress {
            place,
            fitted: place != Place::Aviary || home,
            through: after_bow,
            lesson: if after_bow {
                Lesson::Final
            } else {
                Lesson::Charge
            },
            wins: u16::from(after_bow),
            trusted: home || place == Place::Canal,
            ..Progress::default()
        };
        for aspect in [4. / 3., 16. / 9.] {
            let (mut n, mut g) = Journey::resume(progress);
            let mut impressions = Imprints::default();
            let mut tour = Tour::default();
            let mut camera = Camera::default();
            let mut spans = Vec::new();
            assert!(sample(&impressions, &n, g.pose, false).is_empty());
            for i in 0..(HZ * 20.) as usize {
                let (input, strike) = tour.input(&n, &g);
                let tick = n.step(&mut g, input, strike);
                if tick.entered {
                    break;
                }
                impressions.observe(&n, tick, g.pose);
                camera.yaw = g.pose.yaw;
                let view = camera.update(g.pose, &n.scenery, aspect, DT, false);
                if tick.tap
                    || tick.strip
                    || matches!(
                        tick.moment,
                        Some(
                            Moment::Sill
                                | Moment::Gap
                                | Moment::PaperOx
                                | Moment::Bridge
                                | Moment::Trust
                        )
                    )
                {
                    spans.push((i, n.flick.iter().position(|&f| f == 1.), 0));
                }
                let Some((start, strip, visible)) = spans.last_mut() else {
                    continue;
                };
                // At 120 Hz, look for a tenth of a second of visibility
                // within the first 52 ticks. Sample every third tick.
                let age = i - *start;
                if age >= 52 || age % 3 != 2 {
                    continue;
                }
                // Ignore the previous ribbon, static inlays, the mask and the HUD.
                let mut isolated;
                let frame = if let Some(which) = *strip {
                    isolated = n.clone();
                    isolated.flick[1 - which] = 0.;
                    &isolated
                } else {
                    &n
                };
                let marks = sample(&impressions, frame, g.pose, false);
                if age == 17 {
                    let quiet = sample(&impressions, frame, g.pose, true);
                    assert!(marks.len() > quiet.len(), "no response at {place:?} {i}");
                    assert_eq!(marks, sample(&impressions, frame, g.pose, false));
                }
                let seen = marks
                    .into_iter()
                    .filter(|&p| {
                        (place != Place::Garden || p.y > 0.25)
                            && view.project(p).is_some_and(|uv| {
                                (0.055..0.945).contains(&uv.x)
                                    && (0.11..0.88).contains(&uv.y)
                                    && (uv.x - 0.5).abs() > 0.05
                            })
                    })
                    .take(9)
                    .count();
                if seen == 9 {
                    *visible += 3;
                }
            }
            assert_eq!(spans.len(), expected, "{place:?}");
            assert!(
                spans.iter().all(|(_, _, ticks)| *ticks >= 12),
                "{place:?} {aspect} {spans:?}"
            );
        }
    }
}

#[test]
fn quick_steps_do_not_cut_short_a_lifting_tile() {
    let (mut n, g) = Journey::resume(Progress {
        place: Place::Garden,
        ..Progress::default()
    });
    let mut marks = Imprints::default();
    let tap = Tick {
        tap: true,
        ..Tick::default()
    };
    n.trust.beats = 1;
    marks.observe(&n, tap, g.pose);
    n.age = 0.18;
    let first = sample(&marks, &n, g.pose, false);
    let settled = sample(&marks, &n, g.pose, true);
    assert!(!settled.is_empty() && first.len() > settled.len());
    n.trust.beats = 2;
    marks.observe(&n, tap, g.pose);
    assert!(sample(&marks, &n, g.pose, false).starts_with(&first));
    n.trust.beats = 0;
    marks.observe(
        &n,
        Tick {
            moment: Some(Moment::Fold),
            ..Tick::default()
        },
        g.pose,
    );
    assert!(sample(&marks, &n, g.pose, false).is_empty());
    n.progress.trusted = true;
    let complete = sample(&marks, &n, g.pose, true);
    assert_eq!(complete.len(), 12 * settled.len());
    assert_eq!(complete, sample(&marks, &n, g.pose, false));
}

#[test]
fn passing_the_cart_parts_the_paper_outwards_on_both_routes() {
    for dir in [-1., 1.] {
        let (mut n, game) = Journey::resume(Progress {
            place: Place::Street,
            fitted: true,
            ..Progress::default()
        });
        let mut imprint = Imprints::default();
        n.age = 1.64;
        let p = Pose {
            feet: cart(n.age),
            velocity: Vec3::Z * dir * 16.,
            ..game.pose
        };
        for event in [Moment::MissedGap, Moment::Gap] {
            imprint.observe(
                &n,
                Tick {
                    moment: Some(event),
                    ..Tick::default()
                },
                p,
            );
            let mut reach = 0_f32;
            for i in 0..170 {
                n.age = 1.64 + i as f32 / HZ;
                for point in sample(&imprint, &n, p, false) {
                    let relative = point - cart(n.age);
                    if relative.z.abs() < FLOAT_DEPTH * 0.5 && relative.y < FLOAT_LINTEL {
                        assert!(relative.x.abs() >= FLOAT_OPENING * 0.5);
                    }
                    reach = reach.max(dir * relative.z);
                }
            }
            assert!(sample(&imprint, &n, p, false).is_empty());
            assert_eq!(reach > 6., event == Moment::Gap);
            n.age = 1.64;
        }
    }
}

#[test]
fn crossing_the_bridge_lights_the_water_beside_the_path_in_either_direction() {
    for upstream in [true, false] {
        let (mut n, game) = Journey::resume(Progress {
            place: Place::Canal,
            upstream,
            fitted: true,
            through: true,
            lesson: Lesson::Final,
            wins: 1,
            ..Progress::default()
        });
        let mut imprint = Imprints::default();
        let dir = if upstream { 1. } else { -1. };
        let p = Pose {
            feet: Vec3::ZERO,
            velocity: Vec3::Z * dir * 17.,
            ..game.pose
        };
        imprint.observe(
            &n,
            Tick {
                moment: Some(Moment::Bridge),
                ..Tick::default()
            },
            p,
        );
        let mut extent = 0_f32;
        for i in 0..210 {
            n.age = i as f32 / HZ;
            assert!(sample(&imprint, &n, p, true).is_empty());
            for point in sample(&imprint, &n, p, false) {
                assert!(point.x.abs() > 2.6 && point.x.abs() < 6.);
                assert!(dir * point.z > 0.);
                extent = extent.max(dir * point.z);
            }
        }
        assert!(extent > 12.);
        assert!(sample(&imprint, &n, p, false).is_empty());
    }
}
