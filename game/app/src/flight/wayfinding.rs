//! Folded route silk. Each piece lives in world space and shares the
//! through-camera fade of the gates. No particle layer is required.
use super::{guidance::Waymark, ink::Material, mesh::Mesh};
use glam::Vec3;
use std::f32::consts::TAU;

const INK: u32 = 0x241532;
const GOLD: u32 = 0xffb638;
const IVORY: u32 = 0xffedaf;

/// Draw the first few metres from a crossing towards its destination.
/// `forward` is the heading through `from`. The mark's route strength
/// sets the cloth: 0 removes it, 1 gives the full turn. A still mark holds
/// the travelling highlight in place.
pub(super) fn trail(m: &mut Mesh, from: Vec3, to: Vec3, forward: Vec3, mark: Waymark) {
    let strength = mark.route();
    let (time, steady) = (mark.clock(), mark.still());
    let leg = to - from;
    let length = leg.length();
    if strength <= 0. || length < 2. {
        return;
    }
    let along = leg / length;
    let ahead = forward
        .with_y(0.)
        .normalize_or(along.with_y(0.).normalize_or(Vec3::NEG_Z));
    let right = ahead.cross(Vec3::Y);
    let side = along.cross(Vec3::Y).normalize_or(right);
    let turn = (along.dot(right) * 5.).clamp(-1., 1.);
    // Unwind below the mask and towards the inside bank. Ease from the
    // crossing tangent onto the actual grade, never bridging two openings.
    let start = from + ahead * 0.68 + right * (turn * 0.84) - Vec3::Y * 0.68;
    let reach = (length * 0.74).min(8.);
    let tip = from + along * reach - Vec3::Y * 0.43;
    let bend = start + ahead * (reach * 0.39) + Vec3::Y * (along.y * reach * 0.23);
    let section = |u: f32| {
        let p = start.lerp(bend, u).lerp(bend.lerp(tip, u), u);
        let half = (0.164 - 0.155 * u) * strength;
        let across = right.lerp(side, u).normalize_or(side);
        let width = (across + Vec3::Y * (0.72 - u * 1.36)) * half;
        let ridge = p + (Vec3::Y * 0.55 - across * 0.26) * half;
        [p - width, ridge, p + width * 0.63, p + width]
    };
    let old = m.material;
    m.material = Material::Silk;
    m.hoop(|m| {
        let mut last = section(0.);
        for i in 1..=12 {
            let u = i as f32 / 12.;
            let next = section(u);
            let light = if steady {
                0.
            } else {
                (TAU * (u - time * 0.85)).cos().max(0.).powi(4)
            };
            let glow = strength * (1.46 - 0.64 * u + light * 0.53);
            for (j, (dye, shine)) in [(GOLD, glow), (IVORY, glow * 0.86), (INK, 0.35)]
                .into_iter()
                .enumerate()
            {
                m.quad(last[j], next[j], next[j + 1], last[j + 1], dye, shine);
            }
            last = next;
        }
    });
    m.material = old;
}

/// A single folded point on the entry bevel signals the outgoing bank
/// and grade. A level straight needs no extra mark.
pub(super) fn vane(m: &mut Mesh, center: Vec3, normal: Vec3, radius: f32, to: Vec3, mark: Waymark) {
    let strength = mark.route();
    let leg = (to - center).normalize_or_zero();
    let bearing = leg - normal * leg.dot(normal);
    if strength <= 0. || bearing.length_squared() < 0.0064 {
        return;
    }
    let ray = bearing.normalize();
    let across = ray.cross(normal);
    let heel = center + ray * (radius + 0.16) - normal * 0.33;
    let size = strength.clamp(0., 1.);
    let tip = heel + ray * (0.88 * size);
    let fold = heel + ray * (0.22 * size) - normal * (0.13 * size);
    for sign in [-1., 1.] {
        let wing = heel + across * (sign * 0.4 * size);
        m.tri(
            wing,
            fold,
            tip,
            if sign < 0. { GOLD } else { IVORY },
            1.68 * size,
        );
        m.tri(
            wing,
            tip,
            wing + across * (sign * 0.12 * size) - ray * (0.08 * size),
            INK,
            0.24,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec3;

    #[test]
    fn the_fold_shortens_the_leg_and_tapers_below_the_mask() {
        let mut mesh = Mesh::default();
        let from = vec3(0., 2., 0.);
        let to = vec3(0., 2., -20.);
        let width = |m: &Mesh, near: bool| {
            m.vertices
                .iter()
                .filter(|v| {
                    if near {
                        v.position[2] > -1.
                    } else {
                        v.position[2] < -7.9
                    }
                })
                .map(|v| v.position[0].abs())
                .fold(0_f32, f32::max)
        };
        for help in [1., 0.4, 0.] {
            mesh.vertices.clear();
            trail(
                &mut mesh,
                from,
                to,
                Vec3::NEG_Z,
                Waymark::default().at_route(help),
            );
            assert!(mesh.material == Material::Timber);
            if help == 0. {
                assert!(mesh.vertices.is_empty());
                continue;
            }
            assert!(!mesh.opaque());
            assert!(mesh.vertices.iter().all(|v| {
                let [_, y, z] = v.position;
                y < 1.65 && (-8.1..-0.5).contains(&z)
            }));
            let head = width(&mesh, true);
            let tip = width(&mesh, false);
            assert!((0.14..0.19).contains(&(head / help)));
            assert!(tip > 0. && tip < head * 0.12);
        }
    }

    #[test]
    fn only_the_light_travels_and_steady_stops_it() {
        let silk = |time, steady| {
            let mut mesh = Mesh::default();
            trail(
                &mut mesh,
                Vec3::ZERO,
                vec3(-6., 4., -9.),
                Vec3::NEG_Z,
                Waymark::default().timed(time).stilled(steady),
            );
            mesh.vertices
        };
        let still = silk(0., true);
        let moving = silk(0., false);
        assert!(!still.is_empty());
        assert!(
            bytemuck::cast_slice::<_, u8>(&still)
                == bytemuck::cast_slice::<_, u8>(&silk(0.5, true))
        );
        assert!(
            bytemuck::cast_slice::<_, u8>(&moving)
                != bytemuck::cast_slice::<_, u8>(&silk(0.5, false))
        );
        assert!(
            moving
                .iter()
                .zip(still)
                .all(|(a, b)| a.position == b.position)
        );
    }
}
