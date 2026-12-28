//! Render the attack, body and decay through the same queue as live play.
use super::{Cue, RATE, Score, Theme, isolated, power, resonance};

#[test]
fn passing_through_the_middle_never_flips_the_bell_tail() {
    let bell = |pan| {
        let mut score = Score::new();
        score.solo(true);
        score.play(Cue::Answer, 0.94, pan);
        let mut frames = vec![0.; 2 * RATE as usize / 3];
        score.mix(0., 0., 0., &mut frames);
        frames
    };
    let center = bell(0.);
    let original = center.iter().map(|v| v * v).sum::<f32>();
    for side in [-1., 1.] {
        // One pan step either side of centre. Include the delayed
        // modes and the reflected sound in the comparison.
        let near = bell(side / 127.);
        let difference = near
            .iter()
            .zip(&center)
            .map(|(a, b)| (a - b).powi(2))
            .sum::<f32>();
        assert!(
            difference < original * 0.000_5,
            "pan step changed {:.2}% of energy",
            100. * difference / original
        );
        let wide = bell(side * 0.8);
        let energy = |ear| wide.iter().skip(ear).step_by(2).map(|x| x * x).sum::<f32>();
        let near_ear = usize::from(side > 0.);
        assert!(energy(near_ear) > 3. * energy(1 - near_ear));
    }
}

#[test]
fn a_graze_rattles_against_dive_wind_but_only_a_ring_sustains() {
    let render = |cue| {
        let mut score = Score::new();
        score.theme(Theme::Charge);
        let mut buffer = vec![0.; RATE as usize / 2];
        score.mix(23., -15., 1., &mut buffer);
        if let Some(cue) = cue {
            score.play(cue, 0.84, 0.2);
        }
        // The last group's arrival is what confirms a graze.
        score.play(Cue::WingHome, 0.99, 0.);
        score.mix(23., -15., 1., &mut buffer);
        buffer
            .chunks_exact(2)
            .map(|v| (v[0] + v[1]) * 0.5)
            .collect::<Vec<_>>()
    };
    let wings = render(None);
    let graze = render(Some(Cue::Graze));
    let loose = power(&graze, 55, 90) / power(&wings, 55, 90);
    assert!(loose > 2., "second rattle over wind {loose}");
    let bell = isolated(Cue::Answer);
    let brush = isolated(Cue::Graze);
    let low = resonance(&bell, 110., 10, 90);
    assert!(low > 0.000_45, "missing low bronze body {low}");
    assert!(power(&bell, 180, 240) > 60. * power(&brush, 180, 240));
}

#[test]
fn a_chip_and_a_break_share_porcelain_but_only_the_break_scatters() {
    let chip = isolated(Cue::Stumble);
    let split = isolated(Cue::Crack);
    for cue in [&chip, &split] {
        let glaze = resonance(cue, 1174., 1, 51);
        assert!(glaze > 0.000_2, "missing porcelain onset {glaze}");
    }
    let pull = power(&split, 380, 465);
    let catch = power(&split, 745, 840);
    assert!(
        pull > 0.000_2 && catch > 0.000_025,
        "split {pull}, catch {catch}"
    );
    assert!(power(&chip, 380, 465) < pull * 0.001);
}

#[test]
fn the_rescue_has_one_fast_sleeve_and_the_same_sustained_bell() {
    let sleeve = isolated(Cue::Strike);
    assert!(power(&sleeve, 0, 8) > power(&sleeve, 8, 38));
    let mut rescue = Score::new();
    rescue.solo(true);
    rescue.play(Cue::Strike, 0.92, 0.);
    rescue.play(Cue::Answer, 1., 0.);
    let mut frames = vec![0.; RATE as usize];
    rescue.mix(0., 0., 0., &mut frames);
    let bronze = isolated(Cue::Answer);
    let extra: Vec<_> = frames
        .chunks_exact(2)
        .zip(&bronze)
        .map(|(ears, clean)| (ears[0] + ears[1]) * 0.5 - clean)
        .collect();
    assert!(power(&extra, 0, 10) > 0.001);
    assert!(power(&extra, 230, 320) < 0.001 * power(&bronze, 230, 320));
}

#[test]
fn the_fracture_leaves_room_for_shards_even_under_the_sweep() {
    let mut score = Score::new();
    score.solo(true);
    score.play(Cue::Pulse, 1., 0.);
    let mut frames = vec![0.; RATE as usize];
    score.mix(0., 0., 0., &mut frames[..4800]);
    score.play(Cue::Crack, 0.92, 0.);
    score.mix(0., 0., 0., &mut frames);
    let mono: Vec<_> = frames
        .chunks_exact(2)
        .map(|v| (v[0] + v[1]) * 0.5)
        .collect();
    let wave = resonance(&mono, 98., 290, 490);
    let piece = resonance(&mono, 1365., 392, 440);
    assert!(
        piece > wave * 3.,
        "last shard {piece} under old wave {wave}"
    );
}

#[test]
fn the_bronze_has_weight_and_a_bright_rim_after_the_first_click() {
    let bell = isolated(Cue::Answer);
    // The octave below the strike gives the first few cycles weight.
    // A bright rim must still cut through once the clapper has stopped.
    let hum = resonance(&bell, 110., 10, 80);
    let strike = resonance(&bell, 220., 10, 80);
    let edge: Vec<_> = bell.windows(2).map(|p| p[1] - p[0]).collect();
    let brightness = power(&edge, 40, 100) / power(&bell, 40, 100);
    assert!(
        hum > 0.7 * strike && brightness > 0.02,
        "hum {hum}, strike {strike}, edge {brightness}"
    );
}

#[test]
fn a_loose_clapper_settles_in_three_knocks() {
    let brush = isolated(Cue::Graze);
    let last = power(&brush, 125, 150);
    let gap = power(&brush, 95, 120);
    assert!(last > gap * 2., "last {last}, gap {gap}");
}

#[test]
fn the_hoof_bites_as_soon_as_the_ox_stops() {
    let stop = isolated(Cue::Interrupt);
    let bite = power(&stop, 0, 12);
    assert!(bite > 0.000_4, "bite {bite}");
}

#[test]
fn an_immediate_rescue_cancels_the_remaining_rattle() {
    for elapsed_ms in [20, 95] {
        let mut score = Score::new();
        score.solo(true);
        let mut frames = vec![0.; 2 * (RATE as usize / 1000) * elapsed_ms];
        score.play(Cue::Graze, 1., 0.);
        score.mix(0., 0., 0., &mut frames);
        let pending = |score: &Score, cue| {
            score
                .mixer
                .voices
                .iter()
                .any(|v| v.cue() == Some(cue) && v.level() > 0. && v.delay() > 0)
        };
        assert!(pending(&score, Cue::Graze));
        score.play(Cue::WingHome, 0.99, 0.);
        score.play(Cue::Strike, 0.92, 0.);
        score.play(Cue::Answer, 1., 0.);
        score.mix(0., 0., 0., &mut [0.; 2]);
        assert!(!pending(&score, Cue::Graze));
        assert!(pending(&score, Cue::WingHome));
        assert!(pending(&score, Cue::Answer));
    }
}
