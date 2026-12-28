//! A carved night crane carries the race light in its bill. The swept
//! shelter forms its wings and the scull draws a tail on the mirror.
use super::*;

const LACQUER: u32 = 0x202044;
const BLUE: u32 = 0x374a83;
const CINNABAR: u32 = 0xe73527;
const IVORY: u32 = 0xfff0cf;

/// The hull pitches and rolls, but the blade and its prints meet level water.
struct Boat {
    origin: Vec3,
    hull: Quat,
    level: Quat,
}

impl Boat {
    fn at(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.origin + self.hull * vec3(x, y, z)
    }

    fn water(&self, x: f32, z: f32) -> Vec3 {
        self.origin.with_y(WATER + 0.021) + self.level * vec3(x, 0., z)
    }
}

pub(super) fn vessel(m: &mut Mesh, air: Air, progress: f32) {
    let old = m.material;
    let (boat, light, blade) = rig(m, air, progress);
    wake(m, &boat, air, light, blade, progress);
    m.material = old;
}

fn rig(m: &mut Mesh, air: Air, progress: f32) -> (Boat, Vec3, Vec3) {
    let Vec3 { x, z, .. } = channel(progress);
    let slope = 0.11 * 0.37 * (z * 0.37).cos();
    let level = Quat::from_rotation_y(slope.atan());
    let boat = Boat {
        origin: vec3(x, WATER + 0.012 * air.wave(2.2, 1.4), z),
        hull: level
            * Quat::from_rotation_x(0.026 * air.wave(1.13, 0.7))
            * Quat::from_rotation_z(0.05 * air.wave(1.7, 0.)),
        level,
    };
    skiff(m, &boat);
    shelter(m, &boat, air);
    let light = crane(m, &boat, air);
    let blade = scull(m, &boat, air);
    (boat, light, blade)
}

fn skiff(m: &mut Mesh, boat: &Boat) {
    // Each section runs from the submerged keel over the chine to the
    // inside of the coaming. Both ends pull up into narrow gilded blades.
    let sections = [
        (-0.91, 0., 0.64),
        (-0.81, 0.083, 0.455),
        (-0.63, 0.18, 0.33),
        (-0.38, 0.254, 0.276),
        (0., 0.285, 0.25),
        (0.34, 0.267, 0.257),
        (0.58, 0.219, 0.29),
        (0.73, 0.144, 0.337),
        (0.85, 0., 0.428),
    ];
    for side in [-1., 1.] {
        let section = |(z, beam, rail): (f32, f32, f32)| {
            let p = |w: f32, y: f32, length: f32| boat.at(side * beam * w, y, z * length);
            [
                p(0., -0.1, 0.78),
                p(0.76, 0.055, 0.87),
                p(0.81, 0.082, 0.89),
                p(1., rail - 0.035, 0.99),
                p(1.025, rail, 1.),
                p(0.86, rail + 0.006, 1.),
                p(0.79, 0.218, 0.9),
            ]
        };
        let mut a = section(sections[0]);
        for station in &sections[1..] {
            let b = section(*station);
            m.material = Material::Timber;
            for (i, (color, glow)) in [
                (INK, 0.34),
                (WET, 0.94),
                (LACQUER, 0.61),
                (BRASS, 0.91),
                (HONEY, 1.27),
                (MULBERRY, 0.5),
            ]
            .into_iter()
            .enumerate()
            {
                m.quad(a[i], a[i + 1], b[i + 1], b[i], color, glow);
            }
            // Painted feather curling from the waterline into the bow.
            let lift = boat.hull * Vec3::X * (side * 0.006);
            let quill = |s: &[Vec3; 7], t: f32| s[2].lerp(s[3], t) + lift;
            m.tri(quill(&a, 0.8), quill(&b, 0.47), quill(&b, 0.09), BLUE, 0.87);
            m.tri(quill(&a, 0.8), quill(&b, 0.67), quill(&b, 0.47), GOLD, 0.94);
            a = b;
        }
    }
    let edge = |(z, w, _): (f32, f32, f32), s: f32| boat.at(s * w * 0.79, 0.218, z * 0.9);
    for pair in sections.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        m.quad(
            edge(a, -1.),
            edge(b, -1.),
            edge(b, 1.),
            edge(a, 1.),
            BOARDS,
            0.48,
        );
    }
}

/// A folded silk roof slung between two bows. The tips flare up clear
/// of the gunwales, with the aft pair swept back like flight feathers.
fn shelter(m: &mut Mesh, boat: &Boat, air: Air) {
    let ridge = boat.at(0., 0.655, -0.103);
    for side in [-1., 1.] {
        let roof = |i: usize, u: f32| {
            let v = i as f32 / 6.;
            let bend = (2. * v - 1.).powi(2);
            let fold = if i.is_multiple_of(2) { 0. } else { -0.035 };
            let h = 0.655 + 0.044 * bend - 0.235 * u + (0.061 + 0.087 * bend + fold) * u.powi(3);
            boat.at(
                side * u * (0.32 + 0.029 * bend),
                h,
                -0.371 + v * 0.536 + (0.23 * v - 0.075) * u * u,
            )
        };
        m.material = Material::Timber;
        for (i, z) in [(0, -0.315), (6, 0.145)] {
            let foot = boat.at(0.194 * side, 0.218, z);
            let knee = roof(i, 0.62);
            m.tube(foot, knee, 0.018, 0.025, 3, BRASS, 0.86);
            stripe(m, knee, roof(i, 0.), boat.hull * Vec3::Z * 0.015, HONEY, 1.);
        }
        m.material = Material::Silk;
        let rib = |i| [0., 0.48, 0.85, 0.91, 1.].map(|u| roof(i, u));
        let mut near = rib(0);
        for i in 0_usize..6 {
            let far = rib(i + 1);
            let silk = if i.is_multiple_of(2) {
                CINNABAR
            } else {
                0xb11c32
            };
            for (j, (color, glow)) in [(silk, 0.84), (silk, 0.69), (HONEY, 1.18), (LACQUER, 0.72)]
                .into_iter()
                .enumerate()
            {
                m.quad(near[j], far[j], far[j + 1], near[j + 1], color, glow);
            }
            let a = near[4];
            let b = far[4];
            let point = a.lerp(b, 0.6) + boat.hull * vec3(side * 0.018, -0.067, 0.032);
            m.tri(
                a,
                b,
                point,
                if i.is_multiple_of(2) { GOLD } else { CINNABAR },
                0.92,
            );
            near = far;
        }
        // Ivory pinions on both slopes read as a pair from overhead.
        let up = boat.hull * Vec3::Y * 0.007;
        for i in [1, 3, 5] {
            let base = roof(i, 0.48) + up;
            let w = boat.hull * Vec3::Z * 0.032;
            m.tri(roof(i, 0.08) + up, base - w, base + w, IVORY, 1.1);
            m.tri(base - w, roof(i, 0.79) + up, base + w, PAPER, 0.97);
        }
        tassel(
            m,
            air,
            roof(0, 1.),
            0.208,
            boat.hull * Vec3::Z,
            CINNABAR,
            1.,
            side,
        );
    }
    m.material = Material::Bronze;
    for s in [-1., 1.] {
        m.tube(
            ridge,
            ridge + boat.hull * vec3(0., 0.048, 0.3 * s),
            0.017,
            0.024,
            4,
            GOLD,
            1.,
        );
    }
}

/// An S-cut ivory neck with a gold nape, red crown and gilt bill.
/// Only the lamp swings free of the carving.
fn crane(m: &mut Mesh, boat: &Boat, air: Air) -> Vec3 {
    // Height, spine, half breadth and half depth of each carved section.
    let carving = [
        (0.215, -0.531, 0.076, 0.108),
        (0.492, -0.649, 0.076, 0.125),
        (0.687, -0.665, 0.058, 0.075),
        (0.884, -0.588, 0.044, 0.056),
        (1.084, -0.622, 0.045, 0.058),
        (1.22, -0.739, 0.073, 0.112),
        (1.29, -0.792, 0.077, 0.118),
        (1.354, -0.77, 0.031, 0.058),
    ];
    let ring = |(y, z, w, d): (f32, f32, f32, f32)| {
        [
            boat.at(0., y, z - d),
            boat.at(w, y, z),
            boat.at(0., y, z + d),
            boat.at(-w, y, z),
        ]
    };
    m.material = Material::Porcelain;
    let mut a = ring(carving[0]);
    for (i, section) in carving[1..].iter().enumerate() {
        let b = ring(*section);
        for k in 0..4 {
            let j = (k + 1) % 4;
            let (color, glow) = match (i, k) {
                (6, _) => (CINNABAR, 1.1),
                (0 | 1, 1 | 2) => (GOLD, 1.),
                (_, 0 | 3) => (IVORY, 1.1),
                _ => (0xa9c8db, 0.76),
            };
            m.quad(a[k], b[k], b[j], a[j], color, glow);
        }
        a = b;
    }
    m.quad(a[0], a[3], a[2], a[1], CINNABAR, 1.);
    for side in [-1., 1.] {
        let eye = boat.at(side * 0.078, 1.269, -0.777);
        let w = boat.hull * Vec3::Z * 0.044;
        let h = boat.hull * vec3(0., 0.024, -0.018);
        let inset = boat.hull * Vec3::X * (side * 0.026);
        m.quad(
            eye - w - inset,
            eye + h,
            eye + w * 1.75 - inset * 1.75,
            eye - h,
            INK,
            0.37,
        );
        let glint = eye + boat.hull * Vec3::X * (side * 0.004);
        m.tri(
            glint - w * 0.23,
            glint + h * 0.63,
            glint + w * 0.24,
            HONEY,
            1.7,
        );
        let base = boat.at(side * 0.026, 1.318, -0.747);
        let tip = boat.at(side * 0.109, 1.398, -0.474);
        m.tri(base - h, base + h, tip, CINNABAR, 0.94);
    }
    m.material = Material::Bronze;
    let bill = boat.at(0., 1.236, -1.213);
    let root = boat.at(0., 1.266, -0.826);
    m.tube(root, bill, 0.057, 0.009, 5, GOLD, 1.14);
    let hook = root.lerp(bill, 0.84);
    let down = (Vec3::NEG_Y
        + boat.level * vec3(0.116 * air.wave(1.87, 2.), 0., 0.121 * air.wave(2.16, 0.4)))
    .normalize_or_zero();
    let top = hook + down * 0.113;
    m.tube(hook, top, 0.009, 0.009, 3, BRASS, 0.9);
    lantern(m, boat, air, top, down)
}

/// A split pomegranate of pleated silk. The ivory waist remains a
/// single band of light even when the folds fall below a print cell.
fn lantern(m: &mut Mesh, boat: &Boat, air: Air, top: Vec3, down: Vec3) -> Vec3 {
    let x = (boat.level * Vec3::Z).cross(down).normalize_or_zero();
    let z = down.cross(x);
    let radial = |k: usize| {
        let a = TAU * (k % 12) as f32 / 12.;
        (x * a.cos() + z * a.sin()) * if k.is_multiple_of(2) { 1. } else { 0.84 }
    };
    let glow = 1.93 + 0.29 * air.pulse(2.8);
    m.material = Material::Silk;
    let mut a = radial(0);
    for k in 1..=12 {
        let b = radial(k);
        let warm = if k.is_multiple_of(2) { LAMP } else { 0xff7236 };
        for (h0, r0, h1, r1, color, light) in [
            (0., 0.072, 0.097, 0.185, CINNABAR, 1.22),
            (0.097, 0.185, 0.19, 0.222, warm, 1.63),
            (0.19, 0.222, 0.313, 0.206, IVORY, glow),
            (0.313, 0.206, 0.43, 0.082, warm, 1.54),
        ] {
            let high = top + down * h0;
            let low = top + down * h1;
            m.quad(
                high + a * r0,
                high + b * r0,
                low + b * r1,
                low + a * r1,
                color,
                light,
            );
        }
        let hem = top + down * 0.313;
        m.tri(
            hem + a * 0.206,
            hem + b * 0.206,
            hem + (a + b) * 0.097 + down * 0.088,
            CINNABAR,
            1.05,
        );
        a = b;
    }
    let foot = top + down * 0.43;
    m.material = Material::Bronze;
    m.tube(top - down * 0.035, top, 0.054, 0.09, 6, GOLD, 0.98);
    m.tube(foot, foot + down * 0.037, 0.095, 0.066, 6, BRASS, 0.86);
    m.material = Material::Silk;
    tassel(m, air, foot + down * 0.037, 0.254, x, CINNABAR, 1.17, 5.1);
    top + down * 0.24
}

/// Feather at each reversal, then twist the blade to push water astern.
/// Solve its distance astern so the oar never telescopes on a roll.
fn scull(m: &mut Mesh, boat: &Boat, air: Air) -> Vec3 {
    let sweep = air.wave(PI, 0.);
    let drive = air.wave(PI, PI * 0.5);
    let pivot = boat.at(0.108, 0.49, 0.733);
    let across = boat.level * Vec3::X;
    let aft = boat.level * Vec3::Z;
    let offset = boat.water(0.014 + 0.281 * sweep, 0.) - pivot;
    let transverse =
        across * offset.dot(across) + Vec3::Y * (offset.y - 0.045 - 0.091 * drive * drive);
    let reach = (0.96_f32.powi(2) - transverse.length_squared())
        .max(0.)
        .sqrt();
    let tip = pivot + transverse + aft * reach;
    let axis = (tip - pivot).normalize_or_zero();
    let grip = pivot - axis * 0.508;
    let throat = tip - axis * 0.41;
    m.material = Material::Timber;
    m.tube(
        boat.at(0.102, 0.28, 0.674),
        pivot,
        0.032,
        0.025,
        4,
        BRASS,
        0.87,
    );
    m.tube(grip, throat, 0.018, 0.024, 4, STRAW, 0.89);
    m.tube(
        pivot - axis * 0.032,
        pivot + axis * 0.032,
        0.036,
        0.036,
        4,
        LACQUER,
        0.64,
    );
    let flat = Vec3::Y.cross(axis).normalize_or_zero();
    let width = Quat::from_axis_angle(axis, 0.97 * drive) * flat;
    let ridge = throat.lerp(tip, 0.64) + axis.cross(width) * 0.016;
    for side in [-1., 1.] {
        let edge = throat.lerp(tip, 0.64) + width * (0.069 * side);
        let shoulder = throat.lerp(tip, 0.23) + width * (0.042 * side);
        m.quad(
            throat,
            shoulder,
            edge,
            ridge,
            if side > 0. { IVORY } else { GOLD },
            1.,
        );
        m.tri(ridge, edge, tip, CINNABAR, 0.92);
    }
    pilot(m, boat, air, sweep, drive, pivot, axis);
    // Return the true intersection, even when the tip is deep underwater.
    pivot.lerp(tip, (pivot.y - WATER - 0.021) / (pivot.y - tip.y))
}

fn pilot(m: &mut Mesh, boat: &Boat, air: Air, sweep: f32, drive: f32, pivot: Vec3, axis: Vec3) {
    let q = boat.hull;
    let up = q * Vec3::Y;
    let hip = boat.at(-0.06, 0.478, 0.468);
    let chest = boat.at(
        -0.069 - 0.052 * sweep,
        0.706 - 0.029 * drive * drive,
        0.476 + 0.028 * drive,
    );
    m.material = Material::Silk;
    // Feet braced fore and aft. The trailing leg straightens on the pull.
    for s in [-1., 1.] {
        let heel = boat.at(-0.07 + s * 0.049, 0.219, 0.456 + s * 0.13);
        let knee = boat.at(0.004 + s * 0.045 - 0.021 * sweep, 0.353, 0.484 + s * 0.092);
        m.tube(heel, knee, 0.032, 0.046, 4, INK, 0.42);
        m.tube(knee, hip, 0.061, 0.073, 4, ROBE, 0.61);
    }
    let waist = hip.lerp(chest, 0.24);
    m.tube(hip - up * 0.073, waist, 0.116, 0.066, 6, BLUE, 0.69);
    m.tube(waist, chest, 0.068, 0.096, 6, ROBE, 0.69);
    m.tube(
        waist - up * 0.028,
        waist + up * 0.015,
        0.084,
        0.078,
        6,
        CINNABAR,
        1.,
    );

    // The hands hold separate points on the shaft. Bend each elbow
    // outward while preserving two equal sleeve lengths.
    for s in [-1., 1.] {
        let shoulder = chest + q * vec3(s * 0.031, -0.021, -s * 0.075);
        let hand = pivot - axis * (0.351 + s * 0.097);
        let line = hand - shoulder;
        let along = line.normalize_or_zero();
        let outside = q * vec3(-0.28, -0.75, -s);
        let bend = (outside - along * outside.dot(along)).normalize_or_zero();
        let height = (0.179_f32.powi(2) - 0.25 * line.length_squared())
            .max(0.)
            .sqrt();
        let elbow = shoulder.lerp(hand, 0.5) + bend * height;
        let wrist = elbow.lerp(hand, 0.81);
        m.tube(shoulder, elbow, 0.058, 0.053, 4, BLUE, 0.81);
        m.tube(elbow, wrist, 0.054, 0.041, 4, ROBE, 0.74);
        m.tube(wrist, hand, 0.042, 0.026, 4, PAPER, 1.);
        m.tube(
            hand - axis * 0.03,
            hand + axis * 0.03,
            0.031,
            0.03,
            4,
            SKIN,
            0.83,
        );
    }

    let neck = chest + up * 0.038;
    let head = neck + q * vec3(0.014, 0.099, -0.022);
    m.tube(neck, head, 0.054, 0.072, 6, INK, 0.43);
    // The pilot wears a little ivory half-mask under the brim.
    let cheek = neck.lerp(head, 0.58) + q * vec3(0.054, 0., 0.021);
    let nose = cheek + q * vec3(0.035, 0.001, 0.014);
    for s in [-1., 1.] {
        let temple = cheek + q * vec3(-0.02 - s * 0.019, 0.026, s * 0.059);
        let lid = cheek + up * 0.019;
        m.tri(temple, nose, cheek - up * 0.051, IVORY, 0.95);
        m.tri(temple, lid, nose, CINNABAR, 0.85);
    }
    m.tube(chest, neck, 0.081, 0.074, 5, CINNABAR, 1.);
    for s in [-1., 1.] {
        let tail = |t: f32| {
            neck + q * vec3(
                -0.046 - (0.142 + 0.037 * s) * t + 0.033 * t * air.gust(s + t),
                -0.142 * t * t + 0.047 * t * air.flutter(s - 4. * t),
                (0.34 + 0.1 * s) * t,
            )
        };
        for i in 0..5 {
            let u = i as f32 * 0.2;
            let a = tail(u);
            let b = tail(u + 0.2);
            let w = up * (0.036 - 0.023 * u);
            m.quad(a - w, b - w * 0.8, b + w * 0.8, a + w, CINNABAR, 0.95);
        }
    }
    // A broad straw moon tipped into the stroke. Scarlet at the peak
    // echoes the crane's crown from directly overhead.
    let hat = q
        * Quat::from_rotation_z(0.18 * sweep - 0.13)
        * Quat::from_rotation_x(-0.16 + 0.09 * drive);
    let peak = head + hat * Vec3::Y * 0.155;
    let rim = |i: usize| {
        let a = TAU * (i % 10) as f32 / 10.;
        head + hat * vec3(0.205 * a.cos(), 0., 0.185 * a.sin())
    };
    m.material = Material::Timber;
    let mut a = rim(0);
    for i in 1..=10 {
        let b = rim(i);
        let (l, r) = (a.lerp(peak, 0.14), b.lerp(peak, 0.14));
        let (u, v) = (a.lerp(peak, 0.72), b.lerp(peak, 0.72));
        m.quad(a, b, r, l, HONEY, 1.2);
        m.quad(
            l,
            r,
            v,
            u,
            if i.is_multiple_of(2) { STRAW } else { PAPER },
            0.86,
        );
        m.tri(u, v, peak, CINNABAR, 1.);
        a = b;
    }
}

fn wake(m: &mut Mesh, boat: &Boat, air: Air, light: Vec3, blade: Vec3, progress: f32) {
    m.material = Material::Rain;
    let across = boat.level * Vec3::X;
    let aft = boat.level * Vec3::Z;
    let run = ease(progress * 22.) * ease((1. - progress) * 22.);
    // Broken reflected light follows the suspended silk.
    for i in 0..5 {
        let f = i as f32;
        let c = light.with_y(WATER + 0.021) - aft * (0.04 + 0.145 * f)
            + across * (0.045 * air.flutter(1.9 * f));
        let w = across * (0.175 - 0.027 * f);
        lay(
            m,
            c - w,
            c + w,
            0.028 - 0.004 * f,
            if i == 1 { IVORY } else { LAMP },
            1.42 - 0.18 * f,
        );
    }
    for s in [-1., 1.] {
        let bow = [
            boat.water(s * 0.012, -0.828),
            boat.water(s * 0.174, -0.575),
            boat.water(s * 0.278, -0.292),
            boat.water(s * 0.349, 0.11),
            boat.water(s * 0.448, 0.605),
        ];
        for (i, pair) in bow.windows(2).enumerate() {
            lay(
                m,
                pair[0],
                pair[1],
                (0.017 + 0.015 * run) * (1. - i as f32 * 0.2),
                WET,
                0.82 + 0.52 * run,
            );
        }
        // Two serrated white streamers frame the blade. Only the crests
        // travel down the wake, keeping its V continuous in reduced motion.
        let edge = |u: f32| {
            boat.water(
                s * (0.233 + (0.32 + run * 0.68) * u),
                0.49 + u * (1.14 + 2.13 * run),
            )
        };
        for i in 0..8 {
            let u = i as f32 / 8.;
            let a = edge(u);
            let b = edge(u + 0.125);
            let crest = (0.09 + 0.04 * air.flutter(-u * 16.)) * (1. - 0.65 * u);
            let point = a.lerp(b, 0.58) + (across * s - aft * 0.46) * crest;
            m.tri(a, b, point, RAIN, 0.93 - 0.6 * u);
            m.tri(
                a,
                point,
                point - aft * (0.026 + 0.04 * run),
                WET,
                1.4 - 0.83 * u,
            );
        }
    }
    halo(m, blade, 0.062, 0.021, 10, WET, 1.17);
    // Reversals are half a cycle apart. Let each ring slip astern from
    // its own catch instead of dragging it across with the moving blade.
    for (side, phase) in [(1., 0.75), (-1., 0.25)] {
        let age = air.age(0.5, phase, 0.075 + 0.05 * side) * 4.;
        if age >= 1. {
            continue;
        }
        let c = boat.water(
            0.018 + 0.259 * side * air.sway,
            1.466 + age * (0.23 + 2.39 * run),
        );
        let r = 0.083 + age * 0.405;
        let width = 0.026 * (1. - age);
        halo(m, c, r, width, 14, RAIN, 1.15 - 0.9 * age);
        if air.drops && age < 0.52 {
            for i in 0..5 {
                let a = i as f32 * 1.89;
                let p = c
                    + (across * a.cos() + aft * a.sin()) * r
                    + Vec3::Y * (age * (0.52 - age) * (1.24 + 0.18 * i as f32));
                let w = across * (0.013 * (1. - age));
                m.tri(p - w, p + w, p + Vec3::Y * 0.043, WET, 1.35);
            }
        }
    }
}

#[cfg(test)]
#[test]
fn the_blade_meets_the_water_and_clears_the_seats_through_the_entire_race() {
    use cf_gameplay::flight::journey::opera::RACE_TICKS;
    let mut m = Mesh::default();
    let mut limit = 0_f32;
    for step in 0..=RACE_TICKS {
        m.vertices.clear();
        let t = f32::from(step) * DT;
        let (_, lamp, blade) = rig(
            &mut m,
            Air::new(t, Motion::Full),
            f32::from(step) / f32::from(RACE_TICKS),
        );
        assert!((blade.y - (WATER + 0.021)).abs() < 0.0001 && lamp.y > 0.49);
        // Neighbouring chair backs end at x=4.11 and start at 5.33.
        for v in &m.vertices {
            let [x, y, _] = v.position;
            if y < 0.31 {
                limit = limit.max((x - CHANNEL).abs());
                assert!(
                    (4.11..5.33).contains(&x),
                    "Seat contact at {step}: {:?}",
                    v.position
                );
            }
        }
    }
    eprintln!("Hull and scull stay within {limit:.3} m of the aisle centre.");
}
