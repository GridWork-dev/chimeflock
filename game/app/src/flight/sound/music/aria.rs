//! A question in the left box, an answer from the right. The vocal line
//! borrows the tailor's opening fourth. A second voice needs both catches.
use super::{A, B, Bow, Clay, D, E, Ensemble, F, G, Vowel};

/// Keep the canal accompaniment in place. The singer fills the gaps in
/// its reflection on the crossing where the player heard her and thereafter.
pub(super) fn ferry(band: &mut Ensemble, bar: usize, step: usize, side: f32) {
    let pitch = match (bar % 4, step) {
        (0, 1) | (2, 5) => A / 2.,
        (0, 5) | (3, 0) => D,
        (1, 2) => F,
        (1, 4) => E,
        (2, 1) => B / 2.,
        _ => return,
    };
    band.play(Vowel, pitch, 0.026, -0.26 * side);
}

// The slow two-beat sway of a six-eighth bar separates this space from
// the even canal. The pluck stays low and the far gallery answers in clay.
pub(super) fn hall(band: &mut Ensemble, pulse: u32, solo: bool) {
    let step = (pulse % 6) as usize;
    let bar = (pulse / 6 % 8) as usize;
    let side = if bar % 4 < 2 { -1. } else { 1. };
    let bass = [
        D / 2.,
        B / 4.,
        G / 2.,
        A / 2.,
        B / 4.,
        G / 2.,
        E / 2.,
        D / 2.,
    ][bar];
    match step {
        0 => {
            band.play(Bow, bass, 0.044, -0.19 * side);
            band.pluck(bass * 2., 0.042, 0.21 * side);
        }
        2 if bar.is_multiple_of(2) => band.pluck(bass * 3., 0.029, -0.41 * side),
        3 => band.pluck(bass * 1.5, 0.045, -0.27 * side),
        5 if bar % 4 == 1 => band.play(Clay, D * 2., 0.016, -0.59 * side),
        _ => {}
    }
    if !solo {
        return;
    }
    let line = [
        [A / 2., 0., D, 0., F, 0.],
        [E, 0., 0., D, 0., 0.],
        [0., B / 2., 0., D, 0., E],
        [A / 2., 0., 0., 0., 0., 0.],
        [F, 0., E, D, 0., 0.],
        [B / 2., 0., 0., A / 2., 0., 0.],
        [0., G / 2., 0., B / 2., 0., E],
        [D, 0., 0., 0., 0., 0.],
    ];
    let note = line[bar][step];
    if note > 0. {
        band.play(
            Vowel,
            note,
            if step == 0 { 0.048 } else { 0.036 },
            0.33 * side,
        );
    }
}

/// The reflected half rises as the painted half comes down. Both soloists
/// arrive on the same D from opposite sides of the room.
pub(super) fn duet(band: &mut Ensemble, beat: usize, gain: f32) {
    band.play(Vowel, [A, F, E, D][beat], gain * 0.045, -0.39);
    band.play(Vowel, [D / 2., A / 2., B / 2., D][beat], gain * 0.039, 0.39);
}
