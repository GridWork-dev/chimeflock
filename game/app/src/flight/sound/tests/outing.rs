//! Exercise the desk and the same queue as play without an output device.
use super::{Cue, RATE, Score, Theme, isolated, power, resonance};
#[cfg(feature = "dev-viewer")]
use crate::flight::listen::AuditionState;
use cf_gameplay::flight::journey::OutingCue;

#[test]
fn every_outing_event_reaches_the_same_cue_in_the_desk() {
    use OutingCue::*;
    use cf_gameplay::flight::journey::opera::Beat;
    let mut heard = Vec::new();
    for event in [
        Ticket,
        Landing,
        Audience,
        East,
        Moon,
        Home,
        Song,
        Fish,
        Roof,
        Weaver,
        Score,
        Secret,
        Curve,
        Mend,
        Fold,
        Spill,
        Thread,
        Miss,
        Flash,
        Performance(Beat::Boat),
        Performance(Beat::Gate(1)),
        Performance(Beat::Gate(2)),
        Performance(Beat::Gate(3)),
        Performance(Beat::Braced),
        Performance(Beat::Mended),
    ] {
        let (cue, gain) = Cue::outing(event);
        assert!((0.5..=1.).contains(&gain));
        #[cfg(feature = "dev-viewer")]
        {
            let preview = AuditionState {
                index: cue as usize,
                ..AuditionState::default()
            };
            assert_eq!(preview.cue(), cue);
            assert!(!preview.name().is_empty() && !preview.description().is_empty());
        }
        if !heard.contains(&cue) {
            heard.push(cue);
        }
    }
    heard.sort_by_key(|cue| *cue as usize);
    assert_eq!(heard, &Cue::ALL[Cue::Ticket as usize..=Cue::Silk as usize]);
}

#[test]
fn the_catches_share_the_wood_but_only_a_whole_moon_reaches_the_water() {
    let first = isolated(Cue::Rope);
    let last = isolated(Cue::Moon);
    let catch = |s: &[f32]| power(s, 35, 60);
    assert!(catch(&first) > 0.001);
    assert!((0.92..1.08).contains(&(catch(&first) / catch(&last))));
    let pool = |s: &[f32]| resonance(s, 146.83, 240, 510);
    assert!(pool(&last) > 0.000_12 && pool(&first) < 0.000_000_1);
    assert!(resonance(&last, 587.33, 300, 480) > 0.000_045);
    let missed = isolated(Cue::Slack);
    assert!(power(&missed, 310, 460) < 0.000_001);
    assert!(power(&isolated(Cue::Spill), 115, 165) > power(&missed, 115, 165) * 6.);
}

#[test]
fn one_weaver_tap_cannot_invent_the_second_or_the_opening() {
    let tap = isolated(Cue::Fold);
    let opening = isolated(Cue::Thread);
    let onset = power(&tap, 0, 31);
    assert!(onset > 0.001);
    assert!(power(&tap, 440, 1000) < 0.000_000_1);
    let edge = |s: &[f32]| resonance(s, 987.77, 135, 211);
    assert!(edge(&opening) > 0.000_01 && edge(&opening) > 20. * edge(&tap));
}

#[test]
fn the_shoal_splits_in_stereo_and_keeps_both_wakes_in_mono() {
    let mut score = Score::new();
    score.solo(true);
    score.play(Cue::Shoal, 0.81, 0.);
    let mut samples = vec![0.; RATE as usize / 2];
    score.mix(0., 0., 0., &mut samples);
    let ear = |i| samples[i..].iter().step_by(2).copied().collect::<Vec<_>>();
    let (left, right) = (ear(0), ear(1));
    let mono = isolated(Cue::Shoal);
    for (pitch, near, far) in [(1174.66, &left, &right), (1760., &right, &left)] {
        let wake = |s: &[f32]| resonance(s, pitch, 155, 220);
        assert!(wake(near) > 1.7 * wake(far), "wake {pitch}");
        assert!(wake(&mono) > 0.000_004, "mono wake {pitch}");
    }
}

#[test]
fn a_mend_cuts_through_the_bronze_and_leaves_the_warning_clear() {
    let take = |mend, side: f32| {
        let mut score = Score::new();
        score.theme(Theme::Inside);
        for (cue, weight, pan) in [
            (Cue::Sweep, Cue::sweep_travel(true), 0.7 * side),
            (Cue::Answer, 0.94, -0.7 * side),
            (Cue::Interrupt, 0.83, 0.43 * side),
            (Cue::WingHome, 0.99, 0.),
            (Cue::Land, 1., 0.),
        ] {
            score.play(cue, weight, pan);
        }
        if mend {
            score.play(Cue::Mend, 0.92, 0.);
        }
        let mut frames = vec![0.; RATE as usize];
        score.mix(15., -7., 0.73, &mut frames);
        assert!(frames.iter().all(|v| v.is_finite() && v.abs() < 0.85));
        let ear = |i| frames[i..].iter().step_by(2).copied().collect::<Vec<_>>();
        let near = usize::from(side > 0.);
        let shoulder = |i| resonance(&ear(i), 493.9, 172, 267);
        let bias = shoulder(near) / shoulder(1 - near);
        assert!(
            bias > 2.,
            "warning on side {side}, mend {mend}, near/far {bias:.2}"
        );
        frames
            .chunks_exact(2)
            .map(|s| (s[0] + s[1]) * 0.5)
            .collect::<Vec<_>>()
    };
    for side in [-1., 1.] {
        let plain = take(false, side);
        let healed = take(true, side);
        let porcelain = |s: &[f32]| resonance(s, 784., 101, 192);
        let warning = |s: &[f32]| resonance(s, 493.9, 172, 267);
        assert!(porcelain(&healed) > 5. * porcelain(&plain));
        // The hoof and landing mask the first ring. Keep the porcelain
        // audible after the scrape, even when the attack is louder.
        let tail = resonance(&healed, 784., 300, 400);
        let fraction = tail / porcelain(&healed);
        assert!(
            fraction > 0.07,
            "repair tail retained {fraction:.3} of its opening power"
        );
        assert!(warning(&healed) > 0.85 * warning(&plain));
    }
}
