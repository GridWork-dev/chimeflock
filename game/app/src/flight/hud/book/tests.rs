use super::*;
use crate::flight::{Result, folio::extent, hud::feedback::letters};
use cf_gameplay::flight::{ceremony::Lesson, journey::Outing};
use winit::keyboard::KeyCode as Key;

fn book(place: Place, chapter: Chapter, pin: Lead) -> Session {
    told(place, chapter, false, pin)
}

fn told(place: Place, chapter: Chapter, danced: bool, pin: Lead) -> Session {
    let p = Progress {
        place,
        fitted: true,
        through: true,
        lesson: Lesson::Final,
        wins: 1,
        trusted: true,
        finished: true,
        outing: Outing {
            chapter,
            danced,
            pin,
            curve: true,
            ..Default::default()
        },
        ..Default::default()
    };
    assert!(p.valid());
    let mut s = Session::default();
    s.resume_journey(p);
    s.open_journal();
    s
}

fn read(hud: &mut Hud, s: &Session, aspect: f32) -> String {
    hud.size = extent(aspect);
    hud.vertices.clear();
    hud.book(s, false);
    assert!(hud.within_reserve());
    letters(hud, 0. ..hud.size.y)
}

#[test]
fn a_detour_has_one_pin_and_keeps_the_unfinished_promise_in_view() -> Result<()> {
    let mut h = Hud::new()?;
    for aspect in [4. / 3., 16. / 9.] {
        let mut s = book(Place::Aviary, Chapter::Audience, Lead::Song);
        for key in [Key::Digit1, Key::Digit2] {
            s.journal_key(key);
            let text = read(&mut h, &s, aspect);
            assert!(text.contains("TakethegreenarchtoSilkCanal."), "{text}");
            assert!(text.contains("bringthesistershome"), "{text}");
            assert!(
                text.contains("Here") && text.contains("TheAviary"),
                "{text}"
            );
            assert_eq!(s.checkpoint.map(|p| p.outing.pin), Some(Lead::Song));
        }
        s.journal_key(Key::Enter);
        assert_eq!(s.checkpoint.map(|p| p.outing.pin), Some(Lead::Story));
        s.journal_key(Key::Digit1);
        let map = read(&mut h, &s, aspect);
        assert!(map.contains("highloop"), "{map}");

        let mut s = told(Place::Canal, Chapter::Home, true, Lead::Story);
        for key in [Key::Digit1, Key::Digit2] {
            s.journal_key(key);
            let text = read(&mut h, &s, aspect);
            assert!(text.contains("Freetoroam"), "{text}");
            assert!(!text.contains("bringthesistershome") && !text.contains("Followstory"));
        }
    }
    Ok(())
}

#[test]
fn the_book_leads_to_the_dance_and_records_it_in_a_line_each() -> Result<()> {
    let mut h = Hud::new()?;
    for aspect in [4. / 3., 16. / 9.] {
        // On the map the flag, the goal and the next arch agree.
        let mut s = told(Place::Canal, Chapter::Home, false, Lead::Story);
        let map = read(&mut h, &s, aspect);
        for text in ["Tracked", "Onelastdance", "TakethenortharchtotheAviary."] {
            assert!(map.contains(text), "{text} missing from {map}");
        }
        s.journal_key(Key::Digit2);
        let page = read(&mut h, &s, aspect);
        assert!(
            page.contains("MAINSTORY") && page.contains("goldflag"),
            "{page}"
        );
        assert!(page.contains("Twovoiceshome"), "{page}");
        assert!(!page.contains("COMPLETE"), "{page}");
        // In the square itself the last step is the ring.
        let mut s = told(Place::Square, Chapter::Home, false, Lead::Story);
        for key in [Key::Digit1, Key::Digit2] {
            s.journal_key(key);
            let text = read(&mut h, &s, aspect);
            assert!(text.contains("litringinfrontoftheOx"), "{text}");
        }
        // A detour keeps the flag. The promise stays in view beside it.
        let mut s = told(Place::Canal, Chapter::Home, false, Lead::Song);
        s.journal_key(Key::Digit2);
        let detour = read(&mut h, &s, aspect);
        assert!(detour.contains("onelastdance."), "{detour}");
        // Afterwards the quest and the square each keep one line.
        let mut s = told(Place::Square, Chapter::Home, true, Lead::Story);
        let map = read(&mut h, &s, aspect);
        assert!(map.contains("Thewholesquaredancedhere."), "{map}");
        assert!(!map.contains("Tracked"), "{map}");
        s.journal_key(Key::Digit2);
        let page = read(&mut h, &s, aspect);
        for text in [
            "COMPLETE",
            "Apromisekept",
            "Thewholesquareknowsthetwostepsnow.",
        ] {
            assert!(page.contains(text), "{text} missing from {page}");
        }
    }
    Ok(())
}

#[test]
fn fitted_preview_and_wide_replay_labels_match_the_selected_move() -> Result<()> {
    let mut h = Hud::new()?;
    let mut s = book(Place::Aviary, Chapter::Audience, Lead::Story);
    for key in [Key::Digit3, Key::Digit4, Key::Digit5] {
        s.journal_key(key);
        let current = read(&mut h, &s, 4. / 3.);
        assert!(current.contains("Equipped"), "{current}");
        assert_eq!(
            current.contains("Watchmove"),
            cfg!(feature = "dev-viewer") && key == Key::Digit5
        );
        s.journal_key(Key::ArrowRight);
        let preview = read(&mut h, &s, 4. / 3.);
        assert!(
            preview.contains("Preview") && preview.contains("Undo"),
            "{preview}"
        );
        assert!(!preview.contains("Watchmove"));
        if key == Key::Digit5 {
            s.journal_key(Key::ArrowUp);
            let other = read(&mut h, &s, 4. / 3.);
            assert!(
                other.contains("Preview")
                    && other.contains("Preparebend")
                    && other.contains("Undo")
                    && other.contains("Watchmove") == cfg!(feature = "dev-viewer"),
                "{other}"
            );
        }
        s.journal_key(Key::KeyR);
    }
    Ok(())
}

#[test]
fn technique_notes_describe_the_selected_move_and_its_actual_unlock() -> Result<()> {
    let mut h = Hud::new()?;
    let mut s = Session::default();
    s.resume_journey(Progress::default());
    s.open_journal();
    s.journal_key(Key::Digit5);
    let launch = read(&mut h, &s, 4. / 3.);
    assert!(!launch.contains("Preparevariations"));
    s.journal_key(Key::ArrowUp);
    let locked = read(&mut h, &s, 4. / 3.);
    assert!(locked.contains("Finishthefirstnight"), "{locked}");

    let mut s = book(Place::Canal, Chapter::Start, Lead::Story);
    let mut p = s.checkpoint.unwrap_or_default();
    p.outing.tight = true;
    assert!(p.valid());
    s.resume_journey(p);
    s.open_journal();
    s.journal_key(Key::Digit5);
    let away = read(&mut h, &s, 4. / 3.);
    assert!(
        !away.contains("Watchmove") && away.contains("Wideathome"),
        "{away}"
    );
    Ok(())
}

#[test]
fn from_the_canal_the_ox_and_the_beetle_use_opposite_archways() -> Result<()> {
    let mut h = Hud::new()?;
    let mut s = book(Place::Canal, Chapter::Start, Lead::Story);
    s.journal_key(Key::Digit2);
    s.journal_key(Key::ArrowUp);
    s.journal_key(Key::Enter);
    assert_eq!(s.checkpoint.map(|p| p.outing.pin), Some(Lead::Ox));
    for key in [Key::Digit2, Key::Digit1] {
        s.journal_key(key);
        let text = read(&mut h, &s, 4. / 3.);
        assert!(text.contains("northarchtotheAviary"), "{text}");
    }
    let mut p = s.checkpoint.ok_or("Missing progress")?;
    p.finished = false;
    p.trusted = false;
    p.outing.pin = Lead::Story;
    assert!(p.valid());
    s.resume_journey(p);
    s.open_journal();
    for key in [Key::Digit2, Key::Digit1] {
        s.journal_key(key);
        let text = read(&mut h, &s, 4. / 3.);
        assert!(text.contains("southarchtothegardens"), "{text}");
    }
    Ok(())
}

#[test]
fn technique_hints_follow_remapped_controls_beside_watch_move() -> Result<()> {
    use gilrs::Button;
    let mut h = Hud::new()?;
    let mut s = book(Place::Canal, Chapter::Ticket, Lead::Story);
    for (slot, key) in [
        (0, Key::AltLeft),
        (1, Key::ControlLeft),
        (2, Key::Space),
        (3, Key::ShiftLeft),
        (8, Key::KeyU),
        (9, Key::KeyL),
    ] {
        assert!(s.keys.bind_key(slot, key));
    }
    assert!(s.keys.bind_pad(2, Button::RightTrigger));
    assert!(s.keys.bind_pad(3, Button::LeftTrigger));
    s.journal_key(Key::Digit5);
    for (keyboard, pad, note) in [
        (
            "LHoldtobendOptionCtrlSpaceShiftSteer",
            "LBHoldtobendLSSteer",
            "ChangeyourbendattheAviary.",
        ),
        ("LFeint", "LBFeint", "Sendonegroupaheadinflight."),
        ("Leftclick/UStrike", "RBStrike", "MeetthestepbesidetheOx."),
    ] {
        for aspect in [4. / 3., 16. / 9.] {
            for (controller, label, watch) in
                [(false, keyboard, "VWatchmove"), (true, pad, "YWatchmove")]
            {
                s.pad = controller;
                let text = read(&mut h, &s, aspect);
                assert!(text.contains(label), "{text}");
                assert_eq!(text.contains(watch), cfg!(feature = "dev-viewer"), "{text}");
                assert!(text.contains(note), "{text}");
            }
        }
        s.journal_key(Key::ArrowUp);
    }
    Ok(())
}

#[test]
fn the_wardrobe_names_what_is_earned_and_how_to_earn_the_next_piece() -> Result<()> {
    let mut h = Hud::new()?;
    let mut s = Session::default();
    s.resume_journey(Progress::default());
    s.open_journal();
    s.journal_key(Key::Digit3);
    let locked = read(&mut h, &s, 4. / 3.);
    assert_eq!(locked.matches("1of3earned").count(), 4, "{locked}");
    assert!(locked.contains("BowwiththeOxtoearnGoldseams."), "{locked}");
    let mut s = book(Place::Canal, Chapter::Ticket, Lead::Story);
    s.journal_key(Key::Digit3);
    let fitted = read(&mut h, &s, 4. / 3.);
    assert_eq!(fitted.matches("2of3earned").count(), 3, "{fitted}");
    assert!(fitted.contains("Allmasksearned."), "{fitted}");
    s.journal_key(Key::Digit4);
    let colony = read(&mut h, &s, 4. / 3.);
    assert!(colony.contains("ChangegroupsattheAviary.") && colony.contains("ShowAviary"));
    Ok(())
}

#[test]
fn the_map_follows_the_ticket_to_the_correct_dock() -> Result<()> {
    let mut h = Hud::new()?;
    for (district, chapter, place) in [
        (Place::Canal, Chapter::Start, "squarelamp"),
        (Place::Canal, Chapter::Ticket, "bench"),
        (Place::Canal, Chapter::Audience, "gardensteps"),
        (Place::Opera, Chapter::Moon, "backofthehall"),
    ] {
        let s = book(district, chapter, Lead::Story);
        let text = read(&mut h, &s, 4. / 3.);
        assert!(text.contains(place), "{text}");
        if district == Place::Canal && chapter != Chapter::Start {
            assert!(!text.contains("squarelamp"), "{text}");
        }
        if chapter == Chapter::Audience {
            assert_eq!(text.matches("gardensteps").count(), 1, "{text}");
            assert!(text.contains("bench"), "{text}");
        }
        if district == Place::Opera {
            assert!(!text.contains("gardensteps"), "{text}");
        }
    }
    Ok(())
}
