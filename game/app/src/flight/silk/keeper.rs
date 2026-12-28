//! The wardrobe of the little keeper echoes the Saint's white opera mask.
//! Its two front pincers work a sling around the actual feint target.
//! The six rear feet are free to pluck their own threads independently.
use super::*;

/// All positions are relative to the catching pearl. The rig hangs from
/// the cap of the lantern. Return that hook and both moving paw knots.
pub(in crate::flight) fn keeper(
    m: &mut Mesh,
    eye: Vec3,
    t: f32,
    tension: f32,
    joined: f32,
) -> (Vec3, [Vec3; 2]) {
    let saved = m.material;
    let t = if t.is_finite() { t } else { 0. };
    let breath = (t * 1.74).sin();
    let tilt = (t * 1.03).sin();
    let load = tension * (1. - joined);
    let dip = (joined * PI).sin();
    let core = eye
        + vec3(
            0.044 * tilt,
            0.54 + 0.042 * breath - 0.056 * load - dip * 0.082,
            -1.07 + load * 0.08,
        );
    let lamp = core + vec3(-tilt * 0.045, 0.235 + 0.018 * breath, -0.52);
    let hook = lantern(m, lamp, breath, tension > 0.1);
    let chin = core
        + vec3(
            tilt * 0.031,
            0.01 + 0.018 * (t * 2.2).sin() - 0.054 * dip,
            0.315 + 0.068 * dip,
        );
    // At the catch, draw the two knots outwards. On a clean return
    // gather the pearl back against the mask and bow over the repair.
    let medallion = pearl_at(eye, joined);
    for s in [-1., 1.] {
        limbs(m, core, medallion, t, s, load, tension > 0.1);
    }
    mask(m, chin, t, joined > 0.5);
    cradle(m, medallion, t, load, tension > 0.1);
    m.material = saved;
    (hook, [-1., 1.].map(|s| paw(medallion, t, s, load)))
}

// A bead with a small, fixed number of cuts. Share longitudes from pole
// to pole instead of building a separate heap mesh for each piece.
fn bead<const N: usize>(m: &mut Mesh, p: Vec3, r: Vec3, steps: usize, dye: u32, glow: f32) {
    let directions: [Vec3; N] = std::array::from_fn(|i| {
        let (s, c) = (i as f32 * TAU / N as f32).sin_cos();
        vec3(r.x * s, 0., r.z * c)
    });
    let mut ring = [p - Vec3::Y * r.y; N];
    for k in 1..=steps {
        let (s, c) = (PI * (k as f32 / steps as f32 - 0.5)).sin_cos();
        let new = if k == steps {
            [p + Vec3::Y * r.y; N]
        } else {
            directions.map(|v| p + v * c + Vec3::Y * (s * r.y))
        };
        for i in 0..N {
            let j = (i + 1) % N;
            m.quad(ring[i], ring[j], new[j], new[i], dye, glow);
        }
        ring = new;
    }
}

fn jewel(m: &mut Mesh, at: Vec3, r: Vec3, tint: u32, light: f32) {
    crystal(
        m,
        at,
        [Vec3::X * r.x, Vec3::Y * r.y, Vec3::Z * r.z],
        tint,
        light,
    );
}

// Twelve silk gores. The light is strongest against the equator, and
// the fold in the centre of each panel stands proud of its brass ribs.
fn lantern(m: &mut Mesh, p: Vec3, breath: f32, lit: bool) -> Vec3 {
    let point = |v: Vec3, r: f32, h: f32| p + v * r + Vec3::Y * h;
    let dirs: [Vec3; 24] = std::array::from_fn(|i| {
        let (s, c) = (TAU * i as f32 / 24.).sin_cos();
        vec3(s * 0.51, 0., c * 0.575) * if i % 2 == 0 { 0.966 } else { 1. }
    });
    let dimensions = [
        (0.29, -0.382),
        (0.79, -0.279),
        (1., -0.04),
        (0.962, 0.141),
        (0.76, 0.309),
        (0.32, 0.414),
    ];
    let light = if lit { 0.21 } else { 0. };
    for (j, pair) in dimensions.windows(2).enumerate() {
        let (ra, ya) = pair[0];
        let (rb, yb) = pair[1];
        let power = [0.21, 0.4, 0.63, 0.49, 0.23][j] + 0.036 * breath + light;
        for (i, u) in dirs.into_iter().enumerate() {
            let v = dirs[(i + 1) % 24];
            let face = if i % 2 == 0 {
                [PLUM, WINE, RUBY, RUBY, WINE]
            } else {
                [WINE, RUBY, CORAL, 0xff343c, RUBY]
            };
            m.material = Material::Silk;
            m.quad(
                point(u, ra, ya),
                point(v, ra, ya),
                point(v, rb, yb),
                point(u, rb, yb),
                face[j],
                power,
            );
            if i % 2 == 0 {
                m.material = Material::Bronze;
                let w = u.cross(Vec3::Y) * 0.023;
                let a = point(u, ra + 0.019, ya);
                let b = point(u, rb + 0.019, yb);
                m.quad(
                    a - w,
                    a + w,
                    b + w,
                    b - w,
                    if j == 2 { GOLD } else { HONEY },
                    0.65,
                );
            } else if j == 2 {
                let a = point(u, 1.012, 0.012);
                let across = u.cross(Vec3::Y) * 0.16;
                let up = Vec3::Y * 0.098;
                m.quad(a - up, a + across, a + up, a - across, GOLD, 0.87);
                let pin = a + u * 0.012;
                m.quad(
                    pin - up * 0.55,
                    pin + across * 0.5,
                    pin + up * 0.55,
                    pin - across * 0.5,
                    WINE,
                    0.24,
                );
            }
        }
    }
    m.material = Material::Bronze;
    let y = Vec3::Y;
    m.tube(p - y * 0.412, p - y * 0.368, 0.109, 0.202, 10, BRASS, 0.45);
    m.tube(p + y * 0.39, p + y * 0.446, 0.197, 0.155, 10, HONEY, 0.68);
    m.tube(p + y * 0.44, p + y * 0.511, 0.131, 0.054, 8, PLUM, 0.28);
    let hook = p + y * 0.533;
    jewel(
        m,
        hook,
        vec3(0.063, 0.078, 0.063),
        if lit { MINT } else { GOLD },
        1.03,
    );
    // A silk rosette under the brass collar.
    for s in [-1., 1.] {
        let cord = p + vec3(0., -0.405, 0.);
        let end = cord + vec3(0.16 * s + breath * 0.047, -0.34, -0.16);
        m.tube(cord, end, 0.035, 0.012, 4, RUBY, 0.54);
        jewel(m, end, vec3(0.035, 0.074, 0.035), GOLD, 0.83);
    }
    hook
}

fn mask(m: &mut Mesh, c: Vec3, t: f32, trusted: bool) {
    m.material = Material::Feather;
    bead::<14>(
        m,
        c - Vec3::Z * 0.154,
        vec3(0.449, 0.34, 0.47),
        7,
        INDIGO,
        0.24,
    );
    m.material = Material::Porcelain;
    bead::<16>(m, c, vec3(0.454, 0.341, 0.365), 8, IVORY, 0.44);
    // Half a beat spent looking at the working thread, then a look up
    // towards the mask. Two lids close together and open more slowly.
    let tick = (t + 0.42).rem_euclid(5.04);
    let blink = if tick < 3.82 {
        (3.82 - tick) / 0.062
    } else {
        (tick - 3.82) / 0.17
    }
    .min(1.);
    let glance = (t * 1.34).sin() * 0.016;
    for s in [-1., 1.] {
        let x = Vec3::X * s;
        let y = Vec3::Y;
        let z = Vec3::Z;
        let face = |u: f32, h: f32, d: f32| c + x * u + y * h + z * d;
        let brow = face(0.18, 0.213, 0.282);
        let tip = face(0.472, 0.337, 0.088);
        let tail = face(0.375, 0.092, 0.207);
        let root = face(0.018, 0.157, 0.343);
        m.material = Material::Silk;
        m.tri(root, brow, face(0.209, 0.13, 0.339), WINE, 0.22);
        m.tri(brow, tip, tail, WINE, 0.26);
        m.tri(brow, tail, face(0.209, 0.13, 0.339), RUBY, 0.46);
        m.tri(brow, tip, face(0.299, 0.273, 0.226), GOLD, 0.76);
        // Sweep a gilt comb out behind the cheek. The centre spine
        // catches light from above even when seen straight from behind.
        let spur = face(0.584, 0.324, -0.042);
        let foot = face(0.351, 0.012, -0.03);
        let ridge = face(0.443, 0.249, 0.042);
        m.tri(spur, ridge, foot, HONEY, 0.53);
        m.tri(spur, foot, face(0.42, 0.095, -0.11), RUBY, 0.51);
        m.tri(ridge, foot, face(0.36, 0.126, 0.095), IVORY, 0.55);
        jewel(m, spur, Vec3::splat(0.036), GOLD, 0.78);
        m.material = Material::Porcelain;
        let pupil = face(0.18, 0.006, 0.313);
        let outward = x * 0.335 + z * 0.942;
        let wide = x * 0.942 - z * 0.335;
        // Domed black glass, exposed rim, jade half light and one
        // reflected footlight. Preserve the lower lid on a blink.
        let iris = pupil + outward * 0.026;
        let oval = |k: usize| {
            let (sn, cs) = (k as f32 * TAU / 14.).sin_cos();
            wide * (0.143 * cs)
                + y * (0.035 * cs + 0.093 * sn * (1. - 0.44 * cs.abs()) * (0.09 + 0.91 * blink))
        };
        let gaze = Vec3::X * glance + y * (if trusted { 0.006 } else { -0.009 }) * blink;
        for j in 0..14 {
            let a = oval(j);
            let b = oval((j + 1) % 14);
            let inner = iris + gaze + outward * 0.051;
            m.quad(
                pupil + a * 1.115,
                pupil + b * 1.115,
                iris + b,
                iris + a,
                INK,
                0.14,
            );
            m.quad(
                iris + a,
                iris + b,
                inner + b * 0.88,
                inner + a * 0.88,
                if j < 7 { 0x19405d } else { 0x239e98 },
                if j < 7 { 0.2 } else { 0.68 },
            );
            m.tri(
                inner + a * 0.88,
                inner + b * 0.88,
                inner + outward * 0.022,
                0x090823,
                0.08,
            );
        }
        if blink > 0.25 {
            let point = iris + outward * 0.08 + gaze;
            jewel(
                m,
                point + y * 0.024 * blink - Vec3::X * 0.038,
                vec3(0.020, 0.014 * blink, 0.011),
                PEARL,
                1.06,
            );
        }
        let outer = face(0.381, 0.039, 0.189);
        bead::<7>(m, outer, Vec3::splat(0.065), 4, INK, 0.14);
        jewel(
            m,
            outer + x * 0.027 + z * 0.054,
            Vec3::splat(0.022),
            MINT,
            0.78,
        );
        // Vermilion cheek, and the two fine gold-tipped palps beneath it.
        m.tri(
            face(0.355, -0.117, 0.211),
            face(0.442, -0.084, 0.11),
            face(0.263, -0.209, 0.224),
            RUBY,
            0.47,
        );
        let jaw = face(0.115, -0.204, 0.216);
        let end = face(0.074, -0.335 + 0.014 * (t * 4.2 + s).sin(), 0.321);
        m.material = Material::Bronze;
        m.tube(jaw, end, 0.075, 0.026, 5, WINE, 0.27);
        jewel(m, end, vec3(0.031, 0.058, 0.039), HONEY, 0.64);
    }
    m.material = Material::Bronze;
    jewel(
        m,
        c + vec3(0., 0.237, 0.259),
        vec3(0.078, 0.138, 0.052),
        BRASS,
        0.42,
    );
    jewel(
        m,
        c + vec3(0., 0.239, 0.304),
        vec3(0.049, 0.086, 0.035),
        if trusted { MINT } else { RUBY },
        0.74,
    );
}

// The gripping pair always end on the same two knots as the silk sling.
// Rear tarsi alternately draw in and spread when the pearl takes weight.
fn pearl_at(eye: Vec3, joined: f32) -> Vec3 {
    eye + vec3(0., 0.067, -0.212) * joined
}

fn paw(eye: Vec3, t: f32, s: f32, load: f32) -> Vec3 {
    let pluck = (1. - load) * 0.048 * (t * 4.6 + s * 1.7).sin();
    eye + vec3(s * (0.43 + 0.1 * load + pluck), 0.069 + pluck, -0.031)
}

fn limbs(m: &mut Mesh, core: Vec3, eye: Vec3, t: f32, s: f32, load: f32, lit: bool) {
    let step = |x, y, z| core + vec3(s * x, y, z);
    let lift = load * 0.135;
    for (i, [reach, rise, ahead, spread, low, tip]) in [
        [0.765, 0.175, 0.566, 0., 0., 0.],
        [1.058, 0.414, 0.267, 1.43, -0.413, 0.88],
        [1.063, 0.718, -0.283, 1.575, -0.177, -0.213],
        [0.797, 0.578, -0.911, 1.157, -0.341, -1.29],
    ]
    .into_iter()
    .enumerate()
    {
        let v = (t * 2.94 + 2.36 * i as f32 + 1.55 * s).sin();
        let sway = (0.079 - 0.066 * load) * v;
        let hip = step(0.296, -0.057, 0.295 - 0.15 * i as f32);
        let knee = step(reach + sway * 0.64, rise + sway * 0.62 - lift, ahead);
        let toe = if i == 0 {
            paw(eye, t, s, load)
        } else {
            step(spread + lift + sway * 0.59, low + sway - lift, tip + sway)
        };
        let hock = knee.lerp(toe, 0.71) + vec3(s * 0.125, -0.027, 0.046);
        let wrist = toe.lerp(hock, 0.35) + vec3(s * 0.036, 0., 0.039);
        m.material = Material::Feather;
        m.tube(hip, knee, 0.089, 0.066, 6, INDIGO, 0.38);
        m.material = Material::Bronze;
        m.tube(
            hip.lerp(knee, 0.27),
            hip.lerp(knee, 0.42),
            0.089,
            0.086,
            6,
            BRASS,
            0.54,
        );
        m.tube(hip.lerp(knee, 0.68), knee, 0.079, 0.074, 6, RUBY, 0.64);
        m.tube(knee, hock, 0.078, 0.04, 6, INK, 0.33);
        m.tube(knee, knee.lerp(hock, 0.184), 0.083, 0.075, 6, HONEY, 0.69);
        let edge = Vec3::X * s;
        // A single sweep of gilt down the outside lacquered ridge.
        m.quad(
            knee + edge * 0.08,
            knee + Vec3::Z * 0.077,
            hock + Vec3::Z * 0.041,
            hock + edge * 0.041,
            0xff6e3c,
            0.58,
        );
        jewel(m, knee, vec3(0.099, 0.135, 0.098), BRASS, 0.54);
        jewel(
            m,
            knee + Vec3::Z * 0.068,
            vec3(0.046, 0.074, 0.048),
            if lit { MINT } else { GOLD },
            0.87,
        );
        m.tube(hock, wrist, 0.053, 0.044, 5, RUBY, 0.66);
        m.material = Material::Porcelain;
        m.tube(wrist, toe, 0.052, 0.027, 5, IVORY, 0.67);
        jewel(m, wrist, Vec3::splat(0.062), GOLD, 0.78);
        let hook = if i == 0 {
            vec3(-0.065 * s, 0.043, 0.012)
        } else {
            vec3(-0.084 * s, -0.035, 0.018)
        };
        m.tube(toe, toe + hook, 0.037, 0.004, 4, GOLD, 0.89);
    }
}

// The pearl has a dark lip, a cool underside and a single high spot.
// The half-open frame leaves the upper line of sight clear for the face.
fn cradle(m: &mut Mesh, p: Vec3, t: f32, load: f32, held: bool) {
    let dye = if held { MINT } else { GOLD };
    m.material = Material::Bronze;
    let arc = |i: usize| {
        let (s, c) = ((i as f32 / 24. - 0.5) * PI * 1.18).sin_cos();
        vec3(s, -c, 0.)
    };
    for i in 0..24 {
        let (a, b) = (arc(i), arc(i + 1));
        let l = p + a * 0.29;
        let r = p + b * 0.29;
        let n = Vec3::Z * 0.018;
        m.quad(
            l + n,
            r + n,
            p + b * 0.334,
            p + a * 0.334,
            if i % 3 == 1 { dye } else { HONEY },
            0.78,
        );
        m.quad(l + n, r + n, r - n, l - n, WINE, 0.38);
        m.quad(l - n, r - n, p + b * 0.334, p + a * 0.334, BRASS, 0.56);
    }
    for side in [-1., 1.] {
        let a = paw(p, t, side, load);
        let end = p + arc(if side < 0. { 0 } else { 24 }) * 0.311;
        m.tube(a, end, 0.013, 0.013, 4, dye, 0.92);
        m.tube(
            a,
            p + vec3(0.12 * side, -0.28, 0.),
            0.009,
            0.009,
            3,
            dye,
            0.83,
        );
        jewel(m, end, Vec3::splat(0.046), dye, 0.94);
        m.tube(
            end,
            p + vec3(0.147 * side, 0., 0.),
            0.009,
            0.012,
            4,
            dye,
            0.81,
        );
    }
    jewel(
        m,
        p - Vec3::Y * 0.335,
        vec3(0.061, 0.1, 0.063),
        if held { MINT } else { RUBY },
        0.89,
    );
    m.material = Material::Porcelain;
    bead::<14>(
        m,
        p,
        Vec3::splat(0.169),
        8,
        if held { 0x64edd9 } else { 0xf7b481 },
        0.83,
    );
    bead::<12>(
        m,
        p + vec3(-0.016, 0.03, 0.012),
        Vec3::splat(0.153),
        7,
        if held { 0xc9fff3 } else { IVORY },
        0.89,
    );
    jewel(
        m,
        p + vec3(-0.041, 0.079, 0.151),
        Vec3::splat(0.035),
        PEARL,
        1.23,
    );
}
