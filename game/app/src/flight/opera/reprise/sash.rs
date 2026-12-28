use super::*;

/// A torn sash hangs square to the scout's line of flight. Only the
/// actual crossing closes the two halves and laces them back together.
/// A mended sash is jade at every level. Jade while a stitch would hold
/// times the stitch, so it is guidance.
pub(super) fn draw(m: &mut Mesh, center: Vec3, t: f32, joined: f32, seam_lit: bool, mark: Waymark) {
    let lit = joined > 0.8 || seam_lit && mark.shown();
    const WIDTH: f32 = 0.78;
    let across = (EYE - TURN).cross(Vec3::Y).normalize_or(Vec3::Z);
    let normal = across.cross(Vec3::Y);
    let light = if lit { MINT } else { HONEY };
    let edge = 1.36 - 1.305 * joined;
    let wave = |x: f32| 0.08 * (x * 6.2 + t * 2.47).sin();
    m.material = Material::Silk;
    for side in [-1., 1.] {
        let fold = |i: usize, u: f32| {
            let x = i as f32 / 12. * 2. - 1.;
            let torn = if i.is_multiple_of(2) { 0. } else { 0.125 };
            let hem = edge + torn * (1. - joined);
            let y = (hem + (2.62 - hem) * u) * side;
            let r = if i.is_multiple_of(2) { 0.063 } else { -0.063 } + wave(x) * (1. - u);
            center + across * (x * WIDTH) + Vec3::Y * y + normal * r
        };
        let cuts = [0., 0.105, 0.148, 0.7, 0.891, 0.948, 1.];
        let mut prev = cuts.map(|u| fold(0, u));
        for i in 1..=12 {
            let next = cuts.map(|u| fold(i, u));
            let silk = if i % 2 == 0 { 0xa0173b } else { 0xe1353d };
            for (j, dye) in [0x381847, light, silk, 0x381847, HONEY, MULBERRY]
                .into_iter()
                .enumerate()
            {
                let [a, b, c, d] = [prev[j], next[j], next[j + 1], prev[j + 1]];
                if j != 2 {
                    m.quad(a, b, c, d, dye, if dye == light { 0.99 } else { 0.59 });
                    continue;
                }
                // Cut the lozenge into the panel instead of laying a
                // second face on top of it. Both sides read in the mirror.
                let [low, right, high, left] =
                    [(a + b) * 0.5, (b + c) * 0.5, (c + d) * 0.5, (d + a) * 0.5];
                for [corner, u, v] in [
                    [a, low, left],
                    [b, right, low],
                    [c, high, right],
                    [d, left, high],
                ] {
                    m.tri(corner, u, v, dye, 0.59);
                }
                m.quad(left, low, right, high, HONEY, 0.73);
            }
            if i % 2 == 1 {
                let root = next[0];
                let cord = root
                    + (normal * wave(i as f32) + Vec3::Y * side * (-0.49 - wave(i as f32)))
                        * (1. - joined);
                stripe(
                    m,
                    root,
                    cord,
                    across * 0.028,
                    if lit { MINT } else { PEARL },
                    1.27,
                );
                if joined > 0. {
                    let needle = 2. * edge * Vec3::Y * side;
                    let bias = across * (WIDTH / 6.);
                    stripe(
                        m,
                        root,
                        root + (bias - needle) * joined,
                        across * 0.023,
                        MINT,
                        1.46,
                    );
                }
            }
            prev = next;
        }
        let bar = center + Vec3::Y * side * 2.62;
        m.material = Material::Bronze;
        m.tube(
            bar - across * 0.98,
            bar + across * 0.98,
            0.048,
            0.048,
            6,
            BRASS,
            0.73,
        );
        for s in [-1., 1.] {
            let cap = bar + across * (s * 0.97);
            m.tube(cap, cap + across * s * 0.095, 0.081, 0.061, 5, light, 1.06);
            let far = if side > 0. { 20.3 } else { WATER };
            m.tube(cap, cap.with_y(far), 0.009, 0.009, 3, HONEY, 0.63);
        }
        m.material = Material::Silk;
    }
}
