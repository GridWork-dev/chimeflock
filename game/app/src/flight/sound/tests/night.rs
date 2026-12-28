//! Contrasts heard in The First Night. Run through the real queue with no device.
use super::{AFTER_RELEASE, Cue, RATE, Score, Theme, assert_released, power, resonance};

fn sample(score: &mut Score, millis: usize) -> Vec<f32> {
    let mut frames = vec![0.; 2 * RATE as usize / 1000 * millis];
    score.mix(0., 0., 0., &mut frames);
    frames
}

fn mono(frames: &[f32]) -> Vec<f32> {
    frames
        .chunks_exact(2)
        .map(|p| (p[0] + p[1]) * 0.5)
        .collect()
}

fn solo(cue: Cue, weight: f32, pan: f32) -> Vec<f32> {
    let mut score = Score::new();
    score.solo(true);
    score.play(cue, weight, pan);
    sample(&mut score, 420)
}

#[test]
fn walking_softens_the_heel_but_keeps_the_footfall() -> Result<(), &'static str> {
    use crate::flight::session::Session;
    use winit::keyboard::KeyCode;

    let step = |walk: bool| {
        let mut session = Session::default();
        session.key(KeyCode::KeyW, true);
        if walk {
            session.key(KeyCode::AltLeft, true);
        }
        let mut contact = None;
        for _ in 0..120 {
            session.advance(1. / 120., 1.6, |cue, weight, pan| {
                if cue == Cue::Step {
                    contact = Some((weight, pan));
                }
            });
            if let Some((weight, pan)) = contact {
                return Ok(mono(&solo(Cue::Step, weight, pan)));
            }
        }
        Err("missing first step")
    };
    let walk = step(true)?;
    let run = step(false)?;
    let ratio = power(&walk, 0, 55) / power(&run, 0, 55);
    assert!(
        (0.16..0.34).contains(&ratio),
        "walking/running power {ratio}"
    );
    Ok(())
}

#[test]
fn charge_pushes_more_air_after_the_same_porcelain_snap() {
    let tap = mono(&solo(Cue::Split, 0., 0.));
    let mid = mono(&solo(Cue::Split, 0.5, 0.));
    let charge = mono(&solo(Cue::Split, 1., 0.));
    let edge = power(&charge, 0, 8) / power(&tap, 0, 8);
    let thrust = |frames| power(frames, 58, 129) / power(frames, 0, 8);
    let ratio = thrust(&charge) / thrust(&tap);
    assert!(
        (0.75..1.5).contains(&edge) && ratio > 2.5,
        "edge {edge:.2}, thrust {ratio:.2}"
    );
    assert!(thrust(&tap) < thrust(&mid) && thrust(&mid) < thrust(&charge));
}

#[test]
fn either_braced_hoof_catches_and_sets_down_on_its_own_side() {
    for side in [-1., 1.] {
        let feet = solo(Cue::Interrupt, 0.83, side * 0.68);
        let on = usize::from(side > 0.);
        let ear = |index| {
            feet.iter()
                .skip(index)
                .step_by(2)
                .copied()
                .collect::<Vec<_>>()
        };
        let (near, far) = (ear(on), ear(1 - on));
        for (begin, end) in [(0, 25), (154, 202)] {
            let bias = power(&near, begin, end) / power(&far, begin, end);
            assert!(bias > 2.8, "{side} at {begin} ms, near/far {bias:.2}");
        }
    }
}

#[test]
fn the_bell_opens_into_a_quieter_paired_mode_after_the_rim() {
    let bell = mono(&solo(Cue::Answer, 0.94, 0.));
    // The suspended shell has a fifth pair of modes near the waist.
    // Their beating must still be clear after the transient has died.
    let shoulder = resonance(&bell, 578., 160, 400);
    let lip = resonance(&bell, 571., 160, 400);
    assert!(
        shoulder > 0.18 * lip && lip > 0.000_02,
        "pair {shoulder}, {lip}"
    );
}

#[test]
fn a_full_landing_uses_the_floor_underneath_the_drum() {
    let impact = |theme| {
        let mut score = Score::new();
        score.theme(theme);
        sample(&mut score, 56);
        score.play(Cue::Land, 0.95, 0.);
        mono(&sample(&mut score, 180))
    };
    let plank = impact(Theme::Aviary);
    let canal = impact(Theme::Canal);
    let wood = |frames| resonance(frames, 403., 33, 118);
    let ratio = wood(&plank) / wood(&canal);
    assert!(ratio > 5., "plank over canal {ratio}");
    let spray = |frames: &[f32]| {
        let edge: Vec<_> = frames.windows(2).map(|p| p[1] - p[0]).collect();
        power(&edge, 63, 130)
    };
    assert!(spray(&canal) > spray(&plank) * 1.4);
}

#[test]
fn the_jade_and_shell_eaves_answer_without_spending_a_course_chime() {
    let eave = |cue| {
        let mut score = Score::new();
        score.theme(Theme::Street);
        sample(&mut score, 190);
        score.play(cue, 0.6, 0.);
        let frames = sample(&mut score, 360);
        assert!(score.mixer.ring_at.is_none());
        mono(&frames)
    };
    let high = eave(Cue::Jade);
    let shell = eave(Cue::ShellChime);
    assert!(resonance(&high, 880., 20, 140) > 0.000_15);
    assert!(resonance(&shell, 1174., 38, 164) > 0.000_10);
}

#[test]
fn street_chimes_cannot_change_which_course_or_trust_note_was_played() {
    let mut score = Score::new();
    score.theme(Theme::Street);
    score.play(Cue::Ring, 0.85, 0.);
    sample(&mut score, 170);
    assert_eq!(
        score.mixer.ring_note, 1,
        "the float uses the ordinary course chime"
    );
    score.play(Cue::Trust, 0.85, 0.);
    let frames = mono(&sample(&mut score, 550));
    assert!(
        resonance(&frames, 739.99, 393, 530) > 0.000_16,
        "missing final trust note"
    );
}

#[test]
fn paper_navigation_preserves_pause_and_respects_mute() {
    let mut score = Score::new();
    score.theme(Theme::Charge);
    score.play(Cue::Answer, 1., 0.);
    sample(&mut score, 35);
    score.solo(true);
    assert_released(&sample(&mut score, 150));
    for _ in 0..6 {
        score.play(Cue::Focus, 0.72, -0.25);
        let tick = sample(&mut score, 40);
        assert!(tick.iter().all(|v| v.abs() < 0.19));
        assert!(tick.iter().any(|v| v.abs() > 0.015));
    }
    score.play(Cue::Confirm, 0.85, 0.);
    let mark = mono(&sample(&mut score, 380));
    assert!(power(&mark, 0, 32) > 0.000_8);
    assert!(power(&mark, 280, 360) < 0.000_000_01);
    score.controls.set_quiet(&score.producer, true);
    sample(&mut score, 16);
    for cue in [Cue::Focus, Cue::Confirm] {
        score.play(cue, 1., 0.);
        assert!(sample(&mut score, 120).iter().all(|&v| v == 0.));
    }
}

#[test]
fn a_menu_tick_cannot_reseed_the_weather() {
    let mut first = Score::new();
    let mut second = Score::new();
    first.play(Cue::Focus, 0.72, 0.);
    sample(&mut first, 400);
    sample(&mut second, 400);
    let a = sample(&mut first, 80);
    let b = sample(&mut second, 80);
    assert!(a == b, "wet menu and untouched menu lost the same rain bed");
}

#[test]
fn dive_yields_to_the_last_arrival_then_returns_at_speed() {
    let render = |wing, isolated| {
        let mut score = Score::new();
        score.solo(isolated);
        let mut frames = vec![0.; RATE as usize * 2 / 5];
        score.mix(27., -21., 1., &mut frames);
        if wing {
            score.play(Cue::WingHome, 0.99, 0.);
        }
        frames.resize(RATE as usize * 2 * 7 / 10, 0.);
        score.mix(27., -21., 1., &mut frames);
        mono(&frames)
    };
    let air = render(false, false);
    let together = render(true, false);
    let wing = render(true, true);
    let under: Vec<_> = together.iter().zip(wing).map(|(a, b)| a - b).collect();
    let early = power(&under, 13, 88) / power(&air, 13, 88);
    let late = power(&under, 470, 680) / power(&air, 470, 680);
    assert!(
        early < 0.62 && (0.94..1.06).contains(&late),
        "early {early}, late {late}"
    );
}

#[test]
fn a_batched_stop_keeps_the_waist_beating_under_the_landing() {
    // A low redraw rate can deliver these five events in one callback.
    // The rare worst case needs the same distant answer as plain contact.
    let play = |crowded| {
        let mut score = Score::new();
        score.solo(true);
        if crowded {
            score.play(Cue::Sweep, 0.8, 0.53);
        }
        score.play(Cue::Answer, 0.94, -0.62);
        if crowded {
            score.play(Cue::Interrupt, 0.83, 0.4);
            score.play(Cue::WingHome, 0.99, 0.);
            score.play(Cue::Land, 1., 0.);
        }
        let frames = sample(&mut score, 560);
        let peak = frames.iter().map(|v| v.abs()).fold(0., f32::max);
        assert!(peak < 0.84, "combined peak {peak}");
        let response = mono(&frames);
        resonance(&response, 578., 255, 540)
    };
    let clear = play(false);
    let full = play(true);
    assert!(
        full > clear * 0.46,
        "paired mode {full} against plain {clear}"
    );
}

#[test]
fn the_inside_turn_reaches_the_far_note_earlier_even_in_mono() {
    let lift = |interrupted| {
        let mut score = Score::new();
        // The device can consume this immediately, in the previous room.
        score.theme(Theme::Charge);
        score.play(Cue::Sweep, Cue::sweep_travel(interrupted), -0.6);
        mono(&sample(&mut score, 360))
    };
    let inside = lift(true);
    let outside = lift(false);
    let approach = |frames| resonance(frames, 493.9, 116, 162);
    let arrival = |frames| resonance(frames, 493.9, 192, 278);
    let ratio = approach(&inside) / approach(&outside);
    assert!(ratio > 3., "early far shoulder {ratio}");
    for trace in [&inside, &outside] {
        assert!(
            arrival(trace) > 0.000_16,
            "missing shoulder {}",
            arrival(trace)
        );
    }
}

#[test]
fn solo_returns_to_a_neutral_room_after_a_street_or_wood_floor() {
    for (room, cue) in [
        (Theme::Street, Cue::Ring),
        (Theme::Street, Cue::Trust),
        (Theme::Aviary, Cue::Step),
        (Theme::Canal, Cue::Land),
    ] {
        let mut score = Score::new();
        score.theme(room);
        sample(&mut score, 70);
        score.solo(true);
        score.play(cue, 0.94, 0.);
        assert!(
            sample(&mut score, 420)[AFTER_RELEASE..] == solo(cue, 0.94, 0.)[AFTER_RELEASE..],
            "{room:?} {cue:?}"
        );
    }
}
