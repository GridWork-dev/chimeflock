//! A posable companion for a hand-sized stage. All of its motion rises
//! out of the ankles. The toes stay curled around the same two fingers.
use super::*;

const SHEEN: u32 = 0x387792;
const LAPIS: u32 = 0x1a3c68;
const PLUM: u32 = 0x462d5a;
const JADE: u32 = 0x3ea394;

pub(super) fn draw(m: &mut Mesh, greeting: &Greeting, t: f32) {
    m.material = Material::Feather;
    let beat = (t * 11.1 - 0.81).sin();
    let open = greeting.flutter * (0.8 + beat * 0.2);
    let call = (0.5 + 0.5 * (t * 1.14 + 0.36).cos()).powi(16);
    let rock = 0.035 * (t * 3.27).sin() + 0.056 * open;
    let root = greeting.perch.child(
        vec3(0., 0.102 + 0.0024 * (t * 4.9).sin() + 0.006 * open, -0.009),
        quat_yxz(
            0.045 * (t * 2.1).sin(),
            0.193 + rock,
            0.021 * (t * 1.52).sin(),
        ),
    );
    let turn = -0.106 - 0.184 * (t * 1.87 - 0.3).sin();
    let look = 0.055 * (t * 7.9).cos() - 0.11 * (t * 1.86 - 0.24).sin();
    let head = root.child(
        vec3(0., 0.052 + 0.005 * call, -0.065),
        quat_yxz(turn, -0.12 + look + 0.12 * call, (t * 2.14).cos() * 0.10),
    );

    breast(m, root);
    tail(m, root, t, open);
    face(m, head, t, call);
    for side in [-1., 1.] {
        feet(m, root, greeting.hand, side);
        wing(m, root, open, side);
    }
}

// Cross sections follow the breastbone then narrow into the pinions.
// Two raised tracts of iridescent scales catch the reflected lanterns.
fn breast(m: &mut Mesh, f: Frame) {
    let band = |(z, y, width, depth): (f32, f32, f32, f32), i: usize| {
        let angle = TAU * i as f32 / 16.;
        f.point(vec3(width * angle.sin(), y + depth * angle.cos(), z))
    };
    let profile = [
        (-0.096, 0.014, 0.006, 0.013),
        (-0.086, 0.013, 0.032, 0.039),
        (-0.065, 0.005, 0.051, 0.061),
        (-0.034, -0.002, 0.065, 0.069),
        (0.013, 0., 0.069, 0.061),
        (0.051, 0.008, 0.053, 0.046),
        (0.089, 0.011, 0.035, 0.03),
        (0.118, 0.016, 0.009, 0.01),
    ];
    for (row, pair) in profile.windows(2).enumerate() {
        for i in 0..16 {
            let a = band(pair[0], i);
            let b = band(pair[0], i + 1);
            let c = band(pair[1], i + 1);
            let d = band(pair[1], i);
            let color = match (row, i) {
                (0..=2, 4..=11) => 0x1d5061,
                (_, 6..=9) => INK_MID,
                (_, 3..=12) => INK_INDIGO,
                _ => INK_DEEP,
            };
            m.quad(a, b, c, d, color, 0.12);
            if (1..=4).contains(&row) && (3..=12).contains(&i) {
                let n = safe_norm((a + b + c + d) * 0.25 - f.origin, Vec3::Y);
                let mid = a.lerp(b, 0.5) + n * 0.002;
                let tip = c.lerp(d, 0.5) + n * 0.005;
                let ink = match (row + i) % 4 {
                    0 => JADE,
                    1 => SHEEN,
                    2 => LAPIS,
                    _ => PLUM,
                };
                m.tri(a, mid, tip, ink, 0.39);
                m.tri(b, mid, tip, INK_MID, 0.11);
                if i % 3 == 0 {
                    m.tri(
                        tip,
                        tip.lerp(mid, 0.41) + n * 0.001,
                        tip.lerp(a, 0.28) + n * 0.001,
                        GOLD_BRIGHT,
                        0.52,
                    );
                }
            }
        }
    }
    for side in [-1., 1.] {
        let p = |x: f32, y, z| f.point(vec3(side * x, y, z));
        let bib = p(0., 0.011, -0.102);
        let tip = p(0., -0.065, -0.063);
        m.tri(bib, p(0.045, -0.005, -0.082), tip, VERMILION, 0.47);
        m.tri(bib, p(0.018, -0.012, -0.097), tip, VERMILION_BRIGHT, 0.59);
        m.tri(
            p(0.036, -0.002, -0.088),
            p(0.042, -0.003, -0.083),
            p(0.01, -0.058, -0.069),
            GOLD_RICH,
            0.56,
        );
    }
}

fn face(m: &mut Mesh, head: Frame, t: f32, call: f32) {
    m.oval(head.origin, Vec3::splat(0.055), 17, 10, INK_DEEP, 0.22);
    let blink = smoothstep(0.979, 1., (t * 1.43 - 0.26).sin());
    for sign in [-1., 1.] {
        let at = |x, y, z| head.point(vec3(x * sign, y, z));
        let n = head.dir(vec3(0.91 * sign, 0.18, -0.38)).normalize();
        let u = head.dir(vec3(0.38 * sign, 0., 0.91)).normalize();
        let v = u.cross(n) * sign;
        let eye = head.origin + n * 0.0552;
        let lid = 1. - blink * 0.94;
        for (r, h, c, g) in [
            (0.014, 0., GOLD_DARK, 0.26),
            (0.012, 0.0007, GOLD_BRIGHT, 0.66),
            (0.0096, 0.001, 0x6f341e, 0.29),
            (0.008, 0.0017, EYE_VOID, 0.06),
        ] {
            let point = |a: f32| eye + n * h + u * (a.cos() * r) + v * (a.sin() * r * lid);
            for j in 0..12 {
                let a = TAU * j as f32 / 12.;
                m.tri(
                    eye + n * (h + 0.00045),
                    point(a),
                    point(a + TAU / 12.),
                    c,
                    g,
                );
            }
        }
        let glint = eye + n * 0.003 + v * 0.003 * lid - u * 0.003;
        m.oval(glint, Vec3::splat(0.0031 * lid), 6, 4, IVORY_BRIGHT, 2.1);

        // The little brushstroke above the eye follows the head turn.
        let brow = |a: f32| {
            let z = -0.04 + a * 0.075;
            let y = 0.019 + 0.012 * (a * PI).sin();
            let x = (0.056f32.powi(2) - y * y - z * z).max(0.).sqrt();
            at(x, y, z)
        };
        for j in 0..8 {
            let a = j as f32 / 8.;
            let b = a + 0.125;
            let w = |k: f32| v * (0.006 * (k * PI).sin());
            m.quad(
                brow(a),
                brow(a) + w(a),
                brow(b) + w(b),
                brow(b),
                if j < 4 { GOLD_RICH } else { SHEEN },
                0.64,
            );
        }
        for j in 0..5 {
            let k = j as f32;
            let root = at(0.006 + 0.008 * k, 0.052 - k * 0.003, 0.);
            let tip = at(0.012 + 0.008 * k, 0.061 - k * 0.007, 0.061 - k * 0.004);
            let width = head.dir(Vec3::X) * 0.007;
            m.tri(
                root - width,
                root + width,
                tip,
                if j % 2 == 0 { LAPIS } else { INK_INDIGO },
                0.28,
            );
            m.tri(root + width, root + width * 0.76, tip, SHEEN, 0.48);
        }
        // Two halves of the bill hinge independently when the bird calls.
        let upper = at(0., 0.007, -0.108);
        let lower = at(0., 0.003 - call * 0.017, -0.102);
        let ridge = at(0., 0.009, -0.052);
        let corner = at(0.018, -0.008, -0.043);
        let throat = at(0., -0.021, -0.049);
        m.tri(upper, ridge, corner, 0xffbc51, 0.74);
        m.tri(upper, corner, at(0., -0.009, -0.052), GOLD_DARK, 0.35);
        m.tri(lower, corner, throat, GOLD_RICH, 0.53);
    }
}

// Stagger the two feet in the hand frame. The bird leans separately
// about its ankles as it lifts the wings.
pub(super) fn foot(hand: Frame, side: f32) -> Vec3 {
    hand.point(vec3(-0.019 * side, 0.0165, -0.085 + side * 0.014))
}

fn feet(m: &mut Mesh, body: Frame, hand: Frame, side: f32) {
    let contact = foot(hand, side);
    let p = |x: f32, y, z| contact + hand.dir(vec3(-x * side, y, z));
    let root = body.point(vec3(0.025 * side, -0.039, 0.006));
    let heel = p(0.003, 0.036, -0.012);
    let ankle = p(0., 0.008, 0.);
    m.tube(root, heel, 0.009, 0.004, 6, INK_SHEEN, 0.17);
    m.tube(heel, ankle, 0.0038, 0.003, 6, GOLD_RICH, 0.44);
    for k in [-1., 0., 1.] {
        let joint = p(k * 0.007, 0.006, 0.012);
        let pad = p(k * 0.012, -0.001, 0.031 - k.abs() * 0.006);
        m.tube(ankle, joint, 0.0031, 0.0027, 5, GOLD_RICH, 0.46);
        m.tube(joint, pad, 0.0029, 0.0008, 5, 0xe68a37, 0.48);
    }
    m.tube(
        ankle,
        p(0.003, -0.003, -0.024),
        0.0031,
        0.001,
        5,
        GOLD_RICH,
        0.44,
    );
}

fn tail(m: &mut Mesh, body: Frame, t: f32, flutter: f32) {
    let fan = 0.019 * flutter;
    for i in -3..=3 {
        let k = i as f32 / 3.;
        let base = body.point(vec3(0.022 * k, 0.017, 0.07));
        let tip = body.point(vec3(
            k * (0.048 + fan),
            -0.011 + 0.014 * (t * 3. + k * 0.64).sin() - 0.018 * flutter,
            0.209 + 0.066 * k.abs(),
        ));
        let width = body.dir(vec3(0.014, 0.009 * k, 0.));
        let hump = base.lerp(tip, 0.62) + body.dir(Vec3::Y) * (0.012 - 0.004 * k.abs());
        m.tri(base, hump - width, hump, INK_MID, 0.31);
        m.tri(base, hump + width, hump, LAPIS, 0.34);
        m.tri(hump + width, hump, tip, INK_INDIGO, 0.27);
        m.tri(hump - width, hump, tip, INK_DEEP, 0.14);
        let lip = tip.lerp(hump, 0.21);
        m.tri(tip, lip - width * 0.35, lip + width * 0.35, GOLD_RICH, 0.48);
    }
}

fn wing(m: &mut Mesh, f: Frame, open: f32, side: f32) {
    // The short coverts ride the leading edge. Long primaries open
    // into a fan above the tail without passing through the crown.
    let out = f.dir(vec3(side, 0.17 * open, 0.)).normalize();
    for (row, count) in [(0, 8), (1, 7), (2, 6)] {
        let r = row as f32;
        for i in 0..count {
            let a = i as f32 / (count - 1) as f32;
            let stroke = open * (1. - 0.216 * r);
            let start = f.point(vec3(
                side * (0.047 + 0.009 * r + 0.011 * (a * PI).sin()),
                0.048 - 0.083 * a,
                -0.005 - 0.023 * r - 0.028 * a,
            ));
            let tip = f.point(vec3(
                side * (0.052 + 0.007 * r + stroke * (0.138 + 0.06 * a)),
                0.027 - 0.084 * a + 0.012 * r + stroke * (0.248 - 0.13 * a),
                0.196 - 0.058 * r - 0.112 * a + 0.009 * (r + a) * a - stroke * 0.083,
            ));
            let span = tip - start;
            let width = safe_norm(span.cross(out), f.dir(Vec3::Y)) * (0.013 + 0.001 * r);
            let crown = start.lerp(tip, 0.54) + out * (0.016 - 0.003 * r);
            let upper = crown + width;
            let lower = crown - width;
            let left = crown + out * 0.004;
            let color = match (row, i % 3) {
                (0, _) => INK_INDIGO,
                (1, 1) => PLUM,
                (1, _) => LAPIS,
                (_, 1) => JADE,
                _ => SHEEN,
            };
            m.tri(start, upper, left, color, 0.27);
            m.tri(start, lower, left, INK_DEEP, 0.18);
            m.tri(upper, tip, left, color, 0.39);
            m.tri(lower, tip, left, INK_INDIGO, 0.17);
            m.tri(
                left,
                left - width * 0.13,
                tip,
                if row == 0 { SHEEN } else { 0xa7d1be },
                0.39,
            );
            let drop = left.lerp(tip, 0.61) + out * 0.001;
            let hint = if i % 3 == 0 { GOLD_BRIGHT } else { 0x9bd6d6 };
            m.quad(
                drop + span * 0.075,
                drop - width * 0.245,
                drop - span * 0.11,
                drop + width * 0.245,
                hint,
                0.69,
            );
        }
    }
}
