//! Each material gets four densities, four oriented contour cuts, a stroke
//! weight, a horizontal shear, a curved baseline and a silhouette priority.
use cf_runtime::print::Alphabet;
pub(super) const MATERIALS: usize = 8;

#[repr(u8)]
#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub(super) enum Material {
    #[default]
    Timber,
    // Layer 1 is the sky. Rain shares the wet ground's thin cuts.
    Rain = 2,
    Silk = 3,
    Bronze,
    Feather,
    Porcelain,
    Chime,
    Paving,
    Water,
}

// World pass rows in vertex ID order. Print row, response flags and two
// reserved words for uniform alignment. Wet surfaces share rain's alphabet.
const WET: u32 = 1;
const CURRENT: u32 = 2;
const FABRIC: u32 = 4;
const METAL: u32 = 8;
const BARBS: u32 = 16;
const GLAZE: u32 = 32;
const DROPLET: u32 = 64;
pub(super) const SURFACES: [[u32; 4]; 10] = [
    [0, 0, 0, 0],
    [1, 0, 0, 0],
    [2, DROPLET, 0, 0],
    [3, FABRIC, 0, 0],
    [4, METAL, 0, 0],
    [5, BARBS, 0, 0],
    [6, GLAZE, 0, 0],
    [7, 0, 0, 0],
    [2, WET, 0, 0],
    [2, WET | CURRENT, 0, 0],
];

const _: () = {
    let mut i = 0;
    while i < SURFACES.len() {
        assert!(SURFACES[i][0] < MATERIALS as u32);
        i += 1;
    }
};

pub(super) fn wet(id: u8) -> bool {
    SURFACES
        .get(usize::from(id))
        .is_some_and(|row| row[1] & WET != 0)
}

const CUTS: &[u8; 4] = b"|-\\/";
pub(super) const TYPE: [Alphabet; MATERIALS] = [
    Alphabet {
        tone: [b".:'i", b"+:l-", b"H%VE", b"MW#@"],
        edges: CUTS,
        scale: 1.,
        light: [1.; 4],
        fit: [0.84, 0., 0., 0.32],
    },
    Alphabet {
        tone: [b"  . ", b" .. ", b".: ~", b"~*oO"],
        edges: b"|~\\/",
        scale: 1.,
        light: [1.; 4],
        fit: [0.36, 0., 0.45, 0.66],
    },
    Alphabet {
        tone: [b" .,-", b"-~_:", b"=~~_", b"E=##"],
        edges: b":_\\/",
        scale: 1.,
        light: [1.; 4],
        fit: [0.61, 0., 0.12, 0.72],
    },
    Alphabet {
        tone: [b",.'/", b"f/|i", b"vysJ", b"SYV%"],
        edges: b"!-\\/",
        scale: 1.,
        light: [1.; 4],
        fit: [0.84, 0.13, 0.18, 0.93],
    },
    Alphabet {
        tone: [b".,:o", b"uo()", b"cO08", b"O@8Q"],
        edges: b"l=)(",
        scale: 1.,
        light: [1.; 4],
        fit: [0.94, 0., 1.13, 0.79],
    },
    Alphabet {
        tone: [b"'i./", b"//\\v", b"vVvY", b"VYWX"],
        edges: b"!^\\/",
        scale: 1.,
        light: [1.; 4],
        fit: [1., -0.17, 0.21, 0.84],
    },
    Alphabet {
        tone: [b":. '", b"(.o)", b"cC0O", b"oOc%"],
        edges: b"!-\\/",
        scale: 1.,
        light: [1.; 4],
        fit: [0.26, 0., 0.13, 1.],
    },
    Alphabet {
        tone: [b".'o:", b"*+oO", b"<>*+", b"oO@%"],
        edges: b"|=\\/",
        scale: 1.,
        light: [1.; 4],
        fit: [0.53, 0., 0.75, 1.],
    },
];

pub(super) fn mix(a: u32, b: u32, t: f32) -> u32 {
    let channel = |shift: u32| {
        let from = ((a >> shift) & 255) as f32;
        let to = ((b >> shift) & 255) as f32;
        ((from + (to - from) * t.clamp(0., 1.)) as u32) << shift
    };
    channel(16) | channel(8) | channel(0)
}
