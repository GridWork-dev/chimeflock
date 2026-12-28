//! The three levels at the final mix. Undo the soft limiter first, so parts
//! that add up in the mixer also add up here.
use super::{Controls, Cue, MUTED, Mixer, RATE, Score, Theme};
use crate::flight::levels::{Levels, Volume};
use Volume::{Full, Low, Medium, Off};

const EFFECTS: Levels = Levels([Full, Off, Off]);
const AMBIENCE: Levels = Levels([Off, Full, Off]);
const MUSIC: Levels = Levels([Off, Off, Full]);
const SILENT: Levels = Levels([Off; 3]);

fn unlimited(out: Vec<f32>) -> Vec<f32> {
    out.into_iter().map(|v| v / (1. - v * v).sqrt()).collect()
}
fn sample(score: &mut Score, frames: usize) -> Vec<f32> {
    let mut out = vec![0.; 2 * frames];
    score.mix(20., -6., 0.7, &mut out);
    unlimited(out)
}
fn mute(score: &Score, muted: bool) {
    score.controls.set_quiet(&score.producer, muted);
}
fn energy(samples: &[f32]) -> f32 {
    samples.iter().map(|v| v * v).sum()
}

// A busy stretch of the street, a mute, and the street again.
fn street(levels: Levels) -> [Vec<f32>; 2] {
    let mut score = Score::new();
    score.theme(Theme::Street);
    score.levels(levels);
    let play = |score: &mut Score| {
        let mut out = Vec::new();
        for cue in [Cue::Step, Cue::Answer, Cue::Split, Cue::WingHome] {
            score.play(cue, 0.9, 0.3);
            out.extend(sample(score, RATE as usize / 5));
        }
        out
    };
    let before = play(&mut score);
    mute(&score, true);
    sample(&mut score, 4800);
    mute(&score, false);
    [before, play(&mut score)]
}

#[test]
fn each_level_scales_its_own_part_and_mute_brings_all_three_back() {
    let parts = [EFFECTS, AMBIENCE, MUSIC].map(street);
    for part in &parts {
        assert!(part.iter().all(|out| energy(out) > 0.01));
    }
    for levels in [
        Levels::default(),
        Levels([Low, Full, Full]),
        Levels([Full, Medium, Full]),
        Levels([Full, Full, Low]),
        Levels([Medium, Off, Low]),
    ] {
        let mixed = street(levels);
        for (take, out) in mixed.iter().enumerate() {
            for (i, value) in out.iter().enumerate() {
                let expected: f32 = (0..3)
                    .map(|part| levels.gains()[part] * parts[part][take][i])
                    .sum();
                assert!(
                    (value - expected).abs() < 1e-4,
                    "{levels:?}, take {take}, sample {i}: {value} for {expected}"
                );
            }
        }
    }
    assert!(street(SILENT).iter().flatten().all(|v| *v == 0.));
}

#[test]
fn each_level_is_wired_to_the_sound_it_names() {
    let audible = |levels, theme, cue: Option<Cue>, isolated| {
        let mut score = Score::new();
        score.theme(theme);
        score.levels(levels);
        score.solo(isolated);
        if let Some(cue) = cue {
            score.play(cue, 1., 0.);
        }
        energy(&sample(&mut score, 9600)) > 1e-4
    };
    // Rain falls alone in the study. The street adds a band. A paused room
    // has only its cues.
    for (theme, cue, isolated, expected) in [
        (Theme::Study, None, false, [false, true, false]),
        (Theme::Street, None, false, [false, true, true]),
        (
            Theme::Street,
            Some(Cue::Confirm),
            true,
            [true, false, false],
        ),
    ] {
        let heard = [EFFECTS, AMBIENCE, MUSIC].map(|l| audible(l, theme, cue, isolated));
        assert_eq!(heard, expected, "{theme:?}, isolated {isolated}");
    }
}

#[test]
fn a_level_change_never_steps_the_waveform() {
    // Each part alone, at a moment when it is loud. A glide may only add its
    // own small slope to the movement the sound already had.
    for (part, alone) in [EFFECTS, AMBIENCE, MUSIC].into_iter().enumerate() {
        for (from, to) in [(Full, Off), (Off, Full), (Full, Low), (Low, Medium)] {
            let at = |level| {
                let mut levels = alone;
                levels.0[part] = level;
                levels
            };
            let mut reference = Score::new();
            let mut changed = Score::new();
            for (score, levels) in [(&mut reference, alone), (&mut changed, at(from))] {
                score.theme(Theme::Charge);
                score.levels(levels);
                // A struck bell would duck the music.
                if part == 0 {
                    score.play(Cue::Answer, 1., 0.);
                }
                sample(score, 9000);
            }
            // Turn the level on the loudest sample of the next stretch.
            let mut last = [[0f32; 2]; 2];
            for _ in 0..4800 {
                last = [&mut reference, &mut changed].map(|score| {
                    let frame = sample(score, 1);
                    [frame[0], frame[1]]
                });
                if last[0][0].abs() > 0.02 {
                    break;
                }
            }
            assert!(
                last[0][0].abs() > 0.02,
                "part {part} was too quiet to judge"
            );
            changed.levels(at(to));
            let [steady, moved] = [&mut reference, &mut changed].map(|s| sample(s, 4800));
            let [a, b] = last;
            for (ear, mut before) in [[a[0], b[0]], [a[1], b[1]]].into_iter().enumerate() {
                for i in (ear..steady.len()).step_by(2) {
                    let natural = (steady[i] - before[0]).abs();
                    let step = (moved[i] - before[1]).abs();
                    assert!(
                        step <= natural + 0.001 * steady[i].abs().max(before[0].abs()) + 1e-6,
                        "part {part}, {from:?} to {to:?}, sample {i}: {step} over {natural}"
                    );
                    before = [steady[i], moved[i]];
                }
            }
            // It also arrives.
            let settled = steady.len() / 2;
            let ratio = energy(&moved[settled..]) / energy(&steady[settled..]);
            assert!((ratio - to.gain().powi(2)).abs() < 1e-3, "{ratio}");
        }
    }
}

#[test]
fn an_old_level_never_leaks_when_a_room_opens() {
    // The first device callback can come before or after the saved levels.
    for early in [false, true] {
        let mut mixer = Mixer::new(RATE);
        let (controls, producer, mut reader) = Controls::live();
        let mut out = [0f32; 960];
        if early {
            mixer.render(&controls, &mut reader, &mut out, 2);
        }
        controls.host().levels.set(SILENT);
        controls.set_quiet(&producer, false);
        mixer.render(&controls, &mut reader, &mut out, 2);
        assert!(out.iter().all(|v| *v == 0.), "early callback {early}");
    }
    // A level changed under a mute or behind the pause menu.
    for muted in [false, true] {
        let mut score = Score::new();
        score.theme(Theme::Canal);
        sample(&mut score, 9600);
        if muted {
            mute(&score, true);
        } else {
            score.solo(true);
        }
        sample(&mut score, 960);
        score.levels(SILENT);
        if muted {
            mute(&score, false);
        } else {
            score.solo(false);
        }
        assert!(score.controls.mode() & MUTED == 0);
        assert!(sample(&mut score, 960).iter().all(|v| *v == 0.));
    }
}
