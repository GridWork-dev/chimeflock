//! Two travelling lantern houses carry a pair of hinged paper cranes.
//! The roof joins the houses over an opening that a low slip can cross.
//! The inner posts and underside come from the collision dimensions.
use super::super::{ink::Material, mesh::Mesh};
use cf_gameplay::flight::{FLOAT_DEPTH, FLOAT_HEIGHT, FLOAT_LINTEL, FLOAT_OPENING, FLOAT_WIDTH};
use glam::{Vec3, vec3};
use std::f32::consts::TAU;

const OUT: f32 = FLOAT_WIDTH * 0.5;
const IN: f32 = FLOAT_OPENING * 0.5;
const MID: f32 = (OUT + IN) * 0.5;
const FACE: f32 = FLOAT_DEPTH * 0.5;

const INK: u32 = 0x151728;
const WOOD: u32 = 0x69242a;
const TEAL: u32 = 0x126065;
const JADE: u32 = 0x4ac8b5;
const AMBER: u32 = 0xfc9125;
const PEARL: u32 = 0xffe7a6;
const GOLD: u32 = 0xd49237;
const RUST: u32 = 0xcc4827;

pub(super) fn draw(m: &mut Mesh, center: Vec3, time: f32) {
    let previous = m.material;
    // As the cart moves between the Saint and the camera, dissolve the
    // roof and posts along with the paper. Leaving a solid post behind
    // briefly erases the near wing and the next bell across the square.
    m.material = Material::Timber;
    m.scenery(|m| {
        roof(m, center);
        for side in [-1., 1.] {
            let anchor = center + Vec3::X * (side * MID);
            carriage(m, anchor, time);
            for face in [-1., 1.] {
                let c = CartFace { anchor, side, face };
                m.material = Material::Silk;
                c.screens(m, time);
                m.material = Material::Porcelain;
                c.crane(m, time);
                m.material = Material::Chime;
                c.lights(m, time);
                m.material = Material::Timber;
                for x in [-0.84, 0.84] {
                    c.wheel(m, x, -center.x / 0.39);
                }
            }
        }
    });
    m.material = previous;
}

/// Built from the centre line of a single cart. Negative x always approaches
/// the opening. The birds on both approaches point into the gap.
#[derive(Clone, Copy)]
struct CartFace {
    anchor: Vec3,
    side: f32,
    face: f32,
}

impl CartFace {
    fn at(self, x: f32, y: f32, z: f32) -> Vec3 {
        self.anchor + vec3(self.side * x, y, self.face * z)
    }

    fn wheel(self, m: &mut Mesh, x: f32, roll: f32) {
        let at = |d| self.at(x, 0.39, d);
        let center = at(FACE - 0.04);
        let point = |angle: f32| center + vec3(angle.cos(), angle.sin(), 0.) * 0.29;
        m.tube(at(FACE - 0.26), at(FACE - 0.09), 0.39, 0.39, 12, INK, 0.04);
        m.tube(
            at(FACE - 0.08),
            at(FACE - 0.065),
            0.334,
            0.334,
            12,
            GOLD,
            0.19,
        );
        m.tube(
            at(FACE - 0.06),
            at(FACE - 0.05),
            0.286,
            0.286,
            12,
            WOOD,
            0.14,
        );
        for i in 0..6 {
            let theta = roll + i as f32 * TAU / 6.;
            m.tri(
                point(theta - 0.07),
                point(theta + 0.07),
                center,
                AMBER,
                0.53,
            );
        }
        m.tube(at(FACE - 0.07), at(FACE), 0.114, 0.082, 7, GOLD, 0.56);
    }

    fn screens(self, m: &mut Mesh, time: f32) {
        // Accordion-folded paper with a stitched border. The ribs are one
        // continuous surface, facing inwards and outwards by turns.
        for i in 0..12 {
            let x = |j: i32| -1.22 + j as f32 * (2.44 / 12.);
            let d = |j: i32| FACE - if j % 2 == 0 { 0.51 } else { 0.44 };
            let panel = |y| self.at(x(i), y, d(i));
            let next = |y| self.at(x(i + 1), y, d(i + 1));
            m.quad(
                panel(1.),
                next(1.),
                next(3.22),
                panel(3.22),
                if i % 2 == 0 { 0x12394b } else { 0x165259 },
                0.41,
            );
            m.letter(
                [panel(1.12), next(1.12), next(1.39), panel(1.39)]
                    .map(|p| p + Vec3::Z * (0.008 * self.face)),
                INK,
                0.34,
                b"v^"[i as usize % 2],
                [0, 255],
            );
        }
        let sun = self.at(0.39, 2.22, FACE - 0.41);
        let round = |a: f32| sun + vec3(a.cos(), a.sin(), 0.) * 0.67;
        let glow = 0.77 + 0.04 * (time * 2.7 + self.side).sin();
        for i in 0..20 {
            let a = i as f32 * TAU / 20.;
            let b = a + TAU / 20.;
            m.tri(sun, round(a), round(b), 0xe86330, glow);
        }
        // Slender, scalloped folds at the outer corners of the panel.
        for i in 0..3 {
            let y = 1.43 + i as f32 * 0.151;
            let z = FACE - 0.38;
            let edge = self.at(1.21, y, z);
            let point = self.at(0.27 + i as f32 * 0.17, y - 0.12, z);
            m.tri(edge, edge + Vec3::Y * 0.10, point, JADE, 0.79);
        }
    }

    fn crane(self, m: &mut Mesh, t: f32) {
        // Crease, belly, neck, beak and the two string-operated wings.
        // Keep the flight path clear even at the widest part of the beat.
        let offset = (t * 2.02 + self.side * 0.84 + self.face * 0.3).sin();
        let at = |x, y, z| self.at(x, y, FACE - 0.265 + z);
        let nose = at(-0.55, 2.03, 0.008);
        let belly = at(-0.06, 1.74, 0.035);
        let tail = at(0.98, 2.14, 0.005);
        let keel = at(0.25, 2.04, 0.129);
        let nape = at(-0.77, 2.46, 0.049);
        let brow = at(-0.86, 2.57, 0.028);
        m.tri(nose, belly, keel, 0xf8ae57, 0.62);
        m.tri(belly, tail, keel, PEARL, 0.63);
        m.tri(belly, nape, nose, PEARL, 0.77);
        m.tri(nose, nape, brow, 0xffcb7e, 0.86);
        m.tri(nape, brow, at(-1.177, 2.27, 0.017), AMBER, 0.97);
        m.tri(nape, brow, at(-0.66, 2.54, 0.05), RUST, 0.74);
        for (i, (extent, level, flap)) in [(0.84, 2.86, 0.24), (0.31, 2.99, 0.09)]
            .into_iter()
            .enumerate()
        {
            let tip_y = level + offset * flap;
            let tip = at(extent, tip_y, 0.161 - 0.053 * offset);
            let joint = at(0.16 - i as f32 * 0.36, 2.49 + offset * 0.11, 0.197);
            let hinge = at(-0.32, 1.92, 0.058);
            m.tri(
                hinge,
                joint,
                tip,
                if i == 0 { 0xffcf87 } else { 0xffecb8 },
                0.8,
            );
            m.tri(hinge, tip, keel, if i == 0 { GOLD } else { 0xffb44c }, 0.47);
            m.tube(
                tip,
                at(extent + 0.13, 3.23, 0.10),
                0.008,
                0.008,
                3,
                AMBER,
                0.95,
            );
        }
    }

    fn lights(self, m: &mut Mesh, time: f32) {
        for i in 0..3 {
            let x = (i as f32 - 1.) * 0.74;
            let phase = time * 2.61 + i as f32 + self.side * 0.86;
            let h = 3.52 - if i == 1 { 0.09 } else { 0. };
            let center = self.at(x + phase.sin() * 0.055, h, FACE - 0.206);
            let y = |dy| center + Vec3::Y * dy;
            let light = 1.08 + phase.sin() * 0.088;
            m.tube(
                y(0.14),
                self.at(x, FLOAT_LINTEL + 0.04, FACE - 0.2),
                0.014,
                0.012,
                4,
                GOLD,
                0.28,
            );
            for s in [-1., 1.] {
                m.tube(y(0.09 * s), y(0.188 * s), 0.186, 0.118, 8, AMBER, light);
                m.tube(y(0.17 * s), y(0.204 * s), 0.129, 0.111, 8, WOOD, 0.51);
            }
            m.band(y(-0.094), y(0.095), 0.19, 0.19, 8, PEARL, 0.87, b":o");
            m.tube(
                y(-0.21),
                y(-0.33) + Vec3::X * 0.04 * phase.sin(),
                0.027,
                0.045,
                4,
                RUST,
                0.6,
            );
        }
    }
}

fn carriage(m: &mut Mesh, o: Vec3, time: f32) {
    let a = (OUT - IN) * 0.5;
    let at = |x, y, z| o + vec3(x, y, z);
    m.block(
        at(0., 0.825, 0.),
        vec3(a * 2. - 0.026, 0.36, 2. * FACE - 0.09),
        WOOD,
        0.19,
    );
    m.block(
        at(0., 0.968, 0.),
        vec3(a * 2., 0.044, 2. * FACE),
        GOLD,
        0.72,
    );
    m.block(
        at(0., 3.18, 0.),
        vec3(2. * a - 0.08, 0.12, 1.52),
        TEAL,
        0.33,
    );
    let rise = FLOAT_LINTEL - 0.86;
    for s in [-1., 1.] {
        let end = s * (a - 0.12);
        let y = 0.86 + rise * 0.5;
        m.block(at(end, y, 0.), vec3(0.13, rise, 1.74), TEAL, 0.26);
        for z in [-0.98, 0.98] {
            m.block(at(end, y, z), vec3(0.24, rise, 0.205), INK, 0.10);
            m.block(at(end, y, z), vec3(0.087, rise, 0.222), GOLD, 0.76);
            for dy in [1.09, 3.21, 3.74] {
                m.block(at(end, dy, z), vec3(0.239, 0.097, 0.24), AMBER, 0.89);
            }
        }
        for i in 0..8 {
            let h = 1.01 + i as f32 * 0.339;
            let panel = |z, dy| at(s * (a - 0.051), h + dy, z);
            m.letter(
                [
                    panel(-0.83, 0.),
                    panel(0.83, 0.),
                    panel(0.83, 0.31),
                    panel(-0.83, 0.31),
                ],
                WOOD,
                0.38,
                b"~=-~"[i % 4],
                [0, 255],
            );
        }
        // The lower tassels swing between wheels, leaving the sill open.
        for i in 0..3 {
            let x = s * (0.073 + i as f32 * 0.13);
            let drop = 0.48 - i as f32 * 0.092;
            for z in [-1., 1.] {
                let (sway, fall) = (0.26 * (time * 3.8 - x * 2. + z).sin()).sin_cos();
                m.tri(
                    at(x - 0.074, 0.66, z),
                    at(x + 0.074, 0.66, z),
                    at(x + drop * sway, 0.66 - drop * fall, z * 1.04),
                    AMBER,
                    0.67,
                );
            }
        }
    }
}

fn roof(m: &mut Mesh, c: Vec3) {
    // A shallow upturned roof occupies only the collision lintel. Its gap
    // has no suspended objects, invisible obstructions or swinging fabric.
    let y = FLOAT_LINTEL;
    m.block(
        c + Vec3::Y * (y + 0.08),
        vec3(FLOAT_WIDTH - 0.01, 0.16, FLOAT_DEPTH - 0.02),
        INK,
        0.16,
    );
    m.block(
        c + Vec3::Y * (y + 0.035),
        vec3(FLOAT_WIDTH, 0.057, FLOAT_DEPTH),
        AMBER,
        1.12,
    );
    for face in [-1., 1.] {
        let row = |i: i32| {
            let v = (i as f32 / 12.) - 1.;
            let lift = 0.24 * v.powi(6);
            let p = |h, d| c + vec3(v * OUT, h, face * d);
            [
                p(y + 0.15, FACE - 0.01),
                p(y + 0.189 + lift, FACE),
                p(y + 0.238 + lift, FACE),
                p(y + 0.3 + lift * 0.9, 0.57),
                p(FLOAT_HEIGHT - 0.105 + lift * 0.41, 0.),
            ]
        };
        for i in 0..24 {
            let a = row(i);
            let b = row(i + 1);
            m.letter(
                [a[0], b[0], b[1], a[1]],
                WOOD,
                0.39,
                b"Vv"[i as usize % 2],
                [0, 255],
            );
            m.quad(a[1], b[1], b[2], a[2], GOLD, 0.76);
            let color = if i % 2 == 0 { TEAL } else { 0x183344 };
            m.quad(a[2], b[2], b[3], a[3], color, 0.43);
            m.quad(a[3], b[3], b[4], a[4], color, 0.28);
        }
        for i in [0, 24] {
            let [a, b, d, e, f] = row(i);
            let o = f.with_y(c.y + y + 0.15);
            m.tri(a, b, o, WOOD, 0.26);
            m.tri(b, d, o, WOOD, 0.26);
            m.quad(d, e, f, o, WOOD, 0.45);
        }
        // Turquoise light outlines the empty opening all the way to the ground.
        m.block(
            c + vec3(0., y + 0.113, face * (FACE - 0.017)),
            vec3(FLOAT_OPENING, 0.066, 0.034),
            JADE,
            1.69,
        );
        for s in [-1., 1.] {
            let edge = c + vec3(s * (IN + 0.042), y * 0.5, face * (FACE - 0.033));
            m.block(edge, vec3(0.07, y, 0.066), JADE, 1.63);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_houses_and_their_roof_leave_the_whole_slip_opening_clear() {
        let mut m = Mesh::default();
        for time in [0., 0.81, 2.37, 11.31] {
            let origin = vec3(5.7 * (time * 0.77_f32).cos(), 0., -8.9);
            m.vertices.clear();
            draw(&mut m, origin, time);
            assert!(!m.vertices.is_empty() && m.vertices.len() / 3 < 6_000);
            assert!(m.material == Material::Timber);
            let mut min = Vec3::splat(f32::MAX);
            let mut max = Vec3::splat(f32::MIN);
            // Each whole triangle must belong to a single cart or the
            // lintel. Checking only its corners could miss a diagonal sheet.
            for tri in m.vertices.chunks_exact(3) {
                let mut roof = true;
                let mut left = true;
                let mut right = true;
                for v in tri {
                    let a = Vec3::from(v.position) - origin;
                    assert!(a.is_finite());
                    roof &= a.y >= FLOAT_LINTEL - 1e-4;
                    left &= a.x <= -IN + 1e-4;
                    right &= a.x >= IN - 1e-4;
                    min = min.min(a);
                    max = max.max(a);
                }
                assert!(roof || left || right, "geometry across the opening");
            }
            assert!(min.abs_diff_eq(vec3(-OUT, 0., -FACE), 1e-4), "{min}");
            assert!(
                max.abs_diff_eq(vec3(OUT, FLOAT_HEIGHT, FACE), 0.01),
                "{max}"
            );
        }
    }
}
