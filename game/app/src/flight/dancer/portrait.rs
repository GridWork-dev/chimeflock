//! Shared breath between the mask and the first starling. Keep the
//! hand, feet and folded plumage on the same perch through each flutter.
use super::*;
#[cfg(test)]
use cf_gameplay::flight::Species;
use glam::vec3;

mod costume;
mod starling;

struct Greeting {
    rig: Rig,
    hand: Frame,
    perch: Frame,
    flutter: f32,
}

impl Greeting {
    fn new(p: &Pose, m: &Motion) -> Self {
        let t = m.time;
        let mut rig = build_rig(p, m);
        let breath = (t * 1.83).sin();
        let answer = (0.5 + 0.5 * (t * 1.14 - 1.23).cos()).powi(6);
        let flutter = (0.5 + 0.5 * (t * 1.14 - 0.46).cos()).powi(8);
        let turn = -0.41 + 0.055 * (t * 1.34).cos();
        let nod = -0.094 + 0.029 * breath - 0.092 * answer;
        let roll = -0.094 + 0.063 * (t * 1.58 + 1.1).sin();
        let yaw = rig.yaw_frame;
        let chest = Frame::new(
            rig.chest.origin + yaw.dir(vec3(0.009 * breath, 0., -0.015 - 0.004 * breath)),
            rig.chest.rot * quat_yxz(0.086 + 0.033 * breath, -0.046, -0.027 * answer),
        );
        rig.chest = chest;
        rig.mantle = chest.child(vec3(0., 0.044, 0.068), Quat::IDENTITY);
        rig.mask.rot = yaw.rot * quat_yxz(turn, nod, roll);
        rig.mask.origin =
            chest.point(vec3(0., 0.065, -0.01)) + rig.mask.dir(vec3(0., 0.155, -0.016));

        let resting = chest.point(vec3(-0.215, -0.015, 0.01));
        let (elbow, wrist) = compute_arm_joints(&chest, resting, m, -1., 0.4);
        rig.arms[0] = Arm {
            shoulder: resting,
            elbow,
            wrist,
        };
        let reach = yaw.child(
            vec3(
                0.356 + 0.008 * breath,
                1.348 + 0.009 * breath + 0.012 * answer,
                -0.372 - 0.008 * answer,
            ),
            quat_yxz(-0.71 + 0.02 * breath, 0.081 + 0.027 * answer, 0.206),
        );
        let shoulder = chest.point(vec3(0.215, -0.015, 0.01));
        let elbow = solve_two_bone_ik(
            shoulder,
            reach.origin,
            0.29,
            0.27,
            yaw.dir(vec3(0.54, -1., 0.04)),
        );
        rig.arms[1] = Arm {
            shoulder,
            elbow,
            wrist: reach.origin,
        };
        let perch = reach.child(
            vec3(0., 0.022, -0.091),
            Quat::from_rotation_z(-0.16) * Quat::from_rotation_y(PI),
        );
        Self {
            rig,
            hand: reach,
            perch,
            flutter,
        }
    }
}

pub(super) fn draw(m: &mut Mesh, p: &Pose) {
    let mot = Motion::from_pose(p);
    let greeting = Greeting::new(p, &mot);
    let rig = &greeting.rig;
    let material = m.material;
    m.material = Material::Feather;
    for leg in rig.legs {
        draw_leg(m, rig, &mot, leg);
    }
    draw_arm_and_sleeve(m, rig, &mot, rig.arms[0], -1.);
    draw_torso_and_obi(m, rig, &mot);
    draw_layered_skirt(m, rig, &mot);
    draw_cloak(m, rig, &mot);
    draw_collar(m, rig, &mot);
    draw_mask_and_headdress(m, rig, &mot);
    costume::paint(m, &greeting, &mot);
    starling::draw(m, &greeting, mot.time);
    m.material = material;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_feet_stay_on_the_palm_through_the_greeting() {
        let mut p = Pose {
            stance: Default::default(),
            feet: vec3(0., 0., 21.),
            yaw: 0.,
            pitch: 0.,
            bank: 0.,
            stride: 0.,
            speed: 0.,
            airborne: 0.,
            scatter: 0.,
            landing: 0.,
            time: 0.,
            home: 3,
            bow: 0.,
            response: Response::default(),
            groups: [Species::Starling; 3],
            bats: [false; 3],
            settled: [true; 3],
            swapped: 0.,
        };
        let mut mesh = Mesh::default();
        for i in 0..=360 {
            p.time = i as f32 / 60.;
            let g = Greeting::new(&p, &Motion::from_pose(&p));
            let arm = g.rig.arms[1];
            assert!((arm.shoulder.distance(arm.elbow) - 0.29).abs() < 0.001);
            assert!((arm.elbow.distance(g.hand.origin) - 0.27).abs() < 0.001);
            let feet = [-1., 1.]
                .map(|s| g.hand.rot.conjugate() * (starling::foot(g.hand, s) - g.hand.origin));
            assert!(feet[0].z < feet[1].z - 0.02);
            for toe in feet {
                assert!(toe.x.abs() < 0.029 && (0.014..0.019).contains(&toe.y));
                assert!((-0.104..-0.06).contains(&toe.z));
            }
            if i % 40 == 0 {
                mesh.vertices.clear();
                draw(&mut mesh, &p);
                assert!(mesh.material == Material::Timber);
                assert!((1..16_000).contains(&(mesh.vertices.len() / 3)));
                assert!(
                    mesh.vertices
                        .iter()
                        .all(|v| Vec3::from(v.position).distance(p.feet) < 3.)
                );
            }
        }
    }
}
