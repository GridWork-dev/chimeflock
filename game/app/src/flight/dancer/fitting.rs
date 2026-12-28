use super::{steps::in_sight, tests::sample, *};
use crate::flight::mesh::Vertex;
use glam::vec3;
use std::collections::HashSet;

#[test]
fn every_fitting_keeps_the_same_mask_pivot_and_upload_budget() {
    let mut mesh = Mesh::moving();
    mesh.material = Material::Feather;
    for scatter in [0., 0.5, 1.] {
        let p = Pose {
            scatter,
            airborne: scatter,
            bank: 0.65 * scatter,
            ..sample()
        };
        mesh.vertices.clear();
        let center = draw_prepared(&mut mesh, &p, 0., None);
        let base = mesh.vertices.len() / 3;
        for mask in 0..=2 {
            for mantle in 0..=2 {
                for sash in 0..=2 {
                    for dye in 0..=2 {
                        let outfit = Outfit {
                            mask,
                            mantle,
                            sash,
                            dye,
                        };
                        mesh.vertices.clear();
                        let at = draw_outfit(&mut mesh, &p, 0., None, outfit, Cut::default());
                        assert_eq!(center, at);
                        assert!(mesh.material == Material::Feather);
                        let tris = mesh.vertices.len() / 3;
                        assert!(
                            (600..base + 2500).contains(&tris),
                            "{outfit:?}, {tris} triangles, {base} plain"
                        );
                        assert!(
                            mesh.vertices.iter().all(|v| {
                                let pos = Vec3::from(v.position);
                                pos.is_finite() && pos.distance(p.feet) < 4.5 && pos.y >= 0.
                            }),
                            "{outfit:?} at {scatter}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn persimmon_and_plum_preserve_the_feather_alphabet() {
    let mut m = Mesh::default();
    m.material = Material::Feather;
    let material = |m: &mut Mesh, color| {
        m.vertices.clear();
        m.tri(Vec3::ZERO, Vec3::X, Vec3::Y, color, 0.);
        // Read the actual material byte bound to the GPU, including
        // any change Mesh::tri made while choosing an alphabet.
        let rgba = Vertex::LAYOUT.attributes[2].offset as usize;
        bytemuck::bytes_of(&m.vertices[0])[rgba + 3]
    };
    assert_eq!(material(&mut m, VERMILION), Material::Silk as u8);
    for dye in 0..=2 {
        let mut mot = Motion::from_pose(&sample());
        mot.outfit.dye = dye;
        let colors = mot.dye();
        for color in [
            colors.main,
            colors.shade,
            colors.sheen,
            colors.quill,
            colors.fold,
            colors.shoulder,
        ] {
            assert_eq!(
                material(&mut m, color),
                Material::Feather as u8,
                "{color:x}"
            );
        }
    }
}

// Project only triangles changed by a single fitting. A changed triangle
// behind the cloak or inside the mask cannot pass either sight line.
fn visible_change(before: &HashSet<&[u8]>, after: &Mesh, eye: Vec3) -> bool {
    let mut area = 0.;
    for triangle in after.vertices.chunks_exact(3) {
        if before.contains(bytemuck::cast_slice::<Vertex, u8>(triangle)) {
            continue;
        }
        let [a, b, c] = [0, 1, 2].map(|i| Vec3::from(triangle[i].position));
        let center = (a + b + c) / 3.;
        let ray = (eye - center).normalize();
        let projected = 0.5 * (b - a).cross(c - a).dot(ray).abs();
        if projected > 0.00002 && in_sight(eye, center + ray * 0.0001, after) {
            area += projected;
            if area > 0.003 {
                return true;
            }
        }
    }
    false
}

#[test]
fn each_piece_is_visible_from_both_sides_during_a_stride() {
    let p = Pose {
        speed: 1.6,
        stride: 0.63,
        ..sample()
    };
    let mut before = Mesh::moving();
    let mut after = Mesh::moving();
    for slot in 0..4 {
        let fitting = |mesh: &mut Mesh, choice| {
            let mut o = Outfit::default();
            *[&mut o.mask, &mut o.mantle, &mut o.sash, &mut o.dye][slot] = choice;
            mesh.material = Material::Feather;
            mesh.vertices.clear();
            draw_outfit(mesh, &p, 0., None, o, Cut::default());
        };
        for (a, b) in [(0, 1), (0, 2), (1, 2)] {
            fitting(&mut before, a);
            fitting(&mut after, b);
            let old = before
                .vertices
                .chunks_exact(3)
                .map(bytemuck::cast_slice)
                .collect();
            assert!(!visible_change(&old, &before, vec3(0.47, 1.4, -3.5)));
            for z in [-3.5, 3.5] {
                assert!(
                    visible_change(&old, &after, vec3(0.47, 1.4, z)),
                    "slot {slot}, {a} to {b} from {z}"
                );
            }
        }
    }
}

#[test]
fn a_turn_moves_knot_and_crown_with_the_same_bones() {
    let p = Pose {
        speed: 7.6,
        airborne: 0.43,
        scatter: 0.41,
        pitch: 0.18,
        bank: -0.31,
        ..sample()
    };
    let turned = Pose {
        yaw: -1.18,
        feet: vec3(4., 0., 3.2),
        ..p
    };
    for style in [1, 2] {
        let trim = |p: &Pose| {
            let mut mesh = Mesh::default();
            let mut mot = Motion::from_pose(p);
            mot.outfit.mask = style;
            mot.outfit.sash = style;
            let rig = build_rig(p, &mot);
            sash::knot(&mut mesh, rig.pelvis, &mot);
            for side in [-1., 1.] {
                wardrobe::crown(&mut mesh, rig.mask, side, &mot);
            }
            mesh.vertices
        };
        let a = trim(&p);
        let b = trim(&turned);
        assert!(a.len() > 400 && a.len() == b.len());
        for (v, w) in a.iter().zip(b) {
            let target = turned.feet + Quat::from_rotation_y(turned.yaw) * Vec3::from(v.position);
            assert!(target.distance(Vec3::from(w.position)) < 0.0001);
        }
    }
}

#[test]
fn banked_fittings_clear_the_nape_and_collar() {
    use crate::flight::camera::Camera;
    use cf_gameplay::flight::{Court, DT, Pose as FlightPose};
    let mut cloth = Mesh::default();
    for bank in [-0.68, 0.68] {
        let state = FlightPose {
            feet: vec3(0., 3., 5.),
            velocity: Vec3::NEG_Z * 17.,
            airborne: 1.,
            scatter: 1.,
            bank,
            ..FlightPose::default()
        };
        let eye = Camera::default()
            .update(state, &Court::default(), 16. / 9., DT, false)
            .eye;
        for style in [1, 2] {
            let mut clear = [0; 4];
            for i in 0..16 {
                let p = Pose {
                    feet: state.feet,
                    speed: 17.,
                    pitch: 0.,
                    bank,
                    time: i as f32 / 16.,
                    airborne: 1.,
                    scatter: 1.,
                    ..sample()
                };
                let mut mot = Motion::from_pose(&p);
                mot.outfit = Outfit {
                    mask: style,
                    mantle: style,
                    sash: style,
                    dye: style,
                };
                let rig = build_rig(&p, &mot);
                cloth.vertices.clear();
                draw_cloak(&mut cloth, &rig, &mot);
                for side in [-1., 1.] {
                    wardrobe::crown(&mut cloth, rig.mask, side, &mot);
                }
                for (j, angle) in LAMP_ANGLES.into_iter().enumerate() {
                    clear[j] +=
                        usize::from(in_sight(eye, lamp_center(rig.mask, &mot, angle), &cloth));
                }
                clear[3] += usize::from(in_sight(eye, rig.mask.point(Vec3::Z * 0.131), &cloth));
            }
            assert!(
                clear.iter().all(|&n| n >= 14),
                "{style} at {bank} bank, {clear:?}/16"
            );
        }
    }
}

#[test]
fn the_flying_collar_clears_the_chin_when_the_lens_passes_under_the_arch() {
    for side in [-1., 1.] {
        // The boom can pass almost directly below the mask while the
        // returning figure banks between the pier and the deck.
        let p = Pose {
            feet: vec3(0., 0.635, 0.),
            yaw: side * 1.157,
            bank: side * 0.415,
            pitch: -0.015,
            speed: 11.6,
            airborne: 1.,
            scatter: 0.994,
            time: 1.258,
            ..sample()
        };
        let eye = vec3(side * 0.161, 0.211, -0.153);
        for mantle in 0..=2 {
            let mut mot = Motion::from_pose(&p);
            mot.outfit.mantle = mantle;
            let rig = build_rig(&p, &mot);
            let mut cloth = Mesh::default();
            draw_cloak(&mut cloth, &rig, &mot);
            draw_collar(&mut cloth, &rig, &mot);
            for u in [-0.4, 0., 0.4] {
                let chin = porcelain(rig.mask, u, -0.64, true, 0.);
                assert!(
                    in_sight(eye, chin, &cloth),
                    "bank {side}, mantle {mantle}, chin {u}"
                );
            }
        }
    }
}
