use super::super::{
    Score,
    tests::{RATE, assert_released, resonance},
};
use super::*;

fn table() -> [f32; TABLE_SIZE + 1] {
    std::array::from_fn(|i| (i as f32 * std::f32::consts::TAU / TABLE_SIZE as f32).sin())
}

#[test]
fn the_arrangement_changes_with_the_place_and_the_action() {
    let table = table();
    let mut phrases = Vec::new();
    for (i, theme) in Theme::ALL.into_iter().enumerate() {
        assert_eq!(theme as usize, i);
        let mut band = Music::new(24_000);
        band.visit(theme);
        // Both Opera arrangements share their accompaniment up to the last catch.
        if theme.in_hall() {
            band.duck(Cue::Moon);
        }
        let mut signature = [0.; 28];
        for energy in &mut signature {
            for _ in 0..3_000 {
                let [l, r] = band.sample(&table);
                let peak = f32::max(l.abs(), r.abs());
                assert!(
                    l.is_finite() && r.is_finite() && peak < 0.24,
                    "{theme:?} peak {peak}"
                );
                *energy += (l + r) * (l + r) * 0.25;
            }
        }
        if matches!(theme, Theme::Study | Theme::Bow) {
            assert_eq!(signature, [0.; 28]);
        } else {
            let power = signature.iter().sum::<f32>() / 84_000.;
            assert!(
                (0.000_004..0.001).contains(&power),
                "{theme:?} power {power}"
            );
            assert!(
                !phrases.contains(&signature),
                "duplicate passage for {theme:?}"
            );
            phrases.push(signature);
        }
    }
}

#[test]
fn the_dance_continues_after_a_miss_but_a_new_room_has_its_own_tempo() {
    let mut band = Music::new(48_000);
    let table = table();
    band.visit(Theme::Square);
    for _ in 0..36_000 {
        band.sample(&table);
    }
    let place = (band.pulse, band.until);
    assert!(place.0 > 1);
    for theme in [Theme::Charge, Theme::Inside, Theme::Sweep, Theme::Square] {
        band.visit(theme);
        assert_eq!((band.pulse, band.until), place);
    }
    band.visit(Theme::Canal);
    assert_eq!((band.pulse, band.until), (0, 0));
}

#[test]
fn the_score_steps_by_samples_and_cannot_take_a_contact_voice() {
    let mut a = Score::new();
    let mut b = Score::new();
    let mut first = vec![0.; 24_000];
    let mut second = first.clone();
    for (n, theme) in Theme::ALL
        .into_iter()
        .cycle()
        .take(2 * Theme::ALL.len() + 2)
        .enumerate()
    {
        a.theme(theme);
        if n.is_multiple_of(2) {
            a.play(Cue::Shell, 0.9, 0.2);
            b.play(Cue::Shell, 0.9, 0.2);
        }
        a.mix(15., -1., 0.8, &mut first);
        for chunk in second.chunks_mut(514) {
            b.theme(theme);
            b.mix(15., -1., 0.8, chunk);
        }
        assert!(first == second, "{theme:?} depends on callback size");
        assert!(first.iter().all(|x| x.abs() < 0.85));
    }
    // Distant instruments may be quiet but never consume a gameplay slot.
    assert!(a.mixer.voices.iter().all(|v| v.level() == 0.));
}

#[test]
fn learning_the_song_keeps_the_same_water_and_joins_on_the_next_rest() {
    let table = table();
    let mut plain = Music::new(24_000);
    let mut learned = Music::new(24_000);
    plain.visit(Theme::Canal);
    learned.visit(Theme::Canal);
    for _ in 0..1_200 {
        plain.sample(&table);
        learned.sample(&table);
    }
    learned.visit(Theme::CanalSong);
    assert_eq!((learned.pulse, learned.until), (plain.pulse, plain.until));
    for _ in 0..plain.until {
        assert_eq!(plain.sample(&table), learned.sample(&table));
    }
    let mut energy = 0.;
    for _ in 0..7_200 {
        let [l, r] = plain.sample(&table);
        let [a, b] = learned.sample(&table);
        energy += (l + r - a - b).powi(2) * 0.25;
    }
    assert!(energy / 7_200. > 0.000_025, "missing voice {energy}");
}

#[test]
fn the_two_boxes_trade_a_phrase_before_the_moon_brings_them_together() {
    let table = table();
    let mut band = Music::new(RATE);
    band.visit(Theme::Opera);
    let mut left = Vec::new();
    let mut right = Vec::new();
    for _ in 0..RATE * 6 {
        let [l, r] = band.sample(&table);
        left.push(l);
        right.push(r);
    }
    let singer = |track: &[f32]| resonance(track, A / 2., 147, 331);
    let sister = |track: &[f32]| resonance(track, B / 2., 5_563, 5_747);
    assert!(singer(&left) > 1.3 * singer(&right));
    assert!(sister(&right) > 1.3 * sister(&left));
    for cue in [Cue::Slack, Cue::Rope, Cue::Shoal, Cue::Thread] {
        band.duck(cue);
        assert_eq!(band.reply, None);
    }
    band.duck(Cue::Moon);
    band.duck(Cue::WingHome);
    for _ in 0..RATE / 2 {
        band.sample(&table);
    }
    assert_eq!(band.reply, Some((Reply::Sisters, 0)));
    let mut beats = 0;
    for _ in 0..RATE * 3 {
        assert!(band.sample(&table).into_iter().all(|s| s.abs() < 0.24));
        if let Some((Reply::Sisters, beat)) = band.reply {
            beats |= 1 << beat;
        }
    }
    assert_eq!((beats, band.reply), (0b1111, None));
}

#[test]
fn the_recovered_page_answers_only_a_fresh_west_catch() {
    let tick = 2 * RATE as usize / 120;
    let passage = |score_before, score_after| {
        let mut score = Score::new();
        let mut samples = vec![0.; 4 * RATE as usize];
        score.theme(Theme::Opera);
        score.mix(0., 0., 0., &mut samples[..10 * tick]);
        if score_before {
            score.theme(Theme::OperaScore);
        }
        score.play(Cue::Rope, 0.89, 0.7);
        score.play(Cue::Step, 0.6, -0.2);
        score.mix(0., 0., 0., &mut samples[10 * tick..]);
        score.play(Cue::Moon, 0.96, -0.5);
        let mut answer = vec![0.; 4 * RATE as usize];
        score.mix(0., 0., 0., &mut answer[..tick]);
        if score_after {
            score.theme(Theme::OperaScore);
        }
        score.mix(0., 0., 0., &mut answer[tick..]);
        (samples, answer)
    };
    let (first, plain) = passage(false, false);
    let (recovered, song) = passage(true, false);
    assert!(
        first == recovered,
        "the first catch changed the accompaniment"
    );
    assert!(
        plain == passage(false, true).1,
        "late recovery replayed the catch"
    );
    let first_tap = 2 * RATE as usize * 1_250 / 1_000;
    assert!(
        plain[..first_tap] == song[..first_tap],
        "answer before the moon settled"
    );
    let difference: Vec<_> = song
        .chunks_exact(2)
        .zip(plain.chunks_exact(2))
        .map(|(s, p)| ((s[0] - p[0]) + (s[1] - p[1])) * 0.5)
        .collect();
    for (at, hz) in [(1_250, 880.), (1_667, 1174.66)] {
        let tap = resonance(&difference, hz, at + 15, at + 110);
        assert!(
            (0.000_01..0.000_5).contains(&tap),
            "tap at {at} ms, power {tap}"
        );
    }
}

#[test]
fn warnings_clear_the_mix_and_solo_flushes_the_whole_room() {
    let mut score = Score::new();
    let mut output = vec![0.; 32_000];
    score.theme(Theme::Street);
    score.mix(0., 0., 0., &mut output);
    score.play(Cue::Sweep, 1., -0.7);
    score.mix(0., 0., 0., &mut output);
    assert!(score.mixer.music.level < 0.2);
    score.solo(true);
    score.mix(0., 0., 0., &mut output);
    assert_released(&output);
    score.theme(Theme::Study);
    score.solo(false);
    score.mix(0., 0., 0., &mut output);
    assert_eq!(score.mixer.music.level, 1.);
    assert!(output.iter().all(|&n| n.abs() < 0.08));
}

#[test]
fn leaving_an_instrument_in_mid_note_fades_before_the_study_goes_quiet() {
    let table = table();
    let mut band = Music::new(48_000);
    band.visit(Theme::Aviary);
    let mut last = [0.; 2];
    for _ in 0..1_200 {
        last = band.sample(&table);
        if last[0].abs() > 0.021 {
            break;
        }
    }
    assert!(last[0].abs() > 0.021);
    band.visit(Theme::Study);
    let first = band.sample(&table);
    assert!((first[0] - last[0]).abs() < 0.019, "{last:?}, {first:?}");
    for _ in 0..1_600 {
        band.sample(&table);
    }
    assert_eq!(band.sample(&table), [0.; 2]);
    assert_eq!(band.rain, 1.);
}

#[test]
fn the_children_leave_the_drum_room_to_answer() {
    let table = table();
    let mut band = Music::new(48_000);
    band.visit(Theme::Street);
    for _ in 0..48_000 {
        band.sample(&table);
    }
    band.duck(Cue::Lead);
    let mut quiet = 0.;
    let mut answer = 0.;
    for i in 0..12_000 {
        let [left, right] = band.sample(&table);
        let energy = (left + right).powi(2) * 0.25;
        if (7_200..9_600).contains(&i) {
            quiet += energy;
        } else if i >= 9_600 {
            answer += energy;
        }
    }
    assert!(answer > 0.32 && answer > quiet * 6., "{quiet}, {answer}");
}

#[test]
fn the_lift_carries_over_the_scrape_and_landing_in_mono() {
    let trial = |lift| {
        let mut score = Score::new();
        score.theme(Theme::Sweep);
        if lift {
            score.play(Cue::Sweep, 0.8, 0.75);
        }
        score.play(Cue::Answer, 0.94, -0.75);
        score.play(Cue::Interrupt, 0.83, -0.2);
        score.play(Cue::WingHome, 0.99, 0.);
        let mut frames = vec![0.; 28_800];
        score.mix(18., -9., 1., &mut frames[..4_800]);
        score.play(Cue::Land, 1., 0.);
        score.mix(7., 0., 0., &mut frames[4_800..]);
        assert!(frames.iter().all(|n| n.abs() < 0.85));
        // Project the last 100 ms onto the shoulder's high B. A lone
        // downward drum or the A of the bell must not pass this test.
        let mut in_phase = 0.;
        let mut quadrature = 0.;
        for (i, pair) in frames[19_200..].chunks_exact(2).enumerate() {
            let mono = (pair[0] + pair[1]) * 0.5;
            let phase = std::f32::consts::TAU * B * i as f32 / 48_000.;
            in_phase += phase.cos() * mono;
            quadrature += phase.sin() * mono;
        }
        in_phase * in_phase + quadrature * quadrature
    };
    let without = trial(false);
    let with = trial(true);
    assert!(with > without * 10., "{without}, {with}");
}

#[test]
fn movement_and_trust_draw_distinct_replies_but_leave_the_bow_unplayed() {
    let table = table();
    let passage = |theme, cue, with_reply: bool| {
        let mut band = Music::new(24_000);
        band.visit(theme);
        band.duck(cue);
        if !with_reply {
            // Keep exactly the same ducking envelope for the control.
            band.reply = None;
        }
        (0..48_000).map(|_| band.sample(&table)).collect::<Vec<_>>()
    };
    for (theme, cue) in [
        (Theme::Canal, Cue::Split),
        (Theme::Canal, Cue::WingHome),
        (Theme::Square, Cue::Check),
        (Theme::Canal, Cue::CarpTurn),
        (Theme::Canal, Cue::CarpTrust),
        (Theme::Garden, Cue::Trust),
    ] {
        let dry = passage(theme, cue, false);
        let answered = passage(theme, cue, true);
        let difference = dry[21_600..]
            .iter()
            .zip(&answered[21_600..])
            .map(|(a, b)| (a[0] + a[1] - b[0] - b[1]).powi(2) * 0.25)
            .sum::<f32>()
            / 26_400.;
        assert!(difference > 0.000_001, "{cue:?} in {theme:?} {difference}");
        assert!(answered.iter().flatten().all(|x| x.abs() < 0.21));
        assert!(passage(Theme::Bow, cue, true).iter().all(|x| *x == [0.; 2]));
    }
}

#[test]
fn a_turn_survives_the_relaunch_but_never_sings_over_the_warning_or_the_bow() {
    let mut band = Music::new(24_000);
    band.visit(Theme::Charge);
    band.duck(Cue::Split);
    band.duck(Cue::Recall);
    assert_eq!(band.reply, None, "recall cannot promise a return");
    for cue in [
        Cue::Interrupt,
        Cue::WingHome,
        Cue::Land,
        Cue::Split,
        Cue::Sweep,
    ] {
        band.duck(cue);
    }
    band.visit(Theme::Inside);
    let table = table();
    for _ in 0..10_000 {
        band.sample(&table);
    }
    assert_eq!(band.reply, Some((Reply::Pivot, 0)));
    for _ in 0..10_500 {
        band.sample(&table);
    }
    assert_eq!(band.reply, Some((Reply::Pivot, 1)));
    band.duck(Cue::Meet);
    assert_eq!(band.reply, None);
    band.visit(Theme::Bow);
    band.duck(Cue::WingHome);
    assert_eq!(band.reply, None);
}

#[test]
fn a_pause_freezes_the_beat_without_restarting_the_phrase() {
    let mut score = Score::new();
    score.theme(Theme::Canal);
    let mut output = vec![0.; 48_000];
    score.mix(5., 0., 0., &mut output);
    let beat = score.mixer.music.pulse;
    let until = score.mixer.music.until;
    assert!(beat > 1 && until > 1);
    score.controls.set_quiet(&score.producer, true);
    score.mix(0., 0., 0., &mut output);
    score.controls.set_quiet(&score.producer, false);
    score.mix(5., 0., 0., &mut output[..2]);
    assert_eq!(score.mixer.music.pulse, beat);
    assert_eq!(score.mixer.music.until, until - 1);
}

#[test]
fn the_recovered_score_waits_through_a_menu_and_stops_on_retry() {
    let mut score = Score::new();
    score.theme(Theme::OperaScore);
    score.play(Cue::Moon, 0.96, -0.5);
    let mut half_second = vec![0.; RATE as usize];
    score.mix(0., 0., 0., &mut half_second);
    // A short menu visit can begin and end inside one callback interval.
    // The menu voices must be discarded, but both clay taps are still due.
    score.solo(true);
    score.play(Cue::Focus, 0.7, 0.);
    score.solo(false);
    score.mix(0., 0., 0., &mut []);
    for elapsed in [RATE / 2, RATE, RATE * 3 / 2] {
        assert_eq!(score.mixer.music.score_age, Some(elapsed));
        score.solo(true);
        score.play(Cue::Focus, 0.7, 0.);
        score.mix(0., 0., 0., &mut half_second);
        assert_eq!(score.mixer.music.score_age, Some(elapsed));
        score.solo(false);
        score.mix(0., 0., 0., &mut half_second);
    }
    assert_eq!(score.mixer.music.score_age, None);
    score.play(Cue::Moon, 0.96, -0.5);
    score.mix(0., 0., 0., &mut half_second);
    assert!(score.mixer.music.score_age.is_some());
    score
        .controls
        .transition(&score.producer, false, false, true);
    score.mix(0., 0., 0., &mut half_second);
    assert_eq!(score.mixer.music.score_age, None);
    score.play(Cue::Moon, 0.96, -0.5);
    score.mix(0., 0., 0., &mut half_second);
    assert!(score.mixer.music.score_age.is_some());
    score.controls.set_quiet(&score.producer, true);
    score.mix(0., 0., 0., &mut half_second);
    score.controls.set_quiet(&score.producer, false);
    score.mix(0., 0., 0., &mut half_second);
    assert_eq!(score.mixer.music.score_age, None);
}
