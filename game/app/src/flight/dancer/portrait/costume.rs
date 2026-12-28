use super::*;

pub(super) fn paint(m: &mut Mesh, greeting: &Greeting, mot: &Motion) {
    let arm = greeting.rig.arms[1];
    let Arm {
        shoulder,
        elbow,
        wrist,
    } = arm;
    emit_limb_segment(
        m,
        shoulder,
        elbow,
        0.067,
        0.05,
        0.055,
        0.051,
        Vec3::Y,
        INK_INDIGO,
        0.14,
    );
    emit_limb_segment(
        m,
        elbow,
        wrist,
        0.054,
        0.036,
        0.063,
        0.033,
        Vec3::Y,
        INK_MID,
        0.11,
    );
    hand(m, greeting.hand);
    sleeve(m, arm, mot, greeting.rig.yaw_frame);
    shoulders(m, greeting.rig.chest, mot);
    necklace(m, greeting.rig.chest, mot);
    glaze(m, greeting.rig.mask, mot);
}

fn hand(m: &mut Mesh, f: Frame) {
    m.material = Material::Porcelain;
    let p = |x, y, z| f.point(vec3(x, y, z));
    let strip = |z: f32, width: f32, height: f32| {
        std::array::from_fn(|i| {
            let a = TAU * i as f32 / 8.;
            p(width * a.cos(), height * a.sin(), -z)
        })
    };
    let wrist = strip(-0.008, 0.028, 0.022);
    let base = strip(0.045, 0.044, 0.021);
    let edge = strip(0.103, 0.043, 0.019);
    emit_ring_strip(m, &wrist, &base, IVORY_SHADE, 0.24);
    emit_ring_strip(m, &base, &edge, IVORY_MAIN, 0.31);
    emit_ring_cap_top(m, &edge, p(0., 0., -0.108), IVORY_MAIN, 0.21);
    for (j, length) in [0.055, 0.068, 0.079, 0.076].into_iter().enumerate() {
        let x = (j as f32 - 1.5) * 0.0208;
        let base = p(x, 0.001, -0.098);
        let crease = p(x * 1.08, 0.006, -0.098 - length * 0.57);
        let end = p(x * 1.12, 0.009 + j as f32 * 0.004, -0.098 - length);
        m.tube(base, crease, 0.0125, 0.0104, 7, IVORY_MAIN, 0.26);
        m.tube(crease, end, 0.0106, 0.0081, 7, IVORY_MAIN, 0.29);
        m.oval(end, Vec3::splat(0.0082), 7, 4, IVORY_MAIN, 0.25);
        let midpoint = base.lerp(crease, 0.67);
        if j == 0 || j == 2 {
            m.tube(
                midpoint,
                base.lerp(crease, 0.80),
                0.0118,
                0.0118,
                8,
                GOLD_RICH,
                0.57,
            );
        }
    }
    let thumb = p(0.062, 0.032, -0.052);
    let tip = p(0.056, 0.042, -0.085);
    m.tube(
        p(0.024, -0.001, -0.023),
        thumb,
        0.018,
        0.012,
        7,
        IVORY_SHADE,
        0.25,
    );
    m.tube(thumb, tip, 0.012, 0.009, 7, IVORY_MAIN, 0.23);
    m.oval(tip, Vec3::splat(0.009), 7, 4, IVORY_MAIN, 0.22);
}

fn sleeve(m: &mut Mesh, arm: Arm, mot: &Motion, frame: Frame) {
    let Arm {
        shoulder,
        elbow,
        wrist,
    } = arm;
    let axis = (wrist - elbow).normalize_or(Vec3::Y);
    let near = frame.dir(vec3(-0.79, 0., -0.613));
    m.material = Material::Silk;
    m.tube(
        elbow,
        wrist - axis * 0.063,
        0.072,
        0.056,
        12,
        0x242849,
        0.18,
    );
    m.tube(shoulder, elbow, 0.091, 0.068, 11, INK_INDIGO, 0.12);
    let at = |t: f32, v: f32| {
        let root = if t < 0.5 {
            shoulder.lerp(elbow, 0.51 + t * 0.98)
        } else {
            elbow.lerp(wrist, (t - 0.5) * 1.62)
        };
        let curl = (t * PI).sin();
        let hem = frame.dir(vec3(
            (t - 0.45) * 0.08,
            -0.27 - 0.12 * curl,
            0.106 * (1. - t) + 0.027 * mot.wind(t * 3.),
        ));
        let relief = 0.047 + 0.014 * (t * TAU * 5.).cos() + 0.013 * v * mot.wind(t * 6.);
        root + hem * v + near * relief
    };
    for i in 0..20 {
        let a = i as f32 / 20.;
        let b = a + 0.05;
        let lining = if i % 4 < 2 { INK_MID } else { INK_INDIGO };
        for (v, w, c, g) in [
            (0., 0.64, lining, 0.18),
            (0.64, 0.66, GOLD_BRIGHT, 0.48),
            (0.66, 0.74, INK_SHEEN, 0.18),
            (0.74, 0.77, GOLD_RICH, 0.46),
            (0.77, 1., VERMILION_DEEP, 0.21),
        ] {
            m.quad(at(a, v), at(b, v), at(b, w), at(a, w), c, g);
        }
    }
    // The vermilion lining hangs open below the gilt cuff.
    for i in 0..12 {
        let a = i as f32 / 12.;
        let b = a + 1. / 12.;
        let seam = |v: f32| at(1., v) + near * 0.019;
        let outer = |v: f32| seam(v) + frame.dir(vec3(0., 0., -0.068)) * v;
        let inset = |v: f32| seam(v).lerp(outer(v), 0.79);
        m.quad(seam(a), seam(b), inset(b), inset(a), VERMILION, 0.38);
        m.quad(inset(a), inset(b), outer(b), outer(a), GOLD_RICH, 0.54);
    }
    m.material = Material::Bronze;
    for (offset, h, r, c, g) in [
        (-0.12, 0.028, 0.062, 0x802739, 0.34),
        (-0.106, 0.015, 0.065, GOLD_RICH, 0.42),
        (-0.098, 0.075, 0.056, VERMILION_DEEP, 0.25),
        (-0.074, 0.036, 0.058, VERMILION_BRIGHT, 0.24),
        (-0.08, 0.006, 0.06, GOLD_BRIGHT, 0.65),
        (-0.041, 0.007, 0.06, GOLD_BRIGHT, 0.48),
        (-0.035, 0.018, 0.057, INK_MID, 0.19),
        (-0.019, 0.013, 0.049, GOLD_RICH, 0.54),
        (-0.012, 0.009, 0.044, GOLD_BRIGHT, 0.65),
    ] {
        m.tube(
            wrist + axis * offset,
            wrist + axis * (offset + h),
            r,
            r,
            14,
            c,
            g,
        );
    }
    let u = axis.cross(Vec3::Y).normalize_or(Vec3::X);
    let v = axis.cross(u);
    for i in 0..12 {
        let t = TAU * i as f32 / 12.;
        let side = (u * t.sin() + v * t.cos()) * 0.060;
        let p = wrist - axis * 0.058 + side;
        let w = axis.cross(side) * 0.15;
        let l = axis * 0.012;
        m.quad(
            p - w,
            p + l,
            p + w,
            p - l,
            if i % 2 == 0 { GOLD_GLOW } else { GOLD_RICH },
            0.72,
        );
    }
}

fn shoulders(m: &mut Mesh, f: Frame, mot: &Motion) {
    m.material = Material::Feather;
    for side in [-1., 1.] {
        let p = |x, y, z| f.point(vec3(x * side, y, z));
        let out = f.dir(vec3(side * 0.7, 0.28, -0.7));
        for row in [0, 1] {
            let r = row as f32;
            let n = 9 - row * 2;
            for i in (0..n).rev() {
                let u = i as f32 / (n - 1) as f32;
                let w = f.dir(vec3(side * 0.025, -0.009, 0.027)) * (1. + r * 0.22);
                let sway = mot.wind(1. + u * 1.41 + side) * 0.008;
                let base = p(0.076 + 0.108 * u, 0.052 + r * 0.013, -0.087 + 0.135 * u);
                let mid = p(
                    0.132 + 0.157 * u,
                    0.021 - u * 0.041 + r * 0.014,
                    -0.12 + 0.152 * u,
                ) + out * (0.018 * r);
                let ridge = mid + out * 0.018;
                let tip = p(
                    0.142 + 0.238 * u + sway,
                    -0.128 - 0.091 * u + r * 0.105,
                    -0.161 + 0.247 * u - r * 0.009,
                ) + out * (0.031 * r);
                let l = mid - w;
                let h = mid + w;
                let tone = match (row, i % 3) {
                    (0, 1) => 0x343f68,
                    (0, _) => INK_INDIGO,
                    (1, 0) => 0x457788,
                    _ => 0x2e546f,
                };
                m.tri(base, l, ridge, INK_MID, 0.19);
                m.tri(base, h, ridge, tone, 0.21);
                m.tri(l, ridge, tip, tone, 0.27);
                m.tri(h, ridge, tip, INK_MID, 0.18);
                let gleam = ridge + out * 0.001;
                m.tri(gleam, gleam + w * 0.076, tip, GOLD_RICH, 0.42);
                let s = if row == 0 { 0.15 } else { 0.26 };
                m.tri(
                    tip,
                    l.lerp(tip, 1. - s) + out * 0.002,
                    h.lerp(tip, 1. - s) + out * 0.002,
                    GOLD_BRIGHT,
                    0.54,
                );
                if row == 1 {
                    let eye = ridge.lerp(tip, 0.31) + out * 0.004;
                    let v = (tip - ridge) * 0.18;
                    m.quad(
                        eye - w * 0.31,
                        eye - v,
                        eye + w * 0.31,
                        eye + v,
                        0xf0dab1,
                        0.48,
                    );
                }
            }
        }
        let silk = |t: f32| {
            let curve = 0.033 * (t * PI).sin();
            p(
                0.071 + 0.213 * t,
                0.042 - 0.048 * t + curve,
                -0.111 + 0.099 * t,
            )
        };
        m.material = Material::Silk;
        for i in 0..9 {
            let a = silk(i as f32 / 9.);
            let b = silk((i + 1) as f32 / 9.);
            m.tube(a, b, 0.018, 0.018, 5, VERMILION, 0.47);
            let high = out * 0.015 + Vec3::Y * 0.006;
            m.tube(a + high, b + high, 0.004, 0.004, 4, GOLD_RICH, 0.66);
        }
        m.material = Material::Feather;
    }
}

// Three chains descending to a matching drop of enamel at the throat.
fn necklace(m: &mut Mesh, f: Frame, mot: &Motion) {
    let normal = f.dir(Vec3::NEG_Z);
    let x = f.dir(Vec3::X);
    let y = f.dir(Vec3::Y);
    m.material = Material::Bronze;
    let center = f.point(vec3(0., -0.086, -0.147)) + normal * (0.003 * mot.wind(1.51));
    for s in [-1., 1.] {
        let shoulder = f.point(vec3(s * 0.195, -0.009, -0.123));
        let throat = f.point(vec3(s * 0.095, 0.034, -0.103));
        let hem = |v: f32| {
            f.point(vec3(
                s * 0.12 * v,
                -0.235 + v * 0.26,
                -0.114 - v.sin() * 0.031,
            ))
        };
        for i in 0..8 {
            let a = i as f32 / 8.;
            let b = a + 0.125;
            let h = f.dir(vec3(-s * 0.026, 0.011, -0.004));
            m.quad(hem(a), hem(b), hem(b) + h, hem(a) + h, 0x852739, 0.36);
            m.tube(hem(a), hem(b), 0.003, 0.003, 4, GOLD_BRIGHT, 0.59);
            let lapel = |t| hem(t) + h * 1.26;
            m.tube(lapel(a), lapel(b), 0.002, 0.002, 4, GOLD_RICH, 0.45);
        }
        for (top, sag) in [
            (throat, 0.006),
            (shoulder, 0.044),
            (shoulder + x * s * 0.032, 0.071),
        ] {
            let curve = |t: f32| top.lerp(center, t) + (normal * 0.024 - y * sag) * (t * PI).sin();
            for i in 0..14 {
                let t = i as f32 / 14.;
                let a = curve(t);
                let b = curve(t + 1. / 14.);
                m.tube(a, b, 0.0018, 0.0018, 3, GOLD_RICH, 0.47);
                if i % 3 == 1 {
                    m.oval(
                        a,
                        Vec3::splat(0.0045),
                        5,
                        3,
                        if i % 2 == 0 { GOLD_BRIGHT } else { 0x6eb4ac },
                        0.57,
                    );
                }
            }
        }
    }
    for (i, (r, c, g)) in [
        (0.052, 0x8d502f, 0.46),
        (0.048, GOLD_RICH, 0.57),
        (0.043, INK_DEEP, 0.22),
        (0.031, 0x20606a, 0.38),
        (0.017, GOLD_BRIGHT, 0.72),
    ]
    .into_iter()
    .enumerate()
    {
        let p = center + normal * i as f32 * 0.002;
        m.tube(p - normal * 0.002, p, r, r, 16, c, g);
    }
    for i in 0..8 {
        let a = i as f32 * TAU / 8.;
        let spoke = x * a.cos() + y * a.sin();
        let cross = x * a.sin() - y * a.cos();
        let p = center + normal * 0.008 + spoke * 0.030;
        m.quad(
            p + spoke * 0.012,
            p - cross * 0.005,
            p - spoke * 0.010,
            p + cross * 0.005,
            GOLD_GLOW,
            0.53,
        );
    }
    m.oval(
        center + normal * 0.013,
        Vec3::splat(0.012),
        10,
        5,
        0xff452b,
        1.25,
    );
    let tassel = center + vec3(0.007 * mot.wind(0.), -0.074, -0.012);
    m.tube(center, tassel, 0.002, 0.002, 4, GOLD_RICH, 0.59);
    m.oval(tassel, Vec3::splat(0.008), 6, 4, GOLD_BRIGHT, 0.72);
    m.tube(
        tassel,
        tassel + vec3(0.015 * mot.wind(0.57), -0.098, -0.009),
        0.005,
        0.014,
        7,
        VERMILION,
        0.38,
    );
}

fn glaze(m: &mut Mesh, mask: Frame, mot: &Motion) {
    m.material = Material::Porcelain;
    for s in [-1., 1.] {
        let paint = |x: f32, y| porcelain(mask, s * x, y, true, 0.006);
        // Follow the edge of the fired mask with a pair of gilt seams.
        for u in [0.751, 0.79] {
            let point = |t: f32| paint(u + 0.029 * (t * PI).sin(), -0.73 + 1.636 * t);
            for j in 0..26 {
                let a = point(j as f32 / 26.);
                let b = point((j + 1) as f32 / 26.);
                m.tube(
                    a,
                    b,
                    0.0013,
                    0.0013,
                    4,
                    if u < 0.77 { GOLD_RICH } else { GOLD_DARK },
                    0.50,
                );
            }
        }
        for i in 0..7 {
            let f = i as f32;
            let center = paint(0.737 - 0.039 * f, -0.204 - 0.067 * f);
            m.oval(
                center,
                Vec3::splat(0.0027 - 0.00022 * f),
                5,
                3,
                GOLD_RICH,
                0.63,
            );
        }
        let arc = |u: f32, v: f32| {
            let a = (u - 0.095) / 0.585;
            let bottom = 0.045 + 0.216 * a - 4. * a * (1. - a) * (0.18 - 0.07 * a);
            paint(u, bottom + v)
        };
        for i in 0..13 {
            let a = 0.095 + 0.585 * i as f32 / 13.;
            let b = a + 0.045;
            m.quad(
                arc(a, -0.034),
                arc(b, -0.034),
                arc(b, -0.015),
                arc(a, -0.015),
                GOLD_RICH,
                0.49,
            );
        }
        let p = |x: f32, y, z| mask.point(vec3(s * x, y, z));
        let center = p(0.128, 0.005, 0.015);
        let out = mask.dir(Vec3::X * s);
        let axis = mask.dir(Vec3::Y);
        let cross = mask.dir(Vec3::Z);
        m.material = Material::Bronze;
        for (j, (r, c)) in [
            (0.042, GOLD_DARK),
            (0.037, GOLD_BRIGHT),
            (0.032, INK_DEEP),
            (0.022, VERMILION),
        ]
        .into_iter()
        .enumerate()
        {
            let a = center + out * j as f32 * 0.002;
            m.tube(a - out * 0.004, a, r, r, 15, c, 0.46);
        }
        let pin = center + out * 0.009;
        for j in 0..9 {
            let a = j as f32 * TAU / 9.;
            let v = axis * a.cos() + cross * a.sin();
            let w = axis * a.sin() - cross * a.cos();
            let d = pin + v * 0.018;
            m.quad(
                d + v * 0.012,
                d + w * 0.004,
                d - v * 0.01,
                d - w * 0.004,
                GOLD_GLOW,
                0.63,
            );
        }
        m.oval(pin, Vec3::splat(0.011), 8, 4, 0xff7843, 1.07);
        let ball = pin + vec3(0.017 * s, -0.128, 0.042 + 0.018 * mot.wind(0.31 + s));
        for k in 0..10 {
            m.oval(
                pin.lerp(ball, k as f32 * 0.096),
                Vec3::splat(0.0049),
                5,
                3,
                if k % 3 == 0 { GOLD_GLOW } else { 0xb97128 },
                0.66,
            );
        }
        m.tube(pin, ball, 0.0021, 0.0021, 4, GOLD_DARK, 0.36);
        m.oval(ball, Vec3::splat(0.013), 6, 4, 0x4cc9bc, 0.57);
        let fringe = ball + vec3(s * 0.014, -0.094, 0.046 + 0.031 * mot.wind(0.39 + s));
        m.tube(ball, fringe, 0.004, 0.014, 6, VERMILION, 0.44);
        m.material = Material::Porcelain;
    }
}
