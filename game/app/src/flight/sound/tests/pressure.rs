//! Replay a real banked return, including a relaunch on the first contact.
use super::{Cue, ISOLATED, Mixer, Motion, RATE, Score, Source, Strike, VOICES, Voice};
use crate::flight::{rehearsal::return_line, session::Session};
use cf_gameplay::flight::HZ;
use winit::keyboard::KeyCode as Key;

#[test]
fn the_turn_leaves_room_for_a_relaunch() {
    // Let one callback collect up to a frame of input at the 100 ms cap.
    // Offset the last batch to put the stop, landing, taut cloak and
    // charged takeoff in one callback, just after the first rim strike.
    let mut worst = 0;
    for (ticks, charge, offset, feint, mend) in [
        (1, false, 0, false, false),
        (4, false, 0, false, false),
        (12, false, 0, false, false),
        (1, true, 0, false, false),
        (12, true, 9, false, false),
        (1, true, 0, true, false),
        (12, true, 9, true, false),
        (1, true, 0, true, true),
        (12, true, 9, true, true),
    ] {
        let mut session = Session::default();
        let mut score = Score::new();
        let mut heard = Vec::new();
        let mut peak = 0;
        let mut loudest = 0_f32;
        let mut signal = None;
        let mut dispatched = false;
        let mut repaired = false;
        let mut output = vec![0.; 2 * ticks * RATE as usize / HZ as usize];
        for i in 0..960 {
            return_line(&mut session, i, true);
            match (charge, signal.take()) {
                (true, Some(Cue::Recall)) => session.key(Key::ShiftLeft, true),
                (true, Some(Cue::LaunchReady)) => session.key(Key::ShiftLeft, false),
                (false, Some(Cue::Land)) => {
                    session.key(Key::ShiftLeft, true);
                    session.key(Key::ShiftLeft, false);
                }
                _ => {}
            }
            let (p, _) = session.advance(1. / f64::from(HZ), 16. / 9., |cue, weight, pan| {
                heard.push(cue);
                signal = Some(cue);
                score.play(cue, weight, pan);
                // A feint is legal on the very first tick of a new slip.
                // Add its sound on the relaunch without changing the route.
                if feint && !dispatched && cue == Cue::Split && heard.contains(&Cue::Recall) {
                    score.play(Cue::Feint, 0.76, 0.68);
                    dispatched = true;
                }
                // Stress the same overlap with the three repair partials.
                if mend && !repaired && cue == Cue::Interrupt {
                    score.play(Cue::Mend, 0.92, 0.);
                    repaired = true;
                }
            });
            if (i + 1 + offset) % ticks != 0 {
                continue;
            }
            score.theme(session.theme());
            score.mixer.receive(&score.controls, &mut score.consumer);
            let occupied = score.mixer.voices.iter().filter(|v| v.level() > 0.).count();
            peak = peak.max(occupied);
            score.mix(p.velocity.length(), p.velocity.y, p.scatter, &mut output);
            loudest = output.iter().fold(loudest, |a, b| a.max(b.abs()));
        }
        eprintln!(
            "Batch {ticks}, charge {charge}, feint {feint}, mend {mend}, {peak} of {VOICES} voices, peak {loudest:.3}"
        );
        assert_eq!(dispatched, feint);
        assert_eq!(repaired, mend);
        assert!((0.2..0.85).contains(&loudest), "{loudest}");
        assert!(
            heard.contains(&Cue::Answer)
                && heard.contains(&Cue::Interrupt)
                && heard.contains(&Cue::Land)
        );
        let ready = if charge { Cue::LaunchReady } else { Cue::Land };
        assert!(
            heard.windows(2).any(|pair| pair == [ready, Cue::Split]),
            "{heard:?}"
        );
        worst = worst.max(peak);
    }
    assert!(worst < VOICES, "foreground saturated at {worst} voices");
}

#[test]
fn oversubscribed_footsteps_leave_the_clapper_and_bronze_intact() {
    // Force overload beyond the live traces. Keep attacks that have not
    // started and the quieter paired modes still ringing a beat later.
    for (cue, millis) in [(Cue::Graze, 0), (Cue::Answer, 0), (Cue::Answer, 240)] {
        let mut mixer = Mixer::new(RATE);
        mixer.cue(cue, 1., 0.);
        for _ in 0..millis * RATE / 1000 {
            mixer.sample(Motion::default(), false);
        }
        let count = |m: &Mixer| {
            m.voices
                .iter()
                .filter(|v| {
                    v.cue() == Some(cue)
                        && if millis == 0 {
                            v.delay() > 0
                        } else {
                            v.level() >= 0.01
                        }
                })
                .count()
        };
        let before = count(&mixer);
        assert!(before >= 5);
        for _ in 0..VOICES {
            mixer.cue(Cue::Step, 1., 0.5);
        }
        assert_eq!(count(&mixer), before, "lost {cue:?} at {millis} ms");
    }
}

#[test]
fn replacing_a_sounding_voice_at_its_peak_has_no_step() {
    let mut mixer = Mixer::new(RATE);
    mixer.mode = ISOLATED;
    let heel = Strike {
        cue: Cue::Step,
        gain: 0.08,
        delay: 0.,
        pan: -1.,
    };
    mixer.tone(heel, 110., 0., 0.0001, 0.024);
    // Fill the rest with voices that hold their level, waiting a second.
    let dt = 1. / RATE as f32;
    let waiting = Strike {
        cue: Cue::Ring,
        delay: 1.,
        gain: 0.18,
        pan: 0.,
    };
    let source = Source::mode(dt, 0., 0.);
    mixer.voices[1..].fill(Voice::new(waiting, 0.002, 1., source, dt));
    let sample = |m: &mut Mixer| m.sample(Motion::default(), false)[0];
    for _ in 0..108 {
        sample(&mut mixer);
    }
    let peak = sample(&mut mixer);
    assert!(peak > 0.06);
    mixer.tone(
        Strike {
            cue: Cue::Answer,
            delay: 0.04,
            gain: 0.2,
            ..heel
        },
        220.,
        0.,
        0.002,
        0.268,
    );
    assert_eq!(mixer.voices[0].cue(), Some(Cue::Answer));
    assert!((peak - sample(&mut mixer)).abs() < 0.001);
    for _ in 0..480 {
        sample(&mut mixer);
    }
    assert!(sample(&mut mixer).abs() < 0.0001);
}
