//! Shared print direction and local viewer overrides. Nothing here enters the adventure record.
use super::ink::{MATERIALS, TYPE};
use cf_runtime::print::Alphabet;

#[cfg(feature = "dev-viewer")]
pub(super) const NAMES: [&str; 7] = [
    "Illuminated",
    "Lacquer / Fine",
    "Living type / Fine",
    "Theatre / Fine",
    "Lacquer / Bold",
    "Living type / Bold",
    "Theatre / Bold",
];

#[derive(Default, Clone, Copy, Debug)]
pub(super) struct Study {
    #[cfg(feature = "dev-viewer")]
    pub pick: usize,
    #[cfg(feature = "dev-viewer")]
    pub grid: bool,
    pub tuning: Tuning,
}

mod tuning;
pub(super) use tuning::Tuning;

// Keep the six reference plates independent. Each material has one family
// at play distance, with the bold cuts reserved for moving accents.
pub(super) fn illuminated() -> [Alphabet; MATERIALS] {
    let plates = [3, 1, 2, 4, 5].map(alphabet);
    let mut rows = std::array::from_fn(|i| plates[[0, 0, 1, 2, 3, 4, 1, 3][i]][i]);
    // Timber anchors the regular print grid at every drawable size.
    rows[0].scale = 1.;
    rows[0].light = [0.67, 0.65, 0.94, 0.83];
    rows[5].scale = 1.46;
    rows[4].scale = 1.35;
    rows
}

pub(super) fn alphabet(index: usize) -> [Alphabet; MATERIALS] {
    let mut rows = TYPE;
    if index > 0 {
        let bold = index > 3;
        // Timber, sky, rain/paving, silk, metal, feathers, porcelain, chimes.
        let scale = if bold {
            [1.55, 1.25, 1.36, 2.10, 1.90, 1.84, 0.88, 1.54]
        } else {
            [0.90, 1., 0.83, 1.08, 1.12, 1.04, 0.72, 1.]
        };
        for (row, size) in rows.iter_mut().zip(scale) {
            row.scale = size;
        }
        match (index - 1) % 3 {
            0 => {
                for row in &mut rows {
                    row.light = [1.14, 0.98, 1.08, 0.72];
                }
                rows[4].light = [1.52, 1.10, 0.74, 0.83];
                rows[2].light = [0.70, 1.11, 1.24, 0.65];
                rows[5].light = [0.92, 1.23, 1.42, 0.72];
                rows[0].fit[0] = 0.60;
                rows[4].fit[0] = 0.76;
                rows[6].fit[0] = 0.16;
            }
            1 => {
                for row in &mut rows {
                    row.light = [1.09, 1.05, 0.91, 0.50];
                }
                rows[3].light = [1.44, 0.83, 0.72, 0.54];
                rows[5].light = [0.88, 1.32, 1.22, 0.55];
                rows[3].tone = [b"  ./", b"i|vf", b"wYsJ", b"SYV%"];
                rows[5].tone = [b" .'/", b"/v/|", b"vVvY", b"VYWX"];
                for i in [0, 3, 4, 5] {
                    rows[i].fit[0] = 1.24;
                }
            }
            _ => {
                for row in &mut rows {
                    row.light = [0.84, 0.86, 1.43, 1.28];
                }
                rows[0].light = [0.39, 0.37, 0.68, 0.76];
                rows[2].light = [0.40, 0.62, 1.13, 0.89];
                rows[3].light = [1.36, 0.74, 1.06, 1.30];
                rows[6].light = [1.18, 1.14, 1.06, 0.78];
                rows[4].light = [1.48, 0.99, 0.60, 1.33];
                rows[0].fit[0] = 0.52;
                rows[1].fit[0] = 0.22;
                rows[2].fit[0] = 0.40;
            }
        }
        if bold {
            for i in [0, 2, 3, 4, 5] {
                rows[i].fit[0] *= 1.18;
            }
        }
    }
    rows
}

#[cfg(feature = "dev-viewer")]
pub(super) fn tile(i: usize) -> (f32, f32, f32) {
    (
        0.01 + (i % 3) as f32 * 0.33,
        0.155 + (i / 3) as f32 * 0.344,
        0.32,
    )
}
#[cfg(feature = "dev-viewer")]
use super::inspect::Subject;
#[cfg(feature = "dev-viewer")]
pub(super) const SAMPLES: [(Subject, &str); 4] = [
    (Subject::Motion, "Cloak"),
    (Subject::Square, "Lanterns"),
    (Subject::Guardian, "Bell Ox"),
    (Subject::Pearl, "Keeper"),
];
