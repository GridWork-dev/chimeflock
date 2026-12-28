//! The moving float, the two shoulders and the celebration in the same lane.
//! Keep all painted hits and motion tied to the 120 Hz simulation.
mod cart;
mod cut;
pub(super) mod finale;
mod marks;
pub(super) use cut::Cut;
pub(super) use finale::{Dance, Guest, Part, chord, draw as gathering};

use super::{guardian, guidance::Waymark, ink::Material, mesh::Mesh};
use cf_gameplay::flight::ceremony::Ceremony;
use glam::Vec3;

pub(super) fn float(m: &mut Mesh, center: Vec3, t: f32) {
    cart::draw(m, center, t);
}

pub(super) fn parade(m: &mut Mesh, origin: Vec3, yaw: f32, t: f32, metres: f32, speed: f32) {
    let previous = m.material;
    m.material = Material::Bronze;
    guardian::walking(m, origin, yaw, t, metres, speed);
    m.material = previous;
}

pub(super) fn encounter(m: &mut Mesh, c: &Ceremony, t: f32, quiet: bool, mark: Waymark) {
    float(m, c.float(), t);
    let previous = m.material;
    m.material = Material::Bronze;
    guardian::ceremony(m, c, t, quiet);
    m.material = Material::Chime;
    m.guardian(|m| {
        marks::draw(m, c, quiet, mark);
        // The paper contact uses brushwork distinct from the warning ring.
        m.material = Material::Silk;
        marks::contact(m, c, quiet);
    });
    m.material = previous;
}

#[cfg(test)]
mod tests {
    use super::*;
    use cf_gameplay::flight::ceremony::{Lesson, Phase};
    use glam::vec3;

    #[test]
    fn complete_assemblies_are_finite_with_and_without_particles() {
        let mut m = Mesh::default();
        let check = |m: &Mesh| {
            assert!(m.material == Material::Timber && !m.player);
            assert!(!m.vertices.is_empty() && m.vertices.len() / 3 < 20_000);
            assert!(
                m.vertices
                    .iter()
                    .all(|v| Vec3::from(v.position).is_finite())
            );
        };
        for lead in [-1., 1.] {
            let mut c = Ceremony::new(Lesson::Final, lead);
            for (phase, t) in [
                (Phase::Tell, 0.2),
                (Phase::Charge, 1.76),
                (Phase::Pivot, 1.2),
                (Phase::Sweep, 2.1),
                (Phase::Recover, 0.31),
                (Phase::Bow, 1.74),
                (Phase::Complete, 0.),
            ] {
                c.phase = phase;
                c.time = t;
                c.loose = if phase == Phase::Sweep { 0.73 } else { 0. };
                for quiet in [true, false] {
                    m.vertices.clear();
                    encounter(&mut m, &c, t, quiet, Waymark::default());
                    check(&m);
                }
            }
            m.vertices.clear();
            parade(&mut m, vec3(-8., 0., -10.), lead * 0.52, 0.18, 1.2, 1.9);
            check(&m);
        }
    }
}
