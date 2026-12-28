//! One folded gold wing for the chosen side. Its shorter inner feathers
//! open on a long hold. Two jade wings meet only at the real endpoint.
use super::{Flight, Mesh, Pose, Vec3, View};
use crate::flight::{guidance::Waymark, ink::Material};
#[cfg(test)]
use cf_gameplay::flight::Species;

const GOLD: u32 = 0xffbd4d;
const JADE: u32 = 0x6ff5cf;
const WHITE: u32 = 0xfff5ce;

pub(super) fn draw(m: &mut Mesh, game: &Flight, p: Pose, view: View, mask: Vec3, mark: Waymark) {
    let Some(i) = game.feint_group() else { return };
    let Some(goal) = game.feint_target() else {
        return;
    };
    let wing = game.feint_wing();
    if wing.is_none() && !game.feint_bent() {
        return;
    }
    let at = p.flock[i];
    let sight = (view.aim - view.eye).normalize_or_zero();
    let ray = at - view.eye;
    if ray.dot(sight) < 1.1 || at.distance(mask) < 0.75 {
        return;
    }
    let up = Vec3::Y;
    let front = (goal - at).with_y(0.).normalize_or(p.forward());
    let flight_side = front.cross(up);
    let screen_side = sight.cross(up).normalize_or(flight_side);
    // The choice uses the departing group's bearing. Once the turn is
    // complete, the answer faces the camera, including during a look back.
    let scale = (ray.length() * 0.125).clamp(0.59, 1.25);
    // On an orbit the scout can cross between the lens and the face.
    // Leave a clear cone for the mask even when scenery fade is disabled.
    let line = mask - view.eye;
    let axis = line.normalize_or_zero();
    let depth = ray.dot(axis);
    if depth < line.length() && ray.cross(axis).length() < 1.9 * scale + 0.21 {
        return;
    }
    let bob = if mark.still() {
        0.
    } else {
        0.064 * (mark.clock() * 6.8).sin()
    };
    let base = at + up * ((0.71 + bob) * scale);
    let material = m.material;
    m.material = Material::Chime;
    m.scenery(|m| {
        if let Some((side, tight)) = wing {
            let out = flight_side * side;
            let here = base + out * (0.32 * scale);
            plume(m, here, out * scale, up * scale, GOLD);
            if tight {
                plume(
                    m,
                    here + up * (0.213 * scale),
                    out * (0.69 * scale),
                    up * (0.79 * scale),
                    WHITE,
                );
            }
        } else if game.feint_arrived() {
            for s in [-1., 1.] {
                plume(m, base, screen_side * (s * scale * 0.87), up * scale, JADE);
            }
            let y = up * scale * 0.176;
            let x = screen_side * scale * 0.079;
            m.quad(base - x, base + y, base + x, base - y, WHITE, 2.16);
        } else {
            // Two brief slipstream cuts follow a moving turn. A blocked
            // turn loses its light at once, like a recalled group.
            let old = game.interpolated(0.).flock[i];
            let tail = (game.pose.flock[i] - old).clamp_length_max(0.21) * 3.8;
            for s in [-1., 1.] {
                let h = at + up * (0.21 * scale) + flight_side * (s * scale * 0.41);
                let y = up * (0.069 * scale);
                m.tri(
                    h - y,
                    h + y,
                    h - tail + flight_side * (s * scale * 0.15),
                    JADE,
                    2.27,
                );
            }
        }
    });
    m.material = material;
}

fn plume(m: &mut Mesh, base: Vec3, out: Vec3, up: Vec3, color: u32) {
    // A forked pennant with a separate folded lip stays readable even
    // when the group consists of beetles or the motion option is reduced.
    let root = base + up * 0.081;
    let elbow = base + out * 0.41 + up * 0.123;
    let tip = base + out * 0.97 + up * 0.48;
    let cut = base + out * 0.471 + up * 0.027;
    let low = base + out * 0.71 + up * 0.097;
    let chin = base + out * 0.32 - up * 0.097;
    m.tri(root, base, elbow, color, 1.66);
    m.tri(base, elbow, cut, color, 1.97);
    m.tri(elbow, tip, cut, color, 2.24);
    m.tri(base, chin, low, color, 1.54);
    m.tri(elbow, tip, elbow + up * 0.051, WHITE, 1.64);
}

#[cfg(test)]
mod tests {
    use super::*;
    use cf_gameplay::flight::{
        Input,
        journey::{CarpReel, Journey},
    };
    use glam::Vec2;

    #[test]
    fn real_scout_marks_only_the_chosen_side_then_both_wings_on_arrival() {
        for side in [-1., 1.] {
            for tight in [false, true] {
                let mut progress = CarpReel::start().0.progress;
                progress.outing.curve = true;
                progress.outing.tight = tight;
                progress.groups[2] = Species::original(tight);
                assert!(progress.valid());
                let (mut n, mut g) = Journey::resume(progress);
                let mut arrived = false;
                for tick in 0..115 {
                    n.step(
                        &mut g,
                        Input {
                            launch: tick == 0,
                            held: tick < 109,
                            feint: tick == 0,
                            feint_held: tick < 64,
                            hover: true,
                            movement: Vec2::X * (0.22 * side * f32::from(tick == 10)),
                            ..Input::default()
                        },
                        false,
                    );
                    let p = g.pose;
                    let mask = p.center();
                    let view = View {
                        eye: mask + Vec3::Z * 5.,
                        aim: mask,
                        fov: 1.,
                        aspect: 1.6,
                    };
                    let mut mesh = Mesh::default();
                    draw(
                        &mut mesh,
                        &g,
                        p,
                        view,
                        mask,
                        Waymark::default().stilled(true),
                    );
                    assert!(mesh.material == Material::Timber);
                    let count = mesh.vertices.len() / 3;
                    if !(10..109).contains(&tick) {
                        assert_eq!(count, 0);
                    } else if tick < 64 {
                        assert_eq!(count, if tight && tick >= 48 { 10 } else { 5 });
                        assert!(
                            mesh.vertices
                                .iter()
                                .all(|v| (v.position[0] - p.flock[2].x) * side > 0.)
                        );
                    } else if g.feint_arrived() {
                        arrived = true;
                        assert_eq!(count, 12);
                        for hand in [-1., 1.] {
                            assert!(
                                mesh.vertices
                                    .iter()
                                    .any(|v| (v.position[0] - p.flock[2].x) * hand > 0.65)
                            );
                        }
                    } else {
                        assert_eq!(count, 2);
                    }
                    if tick == 28 {
                        // Looking back through the hovering group must
                        // not put a second bright emblem over the mask.
                        let near = View {
                            eye: p.flock[2] - Vec3::Z * 1.75,
                            ..view
                        };
                        mesh.vertices.clear();
                        draw(
                            &mut mesh,
                            &g,
                            p,
                            near,
                            mask,
                            Waymark::default().timed(p.time),
                        );
                        assert!(mesh.vertices.is_empty());
                    }
                }
                assert!(arrived);
            }
        }
    }
}
