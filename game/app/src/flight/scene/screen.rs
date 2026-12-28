//! Lacquer folding screen behind a live fitting. Draw after the shadow
//! range so its tall wings never darken the mask and embroidered seams.
use super::{Material, Mesh, TAU, Vec3, vec3};

pub(super) fn draw(m: &mut Mesh, eye: Vec3, aim: Vec3, wings: bool) {
    m.material = Material::Timber;
    // Keep the print behind the tips of the silk even in a full rotation.
    let depth = if wings { 2.2 } else { 1.55 };
    let center = vec3(aim.x * depth / eye.z, 1.06, depth);
    let screen = |i: i32| {
        vec3(
            center.x + i as f32 * 0.81,
            0.,
            depth + if i % 2 == 0 { 0.19 } else { 0.33 },
        )
    };
    for i in -12..12 {
        let a = screen(i);
        let b = screen(i + 1);
        m.quad(
            a,
            a + Vec3::Y * 7.,
            b + Vec3::Y * 7.,
            b,
            if i % 2 == 0 { 0x102535 } else { 0x142c39 },
            0.05,
        );
        m.beam(a, a + Vec3::Y * 7., 0.014, 0x4c4745, 0.13);
        for h in [0.045, 0.073, 2.94, 2.958] {
            m.beam(a + Vec3::Y * h, b + Vec3::Y * h, 0.006, 0xb78850, 0.23);
        }
    }
    let spread = if wings { 1.48 } else { 1. };
    let at = |t: f32, r: f32| center + vec3(t.sin(), t.cos(), 0.) * (r * spread);
    for i in 0..128 {
        let a = TAU * i as f32 / 128.;
        let b = a + TAU / 128.;
        m.tri(center, at(a, 1.26), at(b, 1.26), 0x194052, 0.115);
        for r in [1.26, 1.30] {
            m.quad(
                at(a, r),
                at(a, r + 0.007),
                at(b, r + 0.007),
                at(b, r),
                0xc39756,
                0.32,
            );
        }
        if i % 2 == 0 {
            let long = i % 16 == 0;
            let tip = at(a, if long { 1.47 } else { 1.36 });
            m.tri(
                at(a - 0.011, 1.321),
                at(a + 0.011, 1.321),
                tip,
                0xd0a054,
                if long { 0.47 } else { 0.2 },
            );
        }
    }
    // Small hand-cut stars either side of the silhouette.
    for i in 0..71 {
        let arc = 2.4 * i as f32;
        let pos = at(arc, 1.55 + 0.026 * (i * 41 % 63) as f32);
        if pos.y > 0.25 {
            let w = 0.008 + (i % 4) as f32 * 0.002;
            let x = Vec3::X * w;
            let y = Vec3::Y * w * 1.7;
            m.quad(pos - x, pos + y, pos + x, pos - y, 0xe8b270, 0.37);
        }
    }
}
