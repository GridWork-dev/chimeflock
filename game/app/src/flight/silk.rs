//! The keeper and the travelling spiders share a lacquer lantern, a pale
//! brow and four pairs of folded legs. Use bolder shapes at flock scale.
mod keeper;
#[cfg(test)]
mod tests;
pub(super) use keeper::keeper;

use super::{ink::Material, mesh::Mesh};
use glam::{Vec3, vec3};
use std::f32::consts::{PI, TAU};

const INK: u32 = 0x130f28;
const INDIGO: u32 = 0x302850;
const PLUM: u32 = 0x671b46;
const WINE: u32 = 0x9c173e;
const RUBY: u32 = 0xe3223c;
const CORAL: u32 = 0xff5c3c;
const BRASS: u32 = 0xb4602b;
const HONEY: u32 = 0xffb649;
const GOLD: u32 = 0xffdd81;
const IVORY: u32 = 0xfff0ce;
const PEARL: u32 = 0xfffbef;
const MINT: u32 = 0x64ffe2;

fn crystal(m: &mut Mesh, p: Vec3, axes: [Vec3; 3], color: u32, glow: f32) {
    let [x, y, z] = axes;
    let around = [x, y, -x, -y];
    for i in 0..4 {
        let a = p + around[i];
        let b = p + around[(i + 1) % 4];
        m.tri(a, b, p + z, color, glow);
        m.tri(b, a, p - z, color, glow);
    }
}

/// In the chase view the abdomen hangs higher than the eyes. Spread
/// the ankles on contact so a held spider reads differently in silhouette.
pub(super) fn spider(m: &mut Mesh, at: Vec3, forward: Vec3, r: f32, t: f32, anchored: bool) {
    if !at.is_finite() || !(r.is_finite() && r > 0.) {
        return;
    }
    let saved = m.material;
    let front = forward.normalize_or(Vec3::Z);
    let right = Vec3::Y.cross(front).normalize_or(Vec3::X);
    let up = front.cross(right);
    let (x, y, z) = (right * r, up * r, front * r);
    let time = if t.is_finite() && !anchored { t } else { 0. };
    let bob = if anchored {
        0.
    } else {
        (time * 8.).sin() * 0.06
    };
    let body = at - z * 0.42 + y * (0.19 + bob);
    m.material = Material::Silk;
    let mut band = [Vec3::ZERO; 8];
    for (i, point) in band.iter_mut().enumerate() {
        let (s, c) = (i as f32 * PI * 0.25).sin_cos();
        *point = body + x * 0.56 * c + y * 0.48 * s;
    }
    let head = at + z * 0.36;
    for i in 0..8 {
        let (a, b) = (band[i], band[(i + 1) % 8]);
        let tint = [CORAL, RUBY, CORAL, RUBY, WINE, PLUM, WINE, RUBY][i];
        m.tri(body - z * 0.73, b, a, tint, 0.71);
        m.tri(head, a, b, tint, 0.57);
    }
    m.material = Material::Bronze;
    let tail = body - z * 0.76;
    // Silhouette and paired gold rails of the keeper's ribbed lantern.
    for s in [-1., 1.] {
        let edge = body + x * (s * 0.37) + y * 0.37;
        m.tri(tail, edge, edge + x * 0.12 * s - y * 0.05, GOLD, 1.06);
    }
    m.material = Material::Porcelain;
    crystal(m, head, [x * 0.38, y * 0.32, z * 0.44], IVORY, 0.62);
    for s in [-1., 1.] {
        let eye = head + z * 0.23 + x * (s * 0.16) + y * 0.09;
        m.quad(
            eye - x * 0.14,
            eye - y * 0.12,
            eye + x * 0.14,
            eye + y * 0.15,
            MINT,
            1.26,
        );
        let flick = (time * 9. + s * 1.3).sin();
        for (j, (sin, cos)) in [(0.59, 0.81), (0.957, 0.29), (0.954, -0.3), (0.63, -0.78)]
            .into_iter()
            .enumerate()
        {
            let spread = x * (s * sin) + z * cos;
            let w = (z * (s * sin) - x * cos) * 0.09;
            let leg = j as f32;
            let rise = if anchored {
                0.23
            } else {
                0.55 + 0.15 * (leg * 2. + time * 9.).sin()
            };
            let hip = at + z * (0.41 - leg * 0.195) + x * s * 0.18;
            let knee = at + spread * 0.94 + y * rise;
            let toe = if anchored {
                at + spread * 1.47 - y * 0.55
            } else {
                at + spread * 1.25 + y * (-0.25 + 0.16 * flick) - z * 0.18
            };
            let wrist = toe.lerp(knee, 0.24) + spread * 0.095;
            m.material = Material::Silk;
            m.quad(
                hip - w,
                hip + w,
                knee + w,
                knee - w,
                if anchored { GOLD } else { CORAL },
                0.92,
            );
            m.material = Material::Bronze;
            m.quad(
                knee - w,
                knee + w,
                wrist + w * 0.63,
                wrist - w * 0.63,
                if anchored { MINT } else { IVORY },
                0.94,
            );
            let edge = knee + spread * 0.092 + y * 0.036;
            m.tri(knee - w, knee + w, edge, HONEY, 0.99);
            m.tri(
                wrist,
                edge,
                knee - w,
                if anchored { MINT } else { PLUM },
                0.69,
            );
            m.tri(wrist - w * 0.72, wrist + w * 0.72, toe, HONEY, 0.95);
        }
    }
    m.material = Material::Chime;
    let lead = if anchored {
        tail - y * 0.92
    } else {
        tail - z * 0.36 + x * 0.07 * (time * 3.).sin()
    };
    m.tri(tail - x * 0.05, tail + x * 0.05, lead, IVORY, 1.24);
    m.tri(tail - y * 0.05, tail + y * 0.05, lead, IVORY, 1.24);
    m.material = saved;
}

/// A spun strand has a warm and a cool edge. Give the bright travelling
/// knot a dark collar so it can be seen against the painted moon as well.
pub(super) fn filament(m: &mut Mesh, a: Vec3, b: Vec3, t: f32, taut: bool) {
    let span = b - a;
    let length = span.length();
    if !(a.is_finite() && length.is_finite() && length > 0.002) {
        return;
    }
    let saved = m.material;
    let axis = span / length;
    let sag = if taut {
        0.
    } else {
        (length * 0.045).min(0.24) * axis.with_y(0.).length()
    };
    let point = |u: f32| a + span * u - Vec3::Y * (4. * u * (1. - u) * sag);
    let x = axis.any_orthonormal_vector();
    let y = axis.cross(x);
    let width = if taut { 0.021 } else { 0.012 };
    let section = [x * width, y * width, -x * width, -y * width];
    let n = if taut { 1 } else { 8 };
    m.material = Material::Porcelain;
    for i in 0..n {
        let low = point(i as f32 / n as f32);
        let high = point((i + 1) as f32 / n as f32);
        for (j, color) in [IVORY, 0xffb264, IVORY, 0x93f4e6].into_iter().enumerate() {
            let (l, r) = (section[j], section[(j + 1) % 4]);
            m.quad(
                low + l,
                low + r,
                high + r,
                high + l,
                color,
                if taut { 1.34 } else { 0.86 },
            );
        }
    }
    if length > 0.52 {
        let t = if t.is_finite() { t } else { 0. };
        let u = (t * 0.57 + 0.22).rem_euclid(1.);
        let r = width * (1. + 2.1 * (u * PI).sin());
        let p = point(u);
        m.material = Material::Chime;
        let sides = [x * r, y * r];
        if taut {
            crystal(
                m,
                p - axis * 0.065,
                [sides[0] * 1.2, sides[1] * 1.2, axis * r],
                WINE,
                0.5,
            );
        }
        crystal(
            m,
            p,
            [sides[0], sides[1], axis * r * 1.85],
            if taut { MINT } else { GOLD },
            1.64,
        );
    }
    m.material = saved;
}
