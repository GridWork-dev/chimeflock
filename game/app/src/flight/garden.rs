//! The quiet side of Lantern City. Each district has a baked mesh and a
//! smaller moving pass. Only the observed position and shell state of the
//! lead beetle come from the trust encounter.

mod beetles;
mod crossing;
mod pool;

use super::{court::Fitter, districts::Motion, ink::Material, mesh::Mesh, wake::Wake};
use cf_gameplay::flight::{
    journey::Place,
    layout::{Block, Layout, v},
};
use glam::{Vec3, vec3};
use std::{f32::consts::TAU, ops::Range};

const PORCELAIN: u32 = 0xfff1da;
const CELADON: u32 = 0x68cabe;
const JADE: u32 = 0x206879;
const BLUE: u32 = 0x183655;
const INK: u32 = 0x111932;
const GOLD: u32 = 0xf3b55b;
const RUST: u32 = 0xa93832;
const GLOW: u32 = 0xffd888;
// As for the pavement, these faces are absent from the mirror pass. See
// shallows() in world.wgsl. Keep a small separation from the shared ground.

const SURFACE: f32 = 0.025;

fn district(m: &mut Mesh, draw: impl FnOnce(&mut Mesh)) {
    let material = m.material;
    m.scenery(draw);
    m.material = material;
}

/// Bake the garden for a run's layout. Each part that stands for a solid
/// of the court is drawn for the garden as built and fitted onto that
/// solid as the layout places it. Returns the vertex ranges drawn for each
/// solid.
pub(super) fn basin(m: &mut Mesh, l: &Layout) -> Vec<Vec<Range<usize>>> {
    let mut fit = Fitter::new(Place::Garden.court(), Place::Garden.court_in(l));
    district(m, |m| pool::build(m, &mut fit));
    fit.ranges
}

/// Bake the canal for a run's layout, as [`basin`] does the garden.
pub(super) fn canal(m: &mut Mesh, l: &Layout) -> Vec<Vec<Range<usize>>> {
    let mut fit = Fitter::new(Place::Canal.court(), Place::Canal.court_in(l));
    district(m, |m| crossing::build(m, &mut fit));
    fit.ranges
}

pub(super) fn living(
    m: &mut Mesh,
    t: f32,
    guide: Vec3,
    closed: f32,
    trusted: bool,
    wake: &Wake,
    motion: Motion,
) {
    district(m, |m| {
        pool::breathe(m, t, wake, motion != Motion::Full);
        let reply = if !trusted {
            0.
        } else {
            wake.imprints.visits.guide(t, motion == Motion::Reduced)
        };
        beetles::guide(m, t, guide, closed, trusted, reply);
    });
}

pub(super) fn water(m: &mut Mesh, t: f32, wake: &Wake, quiet: bool) {
    district(m, |m| crossing::drift(m, t, wake, quiet));
}

/// Broken arcs expand from the positions where the mask skimmed the water.
/// Test both ends against the shoreline to keep foam off the causeway.
fn ripples(m: &mut Mesh, wake: &Wake, wet: impl Fn(Vec3) -> bool) {
    m.material = Material::Silk;
    for (feet, age, force) in wake.skims() {
        let origin = feet.with_y(SURFACE + 0.011 + age * 0.005);
        if !wet(origin) {
            continue;
        }
        let strength = (age * 8.).min(1.) * (1. - age) * force;
        let r = 0.31 + age * 1.85;
        let ray = |j: usize| {
            let a = j as f32 * TAU / 24.;
            vec3(a.cos(), 0., a.sin())
        };
        for i in 0..24 {
            if i % 6 == 0 {
                continue;
            }
            let (a, b) = (ray(i), ray(i + 1));
            let inner = r - strength * if i % 3 == 0 { 0.085 } else { 0.047 };
            if wet(origin + a * r) && wet(origin + b * r) {
                m.quad(
                    origin + a * r,
                    origin + b * r,
                    origin + b * inner,
                    origin + a * inner,
                    CELADON,
                    0.64 + 1.46 * strength,
                );
            }
        }
    }
}

pub(super) fn beetle(m: &mut Mesh, center: Vec3, forward: Vec3, scale: f32, t: f32) {
    let material = m.material;
    beetles::flock(m, center, forward, scale, t);
    m.material = material;
}

// Both exits use the same masonry footprint: the district's arch deck and
// piers from its layout. Leave the middle clear for a running entrance and
// keep the lintel flat enough to land on. The drawn piers are a little
// slimmer than the collision so the trim bands can stand proud. Both
// courts begin with the arch deck and its west and east piers.
fn gateway(
    m: &mut Mesh,
    fit: &mut Fitter,
    (deck, pier): (&Block, &Block),
    trim: u32,
    wood: u32,
    light: u32,
) {
    m.material = Material::Timber;
    fit.part(m, 0, |m| m.block(v(deck.center), v(deck.size), wood, 0.08));
    for side in [-1., 1.] {
        fit.part(m, if side < 0. { 1 } else { 2 }, |m| {
            gate_post(m, side, pier, (trim, wood, light));
        });
    }
    fit.part(m, 0, |m| {
        for y in [7.66, 8.95] {
            m.block(
                vec3(0., y, deck.center[2]),
                vec3(13.12, 0.09, 2.27),
                GOLD,
                0.71,
            );
        }
    });
}

/// One of the gateway's piers, on the `side` side, with its trim bands and
/// lit panels.
fn gate_post(m: &mut Mesh, side: f32, pier: &Block, (trim, wood, light): (u32, u32, u32)) {
    {
        let center = vec3(side * pier.center[0], 0., pier.center[2]);
        m.block(
            center + Vec3::Y * pier.center[1],
            vec3(2.12, pier.size[1], 2.12),
            wood,
            0.14,
        );
        for (y, h, w, c, g) in [
            (0.43, 0.86, 2.22, INK, 0.11),
            (0.98, 0.24, 2.28, trim, 0.15),
            (1.16, 0.09, 2.26, GOLD, 0.48),
            (6.85, 0.13, 2.32, GOLD, 0.51),
            (7.08, 0.31, 2.34, trim, 0.13),
            (7.42, 0.28, 2.56, wood, 0.14),
        ] {
            m.block(center + Vec3::Y * y, vec3(w, h, w), c, g);
        }
        for dz in [-1., 1.] {
            let base = center + Vec3::Z * 1.091 * dz;
            m.block(base + Vec3::Y * 3.99, vec3(1.24, 5.22, 0.06), INK, 0.22);
            for x in [-0.73, 0.73] {
                m.block(
                    base + vec3(x, 3.99, 0.),
                    vec3(0.049, 5.22, 0.058),
                    GOLD,
                    0.58,
                );
            }
            for i in 0..5 {
                let at = base + vec3(0., 1.97 + i as f32 * 1.02, dz * 0.039);
                let bezel = |m: &mut Mesh, p: Vec3, r: f32, c, g| {
                    let x = Vec3::X * r;
                    let y = Vec3::Y * r;
                    m.quad(p + x, p + y, p - x, p - y, c, g);
                };
                bezel(m, at, 0.46, trim, 0.51);
                bezel(m, at + Vec3::Z * dz * 0.016, 0.31, light, 1.32);
            }
        }
    }
}

// Geometric lantern ribs stand out in profile and in long reflections.
fn lamp(m: &mut Mesh, p: Vec3, r: f32, light: u32) {
    let y = Vec3::Y * r;
    m.tube(p - y, p + y, 0.76 * r, 0.76 * r, 8, light, 1.76);
    for side in [-1., 1.] {
        let h = y * side;
        m.tube(p + h * 0.92, p + h * 1.11, r * 0.93, r * 0.83, 8, INK, 0.06);
        m.tube(
            p + h * 1.09,
            p + h * 1.16,
            r * 0.78,
            r * 0.76,
            8,
            GOLD,
            0.77,
        );
    }
    for k in 0..6 {
        let a = k as f32 * TAU / 6.;
        let center = p + vec3(a.sin(), 0., a.cos()) * r * 0.746;
        let x = vec3(a.cos(), 0., -a.sin()) * r * 0.047;
        m.quad(
            center - x - y,
            center + x - y,
            center + x + y,
            center - x + y,
            BLUE,
            0.15,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(m: &Mesh, budget: usize) {
        let count = m.vertices.len() / 3;
        assert!(
            count > 0 && count <= budget,
            "{count} triangles with budget {budget}"
        );
        assert!(
            m.vertices
                .iter()
                .all(|v| Vec3::from_array(v.position).is_finite())
        );
        assert!(m.material == Material::Timber);
    }

    #[test]
    fn two_districts_stay_in_budget_and_keep_a_clear_approach() {
        let mut m = Mesh::default();
        basin(&mut m, &cf_gameplay::flight::layout::EMBEDDED);
        check(&m, 60_000);
        assert!(m.vertices.iter().all(|v| {
            let [x, y, z] = v.position;
            y <= 0.24 || !(6.8..12.8).contains(&x.hypot(z))
        }));
        m.vertices.clear();
        canal(&mut m, &cf_gameplay::flight::layout::EMBEDDED);
        check(&m, 60_000);
        assert!(m.vertices.iter().all(|v| {
            let [x, y, z] = v.position;
            !(x.abs() < 3. && z.abs() <= 2. && y > 0.12 && y < 3.29)
        }));
    }

    #[test]
    fn both_parapets_leave_a_visible_gap_over_the_high_route() {
        let mut m = Mesh::default();
        canal(&mut m, &cf_gameplay::flight::layout::EMBEDDED);
        let clear = |m: &Mesh| {
            m.vertices.chunks_exact(3).all(|tri| {
                // Examine whole faces, including long beams whose endpoints
                // are both outside the channel.
                let outside = |plane: fn([f32; 3]) -> bool| tri.iter().all(|v| plane(v.position));
                outside(|[_, y, _]| y < 4.12)
                    || outside(|[x, _, _]| x < -2.5)
                    || outside(|[x, _, _]| x > 2.5)
                    || outside(|[_, _, z]| z < -2.1)
                    || outside(|[_, _, z]| z > 2.1)
            })
        };
        assert!(clear(&m));
        m.block(vec3(0., 4.7, 1.91), vec3(15., 0.1, 0.15), GOLD, 0.);
        assert!(!clear(&m));
    }

    #[test]
    fn colony_keeps_its_shape_in_a_dive() {
        for axis in [Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::NEG_Y, Vec3::NEG_Z] {
            let mut m = Mesh::default();
            let p = vec3(3., 1., -14.);
            beetle(&mut m, p, axis, 1., 31.);
            check(&m, 110);
            let span = m
                .vertices
                .iter()
                .map(|v| Vec3::from_array(v.position).distance(p))
                .fold(0f32, f32::max);
            assert!((0.17..0.42).contains(&span), "{span}");
        }
    }

    #[test]
    fn the_guide_can_close_and_reach_the_sleeve() {
        for (i, c) in [0., 0.35, 1.].into_iter().enumerate() {
            let mut m = Mesh::default();
            let t = i as f32 * 8.149;
            living(
                &mut m,
                t,
                vec3(0., 0.6, 9.8),
                c,
                false,
                &Wake::default(),
                Motion::Full,
            );
            check(&m, 4_500);
            m.vertices.clear();
            living(
                &mut m,
                t,
                Vec3::Y * 1.4,
                c,
                true,
                &Wake::default(),
                Motion::Full,
            );
            check(&m, 4_500);
            m.vertices.clear();
            water(&mut m, t, &Wake::default(), false);
            check(&m, 4_500);
        }
    }

    #[test]
    fn a_low_pass_disturbs_water_without_spilling_onto_the_causeway() {
        use cf_gameplay::flight::{DT, Events, Pose};
        for (x, height, active) in [(2.77, 0.03, true), (0., 0.1, false), (4., 3., false)] {
            let mut wake = Wake::default();
            for i in 0..72 {
                let time = i as f32 * DT;
                wake.step(
                    Pose {
                        feet: vec3(x, height, 9. - 15. * time),
                        time,
                        velocity: Vec3::NEG_Z * 15.,
                        scatter: 1.,
                        ..Pose::default()
                    },
                    Events::default(),
                );
            }
            let mut m = Mesh::default();
            water(&mut m, 2., &wake, true);
            let silent = m.vertices.len();
            m.vertices.clear();
            water(&mut m, 2., &wake, false);
            check(&m, 4_500);
            let extra = m.vertices.len() - silent;
            assert_eq!(extra > 0, active);
            for v in &m.vertices[..extra] {
                let [x, y, _] = v.position;
                assert!(x.abs() > 2.6 && (SURFACE..0.05).contains(&y));
            }
        }
    }

    #[test]
    fn the_shell_folds_and_the_new_arrival_fits_the_sleeve() {
        let p = vec3(0., 1.4, 9.8);
        let width = |closed, trusted| {
            let mut m = Mesh::default();
            beetles::guide(&mut m, 0., p, closed, trusted, 0.);
            // Facing east at this sample. Exclude the pool of light.
            m.vertices
                .iter()
                .filter(|v| v.position[1] > 0.1)
                .map(|v| 2. * (v.position[2] - p.z).abs())
                .fold(0f32, f32::max)
        };
        assert!(width(0., false) > 1.3);
        assert!(width(1., false) < 0.8);
        assert!(width(0., true) < 0.74);
    }
}
