//! Use the same stereo queue, early reflections and mono sum as the room.
use super::{Cue, RATE, Score, Theme, isolated, power, resonance};

#[test]
fn the_wing_pushes_air_at_full_thrust_then_gets_out_of_the_next_stroke() {
    let beat = isolated(Cue::Wingbeat);
    let crest = power(&beat, 25, 55);
    assert!(
        crest > 0.001 && crest > 4. * power(&beat, 0, 8),
        "crest {crest}"
    );
    assert!(power(&beat, 275, 315) < 0.005 * crest);
    // A foot or a split speaks immediately, before the wing is open.
    for cue in [Cue::Jump, Cue::Land, Cue::Split, Cue::Answer] {
        let start = power(&isolated(cue), 0, 8);
        assert!(start > 2. * power(&beat, 0, 8), "{cue:?} {start}");
    }
}

#[test]
fn a_fully_drawn_cloak_has_a_quiet_rising_pitch_and_no_bell_tail() {
    let taut = isolated(Cue::LaunchReady);
    let onset = power(&taut, 0, 55);
    assert!(
        onset > 0.000_12 && onset < 0.6 * power(&isolated(Cue::Split), 0, 55),
        "onset {onset}"
    );
    assert!(resonance(&taut, 550., 3, 21) > resonance(&taut, 636., 3, 21));
    assert!(resonance(&taut, 636., 37, 69) > resonance(&taut, 550., 37, 69));
    assert!(power(&taut, 215, 280) < onset * 0.005);
}

#[test]
fn carry_leaves_the_recall_onset_clear_and_changes_pitch_before_the_first_reply() {
    let air = isolated(Cue::Carry);
    let call = isolated(Cue::Recall);
    assert!(power(&air, 0, 24) < 0.24 * power(&call, 0, 24));
    assert!(power(&air, 30, 75) > 0.000_07);
    assert!(resonance(&air, 325., 9, 29) > resonance(&air, 248., 9, 29));
    assert!(resonance(&air, 248., 45, 76) > resonance(&air, 325., 45, 76));
    assert!(power(&air, 160, 240) < 0.03 * power(&air, 30, 75));
}

#[test]
fn the_downstroke_cuts_through_fast_air_in_the_ceremony() {
    let render = |stroke| {
        let mut score = Score::new();
        score.theme(Theme::Charge);
        let mut buffer = vec![0.; RATE as usize / 2];
        score.mix(24., 1., 1., &mut buffer);
        if stroke {
            score.play(Cue::Wingbeat, 0.9, 0.);
        }
        score.mix(24., 1., 1., &mut buffer);
        let mono: Vec<_> = buffer
            .chunks_exact(2)
            .map(|f| (f[0] + f[1]) * 0.5)
            .collect();
        power(&mono, 22, 73)
    };
    let gain = render(true) / render(false);
    assert!(gain > 2.5, "wingbeat over fast air {gain}");
}
