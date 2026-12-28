//! Beyond the route. Mountains are registered to the page, but the
//! moon, birds and eaves keep their proportions as the spread changes.
use super::{DARK, GOLD, Print, SOFT, WHITE};
use cf_runtime::scatter::scatter;
use glam::{Vec2, vec2};

// Stable grain. A pointer change must never move a window or a wave.
fn speck(index: u32) -> f32 {
    (scatter(index) >> 8) as f32 / 16_777_216.
}

pub(super) fn draw(b: &mut Print<'_>, size: Vec2, postcard: bool) {
    let (w, h) = (size.x, size.y);
    let shore = 0.508 * h;
    let unit = size.min_element();
    b.fade(
        [Vec2::ZERO, vec2(w, 0.), vec2(w, shore), vec2(0., shore)],
        [0x0b1c2b, 0x0e2236, 0x568791, 0x325969],
        [1.; 4],
    );

    for i in 1..125 {
        let at = vec2(0.016 + speck(i) * 0.968, 0.012 + speck(i + 130) * 0.31) * size;
        b.gem(
            at,
            0.44 + speck(i + 380) * 1.1,
            0xb1dfdf,
            0.24 + speck(i + 900) * 0.57,
        );
        if i % 17 == 0 && at.y > 5. {
            b.glow(at, Vec2::splat(5.), GOLD, 0.15);
            b.gem(at, 1.7, WHITE, 0.91);
        }
    }
    let (moon, radius) = if postcard {
        (vec2(0.724, 0.234) * size, unit * 0.177)
    } else {
        (vec2(0.827, 0.148) * size, unit * 0.064)
    };
    b.glow(
        moon,
        vec2(radius * 2.29, (radius * 2.29).min(moon.y)),
        0xffbe73,
        0.12,
    );
    b.glow(
        moon,
        Vec2::splat((radius * 1.45).min(moon.y)),
        0xffca84,
        0.15,
    );
    b.ellipse(moon, Vec2::splat(radius), 0xffdc9e, [1.; 2], 42);
    b.ellipse(
        moon - Vec2::Y * radius * 0.06,
        Vec2::splat(radius * 0.94),
        0xffebc1,
        [0.87; 2],
        42,
    );
    for i in 0..10 {
        let p = moon + radius * vec2(speck(i + 18) - 0.58, speck(i + 35) - 0.22);
        b.triangle(
            [
                p,
                p + vec2(0., 1.8),
                p + vec2(speck(i + 24) * radius * 0.54, 0.),
            ],
            0xe89956,
            0.24,
        );
    }
    // Long, staggered streaks of mist cut across the edge of the disc.
    for (x, y, width) in [
        (0.752, 0.174, 0.20),
        (0.8, 0.189, 0.127),
        (0.631, 0.24, 0.303),
        (0.036, 0.111, 0.183),
        (0.067, 0.118, 0.118),
        (0.45, 0.125, 0.176),
        (0.0, 0.265, 0.293),
    ] {
        let p = vec2(x, y) * size;
        let blade = Vec2::X * w * width;
        b.triangle(
            [p, p + blade * 0.54 - Vec2::Y * 3.8, p + blade],
            0x325162,
            0.79,
        );
        b.triangle([p + Vec2::Y * 2., p + blade * 0.36, p + blade], SOFT, 0.45);
    }
    for (x, y, r) in [
        (0.592, 0.095, 6.),
        (0.617, 0.075, 4.),
        (0.557, 0.092, 4.2),
        (0.64, 0.086, 3.5),
        (0.739, 0.124, 5.),
        (0.769, 0.11, 4.),
        (0.801, 0.137, 6.9),
        (0.84, 0.114, 3.8),
    ] {
        b.bird(
            vec2(x, y) * size,
            r,
            -0.19,
            if x > 0.74 { DARK } else { 0xa2bfbe },
        );
    }

    ridge(b, size, 0, 0x557988, 0x315565);
    ridge(b, size, 1, 0x315569, 0x173342);
    b.fade(
        [
            vec2(0., h * 0.275),
            vec2(w, h * 0.275),
            vec2(w, shore),
            vec2(0., shore),
        ],
        [0x9ac6c5; 4],
        [0., 0., 0.16, 0.13],
    );
    ridge(b, size, 2, 0x264252, 0x112735);
    b.fade(
        [vec2(0., shore), vec2(w, shore), size, vec2(0., h)],
        [0x235162, 0x468087, 0x0e2430, 0x0a1a25],
        [1.; 4],
    );

    tide(b, size, moon.x);
    if postcard {
        houses(b, vec2(0., shore), w, (w / 18.).ceil() as u32, 0.44);
        houses(b, vec2(0., h * 0.672), w * 0.21, 5, 0.81);
        houses(b, vec2(w * 0.829, h * 0.704), w * 0.171, 5, 0.81);
        boat(&mut b.inset(vec2(0.239, 0.812) * size, unit / 237.));
        boat(&mut b.inset(vec2(0.769, 0.733) * size, unit / 338.));
    } else {
        houses(b, vec2(0., shore), w, 28, 0.49);
        houses(b, vec2(0., h * 0.557), w * 0.47, 10, 0.74);
        houses(b, vec2(w * 0.882, h * 0.661), w * 0.118, 3, 0.77);
        houses(b, vec2(w * 0.81, h * 0.938), w * 0.19, 3, 0.93);
        houses(b, vec2(0., h * 0.989), w * 0.264, 4, 1.);
        boat(&mut b.inset(vec2(0.172, 0.789) * size, unit / 660.));
        boat(&mut b.inset(vec2(0.915, 0.792) * size, unit / 1050.));
    }

    // A foreground branch and a line of lamps give the lower bank a
    // different scale to the one seen through the haze.
    let p = |x, y| vec2(x, y) * size;
    for side in [0.0_f32, 1.] {
        let bank = |x, y| p(side + (1. - 2. * side) * x, y);
        let mut prev = bank(0.002, 0.665);
        for i in 1..=9 {
            let t = i as f32 / 9.;
            let q = bank(0.014 + 0.107 * t, 0.665 + 0.254 * t - 0.086 * t * t);
            b.stroke(&[prev, q], 1.3, DARK, 0.95);
            if i % 2 == 1 && i < 9 {
                b.lantern(q + Vec2::Y * 6., 3.8 - t * 1.8);
            }
            prev = q;
        }
        let branch = |x, y| bank(x, y + if side > 0. { -0.038 } else { 0. });
        b.triangle(
            [branch(0., 0.82), branch(0., 0.887), branch(0.136, 0.788)],
            DARK,
            1.,
        );
        for i in 0..9 {
            let x = i as f32 * 0.014;
            let y = 0.85 - x * 0.45;
            let end = branch(x + 0.023, y - speck(i + 9) * 0.089 - 0.013);
            b.triangle([branch(x, y), branch(x + 0.025, y), end], DARK, 1.);
            for j in 0..6 {
                let tip = end
                    + vec2(
                        (1. - 2. * side) * speck(i * 17 + j) * 16.,
                        -speck(i * 13 + j) * 14.,
                    );
                b.triangle([end, tip, end + vec2(0., 4.)], 0x102533, 1.);
                if j % 3 == 1 {
                    let r = 1.75 + speck(i + j + 47) * 2.72;
                    b.ellipse(tip, vec2(r * 1.35, r), 0x945049, [0.81; 2], 6);
                    b.triangle(
                        [
                            tip - vec2(r, r * 0.47),
                            tip - vec2(0., r),
                            tip + vec2(r, -r * 0.4),
                        ],
                        0xe8a179,
                        0.9,
                    );
                }
            }
        }
    }

    // Sink the lower edge into the journal just above its key.
    b.fade(
        [p(0., 0.86), p(1., 0.86), size, p(0., 1.)],
        [DARK; 4],
        [0., 0., 0.92, 0.92],
    );
}

fn ridge(b: &mut Print<'_>, size: Vec2, level: u32, lit: u32, shade: u32) {
    let points = 72;
    let point = |i| {
        let x = i as f32 / points as f32;
        let summit = (1. - (x - 0.12).abs() * 5.8).max(0.) * 0.12
            + (1. - (x - 0.925).abs() * 6.1).max(0.) * 0.112;
        let y = 0.301 + level as f32 * 0.069 - summit
            + 0.041 * (x * 15.3 + level as f32 * 4.).sin()
            + speck(i + level * 80) * 0.034;
        vec2(x, y) * size
    };
    // A soft continuous wash under diagonal cuts. Keeping the feet of
    // adjacent slopes in the same ink leaves the haze unbroken.
    let foot = |p: Vec2| vec2(p.x, size.y * 0.508);
    for i in 0..points {
        let a = point(i);
        let c = point(i + 1);
        b.fade(
            [a, c, foot(c), foot(a)],
            [lit, lit, shade, shade],
            [0.94, 0.94, 1., 1.],
        );
    }
    for i in 1..points {
        let a = point(i);
        let c = point(i + 1);
        let mut low = a.lerp(foot(a), 0.19 + speck(i + 220) * 0.7);
        low.x = (low.x - (low.y - a.y) * 0.91).clamp(0., size.x);
        if c.y > a.y {
            b.facet([a, c, low], [lit, lit, shade], [0.23, 0.55, 0.18]);
            if level < 2 {
                b.triangle([a, c, a.lerp(low, 0.23)], 0x9ec4c4, 0.38);
            }
        } else {
            b.facet([a, c, low], [shade, shade, shade], [0.53, 0.82, 0.08]);
            for j in 1..=3 {
                let root = a.lerp(c, j as f32 * 0.25);
                b.triangle(
                    [
                        root,
                        root + vec2(0., 1.4),
                        root.lerp(low, speck(i + j) * 0.94),
                    ],
                    shade,
                    0.64,
                );
            }
        }
    }
}

fn tide(b: &mut Print<'_>, size: Vec2, moon_x: f32) {
    let shore = size.y * 0.51;
    for i in 1..=245 {
        let t = speck(i);
        let y = shore + t * (size.y - shore) - 2.;
        let long = (5. + speck(i + 36) * 45.) * (0.41 + t);
        let x = speck(i + 257) * (size.x - long);
        let start = vec2(x, y);
        b.triangle(
            [
                start,
                start + vec2(long * 0.4, 0.7 + t * 1.3),
                start + vec2(long, 0.),
            ],
            if i % 4 == 0 { 0x6aadb2 } else { 0x081e2c },
            0.54,
        );
    }
    for i in 1..=64 {
        let t = speck(i);
        let at = vec2(
            moon_x + (speck(i + 34) - 0.5) * (0.08 + t * 0.185) * size.x,
            shore + size.y * t * 0.472,
        );
        let width = 2. + speck(i + 17) * size.x * 0.03;
        b.triangle(
            [at, at + vec2(width * 0.38, 1.55), at + vec2(width, 0.)],
            0xffdf9b,
            0.39 * (1. - t),
        );
    }
}

fn houses(b: &mut Print<'_>, base: Vec2, span: f32, count: u32, strength: f32) {
    let w = span / count as f32;
    for i in 0..count {
        let center = base + Vec2::X * (i as f32 + 0.5) * w;
        let height = (0.36 + speck(i + count) * 0.74) * w;
        let p = |x, y| center + vec2(x * w, y * height);
        let dark = if strength < 0.7 { 0x152c39 } else { 0x0a1b29 };
        b.rect(p(-0.5, -1.), vec2(w, height), dark, 1.);
        let levels = if height > 36. { 2 } else { 1 };
        for row in 0..levels {
            let y = -1. + row as f32 / levels as f32;
            let roof = [
                p(-0.5, y + 0.03),
                p(-0.24, y - 0.26),
                p(0.17, y - 0.26),
                p(0.5, y + 0.03),
            ];
            b.slab(roof, dark, 1.);
            b.triangle([roof[0], roof[1], roof[2]], 0x357084, 0.55);
            b.triangle(
                [p(-0.5, y - 0.07), p(-0.31, y + 0.03), roof[3]],
                0x83b3b9,
                0.4,
            );
            b.triangle(
                [p(0.5, y - 0.07), p(0.31, y + 0.03), roof[0]],
                0x83b3b9,
                0.46,
            );
            for j in 0..6 {
                let light = speck(i * 37 + j + row * 12 + count);
                if light > 0.44 {
                    let x = -0.42 + 0.144 * j as f32;
                    let at = p(x, y + 0.17);
                    b.rect(
                        at,
                        vec2(0.078 * w, 0.16 * height),
                        GOLD,
                        light * 0.53 * strength,
                    );
                    if row == 0 && light > 0.73 && strength < 0.9 {
                        for n in 0..4 {
                            let r = speck(j + i * 42 + n);
                            b.rect(
                                p(x, 0.09 + 0.26 * n as f32),
                                vec2(0.18 * w * r, 1.26),
                                GOLD,
                                0.25 * r,
                            );
                        }
                    }
                }
            }
        }
        b.rect(p(-0.5, -0.065), vec2(w, 0.065 * height), DARK, 1.);
    }
}

fn boat(b: &mut Print<'_>) {
    b.slab(
        [
            vec2(-36., -7.),
            vec2(27., -4.),
            vec2(15., 0.),
            vec2(-21., 0.),
        ],
        DARK,
        1.,
    );
    b.slab(
        [
            vec2(-17., -5.),
            vec2(-13., -14.),
            vec2(4., -14.),
            vec2(9., -5.),
        ],
        0x122734,
        1.,
    );
    b.stroke(
        &[
            vec2(-16., -10.),
            vec2(-13., -14.),
            vec2(4., -14.),
            vec2(9., -5.),
        ],
        1.3,
        SOFT,
        0.66,
    );
    b.stroke(
        &[vec2(18., -5.), vec2(18., -26.), vec2(27., -26.)],
        1.6,
        DARK,
        1.,
    );
    b.lantern(vec2(24., -20.), 3.7);
    for i in 0..7 {
        let at = vec2(18. + speck(i) * 5., 3. + i as f32 * 3.2);
        b.rect(
            at,
            vec2(3. + speck(i + 1) * 6., 1.65),
            GOLD,
            0.65 - speck(i) * 0.53,
        );
    }
}
