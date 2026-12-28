use super::super::{steps::in_sight, tests::sample};
use super::*;
use cf_gameplay::flight::Species;

#[test]
fn the_brow_keeps_a_clear_seam_above_the_curved_shell() {
    let mot = Motion::from_pose(&sample());
    let mut rig = build_rig(&sample(), &mot);
    rig.mask = Frame::new(Vec3::ZERO, Quat::IDENTITY);
    let mut m = Mesh::default();
    draw_mask_and_headdress(&mut m, &rig, &mot);
    for side in [-1., 1.] {
        for j in 1..8 {
            let t = j as f32 / 8.;
            let u = side * (0.16 + 0.47 * t);
            let v = 0.308 + 0.147 * t + 0.025 * (1. - (2. * t - 1.).abs());
            // A ray just outside the shell should still meet the enamel.
            let point = porcelain(rig.mask, u, v, true, 0.001);
            assert!(
                !in_sight(point + Vec3::NEG_Z, point, &m),
                "missing at {u},{v}"
            );
        }
    }
}

#[test]
fn the_ink_binding_surrounds_both_porcelain_points() {
    for side in [-1., 1.] {
        let mut m = Mesh::default();
        draw_crest(&mut m, Frame::new(Vec3::ZERO, Quat::IDENTITY), side);
        for tip in [
            vec3(side * 0.161, 0.273, 0.113),
            vec3(side * 0.221, 0.182, 0.133),
        ] {
            let nearby = m
                .vertices
                .iter()
                .map(|v| Vec3::from(v.position))
                .filter(|p| p.distance(tip) < 0.015);
            assert!(nearby.clone().any(|p| p.distance(tip) < 0.0001));
            assert!(
                nearby
                    .into_iter()
                    .any(|p| p.y > tip.y && p.distance(tip) > 0.004)
            );
        }
    }
}

#[test]
fn each_arrival_fills_only_its_own_socket() {
    for beetles in [[false; 3], [true, false, true]] {
        for bits in 0..8 {
            let settled = std::array::from_fn(|i| bits & (1 << i) != 0);
            let p = Pose {
                settled,
                groups: beetles.map(Species::original),
                home: settled.iter().filter(|&&yes| yes).count(),
                ..sample()
            };
            let mot = Motion::from_pose(&p);
            let rig = build_rig(&p, &mot);
            let mut m = Mesh::default();
            draw_collar(&mut m, &rig, &mot);
            for (i, &filled) in settled.iter().enumerate() {
                let point = collar_lamp(&p, 0., None, i);
                let full = m
                    .vertices
                    .iter()
                    .any(|v| Vec3::from(v.position).distance(point) < 0.001);
                assert_eq!(full, filled, "lamp {i} in {settled:?}");
            }
        }
    }
}

#[test]
fn the_three_lamps_clear_the_tail_of_the_swallow() {
    let frame = Frame::new(Vec3::ZERO, Quat::IDENTITY);
    for scatter in [0., 0.5, 1.] {
        let mot = Motion::from_pose(&Pose {
            scatter,
            ..sample()
        });
        let [left, center, right] = LAMP_ANGLES.map(|a| lamp_center(frame, &mot, a));
        assert!(center.x - left.x > 0.10 && right.x - center.x > 0.10);
        assert!(center.y + 0.05 < -0.06);
    }
}

#[test]
fn the_boot_meets_the_ground_on_a_flat_heel() {
    let pose = Pose {
        speed: 0.,
        ..sample()
    };
    let mot = Motion::from_pose(&pose);
    let rig = build_rig(&pose, &mot);
    for leg in rig.legs {
        let mut m = Mesh::default();
        draw_leg(&mut m, &rig, &mot, leg);
        let mut ends = [0_f32; 2];
        for v in m.vertices {
            let p = Vec3::from(v.position);
            if p.y < 0.0031 && p.z - leg.ankle.z > 0.04 {
                let x = p.x - leg.ankle.x;
                ends[0] = ends[0].min(x);
                ends[1] = ends[1].max(x);
            }
        }
        assert!(ends[1] - ends[0] > 0.04, "heel support {ends:?}");
    }
}

#[test]
fn the_last_petal_folds_with_its_group_and_seats_only_on_arrival() {
    use cf_gameplay::flight::{Events, Pose as State};

    // The trailing group can be any of the three. Measure the outer lip
    // and the enamel on the actual mesh, independently of the body fold.
    for (slot, angle) in LAMP_ANGLES.into_iter().enumerate() {
        let mut stance = Stance::default();
        let mut sample_lip = |tick: f32, distance: f32, home: bool| {
            let mut state = State {
                time: tick,
                ..State::default()
            };
            state.home[slot] = home;
            state.flock[slot] = state.center() + Vec3::Z * distance;
            stance.observe(state, Events::default());
            let p = Pose {
                stance,
                time: tick,
                settled: state.home,
                home: if home { 3 } else { 2 },
                ..sample()
            };
            let mot = Motion::from_pose(&p);
            let rig = build_rig(&p, &mot);
            let mut mesh = Mesh::default();
            draw_collar(&mut mesh, &rig, &mot);
            let center = lamp_center(rig.mask, &mot, angle);
            let outward = rig.mask.dir(vec3(angle.sin(), 0., angle.cos()));
            let mut front = f32::NEG_INFINITY;
            let mut filled = false;
            for vertex in &mesh.vertices {
                let delta = Vec3::from(vertex.position) - center;
                if delta.length() < 0.085 {
                    front = front.max(delta.dot(outward));
                    filled |= delta.length() < 0.001;
                }
            }
            assert_eq!(home, filled);
            front
        };
        let far = sample_lip(1., 2., false);
        let near = sample_lip(1.07, 0.24, false);
        let closed = sample_lip(1.08, 0., true);
        assert!(
            far - near > 0.014 && closed.abs() < 0.001,
            "slot {slot}: {far}, {near}, {closed}"
        );
    }
}
