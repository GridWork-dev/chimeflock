//! Both the obi and the free ends carry the same keepsake. The free ends
//! use the transported frame of the long silk, never a separate clock.
use super::*;
use glam::vec3;

const PAPER: u32 = 0xbcd7ea;
const BLUE: u32 = 0x3a659d;

pub(super) fn knot(m: &mut Mesh, waist: Frame, mot: &Motion) {
    let style = mot.outfit.sash;
    if !matches!(style, 1 | 2) {
        return;
    }
    let fish = style == 2;
    // Two crossing loops. The child pulled one through farther than the
    // other and the paper knot sits a little off centre.
    let skew = if fish { 0.022 } else { 0. };
    let tie = waist.child(vec3(skew, 0.158, -0.119), Quat::from_rotation_z(-skew * 8.));
    for side in [-1., 1.] {
        let shade = if fish { BLUE } else { GOLD_DARK };
        let top = if fish { PAPER } else { GOLD_BRIGHT };
        let path = [
            (0., -0.018, -0.017),
            (0.072, 0.041, 0.007),
            (0.121, 0.023, 0.034),
            (0.108, -0.012, 0.018),
            (0.059, -0.016, -0.014),
            (0., 0.013, -0.023),
        ];
        let point = |(x, y, z): (f32, f32, f32)| tie.point(vec3(x * (side - 6. * skew), y, z));
        for pair in path.windows(2) {
            let a = point(pair[0]);
            let b = point(pair[1]);
            let rim = tie.dir(Vec3::Y) * (0.014 * tie.scale);
            let raised = tie.dir(Vec3::NEG_Z) * (0.008 * tie.scale);
            m.quad(a + rim, b + rim, b + raised, a + raised, top, 0.28);
            m.quad(a + raised, b + raised, b - rim, a - rim, shade, 0.18);
        }
    }
    let sway = 0.14 * mot.wind(0.52) + 0.22 * mot.gait.moving * mot.stride.sin() + 0.22 * mot.bank;
    let down = tie.dir(vec3(sway, -1., -0.29));
    pendant(
        m,
        style,
        tie.point(vec3(0., 0.033, -0.014)),
        down,
        tie.dir(Vec3::X),
        waist.scale,
        0.,
    );
}

// Two opposite strands with four facets each. The section follows the
// material frame so the red and blue strands take turns crossing in front.
pub(super) struct Braid([[Vec3; 4]; 2]);

impl Braid {
    pub(super) fn new(point: Vec3, width: Vec3, depth: Vec3, twist: f32) -> Self {
        let (sin, cos) = twist.sin_cos();
        let out = width * cos + depth * sin;
        let cross = depth * cos - width * sin;
        Self([-1., 1.].map(|side| {
            let at = point + out * (0.44 * side);
            [
                at - out * 0.49,
                at - cross * 0.52,
                at + out * 0.49,
                at + cross * 0.52,
            ]
            .map(|p| over_street(p, 0.016, 0.08))
        }))
    }

    pub(super) fn join(&self, mesh: &mut Mesh, next: &Self) {
        for (strand, colors) in [
            [BLUE, PAPER, IVORY_MAIN, 0x7794bf],
            [VERMILION_DEEP, VERMILION, VERMILION_BRIGHT, VERMILION],
        ]
        .into_iter()
        .enumerate()
        {
            let a = self.0[strand];
            let b = next.0[strand];
            for (i, color) in colors.into_iter().enumerate() {
                let j = (i + 1) % 4;
                mesh.quad(a[i], a[j], b[j], b[i], color, 0.23);
            }
        }
    }
}

// Two rows of running stitch between gilt selvages on the festival ribbon.
pub(super) fn brocade(m: &mut Mesh, a: [Vec3; 3], b: [Vec3; 3], index: usize) {
    let glyph = b"o:V:O:V:"[index % 8];
    for face in [0, 1] {
        let edge = face * 2;
        let seam = |r: [Vec3; 3]| r[edge].lerp(r[1], 0.31);
        let (c, w) = if face == 0 {
            (GOLD_RICH, VERMILION_DEEP)
        } else {
            (GOLD_BRIGHT, VERMILION)
        };
        m.quad(a[edge], b[edge], seam(b), seam(a), c, 0.31);
        let span = if face == 0 { [0, 128] } else { [255, 128] };
        m.letter([seam(a), a[1], b[1], seam(b)], w, 0.25, glyph, span);
    }
}

// The small bell swings lower than the paper fish. Both reach the street
// on a steep bank. Curl around that last centimetre with the ribbon.
pub(super) fn pendant(
    m: &mut Mesh,
    style: u8,
    root: Vec3,
    direction: Vec3,
    axis: Vec3,
    scale: f32,
    floor: f32,
) {
    let down = direction.normalize_or(Vec3::NEG_Y);
    let front = axis.cross(down).normalize_or(Vec3::NEG_Z);
    let across = down.cross(front);
    let p = |x: f32, y: f32, z: f32| {
        over_street(
            root + (across * x + down * y + front * z) * scale,
            floor + 0.012,
            0.10,
        )
    };
    // A biconical bead covers the free cut edge and the top of the charm.
    let a = p(0., -0.032, 0.);
    let b = p(0., 0.039, 0.);
    let bead = [
        p(-0.039, 0., 0.),
        p(0., 0., 0.038),
        p(0.039, 0., 0.),
        p(0., 0., -0.038),
    ];
    for i in 0..4 {
        let j = (i + 1) % 4;
        m.tri(bead[i], a, bead[j], VERMILION_BRIGHT, 0.27);
        m.tri(bead[i], b, bead[j], GOLD_RICH, 0.31);
    }
    if style == 2 {
        // Diamond folds meeting along a raised keel. The two little
        // ink eyes keep the head readable if the braid rolls over.
        let nose = p(0., 0.021, 0.);
        let tail = p(0., 0.152, 0.);
        for side in [-1., 1.] {
            let fin = p(0.072 * side, 0.077, 0.);
            let hip = p(0.039 * side, 0.132, 0.);
            for face in [-1., 1.] {
                let keel = p(0., 0.094, 0.035 * face);
                let cheek = nose.lerp(keel, 0.62);
                m.tri(fin, nose, cheek, IVORY_BRIGHT, 0.29);
                m.tri(fin, cheek, keel, PAPER, 0.25);
                m.tri(fin, keel, hip, BLUE, 0.21);
                m.tri(hip, keel, tail, PAPER, 0.22);
                let eye = p(0.015 * side, 0.057, 0.018 * face);
                m.tri(
                    eye,
                    p(0.031 * side, 0.069, 0.016 * face),
                    p(0.012 * side, 0.075, 0.025 * face),
                    INK_DEEP,
                    0.,
                );
            }
            let point = p(0.073 * side, 0.216, 0.021 * side);
            let notch = p(0., 0.185, 0.);
            m.tri(hip, tail, point, VERMILION, 0.22);
            m.tri(tail, notch, point, GOLD_RICH, 0.28);
        }
    } else {
        // A small, matte split bell on a dark cord. Keep the bright,
        // illuminated metal reserved for the guardian's moving targets.
        let ring = |y, r: f32| -> [Vec3; 8] {
            std::array::from_fn(|i| {
                let (s, c) = (i as f32 * TAU / 8.).sin_cos();
                p(r * s, y, r * c)
            })
        };
        let mut last = ring(0.024, 0.015);
        for (y, r, light, shade) in [
            (0.047, 0.042, GOLD_BRIGHT, GOLD_RICH),
            (0.092, 0.055, GOLD_RICH, GOLD_DARK),
            (0.101, 0.061, GOLD_BRIGHT, GOLD_RICH),
            (0.112, 0.051, INK_MID, INK_DEEP),
            (0.138, 0.024, GOLD_RICH, GOLD_DARK),
            (0.14, 0., INK_DEEP, INK_DEEP),
        ] {
            let next = ring(y, r);
            for i in 0..8 {
                let j = (i + 1) % 8;
                m.quad(
                    last[i],
                    last[j],
                    next[j],
                    next[i],
                    if i % 4 <= 1 { light } else { shade },
                    0.19,
                );
            }
            last = next;
        }
    }
}
