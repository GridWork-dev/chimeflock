//! Read the actual offscreen labels at the narrow end of the menu layout.
use super::{ARROW, Choice, Hud, Panel, Result, Session, Style, VALUE};
use crate::flight::input::Action;
use cf_gameplay::flight::{
    CHIMES, HZ,
    ceremony::Lesson,
    drill::{Answer, Phase, RESCUE},
    journey::{Place, Progress},
};
use winit::keyboard::KeyCode as Key;

// Read the first triangle of each displayed letter from the offscreen
// drawing. Exclude the second triangle, shadows, solids and whitespace.
pub(super) fn letters(hud: &Hud, band: std::ops::Range<f32>) -> String {
    use super::{CELL, H, W};
    hud.vertices
        .chunks_exact(3)
        .filter_map(|quad| {
            let ink = quad[0];
            let y = (1. - ink.p[1]) * hud.size.y * 0.5;
            if ink.edge[3] != 0
                || !band.contains(&y)
                || ink.rgba[3] != 255
                || ink.uv[0] >= quad[1].uv[0]
            {
                return None;
            }
            assert!(quad.iter().all(|v| v.p[0].abs() <= 1.));
            let col = (ink.uv[0] * W as f32).round() as usize / CELL;
            let row = (ink.uv[1] * H as f32).round() as usize / CELL;
            Some(char::from(32 + ((row * 16 + col) % 96) as u8))
        })
        .collect()
}

fn draw(hud: &mut Hud, s: &mut Session) {
    let (p, v) = s.advance(0., 4. / 3., |_, _, _| {});
    hud.draw(s, p, v, false, !s.audio_available);
}

#[test]
fn both_runs_and_inspection_show_notices_without_the_hint_strip() -> Result<()> {
    let mut hud = Hud::new()?;
    for place in [Some(Place::Street), Some(Place::Canal), None] {
        let mut s = Session::default();
        s.options.guidance = crate::flight::guidance::Level::Light;
        if let Some(p) = place {
            s.start_run(p);
        } else {
            s.key(Key::KeyI, true);
        }
        s.tell("Use the arrow keys to look around");
        draw(&mut hud, &mut s);
        assert!(letters(&hud, 550. ..700.).contains("Usethearrowkeystolookaround"));
        s.key(Key::KeyM, true);
        draw(&mut hud, &mut s);
        let msg = letters(&hud, 0. ..720.);
        assert_eq!(msg.matches("Soundoff").count(), 1, "{msg}");
        s.tell("Use the arrow keys to look around");
        draw(&mut hud, &mut s);
        assert!(letters(&hud, 0. ..130.).contains("Soundoff"));
        s.key(Key::KeyM, true);
        draw(&mut hud, &mut s);
        assert!(letters(&hud, 550. ..700.).contains("Soundon"));
        s.hidden = true;
        draw(&mut hud, &mut s);
        assert!(hud.vertices.is_empty());
    }
    Ok(())
}

#[test]
fn menus_without_an_audio_row_show_mute_next_to_the_heading() -> Result<()> {
    let mut hud = Hud::new()?;
    let mut s = Session::default();
    s.front();
    s.options.steady = true;
    for panel in [
        Panel::First,
        Panel::Title,
        Panel::Square,
        Panel::Journey,
        Panel::Pass,
        Panel::Finish,
        Panel::Runs,
        Panel::Trial,
        Panel::Pad,
        Panel::Keys,
        Panel::Picture,
        Panel::Styles,
        Panel::Replace,
        Panel::Broken,
    ] {
        s.panel = panel;
        s.key(Key::KeyM, true);
        draw(&mut hud, &mut s);
        let words = letters(&hud, 0. ..126.);
        assert!(words.contains("Soundoff"), "{panel:?} {words}");
        s.key(Key::KeyM, true);
        draw(&mut hud, &mut s);
        assert!(!letters(&hud, 0. ..126.).contains("Soundoff"));
    }
    Ok(())
}

#[test]
fn no_output_device_removes_both_chevrons_from_the_sound_row() -> Result<()> {
    let mut hud = Hud::new()?;
    let mut s = Session::default();
    for panel in [
        Panel::Controls,
        Panel::Sound,
        #[cfg(feature = "dev-viewer")]
        Panel::Listen,
    ] {
        s.panel = panel;
        let row = panel
            .rows()
            .iter()
            .position(|c| *c == Choice::Audio)
            .ok_or("Missing Sound")?;
        s.menu = Some(row);
        for live in [true, false] {
            s.audio_available = live;
            draw(&mut hud, &mut s);
            let y = hud.row_center(panel, row);
            let label = letters(&hud, y - 21. ..y + 13.);
            assert_eq!(label.contains("Unavailable"), !live);
            for x in [VALUE - ARROW, VALUE + ARROW] {
                let found = hud.vertices.iter().any(|v| {
                    let px = (1. + v.p[0]) * 0.5 * hud.size.x;
                    let py = (1. - v.p[1]) * 0.5 * hud.size.y;
                    (px - x).abs() < 6.
                        && (py - y).abs() < 8.
                        && v.edge[3] == 1
                        && v.uv[1].abs() <= 3.1
                });
                assert_eq!(found, live, "{panel:?} {label}");
            }
        }
    }
    Ok(())
}

#[cfg(feature = "dev-viewer")]
#[test]
fn first_study_names_the_clip_it_will_play() -> Result<()> {
    let mut hud = Hud::new()?;
    let mut s = Session::default();
    s.key(Key::KeyI, true);
    s.key(Key::Tab, true);
    for pad in [false, true] {
        s.pad = pad;
        draw(&mut hud, &mut s);
        let keys = letters(&hud, 660. ..720.);
        assert!(
            keys.contains(if pad { "APlayslip" } else { "SpacePlayslip" }),
            "{keys}"
        );
    }
    s.key(Key::Space, true);
    draw(&mut hud, &mut s);
    assert!(letters(&hud, 604. ..720.).contains("SpacePause"));
    Ok(())
}

#[test]
fn reserved_buttons_receive_feedback() -> Result<()> {
    let mut hud = Hud::new()?;
    let mut s = Session::default();
    s.pause(true);
    s.panel = Panel::Pad;
    s.binding = Some(1);
    s.reserved = true;
    draw(&mut hud, &mut s);
    assert!(letters(&hud, 635. ..710.).contains("Buttonunavailable"));
    Ok(())
}

#[test]
fn carry_releases_the_held_mouse_instead_of_an_unrelated_key() -> Result<()> {
    let mut hud = Hud::new()?;
    let mut s = Session::default();
    s.compare(Style::Carry);
    s.queue(Action::RightMouse(true), 0.);
    for _ in 0..360 {
        let (p, v) = s.advance(1. / f64::from(HZ), 4. / 3., |_, _, _| {});
        if s.night
            .as_ref()
            .and_then(|n| n.ox.as_ref())
            .is_some_and(|o| o.release_now())
        {
            hud.draw(&s, p, v, true, false);
            let center = letters(&hud, 150. ..600.);
            assert!(center.contains("ReleaseRecall"), "{center}");
            assert!(!center.contains("Shift"));
            return Ok(());
        }
    }
    Err("No Carry call prompt".into())
}

#[test]
fn saved_notice_and_first_controls_survive_a_tailor_line() -> Result<()> {
    let mut hud = Hud::new()?;
    let mut s = Session::default();
    s.resume_journey(Progress::default());
    s.night.as_mut().ok_or("Missing Aviary")?.age = 1.;
    s.idle = 3.;
    s.saved = 1.;
    s.tell("The first night");
    for pad in [false, true] {
        s.pad = pad;
        draw(&mut hud, &mut s);
        let words = letters(&hud, 0. ..720.);
        assert!(words.contains("Checkpointsaved"), "{words}");
        assert!(
            words.contains(if pad { "StartMenu" } else { "Clicktolook" }),
            "{words}"
        );
        assert!(words.contains("Thefirstnight"));
    }
    s.save_note = Some("Cannot save");
    s.options.guidance = crate::flight::guidance::Level::Light;
    draw(&mut hud, &mut s);
    let words = letters(&hud, 0. ..720.);
    assert!(words.contains("Cannotsave"));
    assert!(!words.contains("Checkpointsaved") && !words.contains("StartMenu"));
    Ok(())
}

#[test]
fn the_journal_no_longer_sends_a_collected_toy_or_finished_colony_home() -> Result<()> {
    let mut hud = Hud::new()?;
    for (place, absent) in [
        (Place::Street, "Lowleftforthetoy"),
        (Place::Garden, "Bringthebeetleshome"),
    ] {
        let mut s = Session::default();
        s.resume_journey(Progress {
            place,
            fitted: true,
            through: true,
            toy: true,
            wins: 1,
            lesson: Lesson::Final,
            trusted: true,
            finished: true,
            ..Progress::default()
        });
        s.pause(true);
        draw(&mut hud, &mut s);
        let words = letters(&hud, 55. ..180.);
        assert!(!words.contains(absent), "{words}");
    }
    Ok(())
}

#[test]
fn the_pause_menu_waits_for_the_bow_before_advertising_retry() -> Result<()> {
    let mut hud = Hud::new()?;
    let mut s = Session::default();
    s.resume_journey(Progress {
        place: Place::Square,
        fitted: true,
        through: true,
        lesson: Lesson::Final,
        ..Progress::default()
    });
    s.pause(true);
    s.menu = s
        .panel
        .rows()
        .iter()
        .position(|item| *item == Choice::Reset);
    draw(&mut hud, &mut s);
    let row = hud.row_center(s.panel, s.menu.ok_or("Missing Retry")?);
    let labels = |h: &Hud| letters(h, row - 21. ..row + 8.);
    assert!(labels(&hud).contains("RetrycheckpointR"));
    s.night
        .as_mut()
        .and_then(|n| n.ox.as_mut())
        .ok_or("No Ox")?
        .phase = cf_gameplay::flight::ceremony::Phase::Bow;
    draw(&mut hud, &mut s);
    assert!(
        !labels(&hud).contains("RetrycheckpointR"),
        "{}",
        labels(&hud)
    );
    assert!(letters(&hud, 630. ..700.).contains("Resumetofinish"));
    Ok(())
}

#[test]
fn unavailable_sound_leaves_a_gap_after_the_longest_chapter_heading() -> Result<()> {
    let mut hud = Hud::new()?;
    let mut s = Session::default();
    s.resume_journey(Progress::default());
    s.pause(true);
    s.audio_available = false;
    draw(&mut hud, &mut s);
    let heading = "O P E N I N G   C H A P T E R     /     P A U S E D";
    let end = super::LEFT + 29. + hud.width(heading, 13., false);
    let left = hud
        .vertices
        .iter()
        .filter(|v| {
            v.rgba[..3] == super::SOFT.to_be_bytes()[1..]
                && v.rgba[3] == 255
                && (1. - v.p[1]) * hud.size.y * 0.5 < 80.
        })
        .map(|v| (1. + v.p[0]) * hud.size.x * 0.5)
        .reduce(f32::min)
        .ok_or("No sound status")?;
    assert!(
        left - end > 20.,
        "Heading and audio status too close, {} px",
        left - end
    );
    Ok(())
}

#[test]
fn a_test_flight_keeps_its_style_prompt_while_a_feint_is_possible() -> Result<()> {
    let mut hud = Hud::new()?;
    for (style, expected) in [
        (Style::Carry, "Surgeandrecall"),
        (Style::Wingbeat, "ShiftWingbeat"),
    ] {
        let mut s = Session::default();
        s.compare(style);
        s.key(Key::ShiftLeft, true);
        let (p, v) = s.advance(0.08, 4. / 3., |_, _, _| {});
        assert!(s.game.slipping());
        assert!(
            s.night
                .as_ref()
                .and_then(|n| n.ox.as_ref())
                .is_some_and(|o| o.taking_bait())
        );
        hud.draw(&s, p, v, true, false);
        let labels = letters(&hud, 560. ..720.);
        assert!(labels.contains(expected), "{style:?}: {labels}");
        assert!(!labels.contains("Feintlow"));
    }
    Ok(())
}

#[test]
fn titles_offer_a_clear_first_step_and_separate_real_controls() -> Result<()> {
    let mut h = Hud::new()?;
    let mut s = Session::welcome(Default::default(), None);
    draw(&mut h, &mut s);
    let text = letters(&h, 0. ..720.);
    assert_eq!(
        text.contains("Sceneviewer"),
        cfg!(feature = "dev-viewer"),
        "{text}"
    );
    for label in ["Newgame", "Practice", "Settings"] {
        assert!(text.contains(label), "{text}");
    }
    for page in [
        Panel::First,
        Panel::Title,
        Panel::Journey,
        Panel::Settings,
        Panel::Practice,
        Panel::Keys,
        #[cfg(feature = "dev-viewer")]
        Panel::Listen,
        Panel::Controls,
        Panel::Sound,
        Panel::Replace,
        Panel::Broken,
    ] {
        for idx in 1..page.rows().len() {
            let middle = (h.row_center(page, idx - 1) + h.row_center(page, idx)) * 0.5;
            let uv = glam::vec2(super::LEFT + 80., middle) / h.size;
            assert_eq!(h.menu_at(page, uv), None, "gap {idx} on {page:?}");
        }
    }
    Ok(())
}

#[test]
fn late_adventures_show_the_correct_chapter_and_saved_location() -> Result<()> {
    let mut h = Hud::new()?;
    let mut s = Session::default();
    s.checkpoint = Some(Progress {
        place: Place::Opera,
        finished: true,
        ..Default::default()
    });
    s.front();
    draw(&mut h, &mut s);
    let words = letters(&h, 0. ..720.);
    assert!(words.contains("THESECONDOUTING"), "{words}");
    assert!(words.contains("ContinueDrownedOpera"), "{words}");
    s.key(Key::Digit1, true);
    s.pause(true);
    draw(&mut h, &mut s);
    let words = letters(&h, 0. ..720.);
    assert!(
        words.contains("ContinueDrownedOpera") && !words.contains("firstnight"),
        "{words}"
    );
    Ok(())
}

#[test]
fn bell_practice_teaches_the_current_action_and_respects_quiet_controls() -> Result<()> {
    let mut h = Hud::new()?;
    let mut s = Session::default();
    s.key(Key::Digit2, true);
    draw(&mut h, &mut s);
    let words = letters(&h, 0. ..720.);
    assert!(
        words.contains("Flypastthelitbell") && words.contains("Taptofly"),
        "{words}"
    );
    assert!(
        !words.contains("Rescuegraze") && !words.contains("Recall"),
        "{words}"
    );
    assert_eq!(letters(&h, 640. ..720.), "ShiftTaptoflyorholdforspeed");
    for stale in ["Menu", "Retry", "Freeflight"] {
        assert!(!words.contains(stale), "{words}");
    }
    s.options.guidance = crate::flight::guidance::Level::Light;
    draw(&mut h, &mut s);
    let quiet = letters(&h, 0. ..720.);
    assert!(
        !quiet.contains("EscMenu") && !quiet.contains("Retry"),
        "{quiet}"
    );
    assert!(quiet.contains("Rings") && quiet.contains("Flypastthelitbell"));
    Ok(())
}

fn exercise_step(s: &mut Session) {
    s.advance(1. / f64::from(HZ), 4. / 3., |_, _, _| {});
}

fn practice_bar(hud: &Hud) -> Option<u32> {
    hud.vertices.chunks_exact(6).find_map(|quad| {
        let [r, g, b, alpha] = quad[0].rgba;
        let x = (1. + quad[0].p[0]) * hud.size.x * 0.5;
        let y = (1. - quad[0].p[1]) * hud.size.y * 0.5;
        (alpha == 255 && (x - 37.).abs() < 0.01 && (y - 93.).abs() < 0.01)
            .then(|| u32::from_be_bytes([0, r, g, b]))
    })
}

#[test]
fn practice_call_waits_for_a_line_and_leads_to_a_real_interrupt() -> Result<()> {
    let mut h = Hud::new()?;
    for wind in [0, 60] {
        let mut s = Session::default();
        s.key(Key::Digit2, true);
        s.key(Key::KeyW, true);
        s.key(Key::ShiftLeft, true);
        for _ in 0..wind {
            exercise_step(&mut s);
        }
        if wind > 0 {
            draw(&mut h, &mut s);
            assert_eq!(letters(&h, 640. ..720.), "ShiftReleasetolaunch");
        }
        s.key(Key::ShiftLeft, false);
        let mut lined_up = false;
        let mut invited = false;
        for tick in 1..=120 {
            exercise_step(&mut s);
            draw(&mut h, &mut s);
            let title = letters(&h, 0. ..115.);
            let strip = letters(&h, 640. ..720.);
            let d = &s.practice.as_ref().ok_or("Lost practice")?.drill;
            if s.game.opening() || !d.is_set_up(s.game.pose) {
                assert!(title.contains("flockroomtotrail"), "{tick} {title}");
                assert!(!strip.contains("Recall"), "{tick} {strip}");
            } else if strip.contains("Recall") {
                assert!(
                    lined_up && title.contains("Recallthroughthebell"),
                    "{tick} {title}"
                );
                assert_eq!(strip, format!("Rightclick/{}Recall", s.keys.recall_key().1));
                assert_eq!(practice_bar(&h), Some(super::paper::JADE));
                invited = true;
                break;
            } else {
                assert_eq!(practice_bar(&h), Some(super::GOLD));
                lined_up |= title.contains("Flypastthelitbell");
            }
        }
        assert!(invited, "No call after {wind} ticks of wind-up");
        // A short reaction after the cue must still play the actual bell.
        for _ in 0..15 {
            exercise_step(&mut s);
        }
        s.key(s.keys.recall_key().0, true);
        let mut provisional = false;
        for _ in 0..90 {
            exercise_step(&mut s);
            draw(&mut h, &mut s);
            let text = letters(&h, 0. ..720.);
            assert!(
                !text.contains("Recall") && !text.contains("Landearly"),
                "{text}"
            );
            let d = &s.practice.as_ref().ok_or("Lost practice")?.drill;
            if d.can_interrupt() {
                assert!(text.contains("Stayaloft"), "{text}");
                provisional = true;
            }
        }
        assert!(provisional);
        assert_eq!(s.practice.as_ref().map(|p| p.interrupts), Some(1));
        assert!(letters(&h, 0. ..115.).contains("TheOxbows"));
    }
    Ok(())
}

#[test]
fn practice_does_not_offer_a_second_call_or_a_call_across_an_empty_lane() -> Result<()> {
    let mut h = Hud::new()?;
    let mut s = Session::default();
    s.key(Key::Digit2, true);
    s.key(Key::ShiftLeft, true);
    s.key(Key::ShiftLeft, false);
    exercise_step(&mut s);
    s.key(s.keys.recall_key().0, true);
    exercise_step(&mut s);
    assert!(s.game.opening() && !s.gesture.flying());
    draw(&mut h, &mut s);
    assert_eq!(letters(&h, 640. ..720.), "WASDSteerthereturn");

    s.key(s.keys.recall_key().0, false);
    s.key(Key::KeyR, true);
    s.camera.yaw = std::f32::consts::PI;
    s.key(Key::KeyW, true);
    s.key(Key::ShiftLeft, true);
    s.key(Key::ShiftLeft, false);
    // Turn away, before the steps on the far side stop the mask.
    for _ in 0..40 {
        exercise_step(&mut s);
    }
    assert!(
        s.practice
            .as_ref()
            .ok_or("Lost practice")?
            .drill
            .is_set_up(s.game.pose)
    );
    draw(&mut h, &mut s);
    assert_eq!(letters(&h, 640. ..720.), "TabFacebell");
    assert!(!letters(&h, 0. ..720.).contains("Recall"));
    Ok(())
}

#[test]
fn practice_jump_prompt_leaves_time_to_clear_the_wave_from_the_start() -> Result<()> {
    let mut h = Hud::new()?;
    let mut s = Session::default();
    s.key(Key::Digit2, true);
    let mut jumped = false;
    for _ in 0..850 {
        exercise_step(&mut s);
        let d = &s.practice.as_ref().ok_or("Lost practice")?.drill;
        if d.phase == Phase::Recover {
            break;
        }
        if d.phase == Phase::Pulse {
            assert!(!d.hit, "The jump landed before the wave arrived");
            draw(&mut h, &mut s);
            if letters(&h, 640. ..720.).contains("Jumpthewave") {
                assert!(!jumped);
                for _ in 0..20 {
                    exercise_step(&mut s);
                }
                s.key(Key::Space, true);
                jumped = true;
            }
        }
    }
    assert!(jumped && letters(&h, 0. ..115.).contains("Watchtheothershoulder"));
    Ok(())
}

#[test]
fn practice_strike_follows_the_live_sleeve_even_between_redraws() -> Result<()> {
    let mut h = Hud::new()?;
    let mut s = Session::default();
    s.key(Key::Digit2, true);
    let d = &mut s.practice.as_mut().ok_or("Lost practice")?.drill;
    d.phase = Phase::Pulse;
    d.answer = Answer::Loose;
    d.loose = RESCUE;
    let bell = d.target(s.game.pose.time);
    let (mut p, v) = s.advance(0., 4. / 3., |_, _, _| {});
    let at = |offset| {
        bell - glam::Vec3::Y * 1.16
            + glam::Vec3::Z * (cf_gameplay::flight::ceremony::REACH + offset)
    };
    for sign in [-1., 1.] {
        s.game.pose.feet = at(sign * 0.02);
        p.feet = at(-sign * 0.02);
        h.draw(&s, p, v, true, false);
        let title = letters(&h, 0. ..115.);
        let strip = letters(&h, 640. ..720.);
        let middle = letters(&h, 115. ..640.);
        // The meter holds still. The heading stays true for the stage and
        // the key moves beside the mask in reach, never into the strip.
        let heading = if sign < 0. {
            "Catchtheloosebell"
        } else {
            "Closeinontheloosebell"
        };
        assert!(title.contains(heading), "{title}");
        assert_eq!(practice_bar(&h), Some(super::paper::CORAL));
        assert!(!strip.contains("Strike"), "{strip}");
        assert_eq!(middle.contains("Strike"), sign < 0., "{middle}");
        assert!(
            !strip.contains("wave") && !strip.contains("Recall"),
            "{strip}"
        );
        // With the mask off screen the key falls back to the strip, on the
        // same onset.
        let away = crate::flight::camera::View {
            aim: v.eye * 2. - v.aim,
            ..v
        };
        h.draw(&s, p, away, true, false);
        let strip = letters(&h, 640. ..720.);
        assert_eq!(strip.contains("Strikenow"), sign < 0., "{strip}");
        assert!(!letters(&h, 115. ..640.).contains("Strike"));
    }
    s.options.guidance = crate::flight::guidance::Level::Off;
    draw(&mut h, &mut s);
    assert!(letters(&h, 640. ..720.).is_empty());
    assert!(letters(&h, 0. ..115.).contains("Closeinontheloosebell"));
    Ok(())
}

#[test]
fn free_flight_keeps_the_sixth_chime_complete_through_idle_and_restart() -> Result<()> {
    let mut h = Hud::new()?;
    let mut s = Session::default();
    s.key(Key::Digit1, true);
    s.game.chimes = (1 << CHIMES.len()) - 1;
    for (pad, binding) in [(false, "RRestart"), (true, "SelectRestart")] {
        s.pad = pad;
        for (idle, resonance) in [(0., 1.), (4., 0.)] {
            s.idle = idle;
            s.game.resonance = resonance;
            draw(&mut h, &mut s);
            let words = letters(&h, 0. ..720.);
            assert!(words.contains("Allsixchimesring"), "{words}");
            for stale in ["Facechime", "flythrough", "Flythrough", "Menu"] {
                assert!(!words.contains(stale), "{words}");
            }
            assert!(words.contains(binding), "{words}");
        }
    }
    s.options.guidance = crate::flight::guidance::Level::Light;
    draw(&mut h, &mut s);
    assert!(letters(&h, 0. ..115.).contains("Allsixchimesring"));
    assert!(letters(&h, 640. ..720.).is_empty());
    s.options.guidance = crate::flight::guidance::Level::Full;
    s.key(Key::ShiftLeft, true);
    s.key(Key::ShiftLeft, false);
    exercise_step(&mut s);
    draw(&mut h, &mut s);
    let moving = letters(&h, 0. ..720.);
    assert!(
        !moving.contains("Restart") && !moving.contains("Menu"),
        "{moving}"
    );
    s.key(Key::KeyR, true);
    draw(&mut h, &mut s);
    assert_eq!(s.game.chimes, 0);
    assert!(letters(&h, 640. ..720.).contains("Facechime"));
    Ok(())
}

#[test]
fn on_foot_in_free_flight_only_relevant_buttons_are_visible() -> Result<()> {
    let mut h = Hud::new()?;
    let mut s = Session::default();
    s.key(Key::Digit1, true);
    for pad in [false, true] {
        s.pad = pad;
        draw(&mut h, &mut s);
        let line = letters(&h, 610. ..720.);
        assert!(
            line.contains("Taptofly") && line.contains("Facechime"),
            "{line}"
        );
        assert!(
            !line.contains("Recall") && !line.contains("Climb"),
            "{line}"
        );
    }
    Ok(())
}

#[test]
fn the_steering_choice_explains_the_effect_of_the_selection() -> Result<()> {
    let mut h = Hud::new()?;
    let mut s = Session::welcome(Default::default(), None);
    s.panel = Panel::Controls;
    s.menu = s.panel.rows().iter().position(|&c| c == Choice::Pilot);
    for (free, word) in [(false, "whereyoulook"), (true, "heightseparately")] {
        s.records.free_look = free;
        draw(&mut h, &mut s);
        let text = letters(&h, 500. ..635.);
        assert!(text.contains(word), "{word} missing from {text}");
    }
    Ok(())
}

#[test]
fn the_controls_card_lists_only_actions_that_the_current_activity_accepts() -> Result<()> {
    let mut hud = Hud::new()?;
    let mut s = Session::default();
    for activity in ["free", "roofs", "water", "bell", "compare", "journey"] {
        match activity {
            "roofs" => s.start_run(Place::Street),
            "water" => s.start_run(Place::Canal),
            "bell" => {
                s = Session::default();
                s.key(Key::Digit2, true);
            }
            "compare" => s.compare(Style::Launch),
            "journey" => s.resume_journey(Default::default()),
            _ => {}
        }
        s.pause(true);
        s.panel = Panel::Controls;
        s.menu = Some(0);
        for pad in [true, false] {
            s.pad = pad;
            draw(&mut hud, &mut s);
            let words = letters(&hud, 288. ..637.);
            assert!(
                words.contains("Facemarker") && words.contains("Landearly"),
                "{words}"
            );
            assert_eq!(
                words.contains("invite"),
                activity == "journey",
                "{activity} {words}"
            );
            assert_eq!(
                words.contains("Feint") || words.contains("feint"),
                matches!(activity, "compare" | "journey"),
                "{activity} {words}"
            );
            assert_eq!(
                words.contains("Rescuegraze"),
                activity == "bell",
                "{activity} {words}"
            );
        }
    }
    Ok(())
}
