//! Paper carried by one breeze over the market roofs. All poses sample scene time.
use super::{ink::Material, mesh::Mesh};
use glam::{Quat, Vec3, vec3};
use std::f32::consts::TAU;

const WIND: Vec3 = vec3(-0.8, 0., 0.6);
const GOLD: u32 = 0xffbd59;
const PAPER: u32 = 0xffe0a5;
const INK: u32 = 0x1c1427;

pub(super) fn draw(m: &mut Mesh, t: f32) {
    let material = m.material;
    m.material = Material::Silk;

    // The northwest market gable leaves a strip of sky above the low chime.
    let mast = |h| vec3(-28.25, h, -28.8);
    m.tube(mast(6.), mast(19.9), 0.115, 0.06, 7, 0xaa3827, 0.29);
    m.tube(mast(19.78), mast(20.02), 0.08, 0.23, 6, GOLD, 0.66);
    m.tube(mast(20.02), mast(20.45), 0.23, 0.015, 6, GOLD, 0.84);
    carp(m, mast(19.19), 0.87, t, [0xe84831, 0x8d1c38, 0xff9c52]);
    carp(
        m,
        mast(17.31),
        0.68,
        t - 0.43,
        [0x239da7, 0x224073, 0x81f4db],
    );

    // Separate releases beside the drum house, east stair and playhouse.
    for (x, z, start, size) in [
        (-22., -61., 0.45, 0.96),
        (-16., -56., 0.31, 1.06),
        (-11., -48., 0.64, 0.81),
        (42., -36., 0.51, 1.05),
        (37., -32., 0.29, 0.88),
        (39., 15., 0.73, 0.94),
        (22., 44., 0.34, 0.97),
        (27., 44., 0.59, 0.86),
        (-28., 42., 0.12, 0.86),
        (-39., 11., 0.52, 1.04),
    ] {
        let age = (t / 39. + start).rem_euclid(1.);
        let phase = start * 51.;
        let p = vec3(x, 8. + 29. * age, z)
            + WIND * (10. * age + 0.51 * (t * 0.47 + phase).sin())
            + WIND.cross(Vec3::Y) * (0.72 * (t * 0.39 + phase).cos());
        // Close to a point before wrapping, even when seen from above.
        let u = (age * 9.).min((1. - age) * 3.4).min(1.);
        let fade = u * u * (3. - 2. * u);
        lantern(m, p, size * fade, t + phase);
    }
    m.material = material;
}

#[derive(Clone, Copy)]
struct Fold {
    at: Vec3,
    along: Vec3,
    up: Vec3,
    side: Vec3,
}

impl Fold {
    fn rim(self, j: usize) -> Vec3 {
        let (s, c) = (TAU * (j % 10) as f32 / 10.).sin_cos();
        self.at + self.up * c + self.side * s
    }
}

// The bridle holds the mouth open. Advance by the cut length of each panel
// so that the gust bends the paper without stretching its painted scales.
fn carp(m: &mut Mesh, knot: Vec3, size: f32, t: f32, [body, shade, glint]: [u32; 3]) {
    let mut at = knot;
    let mut previous = -1.25; // Distance from the knot to the mouth hoop.
    let folds = [
        (0., 0.53),
        (0.12, 0.54),
        (0.77, 0.72),
        (1.42, 0.76),
        (1.51, 0.77),
        (1.68, 0.78),
        (2.4, 0.75),
        (3.1, 0.69),
        (3.72, 0.56),
        (4.33, 0.33),
        (4.51, 0.27),
        (4.63, 0.26),
        (5.23, 0.57),
        (6.12, 0.93),
    ]
    .map(|(distance, r)| {
        let u = distance / 6.12;
        let wave = t * 3.2 - u * 6.1;
        let yaw = 0.14 * (t * 0.91 - u).sin() + 0.39 * u * wave.sin();
        let lift = -0.166 + 0.037 * (t * 1.35 - u).cos() + 0.25 * u * wave.cos();
        let dir = (Quat::from_rotation_y(yaw) * WIND + Vec3::Y * lift).normalize();
        let side = dir.cross(Vec3::Y).normalize();
        let up = side.cross(dir);
        let along = dir * size;
        at += along * (distance - previous);
        previous = distance;
        Fold {
            at,
            along,
            up: up * (r * size),
            side: side * (0.72 * r * size),
        }
    });

    m.tube(
        knot - Vec3::Y * 0.1,
        knot + Vec3::Y * 0.1,
        0.13,
        0.13,
        6,
        GOLD,
        0.8,
    );
    for j in [0, 3, 7] {
        m.tube(knot, folds[0].rim(j), 0.022, 0.022, 3, PAPER, 0.62);
    }
    for (i, pair) in folds[..12].windows(2).enumerate() {
        let (front, back) = (pair[0], pair[1]);
        for j in 0..10 {
            let (a, b) = (front.rim(j), front.rim(j + 1));
            let (c, d) = (back.rim(j + 1), back.rim(j));
            let color = match i {
                0 | 4 | 10 => GOLD,
                3 | 9 => INK,
                _ if j == 4 || j == 5 => PAPER,
                _ if j == 0 || j == 9 => shade,
                _ => body,
            };
            if (5..9).contains(&i) && matches!(j, 1..=3 | 6..=8) {
                // A short pleat catches the light at the tip of each scale.
                let ridge = (a + b + c + d) * 0.25;
                let tip = ridge.lerp((c + d) * 0.5, 0.76) + (a + b - front.at * 2.) * 0.065;
                m.tri(a, b, ridge, body, 0.65);
                m.tri(a, ridge, tip, glint, 0.83);
                m.tri(b, tip, ridge, glint, 0.83);
                m.tri(b, c, tip, shade, 0.53);
                m.tri(c, d, tip, body, 0.56);
                m.tri(d, a, tip, body, 0.59);
            } else {
                m.quad(a, b, c, d, color, 0.61);
            }
        }
    }

    for hand in [-1., 1.] {
        // Lacquer roundels, ivory ring, pupil and catchlight.
        let head = folds[2];
        let side = head.side * hand;
        let eye = head.at + side * 1.02 + head.up * 0.1;
        let pupil = eye + side * 0.1 - head.along * 0.058;
        for (at, radius, color) in [
            (eye, 0.37, INK),
            (eye + side * 0.05, 0.32, PAPER),
            (pupil, 0.2, INK),
            (pupil + side * 0.05 + head.up * 0.13, 0.061, PAPER),
        ] {
            m.tube(
                at - side * 0.08,
                at,
                radius * size,
                radius * size,
                9,
                color,
                0.76,
            );
        }
        let gill = folds[5];
        let fin = folds[6].at + folds[6].side * hand * 1.45 - folds[6].up * 0.53;
        let tip = folds[7].at + folds[7].side * hand * 1.4 - folds[7].up * 1.42;
        let (a, b) = if hand > 0. { (2, 3) } else { (8, 7) };
        let joint = gill.rim(a).lerp(gill.rim(b), 0.5);
        m.tri(joint, fin, tip, glint, 0.7);
        m.tri(gill.rim(b), joint, tip, shade, 0.56);

        let [root, fork, end] = [folds[11], folds[12], folds[13]];
        let base = root.at + root.up * hand;
        let point = end.at + end.up * hand;
        let crease = fork.at + fork.up * hand * 0.83;
        m.tri(root.at, base, crease, body, 0.71);
        m.tri(root.at, crease, fork.at, shade, 0.63);
        m.tri(fork.at, crease, point, body, 0.61);
        m.tri(base, point, crease, glint, 0.83);
    }
}

fn lantern(m: &mut Mesh, at: Vec3, size: f32, t: f32) {
    paper(m, at, size, t, 6, 1.);
}

/// One paper lantern, folded on `ribs` sides around a wick that burns at
/// `flame`. The square releases a few of its own during the last dance.
/// Only the full six ribs are bound in darker paper.
pub(super) fn paper(m: &mut Mesh, at: Vec3, size: f32, t: f32, ribs: usize, flame: f32) {
    let tilt = Quat::from_axis_angle(WIND.cross(Vec3::Y), 0.13 * (t * 1.2).sin());
    let up = tilt * Vec3::Y * size;
    let heat = flame * (1. + 0.062 * (t * 3.4).sin() + 0.041 * (t * 5.2).sin());
    for j in 0..ribs {
        let rib = |i| {
            let (s, c) = (TAU * (i % ribs) as f32 / ribs as f32 + t * 0.19).sin_cos();
            tilt * vec3(s, 0., c) * size
        };
        let (left, right) = (rib(j), rib(j + 1));
        let mut a = at - up * 0.61 + left * 0.25;
        let mut b = at - up * 0.61 + right * 0.25;
        for (height, r, color, glow) in [
            (-0.54, 0.27, 0x943423, 0.74),
            (-0.39, 0.34, 0xffda78, 1.95),
            (0.07, 0.46, 0xffa241, 1.59),
            (0.47, 0.48, 0xff6d31, 1.18),
            (0.62, 0.33, 0xcc3828, 0.78),
        ] {
            let c = at + up * height + right * r;
            let d = at + up * height + left * r;
            let (e, f) = (a.lerp(b, 0.092), d.lerp(c, 0.092));
            if ribs < 6 {
                m.quad(a, b, c, d, color, glow * heat);
            } else {
                m.quad(a, e, f, d, 0x933021, 0.61);
                m.quad(e, b, c, f, color, glow * heat);
            }
            (a, b) = (d, c);
        }
        m.tri(a, b, at + up * 0.67, 0xe34e23, 0.76);
        let wick = at - up * 0.59;
        m.tri(
            wick - up * 0.06,
            wick + left * 0.23,
            wick + right * 0.23,
            PAPER,
            heat * 2.,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moving_paper_repeats_outside_the_court_within_budget() {
        let frame = |t| {
            let mut m = Mesh::default();
            draw(&mut m, t);
            assert!(m.material == Material::Timber);
            assert!(!m.vertices.is_empty() && m.vertices.len() < 4_000 * 3);
            for v in &m.vertices {
                let [x, y, z] = v.position;
                assert!(x.is_finite() && y.is_finite() && z.is_finite());
                assert!(x.abs() >= 26. || z.abs() >= 33.);
            }
            bytemuck::cast_slice::<_, u8>(&m.vertices).to_vec()
        };
        let start = frame(0.);
        assert!(start != frame(1.));
        for i in 1..=100 {
            frame(i as f32 * 0.5);
        }
        assert!(start == frame(0.));
    }
}
