use super::{Hud, Session, Subject};
use crate::flight::{Result, hud::feedback::letters};
use winit::keyboard::KeyCode as Key;

fn draw(hud: &mut Hud, s: &mut Session, aspect: f32) -> String {
    let (p, v) = s.advance(0., aspect, |_, _, _| {});
    hud.draw(s, p, v, false, !s.audio_available);
    letters(hud, 0. ..hud.size.y)
}

#[test]
fn the_sound_switch_names_its_scope_and_the_scene_names_its_audio() -> Result<()> {
    let mut hud = Hud::new()?;
    let mut s = Session::default();
    s.key(Key::KeyI, true);
    for aspect in [4. / 3., 16. / 9., 21. / 9.] {
        for (scene, audio) in [
            (Subject::Moment, "Silentstudy"),
            (Subject::Motion, "Silentstudy"),
            (Subject::Opera, "Soundfollowsthepilot"),
        ] {
            s.inspect.as_mut().ok_or("No viewer")?.select(scene);
            for (enabled, muted, state) in [
                (true, false, "Soundon"),
                (true, true, "Soundoff"),
                (false, true, "Noaudio"),
                (false, false, "Noaudio"),
            ] {
                s.audio_available = enabled;
                s.options.muted = muted;
                let labels = draw(&mut hud, &mut s, aspect);
                assert!(
                    labels.contains("Allmodes") && labels.contains(state),
                    "{labels}"
                );
                assert!(labels.contains(audio), "{labels}");
            }
        }
    }
    Ok(())
}

#[test]
fn empty_search_has_a_live_way_out_on_keyboard_and_pad() -> Result<()> {
    use gilrs::Button as Pad;
    let mut hud = Hud::new()?;
    let mut s = Session::default();
    s.key(Key::KeyI, true);
    s.key(Key::Slash, true);
    s.search_text("no match here");
    let keyboard = draw(&mut hud, &mut s, 4. / 3.);
    assert!(
        keyboard.contains("EscClear") && !keyboard.contains("EnterView"),
        "{keyboard}"
    );
    assert!(!keyboard.contains("ExitI") && !keyboard.contains("SpacePlay"));
    s.pad = true;
    s.gallery_pad(Pad::DPadDown);
    let pad = draw(&mut hud, &mut s, 4. / 3.);
    assert!(pad.contains("AClear") && !pad.contains("AView"), "{pad}");
    s.gallery_pad(Pad::South);
    assert!(s.gallery.open && !s.searching() && !s.gallery.results().is_empty());
    assert_eq!(s.inspect.as_ref().map(|i| i.subject), Some(Subject::Moment));
    Ok(())
}

#[test]
fn pad_start_controls_playback_with_the_index_open() -> Result<()> {
    let mut hud = Hud::new()?;
    let mut s = Session::default();
    s.key(Key::KeyI, true);
    s.pad = true;
    for action in ["StartPlayslip", "StartPause", "StartPlay"] {
        let labels = draw(&mut hud, &mut s, 4. / 3.);
        assert!(labels.contains(action), "{labels}");
        s.gallery_pad(gilrs::Button::Start);
    }
    Ok(())
}

#[test]
fn bell_replay_calls_out_each_take_including_after_a_seek() -> Result<()> {
    let mut hud = Hud::new()?;
    let mut s = Session::default();
    s.key(Key::KeyI, true);
    s.inspect
        .as_mut()
        .ok_or("Missing viewer")?
        .select(Subject::BellPractice);
    for (tick, take) in [
        (0, "1/3"),
        (720, "1/3"),
        (721, "2/3"),
        (2160, "3/3"),
        (1440, "2/3"),
    ] {
        s.inspect.as_mut().ok_or("Missing viewer")?.seek(tick);
        let labels = draw(&mut hud, &mut s, 4. / 3.);
        assert!(labels.contains(&format!("Take{take}")), "{tick} {labels}");
    }
    Ok(())
}

#[test]
fn live_stage_cues_stay_in_gold_after_seeking_the_opera_replays() -> Result<()> {
    let mut hud = Hud::new()?;
    let mut s = Session::default();
    s.key(Key::KeyI, true);
    for (subject, tick) in [
        (Subject::RainGallery, 230),
        (Subject::SilkSpider, 470),
        (Subject::MovingSeam, 501),
        (Subject::MovingSeam, 1110),
        (Subject::Encore, 660),
    ] {
        let i = s.inspect.as_mut().ok_or("Missing viewer")?;
        i.select(subject);
        i.seek(tick);
        let caption = i.caption();
        assert_ne!(caption, subject.blurb());
        draw(&mut hud, &mut s, 4. / 3.);
        hud.vertices
            .retain(|v| v.rgba[..3] == super::GOLD.to_be_bytes()[1..]);
        let deck = letters(&hud, 600. ..720.);
        assert!(
            deck.contains(&caption.replace(' ', "")),
            "{subject:?} missing {caption} from {deck}"
        );
    }
    Ok(())
}

#[test]
fn every_viewer_scene_keeps_its_caption_at_the_minimum_width() -> Result<()> {
    let mut hud = Hud::new()?;
    let mut s = Session::default();
    s.key(Key::KeyI, true);
    for subject in Subject::ALL {
        s.inspect.as_mut().ok_or("No scene")?.select(subject);
        for pad in [false, true] {
            s.pad = pad;
            for (open, typing) in [(false, false), (true, false), (true, true)] {
                s.gallery.open = open;
                s.gallery.typing = typing;
                draw(&mut hud, &mut s, 4. / 3.);
                let caption = s
                    .inspect
                    .as_ref()
                    .ok_or("No inspection")?
                    .caption()
                    .replace(' ', "");
                let deck = letters(&hud, 600. ..720.);
                assert!(
                    deck.contains(&caption),
                    "{subject:?} missing {caption} from {deck}"
                );
            }
        }
    }
    Ok(())
}

// A pad's recovery bindings and a long save warning take the most room from
// the caption's line. Neither may push a caption off the deck.
#[test]
fn pad_recovery_and_save_warnings_leave_every_caption_at_the_minimum_width() -> Result<()> {
    use gilrs::Button as Pad;
    const WARNING: &str = "Save folder unavailable. Progress is temporary.";
    let mut hud = Hud::new()?;
    let mut s = Session::default();
    s.key(Key::KeyI, true);
    s.key(Key::Slash, true);
    s.search_text("no match here");
    s.pad = true;
    s.gallery_pad(Pad::DPadDown);
    assert!(s.gallery.open && !s.searching() && s.gallery.results().is_empty());
    // A notice does not age at zero elapsed time, so draw the calm deck first.
    for warned in [false, true] {
        if warned {
            s.tell(WARNING);
        }
        for subject in Subject::ALL {
            s.inspect.as_mut().ok_or("No scene")?.select(subject);
            let timed = subject.last_tick().is_some();
            for playing in [false, true] {
                // The held pose has no playing state.
                if playing && !timed {
                    continue;
                }
                let study = s.inspect.as_mut().ok_or("No scene")?;
                study.playing = playing;
                let caption = study.caption().replace(' ', "");
                let labels = draw(&mut hud, &mut s, 4. / 3.);
                assert!(labels.contains("Nomatches"), "{subject:?} {labels}");
                let deck = letters(&hud, 600. ..720.);
                assert!(
                    deck.contains(&caption),
                    "{subject:?} playing={playing} warned={warned} missing {caption} from {deck}"
                );
                if warned {
                    assert!(
                        deck.contains(&WARNING.replace(' ', "")) && !deck.contains("AClearsearch"),
                        "{subject:?} {deck}"
                    );
                } else {
                    assert!(
                        deck.contains("D-padTabs")
                            && deck.contains("AClearsearch")
                            && !deck.contains("AView"),
                        "{subject:?} {deck}"
                    );
                }
                if !timed {
                    assert!(
                        deck.contains("StartPlayslip") && deck.contains("Heldpose"),
                        "{deck}"
                    );
                } else if !warned {
                    let action = if playing { "StartPause" } else { "StartPlay" };
                    assert!(deck.contains(action), "{subject:?} {deck}");
                }
            }
        }
    }
    Ok(())
}

#[test]
fn the_list_and_reflection_buttons_name_their_actual_actions() -> Result<()> {
    let mut hud = Hud::new()?;
    let mut s = Session::default();
    s.key(Key::KeyI, true);
    let buttons = draw(&mut hud, &mut s, 4. / 3.);
    assert!(
        buttons.contains("Hidelist") && buttons.contains("Reflections"),
        "{buttons}"
    );
    s.key(Key::Tab, true);
    assert!(draw(&mut hud, &mut s, 4. / 3.).contains("ScenesTab"));
    Ok(())
}

#[test]
fn a_lesson_names_the_way_back_without_taking_escape_from_search() -> Result<()> {
    let mut hud = Hud::new()?;
    let mut s = Session::default();
    s.resume_journey(Default::default());
    s.open_journal();
    for key in [Key::Digit5, Key::ArrowDown, Key::ArrowDown, Key::KeyV] {
        s.journal_key(key);
    }
    assert!(draw(&mut hud, &mut s, 4. / 3.).contains("BackEsc"));
    s.key(Key::Slash, true);
    let typing = draw(&mut hud, &mut s, 4. / 3.);
    assert!(
        !typing.contains("BackEsc") && typing.contains("EscDone"),
        "{typing}"
    );
    s.key(Key::Escape, true);
    assert!(s.inspect.is_some());
    s.key(Key::Escape, true);
    assert!(s.journal_open() && s.folio.row == 2);
    Ok(())
}
