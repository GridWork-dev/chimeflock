//! Listen, pause and mute can race a device callback in either direction.
use super::{Cue, ISOLATED, MUTED, NEXT_GENERATION, RATE, Score, Theme, assert_released};

fn sample(score: &mut Score, frames: usize) -> Vec<f32> {
    let mut out = vec![0.; 2 * frames];
    score.mix(0., 0., 0., &mut out);
    out
}

#[test]
fn a_replay_publishes_one_generation_even_if_both_flags_change() {
    let mut score = Score::new();
    let mode = || score.controls.mode();
    score.play(Cue::Answer, 1., 0.);
    score.controls.transition(&score.producer, true, true, true);
    assert_eq!(mode(), NEXT_GENERATION | MUTED | ISOLATED);
    score
        .controls
        .transition(&score.producer, true, true, false);
    assert_eq!(mode(), NEXT_GENERATION | MUTED | ISOLATED);
    score.play(Cue::Meet, 1., 0.);
    score
        .controls
        .transition(&score.producer, false, true, true);
    assert_eq!(mode(), (2 * NEXT_GENERATION) | ISOLATED);
    assert!(sample(&mut score, 4800).iter().all(|&v| v == 0.));
}

#[test]
fn unmuting_after_a_short_pause_does_not_replay_the_release() {
    let mut score = Score::new();
    score.play(Cue::Answer, 1., 0.);
    sample(&mut score, 600);
    score.controls.transition(&score.producer, true, true, true);
    let quiet = sample(&mut score, 3 * RATE as usize / 1000);
    assert!(quiet.iter().any(|&v| v != 0.));
    assert_eq!(quiet.last(), Some(&0.));
    score
        .controls
        .transition(&score.producer, false, true, true);
    assert!(sample(&mut score, 4800).iter().all(|&v| v == 0.));
}

#[test]
fn reaudition_starts_with_the_first_chime_in_both_rooms() {
    for isolated in [false, true] {
        let mut score = Score::new();
        for expected in [1, 2, 1] {
            score
                .controls
                .transition(&score.producer, false, isolated, expected == 1);
            score.play(Cue::Ring, 0.94, 0.);
            sample(&mut score, 2400);
            assert_eq!(score.mixer.ring_note, expected);
        }
    }
}

#[test]
fn a_peak_releases_without_a_step_or_a_delayed_second_strike() -> Result<(), &'static str> {
    for (mute, solo) in [(false, true), (true, true), (true, false)] {
        let mut score = Score::new();
        score.theme(Theme::Charge);
        sample(&mut score, 1800);
        score.play(Cue::Hoof, 1., 0.);
        score.play(Cue::Answer, 1., 0.);
        let peak = (0..1200)
            .map(|_| sample(&mut score, 1))
            .find(|frame| frame[0].abs() > 0.32);
        let last = peak.ok_or("expected a loud contact before changing rooms")?;
        score.controls.transition(&score.producer, mute, solo, true);
        let after = sample(&mut score, RATE as usize / 4);
        for ear in 0..2 {
            assert!(
                (last[ear] - after[ear]).abs() < 0.01,
                "muted {mute}, solo {solo}: {} to {}",
                last[ear],
                after[ear]
            );
        }
        assert_released(&after);
    }
    Ok(())
}

#[test]
fn replaying_in_rain_preserves_the_bed_and_the_whole_attack() {
    let mut wet = Score::new();
    let mut control = Score::new();
    sample(&mut wet, 4000);
    sample(&mut control, 4000);
    wet.controls.transition(&wet.producer, false, false, true);
    assert!(
        sample(&mut wet, 900) == sample(&mut control, 900),
        "rain restarted"
    );

    for solo_before in [false, true] {
        let mut heard = Score::new();
        heard.solo(solo_before);
        sample(&mut heard, 4000);
        heard
            .controls
            .transition(&heard.producer, false, false, true);
        heard.play(Cue::Graze, 0.94, 0.);
        let mut reference = Score::new();
        reference.solo(true);
        reference.play(Cue::Graze, 0.94, 0.);
        let first_ms = |score| {
            sample(score, RATE as usize / 1000)
                .iter()
                .map(|v| v * v)
                .sum::<f32>()
        };
        let ratio = first_ms(&mut heard) / first_ms(&mut reference);
        assert!((0.88..1.12).contains(&ratio), "first ms {ratio}");
    }
}

#[test]
fn retry_between_the_west_catch_and_the_taps_releases_the_whole_room() -> Result<(), &'static str> {
    use crate::flight::session::Session;
    use cf_gameplay::flight::journey::rehearsal::outing::OutingReel;
    use winit::keyboard::KeyCode;

    let reel = OutingReel::MoonRopes;
    let (mut n, g) = reel.start();
    n.progress.outing.score = true;
    let mut session = Session::default();
    session.enter_scene(n, g);
    session.cut_audio = false; // the first draw consumed the opening cut
    let mut catch = None;
    for tick in 0..reel.ticks() {
        let night = session.night.as_ref().ok_or("missing hall")?;
        let (input, strike) = reel.input(tick, night, &session.game);
        session.travel(input, strike, false, &mut |cue, weight, pan| {
            if cue == Cue::Moon {
                catch = Some((weight, pan));
            }
        });
        if catch.is_some() {
            break;
        }
    }
    let (weight, pan) = catch.ok_or("missing west catch")?;
    let mut score = Score::new();
    score.theme(session.theme());
    score.play(Cue::Moon, weight, pan);
    sample(&mut score, RATE as usize);

    session.key(KeyCode::KeyR, true);
    assert_eq!(session.theme(), Theme::OperaScore);
    let retry = std::mem::take(&mut session.cut_audio);
    score
        .controls
        .transition(&score.producer, false, false, retry);
    let mut fresh = Score::new();
    fresh.theme(session.theme());
    let after = sample(&mut score, RATE as usize);
    let reference = sample(&mut fresh, RATE as usize);
    assert!(
        after[super::AFTER_RELEASE..] == reference[super::AFTER_RELEASE..],
        "old hall or musical answer survived retry"
    );
    Ok(())
}

#[test]
fn live_number_shortcuts_cut_only_the_previous_attempt() {
    use crate::flight::{gesture::Style, session::Session};
    use winit::keyboard::KeyCode::{Digit1, Digit2, Digit3};
    for compare in [false, true] {
        let mut session = Session::default();
        if compare {
            session.compare(Style::Launch);
        } else {
            session.key(Digit2, true);
            session.key(Digit2, false);
        }
        let mut score = Score::new();
        for key in [Digit1, Digit2, Digit2, Digit3] {
            score.theme(session.theme());
            score.play(Cue::Answer, 1., 0.);
            sample(&mut score, 4800);
            session.cut_audio = false;
            session.key(key, true);
            session.key(key, false);
            let flush = std::mem::take(&mut session.cut_audio);
            assert!(flush, "compare={compare}, key={key:?}");
            score.theme(session.theme());
            score
                .controls
                .transition(&score.producer, false, false, flush);
            let mut fresh = Score::new();
            fresh.theme(session.theme());
            for mix in [&mut score, &mut fresh] {
                mix.play(Cue::Lead, 0.9, 0.);
            }
            let actual = sample(&mut score, 4800);
            let start = sample(&mut fresh, 4800);
            // A cut in Study keeps the running rain. Compare the fresh
            // score only when the entire room ought to restart.
            if session.theme() != Theme::Study {
                assert!(
                    actual[super::AFTER_RELEASE..] == start[super::AFTER_RELEASE..],
                    "{key:?}"
                );
            }
            assert!(actual.iter().any(|v| v.abs() > 0.01));
        }
    }
}
