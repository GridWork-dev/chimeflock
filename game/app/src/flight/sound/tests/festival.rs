//! Test the same queued stereo mix as the rehearsal room, including reflections.
use super::{Cue, RATE, Score, Theme, isolated, power, resonance};

fn stereo(cue: Cue, pan: f32) -> [Vec<f32>; 2] {
    let mut score = Score::new();
    score.solo(true);
    score.play(cue, 0.8, pan);
    let mut frames = vec![0.; RATE as usize];
    score.mix(0., 0., 0., &mut frames);
    std::array::from_fn(|ear| frames[ear..].iter().step_by(2).copied().collect())
}

#[test]
fn the_sleeve_meets_a_step_without_scoring_or_stealing_the_loose_bell() {
    let check = isolated(Cue::Check);
    let bell = isolated(Cue::Answer);
    let onset = power(&check, 0, 45);
    assert!(onset > 0.001 && onset < power(&bell, 0, 45));
    assert!(resonance(&check, 182., 35, 70) > 0.000_06);
    assert!(power(&check, 280, 400) < onset * 0.001);
    let mut score = Score::new();
    score.solo(true);
    score.play(Cue::Graze, 1., -0.75);
    score.play(Cue::Check, 1., 0.75);
    let mut frames = vec![0.; RATE as usize / 2];
    score.mix(0., 0., 0., &mut frames);
    let loose: Vec<_> = frames.into_iter().step_by(2).collect();
    assert!(resonance(&loose, 956., 126, 147) > 0.000_3);
}

#[test]
fn a_feint_leaves_the_collar_and_flies_towards_either_side() {
    for pan in [-0.86, 0.86] {
        let [left, right] = stereo(Cue::Feint, pan);
        let [near, far] = if pan < 0. {
            [left, right]
        } else {
            [right, left]
        };
        let center = power(&near, 0, 10) / power(&far, 0, 10);
        let away = power(&near, 48, 84) / power(&far, 48, 84);
        assert!(
            (0.78..1.35).contains(&center) && away > 4.,
            "pan {pan}, {center} to {away}"
        );
        assert!(power(&near, 270, 360) < power(&near, 48, 84) * 0.002);
    }
}

#[test]
fn the_wind_carp_reverses_its_glide_in_mono_and_keeps_its_place_in_stereo() {
    for (cue, opening, end) in [(Cue::CarpDive, 1000., 675.), (Cue::CarpTurn, 840., 1159.)] {
        let mono = isolated(cue);
        assert!(resonance(&mono, opening, 7, 21) > 3. * resonance(&mono, end, 7, 21));
        assert!(resonance(&mono, end, 78, 122) > 6. * resonance(&mono, opening, 78, 122));
        let [l, r] = stereo(cue, -0.68);
        assert!(power(&l, 0, 86) > power(&r, 0, 86) * 3.);
    }
}

#[test]
fn only_trust_finishes_the_carps_phrase() {
    let pass = isolated(Cue::CarpLantern);
    let lost = isolated(Cue::CarpLost);
    let trust = isolated(Cue::CarpTrust);
    assert!(resonance(&pass, 880., 18, 87) > 0.000_3);
    assert!(resonance(&lost, 450., 74, 118) > 0.000_01);
    for call in [pass, lost] {
        assert!(power(&call, 480, 690) < 0.000_000_1);
    }
    assert!(resonance(&trust, 1174.66, 470, 630) > 0.000_05);
    assert!(power(&trust, 890, 990) < power(&trust, 470, 630) * 0.025);
}

#[test]
fn a_rehearsal_loop_restarts_the_score_without_a_stale_response() {
    let take = |score: &mut Score| {
        score.play(Cue::Feint, 0.76, 0.7);
        let mut frames = vec![0.; RATE as usize * 2];
        score.mix(15., 4., 0.7, &mut frames);
        frames
    };
    let mut clean = Score::new();
    clean.theme(Theme::Canal);
    let reference = take(&mut clean);
    for mute_at_cut in [false, true] {
        let mut rehearsal = Score::new();
        rehearsal.theme(Theme::Canal);
        rehearsal.play(Cue::CarpTrust, 0.9, -0.4);
        rehearsal.mix(23., 0., 1., &mut vec![0.; RATE as usize * 2]);
        rehearsal
            .controls
            .transition(&rehearsal.producer, mute_at_cut, false, true);
        // Muting and unmuting around a seek can fit between callbacks.
        rehearsal.controls.set_quiet(&rehearsal.producer, false);
        let frames = take(&mut rehearsal);
        // The previous sample is tapered off at the cut.
        assert!(frames[super::AFTER_RELEASE..] == reference[super::AFTER_RELEASE..]);
    }
}

#[test]
fn navigation_is_quieter_than_a_launch_and_a_tab_is_lighter_than_a_choice() {
    let onset = |cue| power(&isolated(cue), 0, 35);
    let (focus, confirm, split) = (onset(Cue::Focus), onset(Cue::Confirm), onset(Cue::Split));
    assert!(
        focus > 0.000_2 && focus < confirm * 0.29,
        "{focus} vs {confirm}"
    );
    assert!(
        confirm > 0.001 && confirm < split * 0.74,
        "{confirm} vs {split}"
    );
}

#[test]
fn the_rush_builds_smoothly_and_a_carp_can_still_turn_at_top_speed() {
    let take = |dive, turn| {
        let mut score = Score::new();
        let mut frames = vec![0.; RATE as usize / 2];
        score.mix(0., 0., 0., &mut frames);
        let (speed, rise, scatter) = if dive { (32., -26., 1.) } else { (0., 0., 0.) };
        score.mix(speed, rise, scatter, &mut frames);
        if turn {
            score.play(Cue::CarpTurn, 0.8, 0.54);
        }
        let mut rest = vec![0.; RATE as usize / 2];
        score.mix(speed, rise, scatter, &mut rest);
        frames.extend(rest);
        frames
            .chunks_exact(2)
            .map(|p| (p[0] + p[1]) * 0.5)
            .collect::<Vec<_>>()
    };
    let idle = take(false, false);
    let dive = take(true, false);
    let ramp: Vec<_> = dive.iter().zip(idle).map(|(a, b)| a - b).collect();
    let at_speed = power(&ramp, 230, 470);
    let edge = power(&ramp, 0, 4) / at_speed;
    assert!(
        edge < 0.000_1 && (0.000_34..0.000_65).contains(&at_speed),
        "edge {edge}, rush {at_speed}"
    );
    let glide = |take: &[f32]| resonance(take, 1159., 328, 372);
    assert!(glide(&take(true, true)) > 6. * glide(&dive));
}

// Keep the rest of the mix identical, including weather, music ducking
// and the noise samples consumed by the launch. Fold the result to mono.
fn dive_mix_and_backing(
    theme: Theme,
    cue: Cue,
    weight: f32,
    pan: f32,
    launch: bool,
) -> [Vec<f32>; 2] {
    [false, true].map(|mute| {
        let mut score = Score::new();
        score.theme(theme);
        let mut buffer = vec![0.; RATE as usize / 2];
        score.mix(26., -16., 1., &mut buffer);
        score.play(cue, weight, pan);
        if launch {
            score.play(Cue::Split, 1., 0.);
        }
        score.mixer.receive(&score.controls, &mut score.consumer);
        if mute {
            for voice in &mut score.mixer.voices {
                if voice.cue() == Some(cue) {
                    voice.set_pan([0.; 2]);
                }
            }
        }
        score.mix(26., -16., 1., &mut buffer);
        buffer
            .chunks_exact(2)
            .map(|v| (v[0] + v[1]) * 0.5)
            .collect()
    })
}

#[test]
fn a_scout_sent_on_launch_keeps_both_snap_and_chirp() {
    for pan in [-0.86, 0., 0.86] {
        let [mix, rest] = dive_mix_and_backing(Theme::Square, Cue::Feint, 0.76, pan, true);
        // The rising call passes 1048 Hz well after the launch snap.
        let chirp = |samples: &[f32]| resonance(samples, 1048., 70, 106);
        let snap = |samples: &[f32]| resonance(samples, 933., 0, 25);
        let ratio = chirp(&mix) / chirp(&rest);
        assert!(ratio > 6., "chirp over launch {ratio}, pan {pan}");
        assert!(snap(&mix) > 0.8 * snap(&rest));
    }
    let solo = isolated(Cue::Feint);
    assert!(power(&solo, 0, 180) < power(&isolated(Cue::Confirm), 0, 180));
}

#[test]
fn the_two_soft_misses_survive_a_dive_in_the_canal() {
    for (cue, weight, pan) in [
        (Cue::Slack, 0.59, 0.),
        (Cue::CarpLost, 0.60, -0.94),
        (Cue::CarpLost, 0.60, 0.94),
    ] {
        let [mix, rest] = dive_mix_and_backing(Theme::Canal, cue, weight, pan, false);
        // Compare the falling note after the initial splash or rasp.
        let signal: Vec<_> = mix.iter().zip(&rest).map(|(a, b)| a - b).collect();
        let ratio = power(&signal, 35, 80) / power(&rest, 35, 80);
        assert!(ratio > 1., "{cue:?} over dive wind {ratio}, pan {pan}");
    }
}

/// Practice from a standing start to the tick before a recall. `sway` banks
/// off the bell line and back on, and returns every opening call.
fn opening_calls(level: crate::flight::guidance::Level, sway: bool) -> Vec<(i32, bool)> {
    use crate::flight::session::Session;
    use winit::keyboard::KeyCode as Key;

    let mut s = Session::default();
    s.options.guidance = level;
    s.double_turn();
    let mut calls = Vec::new();
    let mut windows = 0;
    let mut was = false;
    for tick in 0..330 {
        match tick {
            1 => {
                s.key(Key::KeyJ, true);
                s.key(Key::KeyJ, false);
            }
            225 => {
                s.key(Key::KeyW, true);
                s.key(Key::ShiftLeft, true);
                s.key(Key::ShiftLeft, false);
                s.mouse_look(glam::vec2(0., -0.68), 0.);
            }
            241 => s.mouse_look(glam::vec2(0., 0.68), 0.),
            _ => {}
        }
        let mut called = false;
        s.advance(1. / 120., 16. / 9., |cue, _, _| {
            called |= cue == Cue::RecallOpen;
        });
        // Lose the prompt for a moment by leaving the line, as a bank does.
        if sway && (278..284).contains(&tick) {
            s.game.pose.feet.x += if tick < 281 { 3. } else { -3. };
        }
        let ready = s
            .night
            .as_ref()
            .and_then(|n| n.ox.as_ref())
            .is_some_and(|o| o.release_now());
        windows += i32::from(ready && !was);
        was = ready;
        if called {
            calls.push((tick, ready));
        }
    }
    assert_eq!(windows, if sway { 2 } else { 1 }, "prompt windows");
    calls
}

#[test]
fn double_turn_opening_matches_the_first_usable_tick_and_the_guidance_level() {
    use crate::flight::guidance::Level;
    for level in Level::ALL {
        let calls = opening_calls(level, false);
        if level.marks() {
            assert_eq!(calls, [(274, true)], "{level:?}");
        } else {
            assert!(calls.is_empty(), "{level:?} still calls the recall");
        }
    }
}

#[test]
fn double_turn_opening_survives_prompt_flicker_without_a_second_call() {
    let calls = opening_calls(crate::flight::guidance::Level::Full, true);
    assert_eq!(calls, [(274, true)]);
}

#[test]
fn double_turn_opening_calls_again_after_a_miss() {
    use crate::flight::session::Session;
    let mut s = Session::default();
    s.double_turn();
    s.recall_told = true;
    let mut stamps = 0;
    s.key(winit::keyboard::KeyCode::KeyJ, true);
    s.key(winit::keyboard::KeyCode::KeyJ, false);
    for _ in 0..1600 {
        let mut stamped = false;
        s.advance(1. / 120., 16. / 9., |cue, _, _| {
            stamped |= cue == Cue::Plant;
        });
        if stamped {
            assert!(!s.recall_told, "stamp {stamps} did not rearm the call");
            stamps += 1;
            s.recall_told = true;
        }
    }
    assert!(stamps >= 2, "{stamps} stamps");
}

#[test]
fn double_turn_opening_is_a_quiet_short_call() {
    let call = isolated(Cue::RecallOpen);
    let onset = power(&call, 0, 75);
    assert!(onset > 0.0001, "silent opening {onset}");
    for cue in [Cue::Plant, Cue::Lead, Cue::Recall] {
        let other = power(&isolated(cue), 0, 75);
        assert!(onset < other, "{onset} vs {cue:?} {other}");
    }
    assert!(power(&call, 155, 200) < onset * 0.002);
}

#[test]
fn double_turn_check_leaves_a_gap_for_the_launch_snap() {
    let mut score = Score::new();
    score.solo(true);
    score.play(Cue::LowCheck, 0.9, -0.18);
    let mut frames = [0.; 800 * 8];
    // Four simulation ticks from check to launch in Practice.
    let (check, launch) = frames.split_at_mut(800 * 4);
    score.mix(0., 0., 0., check);
    score.play(Cue::Split, 0., 0.);
    score.mix(0., 0., 0., launch);
    let mono: Vec<_> = frames
        .chunks_exact(2)
        .map(|f| (f[0] + f[1]) * 0.5)
        .collect();
    let palm = power(&mono, 0, 10);
    let gap = power(&mono, 25, 33);
    let snap = power(&mono, 34, 44);
    assert!(
        palm > 0.001 && gap * 6. < palm && gap * 3. < snap,
        "palm {palm}, gap {gap}, snap {snap}"
    );
}
