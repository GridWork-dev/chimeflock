//! The starlings skim the direct route. Porcelain beetles carry a wider
//! turn to the opposite shoulder. Both routes follow the running Saint.
use crate::flight::{camera::View, garden, ink::Material, mesh::Mesh};
use cf_gameplay::flight::{Pose, Species, journey::PERCH};
use glam::{Vec3, vec3};
use std::f32::consts::TAU;

const COUNT: usize = 4;
const STAGGER: f32 = 0.072;
const DURATION: f32 = 1. - (COUNT - 1) as f32 * STAGGER;

pub(super) fn draw(
    m: &mut Mesh,
    p: Pose,
    view: View,
    swapped: f32,
    trade: [Species; 2],
    quiet: bool,
) {
    if !(0. < swapped && swapped < 1.) {
        return;
    }
    let age = 1. - swapped;
    let material = m.material;
    let sight = (view.aim - view.eye).normalize_or(p.forward());
    let across = p.forward().cross(Vec3::Y);
    let span = (PERCH - p.center()).with_y(0.);
    // The wide turn stays on the same world-space side in either direction.
    // Ease the side offset away if the player flies directly over the bowl.
    let lane = span.cross(Vec3::Y) / span.length().max(0.86);
    m.material = Material::Feather;
    m.guardian(|m| {
        for j in 0..COUNT {
            let index = j as f32;
            let u = (age - index * STAGGER) / DURATION;
            if !(0. < u && u < 1.) {
                continue;
            }
            let fan = index - 1.5;
            let collar = p.center() + across * (fan * 0.16) - p.forward() * 0.18
                + Vec3::Y * (0.17 - 0.12 * p.scatter);
            // Pick every second beetle in the seven circling the perch.
            let angle = TAU * index * 2. / 7. + p.time * 0.84;
            let rim = PERCH + vec3(angle.sin() * 0.66, 0.061, angle.cos() * 0.66);
            for species in Species::ALL {
                if !trade.contains(&species) {
                    continue;
                }
                let shell = species == Species::Beetle;
                let from_bowl = species == trade[1];
                let t = if from_bowl { 1. - u } else { u };
                let arch = if species == Species::Spider {
                    Vec3::Y * (1.06 + fan * 0.13) - lane * 0.68
                } else if shell {
                    Vec3::Y * (0.77 + fan * 0.178) + lane * (1.42 - fan * 0.15)
                } else {
                    Vec3::Y * (0.49 + fan * 0.152) - lane * (0.04 + fan * 0.08)
                };
                let center = collar.lerp(rim, t) + arch * (4. * t * (1. - t));
                let depth = (center - view.eye).dot(sight);
                if depth < 0.61 {
                    continue;
                }
                // Analytic tangent including the velocity of the moving handoff.
                let tangent = rim - collar + arch * (4. - 8. * t);
                let direction = if from_bowl { -tangent } else { tangent };
                let motion = direction + p.velocity * ((1. - t) * DURATION);
                let forward = motion.normalize_or(p.forward());
                let scale = ease(u.min(1. - u) * 7.) * ease((depth - 0.61) * 0.78);
                // Two short calligraphic tails on the outside pair. Moving
                // the endpoint back along the runner's velocity keeps the
                // threads on the arc the wings just travelled. Leave the
                // actual departing and incoming animals clear in both modes.
                if !quiet && (j == 0 || j == COUNT - 1) && u > 0.08 {
                    let path = |f: f32| {
                        let delta = u.min(0.21) * f;
                        let v = if from_bowl { t + delta } else { t - delta };
                        let then = collar - p.velocity * (delta * DURATION);
                        then.lerp(rim, v) + arch * (4. * v * (1. - v))
                    };
                    let width = motion.cross(sight).normalize_or(across) * scale;
                    for k in 1..7 {
                        let a = path(k as f32 / 7.);
                        let b = path((k + 1) as f32 / 7.);
                        if (a - view.eye).dot(sight).min((b - view.eye).dot(sight)) < 0.72 {
                            break;
                        }
                        let w = width * (1. - k as f32 / 7.);
                        if shell {
                            let mid = a.lerp(b, 0.49);
                            m.quad(a, mid + w * 0.09, b, mid - w * 0.09, 0x72f6df, 1.7);
                        } else {
                            m.quad(
                                a + w * 0.036,
                                a - w * 0.036,
                                b - w * 0.027,
                                b + w * 0.027,
                                0xffd771,
                                1.74,
                            );
                        }
                    }
                }
                if species == Species::Spider {
                    crate::flight::silk::spider(
                        m,
                        center,
                        forward,
                        0.17 * scale,
                        p.time + index,
                        false,
                    );
                } else if shell {
                    garden::beetle(m, center, forward, 0.88 * scale, p.time + index * 0.26);
                } else {
                    starling(m, center, forward, scale, p.time * 23. + index * 2.68);
                }
            }
        }
    });
    m.material = material;
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// Forked tail, vermilion throat and a gilt glint on each leading edge.
// The outer quills trail the upstroke, then catch up on the downstroke.
fn starling(m: &mut Mesh, center: Vec3, forward: Vec3, scale: f32, phase: f32) {
    let side = forward.cross(Vec3::Y).normalize_or(Vec3::X);
    let up = side.cross(forward);
    let r = 0.20 * scale;
    let point = |x, y, z| center + (side * x + up * y + forward * z) * r;
    let bill = point(0., 0.13, 1.08);
    let brow = point(0., 0.19, 0.76);
    let breast = point(0., -0.226, 0.262);
    let back = point(0., 0.136, -0.12);
    let rump = point(0., 0., -0.64);
    for s in [-1., 1.] {
        let cheek = point(s * 0.135, 0.035, 0.72);
        let shoulder = point(s * 0.236, 0.032, 0.31);
        let tail = point(s * 0.26, 0.082, -1.17);
        m.tri(brow, cheek, bill, 0xffcb65, 1.05);
        m.quad(brow, cheek, shoulder, back, 0x254369, 0.32);
        m.tri(cheek, shoulder, breast, 0xff4b32, 0.93);
        m.tri(shoulder, breast, rump, 0x12192e, 0.18);
        m.tri(shoulder, back, rump, 0x1d2548, 0.21);
        m.tri(shoulder, rump, tail, 0x131729, 0.29);
        m.tri(
            tail,
            rump,
            tail.lerp(shoulder, 0.17) + up * r * 0.033,
            0xffb060,
            1.06,
        );

        let elbow = point(s * 0.73, 0.16 + phase.sin() * 0.58, 0.19);
        let wrist = point(s * 1.14, 0.084 + (phase - 0.34).sin() * 0.96, -0.12);
        let vane = point(s * 0.71, (phase - 0.28).sin() * 0.54, -0.38);
        let edge = elbow + up * (0.12 * r) + forward * (0.146 * r);
        m.quad(back, shoulder, elbow, vane, 0x233f65, 0.31);
        m.tri(elbow, wrist, vane, 0x142d49, 0.23);
        m.tri(shoulder, elbow, edge, 0x86dbc7, 1.28);
        m.tri(edge, elbow, wrist, 0xffda83, 1.93);
        for i in 0..3 {
            let f = i as f32 / 3.;
            let root = wrist.lerp(vane, f);
            let tip = point(
                s * (1.41 - 0.69 * f),
                (phase - 0.54).sin() * (1.03 - f * 0.55),
                -0.47 - f * 0.22,
            );
            m.tri(root, wrist.lerp(vane, f + 1. / 3.), tip, 0x0d162d, 0.18);
            m.tri(
                root,
                tip,
                root.lerp(vane, 0.13) + up * (r * 0.025),
                0x60a799,
                0.67,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_directions_finish_cleanly_and_skip_the_near_plane() {
        let mut m = Mesh::default();
        let mut p = Pose {
            feet: vec3(-4., 0., 9.),
            velocity: Vec3::NEG_Z * 8.,
            ..Pose::default()
        };
        let mut view = View {
            eye: vec3(-4., 2.55, 14.),
            aim: PERCH,
            fov: 1.,
            aspect: 1.6,
        };
        for incoming in [false, true] {
            for amount in [1., 0., -1., f32::NAN] {
                draw(
                    &mut m,
                    p,
                    view,
                    amount,
                    [Species::original(!incoming), Species::original(incoming)],
                    false,
                );
                assert!(m.vertices.is_empty());
            }
            p.time = 0.5;
            draw(
                &mut m,
                p,
                view,
                0.5,
                [Species::original(!incoming), Species::original(incoming)],
                false,
            );
            assert!((440..690).contains(&(m.vertices.len() / 3)));
            let mut quiet = Mesh::default();
            draw(
                &mut quiet,
                p,
                view,
                0.5,
                [Species::original(!incoming), Species::original(incoming)],
                true,
            );
            assert!(
                quiet.vertices.len() / 3 >= 440 && m.vertices.len() > quiet.vertices.len(),
                "both the animals and their paths must read: {} full, {} quiet",
                m.vertices.len() / 3,
                quiet.vertices.len() / 3
            );
            assert!(
                m.vertices
                    .iter()
                    .all(|v| Vec3::from(v.position).distance(PERCH) < 5.)
            );
            assert!(m.material == Material::Timber);
            m.vertices.clear();
            view.aim = view.eye + Vec3::Z;
            draw(
                &mut m,
                p,
                view,
                0.5,
                [Species::original(!incoming), Species::original(incoming)],
                false,
            );
            assert!(m.vertices.is_empty());
            view.aim = PERCH;
        }
    }

    #[test]
    fn swapping_back_reverses_the_two_departures() {
        let p = Pose {
            feet: vec3(-3., 0., 8.),
            ..Pose::default()
        };
        let view = View {
            eye: vec3(-4., 3., 14.),
            aim: PERCH,
            fov: 1.,
            aspect: 1.6,
        };
        for incoming in [true, false] {
            let mut mesh = Mesh::default();
            // Only the leading pair has launched. The first vertex is a
            // starling and the last belongs to the porcelain beetle.
            draw(
                &mut mesh,
                p,
                view,
                0.96,
                [Species::original(!incoming), Species::original(incoming)],
                false,
            );
            let (bird, beetle) = if incoming {
                (p.center(), PERCH)
            } else {
                (PERCH, p.center())
            };
            assert!(
                mesh.vertices
                    .first()
                    .is_some_and(|v| Vec3::from(v.position).distance(bird) < 1.)
            );
            assert!(
                mesh.vertices
                    .last()
                    .is_some_and(|v| Vec3::from(v.position).distance(beetle) < 1.)
            );
        }
    }
}
