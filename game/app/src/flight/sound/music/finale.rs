//! The Square's two plucks per bar gradually fill with the tailor's song.
//! Only the bow has a fixed length. Every other phrase can turn back on itself.
use super::{A, B, Bow, Clay, D, Drum, E, Ensemble, F, G, Reed, SONG, Theme, Vowel, aria};

pub(super) fn square(band: &mut Ensemble, theme: Theme, bar: usize, step: usize, side: f32) {
    let root = [D / 2., B / 4., G / 2., A / 4.][bar % 4];
    let waiting = theme == Theme::Gather;
    if step == 0 {
        band.play(Bow, root, if waiting { 0.032 } else { 0.049 }, 0.2 * side);
    }
    if matches!(step, 0 | 4) {
        band.pluck(root * 2., if waiting { 0.042 } else { 0.047 }, -0.24 * side);
    }
    if waiting {
        if step == 6 && bar.is_multiple_of(2) {
            band.play(Reed, E, 0.023, 0.44);
        }
        if bar % 3 == 1 && matches!(step, 2 | 4) {
            band.play(
                Drum,
                if step == 2 { D / 2. } else { A / 4. },
                0.069,
                side * 0.33,
            );
        }
        return;
    }

    let note = SONG[bar % SONG.len()][step];
    if theme == Theme::Dance || !bar.is_multiple_of(2) {
        band.pluck(note, 0.053, 0.36 * side);
    }
    if theme == Theme::Chorus {
        if step == 0 {
            band.play(Bow, root * 1.5, 0.023, -0.29 * side);
        }
        if step.is_multiple_of(2) && bar.is_multiple_of(2) {
            aria::duet(band, step / 2, 1.29);
        } else if step == 7 && bar.is_multiple_of(2) {
            band.play(Clay, A, 0.042, -0.46 * side);
        } else if note > 0. {
            band.play(Clay, note * 2., 0.034, -0.46 * side);
        }
    } else if step == 6 {
        band.play(Reed, [E, D, B / 2., A / 2.][bar % 4], 0.026, 0.42 * side);
    }
}

pub(super) fn bow(band: &mut Ensemble, pulse: u32) {
    // Leave the rising answers and shared bell alone. The last line moves
    // at half speed, the two voices arriving together on the same D.
    match pulse {
        0 => band.play(Bow, D / 2., 0.032, 0.),
        8 | 12 | 16 | 20 => {
            let beat = (pulse / 4 - 2) as usize;
            aria::duet(band, beat, 1.75);
            band.play(Bow, [D / 2., B / 4., A / 4., D / 2.][beat], 0.051, 0.12);
            band.pluck([F, D, A / 2., D][beat], 0.048, -0.32);
        }
        22 => band.play(Vowel, F, 0.048, 0.31),
        24 | 26 | 27 | 28 | 30 => {
            let pitch = [A / 2., 0., D, F, E, 0., D][(pulse - 24) as usize];
            band.pluck(pitch, 0.055, 0.23);
            if pulse == 30 {
                band.play(Clay, D * 2., 0.026, -0.29);
            }
        }
        _ => {}
    }
}
