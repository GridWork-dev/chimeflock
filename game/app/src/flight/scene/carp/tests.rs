use super::*;
use crate::flight::{gpu::Effects, wake::Wake};
use cf_gameplay::flight::journey::CarpReel;

#[test]
fn the_recording_animates_a_bounded_mesh_in_full_and_reduced_motion() {
    let (mut n, mut g) = CarpReel::start();
    let mut reel = CarpReel::default();
    let mut mesh = Mesh::moving();
    let mut max_triangles = 0;
    let mut low = f32::INFINITY;
    let mut arch = 0.0_f32;
    let wake = Wake::default();
    let mut seen = Vec::new();
    for t in 0..CarpReel::TICKS {
        let input = reel.input(&n, &g);
        let tick = n.step(&mut g, input, false);
        if t % 3 != 0 && tick.carp.is_none() {
            continue;
        }
        let world = World {
            study: Default::default(),
            game: &g,
            title: false,
            fitting: None,
            night: Some(&n),
            wake: &wake,
            run: None,
            practice: None,
            #[cfg(feature = "dev-viewer")]
            rival: None,
            effects: Effects::default(),
            steady: false,
            guidance: Default::default(),
            wind: 0.,
            route_help: 1.,
            stage: Default::default(),
        };
        if !seen.contains(&n.carp.phase()) {
            seen.push(n.carp.phase());
        }
        let mut animated = 0;
        for steady in [false, true] {
            mesh.vertices.clear();
            let material = mesh.material;
            draw(&mut mesh, World { steady, ..world }, g.pose);
            assert!(mesh.material == material && !mesh.player);
            let triangles = mesh.vertices.len() / 3;
            if steady {
                assert!(triangles < animated);
            } else {
                animated = triangles;
            }
            max_triangles = max_triangles.max(triangles);
            for tri in mesh.vertices.chunks_exact(3) {
                let [a, b, c] = [0, 1, 2].map(|i| Vec3::from_array(tri[i].position));
                for p in [a, b, c] {
                    assert!(p.is_finite());
                    low = low.min(p.y);
                    if p.z.abs() <= 1.9 {
                        arch = arch.max(p.y);
                    }
                }
                assert!((b - a).cross(c - a).length_squared() > 0.);
            }
        }
    }
    assert_eq!(
        seen,
        [
            CarpPhase::Circle,
            CarpPhase::Dive,
            CarpPhase::Follow,
            CarpPhase::Trusted
        ]
    );
    assert!(low >= 0., "{low}");
    assert!(arch < 3.3, "{arch}");
    assert!((1000..=2200).contains(&max_triangles), "{max_triangles}");
}

#[test]
fn the_gilt_reed_answers_the_real_carp_on_both_banks() {
    use cf_gameplay::flight::journey::{Journey, Progress, lesson};
    for upstream in [false, true] {
        let (mut n, mut g) = Journey::resume(Progress {
            upstream,
            finished: true,
            ..CarpReel::start().0.progress
        });
        let mut reel = CarpReel::default();
        let mut low = f32::INFINITY;
        let mut high = f32::NEG_INFINITY;
        let mut samples = 0;
        for _ in 0..CarpReel::TICKS {
            let input = reel.input(&n, &g);
            n.step(&mut g, input, false);
            if !n.carp.teaching() {
                continue;
            }
            let mut mesh = Mesh::default();
            reed::draw(
                &mut mesh,
                &n,
                &g,
                g.pose,
                n.carp.position(),
                true,
                Default::default(),
            );
            let reed = lesson::reed(&n);
            let tip = mesh
                .vertices
                .iter()
                .max_by(|a, b| a.position[1].total_cmp(&b.position[1]));
            if let Some(tip) = tip {
                samples += 1;
                assert!(tip.position[1] > reed.y + 0.92);
                assert!((tip.position[2] - reed.z).abs() < 0.31);
                low = low.min(tip.position[0]);
                high = high.max(tip.position[0]);
            }
            assert!(
                mesh.vertices
                    .iter()
                    .all(|v| v.position[2] * reed.z > 9. * reed.z.abs())
            );
        }
        assert!(samples > 150);
        assert!(
            high - low > 0.14,
            "reed stayed still on upstream={upstream}"
        );
    }
}
