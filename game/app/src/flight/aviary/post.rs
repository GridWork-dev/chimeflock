//! The peg, reed and folded fish are ornaments on the existing solid spool.
//! Only an outgoing scout moves the fish. The strips listen for the return.
use super::*;

const BEAD: Vec3 = vec3(-2., 2., 0.5);
const REED: Vec3 = vec3(0., 2., 0.55);

#[derive(Default, Debug)]
pub(super) struct Touch {
    pub(super) turn: f32,
    pub(super) nod: f32,
    pub(super) fan: f32,
    near: f32,
}

pub(super) fn sample(g: &Flight, p: Pose) -> Touch {
    let Some(group) = g.feint_group() else {
        return Touch::default();
    };
    let at = p.flock[group];
    let near = (1. - at.distance(BEAD) / 8.).clamp(0., 1.);
    let turn = ((at.x - BEAD.x) * 0.64).tanh() * near;
    let nod = ((1.38 - at.distance(REED)) * 1.2).clamp(0., 1.);
    let fan = ((1.12 - at.distance(BEAD)) * 2.7).clamp(0., 1.);
    Touch {
        turn,
        nod,
        fan,
        near,
    }
}

pub(super) fn draw(m: &mut Mesh, t: f32, g: &Flight, p: Pose) {
    let touch = sample(g, p);
    let x = Vec3::X;
    let y = Vec3::Y;
    let z = Vec3::Z;
    // Two gilt strides cross the open lane without adding another trigger.
    m.material = Material::Silk;
    let mark = PRACTICE + y * 0.021;
    loop_band(m, mark, x * 0.97, z * 1.19, 0.92, GOLD, 0.64);
    for s in [-1., 1.] {
        let toe = mark + x * s * 0.22;
        m.quad(
            toe - z * 0.49,
            toe + x * s * 0.164 - z * 0.07,
            toe + z * 0.41,
            toe - x * s * 0.117,
            PAPER,
            0.77,
        );
        m.tri(
            mark - z * 1.75,
            mark - z * 1.29 + x * s * 0.295,
            mark - z * 1.38,
            LEMON,
            0.69,
        );
    }
    m.material = Material::Bronze;
    diamond(m, REED, 0.59, INDIGO, 0.26);
    let face = REED + z * 0.087;
    loop_band(m, face, x * 0.292, y * 0.292, 0.84, GOLD, 0.62);
    diamond(m, face, 0.183, LEMON, 0.87 + touch.nod);
    let arm = BEAD + y * 2.35;
    reed(m, t, touch.nod, arm);
    cord(m, arm, BEAD, 0.014, LEMON);
    diamond(m, BEAD, 0.181, SEA, 0.82 + touch.fan);
    diamond(m, BEAD + z * 0.025, 0.078, PAPER, 1.);
    fish(m, t, touch);
}

fn reed(m: &mut Mesh, t: f32, nod: f32, arm: Vec3) {
    // The old spool supports a bent length of cane. Its two low leaves
    // part when a scout hits the front of the post instead of passing it.
    let stalk = |i: i32| {
        let u = i as f32 / 12.;
        let foot = REED + vec3(0., 0.31, 0.);
        let elbow = vec3(0., 4.91, 0.55);
        foot.lerp(elbow, u).lerp(elbow.lerp(arm, u), u)
    };
    let right = Vec3::X;
    for i in 0..12 {
        let a = stalk(i);
        let b = stalk(i + 1);
        cord(m, a, b, 0.059, GOLD);
        if i % 3 == 1 {
            m.tube(a, a.lerp(b, 0.19), 0.062, 0.062, 6, JADE, 0.32);
        }
    }
    for (i, side) in [(0, -1.), (1, 1.), (4, -1.), (7, 1.), (11, -1.)] {
        let root = stalk(i);
        let change = if i <= 1 { nod } else { 0. };
        let axis = right * side * (0.27 + 0.4 * change)
            + vec3(
                0.,
                0.43 - 0.48 * change + 0.061 * (t * 2.51 + i as f32).sin(),
                0.086 * side,
            );
        let tip = root + axis;
        let width = Vec3::Z.cross(axis) * 0.171;
        let peak = root + axis * 0.46 + Vec3::Z * 0.043;
        for (s, c) in [(-1., JADE), (1., SEA)] {
            let edge = root + axis * 0.39 + width * s;
            m.tri(root, peak, edge, c, 0.41 + change);
            m.tri(tip, peak, edge, c, 0.41 + change);
        }
        cord(m, peak, tip, 0.012, LEMON);
    }
    diamond(m, arm, 0.128, JADE, 0.75);
    cord(m, vec3(0., 4.83, 0.), arm, 0.017, GINGER);
}

fn fish(m: &mut Mesh, t: f32, touch: Touch) {
    // This swivel is pinned through the paper cheek. The nose points down
    // at the plumb on contact. A miss tilts it to the scout's actual side.
    let pivot = BEAD + Vec3::Y * 1.066;
    let idle = 0.097 * (t * 2.7).sin() - 0.081;
    let turn = idle * (1. - touch.near) - PI * 0.5 * touch.near + touch.turn * 1.36;
    let twist = 0.16 * (t * 1.92).sin() - 0.08;
    let rotation = Quat::from_rotation_y(twist) * Quat::from_rotation_z(turn);
    let at = |x, y, z| pivot + rotation * vec3(x, y, z);
    let nose = at(0.552, 0., 0.);
    let throat = at(0.083, -0.264, 0.);
    let brow = at(0.114, 0.265, 0.);
    let fins = [at(-0.171, -0.205, 0.), at(-0.171, 0.205, 0.)];
    let tail = at(-0.514, 0., 0.);
    let fan = touch.fan;
    m.material = Material::Silk;
    for side in [-1., 1.] {
        let cheek = at(0.133, 0., 0.164 * side);
        let spine = at(-0.144, 0.016, 0.161 * side);
        let hip = at(-0.346, -0.045, 0.097 * side);
        m.tri(nose, brow, cheek, PAPER, 0.82);
        m.tri(nose, throat, cheek, LEMON, 0.75);
        m.quad(brow, cheek, spine, fins[1], SEA, 0.72);
        m.quad(throat, cheek, spine, fins[0], JADE, 0.54);
        for fin in fins {
            m.tri(spine, fin, hip, PAPER, 0.76);
            m.tri(hip, fin, tail, GINGER, 0.72);
        }
        // The eye is stamped onto the sloping cheek, including the
        // reverse face seen by a visitor coming back through the arch.
        let lid = nose * 0.34 + cheek * 0.43 + brow * 0.23;
        let normal = (brow - nose).cross(cheek - nose).normalize() * side;
        let forward = (nose - cheek).normalize();
        let iris = |r: f32, z: f32| {
            let left = forward * r;
            let up = normal.cross(left);
            let eye = lid + normal * z;
            [eye + left, eye + up, eye - left, eye - up]
        };
        let [a, b, c, d] = iris(0.061, 0.004);
        m.quad(a, b, c, d, GOLD, 0.74);
        let [a, b, c, d] = iris(0.039, 0.009);
        m.quad(a, b, c, d, INK, 0.);
        let flap = at(-0.285, -0.194 - fan * 0.12, (0.237 + fan * 0.072) * side);
        m.tri(cheek, spine, flap, LEMON, 0.42 + fan);
        m.tri(cheek, flap, throat, GINGER, 0.69);
        cord(m, cheek, flap, 0.016, PAPER);
    }
    // Pleats share their creases. The narrow folded roll becomes a broad
    // fork with two lit tips only while the departing group is at the bead.
    let rim = |i: i32| {
        let s = i as f32 / 5.;
        let a = s * (0.154 + 0.937 * fan);
        let length = 0.211 + 0.368 * s.abs();
        let depth = 0.017 + 0.039 * fan;
        at(
            -0.514 - length * a.cos(),
            length * a.sin(),
            if i % 2 == 0 { depth } else { -depth },
        )
    };
    for i in -5..5 {
        let a = rim(i);
        let b = rim(i + 1);
        let ink = if i % 2 == 0 { GINGER } else { CLAY };
        let hem = |p| tail.lerp(p, 0.78);
        m.tri(tail, hem(a), hem(b), ink, 0.63 + fan * 0.53);
        m.quad(a, b, hem(b), hem(a), PAPER, 0.71 + fan);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::mesh::Vertex;

    #[test]
    fn the_fan_opens_in_silhouette_and_both_eyes_stay_on_the_paper() {
        let colors = |v: &Vertex| {
            let start = Vertex::LAYOUT.attributes[2].offset as usize;
            let bytes = &bytemuck::bytes_of(v)[start..];
            u32::from_be_bytes([0, bytes[0], bytes[1], bytes[2]])
        };
        for t in [0., 1.6, 2.4] {
            let size = |fan| {
                let mut m = Mesh::default();
                fish(
                    &mut m,
                    t,
                    Touch {
                        fan,
                        near: 1.,
                        ..Touch::default()
                    },
                );
                // View the pleats from the gold mark and from the far arch.
                let mut width = [0_f32; 2];
                let mut eyes = [0; 2];
                for face in m.vertices.chunks_exact(3) {
                    let [a, b, c] = [0, 1, 2].map(|i| Vec3::from(face[i].position));
                    let center = (a + b + c) / 3.;
                    let normal = (b - a).cross(c - a);
                    if colors(&face[0]) == INK {
                        let index = usize::from(center.z > BEAD.z);
                        eyes[index] += 1;
                        assert!(m.vertices.chunks_exact(3).any(|tri| {
                            if colors(&tri[0]) != PAPER {
                                return false;
                            }
                            let [p, q, r] = [0, 1, 2].map(|i| Vec3::from(tri[i].position));
                            let out = (q - p).cross(r - p).normalize();
                            ((center - p).dot(out).abs() - 0.009).abs() < 0.0001
                                && normal.normalize().dot(out).abs() > 0.999
                        }));
                    }
                    if center.y > BEAD.y + 1.58 {
                        for (w, eye) in width.iter_mut().zip([PRACTICE + Vec3::Y * 1.6, GATE]) {
                            *w += normal.dot((eye - center).normalize()).abs() * 0.5;
                        }
                    }
                }
                assert_eq!(eyes, [2, 2]);
                width
            };
            let folded = size(0.);
            for (small, large) in folded.into_iter().zip(size(1.)) {
                assert!(small > 0.01 && large > small * 2., "{small} {large}");
            }
        }
    }
}
