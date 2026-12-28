//! Exercise the campaign's event routing and the device-free mixer together.
use super::{Cue, RATE, Score, Theme, isolated, power, resonance};
use crate::flight::session::{Session, emit};
use cf_gameplay::flight::{
    HZ, Input,
    ceremony::Lesson,
    journey::{Act, Chapter, Outing, Place, Progress, finale::DANCE_MARK},
};
use glam::Vec2;

fn perform(wait: f32, mut render: impl FnMut(&Session, &[(Cue, f32, f32)])) {
    let mut s = Session::default();
    s.resume_journey(Progress {
        place: Place::Square,
        fitted: true,
        through: true,
        wins: 2,
        lesson: Lesson::Final,
        trusted: true,
        finished: true,
        outing: Outing {
            chapter: Chapter::Home,
            ..Outing::default()
        },
        ..Progress::default()
    });
    s.game.pose.feet = DANCE_MARK.with_y(0.);
    let mut events = Vec::new();
    let mut heard = Vec::new();
    let mut themes = Vec::new();
    let mut finished = 0;
    for tick in 0..(HZ * 100.) as usize {
        let mut input = Input::default();
        let mut strike = false;
        if let Some(f) = s.night.as_ref().and_then(|n| n.finale) {
            match f.act {
                Act::Waiting => strike = f.age >= wait.max(4.2),
                Act::Steps if f.age >= wait.max(if f.round == 0 { 0.55 } else { 1.2 }) => {
                    input.movement = Vec2::Y * if f.round == 0 { -0.36 } else { 0.36 };
                }
                Act::Leap if f.age >= wait.max(0.35) => {
                    input.launch = s.game.grounded();
                    input.held = true;
                    input.hover = true;
                }
                Act::Air => {
                    input.held = f.age < wait.max(0.50);
                    input.hover = true;
                }
                _ => {}
            }
        } else {
            finished += 1;
            if finished > (HZ * 4.) as usize {
                break;
            }
        }
        events.clear();
        let mut play = |cue, gain, pan| events.push((cue, gain, pan));
        let flight = s.travel(input, strike, false, &mut play);
        emit(flight, &s.game, play);
        for &(cue, _, _) in &events {
            eprintln!("{:.3} {cue:?}", tick as f32 / HZ);
            if (Cue::DanceJoin as usize..=Cue::DanceEnd as usize).contains(&(cue as usize)) {
                heard.push(cue);
            }
        }
        if themes.last() != Some(&s.theme()) {
            themes.push(s.theme());
        }
        render(&s, &events);
    }
    use Cue::*;
    assert_eq!(
        heard,
        [
            DanceJoin,
            DanceFirst,
            DanceSecond,
            OxEcho,
            DanceLeap,
            DanceHome,
            DanceFirst,
            DanceSecond,
            SquareEcho,
            DanceLeap,
            DanceHome,
            DanceBow,
            DanceEnd,
        ]
    );
    assert_eq!(
        themes,
        [
            Theme::Gather,
            Theme::Dance,
            Theme::Chorus,
            Theme::Coda,
            Theme::Parade
        ]
    );
}

#[test]
fn every_dance_contact_reaches_the_score_once_even_with_long_waits() {
    for wait in [0., 10.] {
        perform(wait, |_, _| {});
    }
}

#[test]
fn the_sleeve_answers_with_three_rising_notes_in_mono() {
    let home = isolated(Cue::DanceHome);
    for (pitch, start) in [(370., 60), (494., 330), (659., 600)] {
        assert!(resonance(&home, pitch, start, start + 100) > 0.0006);
    }
}

#[test]
fn both_echoes_repeat_the_soles_and_only_the_second_adds_shells() {
    let echo = |cue| {
        let mut score = Score::new();
        score.solo(true);
        score.play(cue, 1., 0.);
        let mut frames = vec![0.; RATE as usize * 3];
        score.mix(0., 0., 0., &mut frames);
        frames
            .chunks_exact(2)
            .map(|p| (p[0] + p[1]) * 0.5)
            .collect::<Vec<_>>()
    };
    let ox = echo(Cue::OxEcho);
    let all = echo(Cue::SquareEcho);
    for at in [536, 1072] {
        for take in [&ox, &all] {
            assert!(power(take, at, at + 50) > 12. * power(take, at - 50, at));
        }
        let shell = |take: &[f32]| resonance(take, 1567., at + 48, at + 85);
        assert!(shell(&all) > 5. * shell(&ox));
    }
}

#[test]
fn an_arch_stops_the_answer_before_the_next_district() {
    for (theme, cue) in [
        (Theme::Dance, Cue::OxEcho),
        (Theme::Chorus, Cue::SquareEcho),
        (Theme::Coda, Cue::DanceBow),
    ] {
        let mut score = Score::new();
        score.theme(theme);
        score.play(cue, 1., 0.);
        score.mix(0., 0., 0., &mut [0.; 800]);
        let pending = |s: &Score| {
            s.mixer
                .voices
                .iter()
                .any(|v| v.level() > 0. && v.delay() > 0)
        };
        assert!(pending(&score));
        score.theme(Theme::Garden);
        score.mix(0., 0., 0., &mut [0.; 800]);
        assert!(!pending(&score), "{cue:?}");
    }
}

#[test]
fn the_sisters_enter_in_round_two_and_return_after_the_bells() {
    let song = |theme| {
        let mut score = Score::new();
        score.theme(theme);
        let mut frames = vec![0.; 6 * RATE as usize];
        score.mix(0., 0., 0., &mut frames);
        frames
            .chunks_exact(2)
            .map(|p| (p[0] + p[1]) * 0.5)
            .collect::<Vec<_>>()
    };
    let voice = |take: &[f32], start| resonance(take, 440., start, start + 180);
    let first = voice(&song(Theme::Dance), 160);
    let second = voice(&song(Theme::Chorus), 160);
    let bow = voice(&song(Theme::Coda), 2300);
    assert!(
        second > 0.00015 && second > 5. * first && bow > 0.00015,
        "{first} {second} {bow}"
    );
}

#[test]
#[ignore = "writes the two listening takes and isolated cues to target/finale-audio"]
fn render_last_dance() -> std::io::Result<()> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/finale-audio");
    std::fs::create_dir_all(&dir)?;
    let save = |name: &str, frames: &[f32]| {
        let size = frames.len() as u32 * 2;
        let mut bytes = b"RIFF".to_vec();
        bytes.extend((size + 36).to_le_bytes());
        bytes.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
        bytes.extend(RATE.to_le_bytes());
        bytes.extend((RATE * 4).to_le_bytes());
        bytes.extend(b"\x04\0\x10\0data");
        bytes.extend(size.to_le_bytes());
        for &sample in frames {
            assert!(sample.is_finite() && sample.abs() < 0.85);
            bytes.extend(((sample * 32767.).round() as i16).to_le_bytes());
        }
        std::fs::write(dir.join(format!("{name}.wav")), bytes)
    };
    for (name, wait) in [("dance", 0.), ("slow", 10.)] {
        let mut score = Score::new();
        let mut track = Vec::new();
        let mut buffer = [0.; 2 * RATE as usize / HZ as usize];
        perform(wait, |s, events| {
            for &(cue, gain, pan) in events {
                score.play(cue, gain, pan);
            }
            score.theme(s.theme());
            let p = s.game.pose;
            score.mix(p.velocity.length(), p.velocity.y, p.scatter, &mut buffer);
            track.extend(buffer);
        });
        // Only the recording ends here. Taper the last 50 ms of parade.
        for (i, frame) in track
            .rchunks_exact_mut(2)
            .take(RATE as usize / 20)
            .enumerate()
        {
            let gain = i as f32 * 20. / RATE as f32;
            frame[0] *= gain;
            frame[1] *= gain;
        }
        save(name, &track)?;
    }
    for &cue in &Cue::ALL[Cue::DanceJoin as usize..=Cue::DanceEnd as usize] {
        let mut score = Score::new();
        score.solo(true);
        score.play(cue, 1., 0.);
        let seconds = if cue == Cue::DanceBow { 6 } else { 2 };
        let mut frames = vec![0.; 2 * seconds * RATE as usize];
        score.mix(0., 0., 0., &mut frames);
        save(&format!("{cue:?}"), &frames)?;
    }
    Ok(())
}
