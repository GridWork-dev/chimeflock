//! The palette follows the garment. Keep the face, live colony, cuff flash
//! and collar jewels independent of the tailor's work.
use super::*;
use glam::vec3;

pub(super) struct Dye {
    pub shade: u32,
    pub main: u32,
    pub sheen: u32,
    pub quill: u32,
    pub fold: u32,
    pub shoulder: u32,
}

impl Motion {
    pub(super) fn dye(&self) -> Dye {
        // Even the orange highlights must still read as feather to Mesh.
        match self.outfit.dye {
            1 => Dye {
                shade: 0x431e23,
                main: 0x773d21,
                sheen: 0xa45626,
                quill: 0x924b20,
                fold: 0x57292a,
                shoulder: 0xa9662d,
            },
            2 => Dye {
                shade: 0x311c3f,
                main: 0x5f3268,
                sheen: 0x905688,
                quill: 0x814479,
                fold: 0x432753,
                shoulder: 0xa675ac,
            },
            _ => Dye {
                shade: INK_MID,
                main: INK_INDIGO,
                sheen: INK_SHEEN,
                quill: 0x304369,
                fold: 0x1e2a47,
                shoulder: 0x537897,
            },
        }
    }
}

pub(super) fn crown(m: &mut Mesh, mask: Frame, side: f32, mot: &Motion) {
    match mot.outfit.mask {
        1 => {
            inlay(m, mask, side);
            horn(m, mask, side);
        }
        2 => fin(m, mask, side, mot),
        _ => draw_crest(m, mask, side),
    }
}

// Chased gold follows both curves of the shell. The dark lacquer under the
// leaf is continuous and unlit, even when a fresh impact rocks the mask.
fn inlay(m: &mut Mesh, mask: Frame, side: f32) {
    for front in [true, false] {
        let line = |u, v, width: f32| {
            let p = |s: f32, r| porcelain(mask, side * (u + s * width), v, front, r);
            [p(-1., 0.008), p(-0.57, 0.011), p(0.47, 0.012), p(1., 0.008)]
        };
        // Fork at the brow, skirt the eye and the swallow, close by the jaw.
        for nodes in [
            &[
                (0.16, 0.90, 0.09),
                (0.24, 0.78, 0.11),
                (0.20, 0.65, 0.068),
                (0.43, 0.59, 0.086),
                (0.59, 0.47, 0.062),
                (0.73, 0.33, 0.058),
                (0.82, 0.10, 0.067),
                (0.75, -0.12, 0.075),
                (0.53, -0.31, 0.078),
                (0.56, -0.45, 0.106),
                (0.34, -0.60, 0.072),
                (0.26, -0.80, 0.044),
            ][..],
            &[(0.72, 0.82, 0.012), (0.48, 0.72, 0.046), (0.43, 0.59, 0.04)],
            &[
                (0.56, -0.45, 0.041),
                (0.29, -0.47, 0.052),
                (0.16, -0.60, 0.009),
            ],
        ] {
            let mut last = line(nodes[0].0, nodes[0].1, nodes[0].2);
            for &(u, v, width) in &nodes[1..] {
                let next = line(u, v, width);
                for (i, c) in [0x733e17, GOLD_RICH, 0x572719].into_iter().enumerate() {
                    m.quad(last[i], last[i + 1], next[i + 1], next[i], c, 0.24);
                }
                last = next;
            }
        }
    }
}

// One short upturned horn on either side of the repair. The gold bands
// replace sections of the horn itself so the joins stay sharp in profile.
fn horn(m: &mut Mesh, mask: Frame, side: f32) {
    let section = |x: f32, y: f32, z: f32, dx: f32, dy: f32, radius: f32| {
        let p = |a: f32, b: f32| mask.point(vec3(side * (x + a * dx), y + a * dy, z + b * radius));
        [p(-1., 0.), p(0., -1.), p(1., 0.), p(0., 1.)]
    };
    let mut last = section(0.078, 0.066, 0.022, -0.020, 0.036, 0.047);
    for (next, light, shade) in [
        (
            section(0.133, 0.088, 0.023, -0.023, 0.051, 0.052),
            GOLD_RICH,
            GOLD_DARK,
        ),
        (
            section(0.156, 0.099, 0.026, -0.026, 0.049, 0.049),
            INK_INDIGO,
            INK_DEEP,
        ),
        (
            section(0.171, 0.109, 0.032, -0.031, 0.045, 0.048),
            GOLD_BRIGHT,
            GOLD_RICH,
        ),
        (
            section(0.213, 0.155, 0.045, -0.037, 0.022, 0.038),
            IVORY_BRIGHT,
            IVORY_SHADE,
        ),
        (
            section(0.222, 0.184, 0.054, -0.031, 0.011, 0.03),
            GOLD_BRIGHT,
            GOLD_DARK,
        ),
        (
            section(0.227, 0.225, 0.063, -0.022, -0.003, 0.021),
            IVORY_MAIN,
            IVORY_SHADE,
        ),
        (
            section(0.215, 0.261, 0.075, -0.011, -0.006, 0.012),
            IVORY_BRIGHT,
            IVORY_MAIN,
        ),
        (
            section(0.189, 0.299, 0.093, 0., 0., 0.),
            GOLD_BRIGHT,
            GOLD_RICH,
        ),
    ] {
        for i in 0..4 {
            let j = (i + 1) % 4;
            let upper = i == 1 || i == 2;
            m.quad(
                last[i],
                last[j],
                next[j],
                next[i],
                if upper { light } else { shade },
                if upper { 0.38 } else { 0.2 },
            );
        }
        last = next;
    }
}

// The same notched fan and crescent stitching as the wind carp. Rooted at
// the porcelain brow, the outer rays trail the turn and press flat in a dive.
fn fin(m: &mut Mesh, mask: Frame, side: f32, mot: &Motion) {
    let root = mask.point(vec3(0.086 * side, 0.061, -0.055));
    let ribs: [(f32, f32, f32); 10] = [
        (0.042, 0.116, 0.005),
        (0.118, 0.247, 0.054),
        (0.216, 0.319, 0.141),
        (0.196, 0.227, 0.114),
        (0.304, 0.238, 0.147),
        (0.264, 0.158, 0.107),
        (0.339, 0.111, 0.154),
        (0.241, 0.082, 0.092),
        (0.254, 0.036, 0.107),
        (0.114, 0.026, 0.029),
    ];
    let fold = mot.dive * 0.48 + mot.air_speed * 0.14 + 0.13 * (-side * mot.bank).max(0.);
    let ray = |i: usize| {
        let (x, y, z) = ribs[i];
        let t = i as f32 / 9.;
        let edge = (x - 0.08).max(0.);
        let flutter = mot.wind(1.7 * t + 0.28 * side);
        let tip = mask.point(vec3(
            side * (x - 0.47 * fold * edge),
            y + edge * (0.068 * flutter - 0.18 * fold),
            z + edge * (0.15 * flutter + 0.78 * fold),
        ));
        let ridge =
            mask.dir(Vec3::Z) * mask.scale * if i.is_multiple_of(2) { 0.021 } else { -0.025 };
        [0.32, 0.72, 0.79, 0.9, 0.963, 1.].map(|v| root.lerp(tip, v) + ridge * (4. * v * (1. - v)))
    };
    let mut last = ray(0);
    for i in 1..ribs.len() {
        let next = ray(i);
        let light = i.is_multiple_of(2);
        m.tri(
            root,
            last[0],
            next[0],
            if light { GOLD_RICH } else { GOLD_DARK },
            0.28,
        );
        let blue = if light { 0x4288b0 } else { 0x114069 };
        let outer = if light { IVORY_BRIGHT } else { IVORY_SHADE };
        m.letter(
            [last[0], next[0], next[1], last[1]],
            blue,
            0.2,
            b')',
            [0, 255],
        );
        for (band, c) in [INK_DEEP, GOLD_RICH, outer, INK_DEEP]
            .into_iter()
            .enumerate()
        {
            let k = band + 1;
            m.quad(
                last[k],
                next[k],
                next[k + 1],
                last[k + 1],
                c,
                if k == 3 { 0.42 } else { 0.23 },
            );
        }
        last = next;
    }
}
