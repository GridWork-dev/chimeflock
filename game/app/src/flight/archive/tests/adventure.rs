//! Adventure fixtures use only in-memory profiles and temporary folders.
use super::*;
use crate::flight::{panel::Choice, session::Session};

// The 46 bytes of trip() in save version 1, with a mixed flock, a remapped
// key and controller, reduced motion and a non-default zoom.
const V1: [u8; 46] = [
    67, 70, 65, 86, 1, 219, 1, 0, 0, 128, 63, 205, 204, 204, 64, 0, 1, 2, 3, 11, 5, 6, 7, 8, 9, 3,
    1, 2, 0, 5, 63, 3, 0, 2, 6, 0, 0, 0, 0, 0, 0, 0, 153, 223, 54, 126,
];

fn previous_v1() -> [u8; 46] {
    let mut previous = V1;
    previous[34] = 1;
    let seal = checksum(&previous[..ORIGINAL]);
    previous[ORIGINAL..].copy_from_slice(&seal.to_le_bytes());
    previous
}

#[test]
fn reverting_a_locked_preference_keeps_both_old_generations() -> io::Result<()> {
    let dir = Folder::new()?;
    let previous = previous_v1();
    fs::write(dir.0.join(FILE), V1)?;
    fs::write(dir.0.join(BACKUP), previous)?;
    let mut slot = dir.open();
    let guard = File::create(dir.0.join(Profile::LOCK))?;
    guard.try_lock()?;
    slot.sync(Profile {
        distance: 5.1,
        ..trip()
    });
    assert!(slot.retry_at().is_some());
    drop(guard);
    slot.flush(trip());
    assert_eq!(slot.notice(), None);
    assert_eq!(fs::read(dir.0.join(FILE))?, V1);
    assert_eq!(fs::read(dir.0.join(BACKUP))?, previous);
    Ok(())
}

#[test]
fn a_failed_primary_rename_keeps_a_distinct_backup_for_an_undo() -> io::Result<()> {
    let dir = Folder::new()?;
    let primary = dir.0.join(FILE);
    let backup = dir.0.join(BACKUP);
    let prior = previous_v1();
    fs::write(&primary, V1)?;
    fs::write(&backup, prior)?;
    let mut slot = dir.open();
    let folder = File::open(&dir.0)?;
    // Lose the staged primary between its sync and the final rename.
    assert_eq!(
        slot.install_staged(&folder, &dir.0.join("missing"))
            .err()
            .map(|e| e.kind()),
        Some(io::ErrorKind::NotFound)
    );
    slot.set_retry_at(Some(Instant::now()));
    slot.flush(trip());
    assert_eq!(fs::read(&primary)?, V1);
    assert_eq!(fs::read(&backup)?, prior);
    assert_eq!(slot.notice(), None);
    let later = Profile {
        distance: 5.1,
        ..trip()
    };
    slot.flush(later);
    assert_eq!(dir.open().profile(), later);
    assert_eq!(fs::read(backup)?, V1);
    Ok(())
}

#[test]
fn an_old_journey_only_changes_on_a_real_save_and_keeps_its_exact_backup() -> io::Result<()> {
    let dir = Folder::new()?;
    let primary = dir.0.join(FILE);
    let previous = dir.0.join(BACKUP);
    let times = dir.0.join(Records::NAME);
    let book = Records::default().bytes();
    fs::write(&times, &book)?;
    fs::write(&primary, V1)?;
    let mut archive = dir.open();
    assert_eq!(archive.profile(), trip());
    let s = Session::welcome(archive.profile(), archive.notice());
    archive.sync(s.profile());
    archive.flush(s.profile());
    assert_eq!(fs::read(&primary)?, V1);
    assert!(!previous.exists());
    let mut later = trip();
    if let Some(p) = &mut later.journey {
        p.outing.chapter = Chapter::Home;
        p.outing.silk = true;
        p.outing.rain_best = 539;
        p.groups[1] = Species::Spider;
    }
    archive.sync(later);
    assert_eq!(fs::read(&primary)?, later.bytes());
    assert_eq!(dir.open().profile(), later);
    assert_eq!(fs::read(&previous)?, V1);
    fs::write(&primary, b"CFAV\x02broken")?;
    let mut recovery = dir.open();
    assert!(recovery.recovered());
    assert_eq!(recovery.profile(), trip());
    recovery.flush(trip());
    assert_eq!(dir.open().profile(), trip());
    assert_eq!(fs::read(previous)?, V1);
    assert_eq!(fs::read(times)?, book);
    Ok(())
}

#[test]
fn both_generations_decode_each_slot_without_confusing_the_checksum_with_silk() {
    for mask in 0..8 {
        let mut bytes = V1;
        bytes[34] = mask;
        let seal = checksum(&bytes[..ORIGINAL]);
        bytes[ORIGINAL..].copy_from_slice(&seal.to_le_bytes());
        let mut expected = trip();
        if let Some(j) = &mut expected.journey {
            j.groups = std::array::from_fn(|i| Species::original(mask & (1 << i) != 0));
        }
        assert_eq!(Profile::parse(&bytes), Ok(expected));
    }
    for mix in 0..27 {
        let mut profile = opera();
        if let Some(p) = &mut profile.journey {
            p.outing.chapter = Chapter::Home;
            p.outing.silk = true;
            p.outing.encore = true;
            p.outing.rain_best = 719;
            p.groups = std::array::from_fn(|i| Species::ALL[mix / 3_usize.pow(i as u32) % 3]);
        }
        assert_eq!(Profile::parse(&profile.bytes()), Ok(profile));
    }
}

#[test]
fn a_valid_checksum_cannot_equip_two_species_in_one_slot_or_invent_an_invitation() {
    let mut p = opera();
    for (offset, value) in [(42, 1), (43, 1), (43, 2), (44, 5), (41, Lead::Race as u8)] {
        assert_eq!(
            Profile::parse(&edited(p, offset, value)),
            Err(Issue::Corrupt)
        );
    }
    if let Some(j) = &mut p.journey {
        j.outing.chapter = Chapter::Home;
    }
    assert_eq!(Profile::parse(&edited(p, 42, 1)), Err(Issue::Corrupt));
    if let Some(j) = &mut p.journey {
        j.outing.silk = true;
    }
    for (offset, value) in [(42, 2), (42, 8), (43, 4), (45, 3), (41, Lead::Silk as u8)] {
        assert_eq!(
            Profile::parse(&edited(p, offset, value)),
            Err(Issue::Corrupt)
        );
    }
    let mut late = V1;
    late[35] = Chapter::Home as u8;
    late[41] = Lead::Encore as u8;
    let seal = checksum(&late[..ORIGINAL]);
    late[ORIGINAL..].copy_from_slice(&seal.to_le_bytes());
    assert_eq!(Profile::parse(&late), Err(Issue::Corrupt));
}

fn opera() -> Profile {
    let mut p = trip();
    if let Some(j) = &mut p.journey {
        j.place = Place::Opera;
        j.wins = 1;
        j.upstream = false;
        j.outing = Outing {
            chapter: Chapter::Moon,
            curve: true,
            tight: true,
            song: true,
            fish: true,
            roof: true,
            weaver: true,
            score: true,
            secret: true,
            outfit: Outfit {
                mask: 2,
                mantle: 2,
                sash: 2,
                dye: 2,
            },
            pin: Lead::Ox,
            ..Outing::default()
        };
    }
    p
}

// Seal a deliberately edited payload to exercise validation beyond the checksum.
fn edited(p: Profile, offset: usize, value: u8) -> Vec<u8> {
    let mut b = p.bytes();
    b[offset] = value;
    let seal = checksum(&b[..PAYLOAD]).to_le_bytes();
    b[PAYLOAD..].copy_from_slice(&seal);
    b
}

#[test]
fn the_current_adventure_carries_each_chapter_lead_and_outfit_slot() {
    let b = opera().bytes();
    assert_eq!(b.len(), 50);
    assert_eq!(&b[..5], b"CFAV\x03");
    assert_eq!(b[29], 6);
    assert_eq!(&b[35..42], &[5, 255, 2, 2, 2, 2, 8]);
    assert_eq!(Profile::parse(&b), Ok(opera()));
    let mut p = trip();
    for chapter in Chapter::ALL {
        if let Some(j) = &mut p.journey {
            j.outing.chapter = chapter;
            j.upstream = false;
            j.place = match chapter {
                Chapter::Audience | Chapter::East | Chapter::Moon => Place::Opera,
                _ => Place::Canal,
            };
        }
        assert_eq!(Profile::parse(&p.bytes()), Ok(p));
    }
    // Every optional lead must still be unfinished when it is tracked.
    let mut p = trip();
    for pin in Lead::ALL {
        if let Some(j) = &mut p.journey {
            j.wins = 1;
            j.outing.chapter = Chapter::Home;
            j.outing.pin = pin;
            j.outing.outfit = Outfit {
                mask: 1,
                mantle: 0,
                sash: 1,
                dye: 1,
            };
        }
        assert_eq!(Profile::parse(&p.bytes()), Ok(p));
    }
}

#[test]
fn all_compatible_quest_flags_round_trip_independently() {
    let mut p = opera();
    if let Some(j) = &mut p.journey {
        j.outing.outfit = Outfit::default();
    }
    for flags in 0..=u8::MAX {
        let bytes = edited(p, 36, flags);
        let parsed = Profile::parse(&bytes);
        // Tight bend and the prompter's box need the carp's lesson.
        if flags & 0b1000_0010 != 0 && flags & 1 == 0 {
            assert_eq!(parsed, Err(Issue::Corrupt), "flags {flags:08b}");
        } else {
            assert_eq!(parsed.map(Profile::bytes), Ok(bytes), "flags {flags:08b}");
        }
    }
}

#[test]
fn sealed_unknown_values_and_progress_without_a_journey_are_rejected() {
    for (i, bad) in [
        (29, 7),
        (33, 3),
        (35, 7),
        (37, 3),
        (38, 3),
        (39, 3),
        (40, 3),
        (41, 12),
    ] {
        assert_eq!(
            Profile::parse(&edited(opera(), i, bad)),
            Err(Issue::Corrupt),
            "byte {i}"
        );
    }
    for i in 35..PAYLOAD {
        assert_eq!(
            Profile::parse(&edited(Profile::default(), i, 1)),
            Err(Issue::Corrupt),
            "byte {i}"
        );
    }
}

#[test]
fn a_valid_checksum_cannot_skip_the_teacher_the_ferry_or_a_reward() {
    let mut p = trip();
    if let Some(j) = &mut p.journey {
        j.upstream = false;
        j.finished = false;
    }
    assert_eq!(Profile::parse(&p.bytes()), Ok(p));
    assert_eq!(Profile::parse(&edited(p, 35, 1)), Err(Issue::Corrupt));
    assert_eq!(Profile::parse(&edited(p, 36, 4)), Err(Issue::Corrupt));
    // The carp can teach the curve before the first homecoming.
    if let Some(j) = &mut p.journey {
        j.outing.curve = true;
    }
    assert_eq!(Profile::parse(&p.bytes()), Ok(p));
    if let Some(j) = &mut p.journey {
        j.finished = true;
        j.outing.curve = false;
    }
    for (i, value) in [
        (29, 6),
        (36, 2),
        (36, 64),
        (37, 2),
        (38, 2),
        (39, 2),
        (40, 2),
        (41, 6),
    ] {
        assert_eq!(
            Profile::parse(&edited(p, i, value)),
            Err(Issue::Corrupt),
            "byte {i}"
        );
    }
    if let Some(j) = &mut p.journey {
        j.outing.chapter = Chapter::Landing;
    }
    assert_eq!(Profile::parse(&p.bytes()), Ok(p));
    assert_eq!(Profile::parse(&edited(p, 36, 128)), Err(Issue::Corrupt));
}

#[test]
fn a_locked_reward_cannot_replace_an_intact_opera_checkpoint() -> io::Result<()> {
    let path = Folder::new()?;
    let mut a = path.open();
    a.sync(opera());
    let mut invalid = trip();
    if let Some(j) = &mut invalid.journey {
        j.outing.outfit.mantle = 2;
    }
    a.sync(invalid);
    assert_eq!(a.blocked(), Some(Issue::Corrupt));
    assert_eq!(path.open().profile(), opera());
    assert!(!path.0.join(BACKUP).exists());
    Ok(())
}

#[test]
fn continue_in_the_opera_then_confirm_new_game_keeps_records_and_settings() -> io::Result<()> {
    let path = Folder::new()?;
    let record = Records {
        best: [913, 977],
        free_look: true,
        toy: true,
        kite: true,
        ..Records::default()
    };
    let book = || RecordStore::open(path.0.clone());
    book().sync(record);
    path.open().sync(opera());
    let mut a = path.open();
    let mut s = Session::welcome_with_records(a.profile(), book().profile(), a.notice());
    s.choose(1, true);
    assert!(!s.title);
    assert_eq!(s.night.as_ref().map(|n| n.progress), opera().journey);
    s.front();
    for choice in [Choice::New, Choice::Confirm] {
        s.menu = s.panel.rows().iter().position(|c| *c == choice);
        assert!(s.menu.is_some());
        s.choose(1, true);
    }
    assert_eq!(s.records, record);
    a.sync(s.profile());
    assert_eq!(
        path.open().profile(),
        Profile {
            journey: Some(Progress::default()),
            ..opera()
        }
    );
    assert_eq!(fs::read(path.0.join(BACKUP))?, opera().bytes());
    assert_eq!(book().profile(), record);
    assert!(!path.0.join(Records::PRIOR).exists());
    Ok(())
}

#[test]
fn a_completed_detour_cannot_displace_the_last_good_checkpoint() -> io::Result<()> {
    let mut finished = opera();
    if let Some(j) = &mut finished.journey {
        j.wins = 2;
        j.outing.pin = Lead::Story;
    }
    for pin in Lead::ALL.into_iter().filter(|l| *l != Lead::Story) {
        assert_eq!(
            Profile::parse(&edited(finished, 41, pin as u8)),
            Err(Issue::Corrupt),
            "{pin:?}"
        );
    }
    let path = Folder::new()?;
    fs::write(path.0.join(FILE), edited(finished, 41, Lead::Song as u8))?;
    fs::write(path.0.join(BACKUP), opera().bytes())?;
    let a = path.open();
    assert_eq!(a.profile(), opera());
    assert_eq!(fs::read(path.0.join(BACKUP))?, opera().bytes());
    Ok(())
}

#[test]
fn the_last_ferry_commits_only_on_the_far_bank_and_preserves_the_moon() -> io::Result<()> {
    for prior in [None, Some(trip())] {
        last_ferry(prior)?;
    }
    Ok(())
}

fn last_ferry(prior: Option<Profile>) -> io::Result<()> {
    use crate::flight::sound::Cue;
    use cf_gameplay::flight::Input;
    let path = Folder::new()?;
    let mut save = path.open();
    if let Some(p) = prior {
        save.sync(p);
    }
    save.sync(opera());
    let mut voices = 0;
    let mut s = Session::welcome(save.profile(), None);
    s.choose(1, true);
    let mut ride = false;
    for _ in 0..120 {
        let board = !ride && s.night.as_ref().is_some_and(|n| n.at_boat(s.game.pose));
        s.travel(
            Input {
                movement: glam::Vec2::NEG_Y,
                ..Input::default()
            },
            board,
            false,
            &mut |cue, _, _| voices += u32::from(cue == Cue::Singer),
        );
        save.sync(s.profile());
        if s.transition_committed() {
            ride = true;
            assert_eq!(s.profile(), opera());
            assert!(
                s.night
                    .as_ref()
                    .is_some_and(|n| n.progress.outing.chapter == Chapter::Moon)
            );
            // The window drop path makes one last synchronous attempt.
            save.flush(s.profile());
            assert_eq!(voices, 0);
            assert_eq!(path.open().profile(), opera());
            if let Some(p) = prior {
                assert_eq!(fs::read(path.0.join(BACKUP))?, p.bytes());
            } else {
                assert!(!path.0.join(BACKUP).exists());
            }
        } else if ride {
            break;
        }
    }
    assert!(ride && !s.transition_committed());
    assert_eq!(voices, 1);
    assert!(
        path.open()
            .profile()
            .journey
            .is_some_and(|p| p.place == Place::Canal && p.outing.chapter == Chapter::Home)
    );
    assert_eq!(fs::read(path.0.join(BACKUP))?, opera().bytes());
    Ok(())
}

// Rewrite the option bits of a current file as an older generation would
// have stored them, then seal it again at that generation's length.
fn older(version: u8, prompts: bool, guide: bool) -> Vec<u8> {
    older_from(trip(), version, prompts, guide)
}

fn older_from(p: Profile, version: u8, prompts: bool, guide: bool) -> Vec<u8> {
    let mut b = p.bytes();
    b[4] = version;
    b[5] = b[5] & !0b1_1000 | u8::from(prompts) << 3 | u8::from(guide) << 4;
    let end = if version == 1 { ORIGINAL } else { PAYLOAD };
    b.truncate(end);
    let seal = checksum(&b).to_le_bytes();
    b.extend(seal);
    b
}

#[test]
fn older_saves_open_at_the_nearest_guidance_level_and_save_forward() {
    use crate::flight::guidance::Level;
    // The frozen first-generation fixture had both toggles on.
    assert_eq!(V1[5] & 0b1_1000, 0b1_1000);
    assert_eq!(
        Profile::parse(&V1).map(|p| p.options.guidance),
        Ok(Level::Full)
    );
    for version in [1, 2] {
        for (prompts, guide, level) in [
            (true, true, Level::Full),
            (false, true, Level::Light),
            (true, false, Level::Light),
            (false, false, Level::Off),
        ] {
            let opened = Profile::parse(&older(version, prompts, guide))
                .unwrap_or_else(|_| Profile::default());
            assert_eq!(
                opened.options.guidance, level,
                "v{version} {prompts} {guide}"
            );
            // trip() has no spiders or Opera rewards, so only the guidance
            // setting changes meaning between generations.
            let mut expected = trip();
            expected.options.guidance = level;
            assert_eq!(opened, expected);
            let forward = opened.bytes();
            assert_eq!(forward[4], 3);
            assert_eq!(Profile::parse(&forward), Ok(opened));
        }
    }
}

#[test]
fn an_unassigned_guidance_level_is_rejected_rather_than_guessed() {
    let mut b = trip().bytes();
    b[5] |= 0b1_1000;
    let seal = checksum(&b[..PAYLOAD]).to_le_bytes();
    b[PAYLOAD..].copy_from_slice(&seal);
    assert_eq!(Profile::parse(&b), Err(Issue::Corrupt));
    // The same bits are two valid toggles in the previous generation.
    b[4] = 2;
    let seal = checksum(&b[..PAYLOAD]).to_le_bytes();
    b[PAYLOAD..].copy_from_slice(&seal);
    assert!(Profile::parse(&b).is_ok());
}

// The level mapping and a zoom outside the tuned range meet in one parse. An
// older file opens at the nearest level and keeps its saved zoom exactly, so
// a store check under any range agrees. The camera that takes the profile
// clamps it to the range it runs with, and opening the file writes nothing.
#[test]
fn an_older_save_with_an_old_zoom_maps_the_level_keeps_the_zoom_and_writes_nothing()
-> io::Result<()> {
    use crate::flight::guidance::Level;
    let zoom = super::super::super::camera::Tuning::default().distance;
    for version in [1, 2] {
        for (prompts, guide, level) in [
            (true, true, Level::Full),
            (false, true, Level::Light),
            (true, false, Level::Light),
            (false, false, Level::Off),
        ] {
            for saved in [zoom.max + 4., zoom.min * 0.5] {
                let original = older_from(
                    Profile {
                        distance: saved,
                        ..trip()
                    },
                    version,
                    prompts,
                    guide,
                );
                let mut expected = trip();
                expected.options.guidance = level;
                expected.distance = saved;
                // The clamp on open is tested with the camera, in
                // `a_saved_zoom_from_a_wider_range_opens_within_the_running_range`.
                assert_eq!(Profile::parse(&original), Ok(expected), "v{version}");
                let path = Folder::new()?;
                fs::write(path.0.join(FILE), &original)?;
                let a = path.open();
                assert_eq!(a.profile(), expected);
                assert_eq!(fs::read(path.0.join(FILE))?, original);
                assert!(!path.0.join(BACKUP).exists());
            }
        }
    }
    Ok(())
}

// The whole open path: open a file whose zoom
// lies outside the running range, build the session from it, then sync and
// close with no input. The camera shows the clamped zoom, but that is not a
// change to the profile, so the file and the absence of a backup are left
// exactly as they were, for every generation. The first real zoom saves.
#[test]
fn opening_an_old_zoom_then_syncing_and_closing_without_input_writes_nothing() -> io::Result<()> {
    let zoom = super::super::super::camera::Tuning::default().distance;
    for saved in [zoom.max + 4., zoom.min * 0.5] {
        let current = Profile {
            distance: saved,
            ..trip()
        };
        for (version, original) in [
            (1, older_from(current, 1, true, true)),
            (2, older_from(current, 2, true, true)),
            (3, current.bytes().to_vec()),
        ] {
            let path = Folder::new()?;
            fs::write(path.0.join(FILE), &original)?;
            let mut a = path.open();
            let mut s = Session::welcome(a.profile(), None);
            assert!((zoom.min..=zoom.max).contains(&s.camera.distance));
            a.sync(s.profile());
            // Re-entering the saved checkpoint builds a new scene, which
            // keeps the zoom the player has not touched.
            s.restart();
            a.sync(s.profile());
            a.flush(s.profile());
            assert_eq!(fs::read(path.0.join(FILE))?, original, "v{version}");
            assert!(!path.0.join(BACKUP).exists(), "v{version}");
            // One real zoom is a change, saved as usual.
            let mut a = path.open();
            // Scroll away from whichever limit it opened at.
            s.camera.scroll(if s.camera.distance > zoom.min {
                1.
            } else {
                -1.
            });
            assert_ne!(s.profile().distance, saved);
            a.flush(s.profile());
            assert_eq!(
                path.open().profile().distance,
                s.camera.distance,
                "v{version}"
            );
        }
    }
    Ok(())
}

/// A save holding `saved` as its zoom, opened into a session.
fn opened_with_zoom(saved: f32) -> io::Result<(Folder, Archive, Session)> {
    let path = Folder::new()?;
    fs::write(
        path.0.join(FILE),
        Profile {
            distance: saved,
            ..trip()
        }
        .bytes(),
    )?;
    let archive = path.open();
    let mut session = Session::welcome(archive.profile(), None);
    // Continue into play, so keys reach the camera rather than the title.
    session.restart();
    assert!(session.menu.is_none());
    Ok((path, archive, session))
}

/// Player zoom input, by wheel or by key: `-1` zooms out, `1` zooms in.
fn zoom(s: &mut Session, by_key: bool, lines: f32) {
    use winit::keyboard::KeyCode;
    if by_key {
        let key = if lines > 0. {
            KeyCode::Equal
        } else {
            KeyCode::Minus
        };
        s.key(key, true);
        s.key(key, false);
    } else {
        s.scroll(lines);
    }
}

// The save holds 13.5 and the camera opens at 9.5, its far limit. The
// player zooms in to 8.94, which is saved, then back out to 9.5. That is
// the player's zoom now, so 9.5 is saved, not the old 13.5.
#[test]
fn zooming_back_to_the_opened_value_saves_it_rather_than_the_old_zoom() -> io::Result<()> {
    for by_key in [false, true] {
        let (path, mut a, mut s) = opened_with_zoom(13.5)?;
        assert_eq!(s.camera.distance, 9.5);
        zoom(&mut s, by_key, 1.);
        assert_eq!(s.camera.distance, 8.94, "key {by_key}");
        a.flush(s.profile());
        assert_eq!(path.open().profile().distance, 8.94);
        zoom(&mut s, by_key, -1.);
        assert_eq!(s.camera.distance, 9.5);
        assert_eq!(s.profile().distance, 9.5, "key {by_key}");
        a.flush(s.profile());
        assert_eq!(path.open().profile().distance, 9.5);
    }
    Ok(())
}

// Zoom input that lands exactly on the opened value is still the player's
// choice: a zoom out against the far limit leaves the camera at 9.5, and
// 9.5 is saved.
#[test]
fn a_zoom_against_the_limit_is_still_the_players_choice() -> io::Result<()> {
    for by_key in [false, true] {
        let (path, mut a, mut s) = opened_with_zoom(13.5)?;
        zoom(&mut s, by_key, -1.);
        assert_eq!(s.camera.distance, 9.5);
        assert_eq!(s.profile().distance, 9.5, "key {by_key}");
        a.flush(s.profile());
        assert_eq!(path.open().profile().distance, 9.5);
    }
    Ok(())
}

// A sideways trackpad swipe or a momentum packet reaches the wheel path
// with no vertical step, and a real step can be too small to move the
// camera at all. Neither is a zoom: the camera stays put, the saved
// zoom still stands in for the profile, and opening any generation then
// syncing and closing writes nothing. A real step afterwards still counts.
#[test]
fn a_wheel_step_that_cannot_move_the_camera_keeps_the_saved_zoom_and_writes_nothing()
-> io::Result<()> {
    use crate::flight::window::zoom::WheelSave;
    use std::time::{Duration, Instant};
    let current = Profile {
        distance: 13.5,
        ..trip()
    };
    for (version, original) in [
        (1, older_from(current, 1, true, true)),
        (2, older_from(current, 2, true, true)),
        (3, current.bytes().to_vec()),
    ] {
        let path = Folder::new()?;
        fs::write(path.0.join(FILE), &original)?;
        let mut a = path.open();
        let mut s = Session::welcome(a.profile(), None);
        s.restart();
        let mut wheel = WheelSave::default();
        let now = Instant::now();
        // The last two are real numbers too small to move the camera.
        for step in [
            0.,
            -0.,
            f32::NAN,
            f32::INFINITY,
            f32::NEG_INFINITY,
            1e-9,
            -1e-9,
        ] {
            wheel.scroll(&mut s, step, now);
            assert_eq!(s.camera.distance, 9.5, "v{version} {step}");
            assert_eq!(s.profile().distance, 13.5, "v{version} {step}");
        }
        wheel.sync(&mut a, s.profile(), now);
        a.flush(s.profile());
        assert_eq!(fs::read(path.0.join(FILE))?, original, "v{version}");
        assert!(!path.0.join(BACKUP).exists(), "v{version}");
        // A real step is the player's zoom and is saved once it settles.
        let mut a = path.open();
        wheel.scroll(&mut s, 1., now);
        assert_eq!(s.profile().distance, 8.94);
        wheel.sync(&mut a, s.profile(), now + Duration::from_secs(1));
        assert_eq!(path.open().profile().distance, 8.94, "v{version}");
    }
    Ok(())
}

// A live camera reload applies its range at once. Before the player zooms,
// the opened value follows the saved zoom under the new range and nothing
// is written; after, the player's own zoom is clamped.
#[test]
fn a_camera_reload_reclamps_the_zoom_at_once() -> io::Result<()> {
    const CAMERA: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../content/tuning/camera.toml"
    ));
    let wider = CAMERA.replacen("max = 9.5 ", "max = 12.0 ", 1);
    let narrower = CAMERA.replacen("max = 9.5 ", "max = 8.0 ", 1);
    let (path, mut a, mut s) = opened_with_zoom(13.5)?;
    let original = fs::read(path.0.join(FILE))?;
    let tune = |s: &mut Session, text: &str| s.apply_tuning("camera.toml", text).map(|_| ());
    tune(&mut s, &wider).map_err(io::Error::other)?;
    assert_eq!(s.camera.distance, 12.);
    assert_eq!(s.profile().distance, 13.5);
    a.sync(s.profile());
    a.flush(s.profile());
    assert_eq!(fs::read(path.0.join(FILE))?, original);
    assert!(!path.0.join(BACKUP).exists());
    // Once the player has zoomed, a narrower range clamps their value.
    let mut a = path.open();
    s.scroll(1.);
    assert_eq!(s.camera.distance, 11.44);
    tune(&mut s, &narrower).map_err(io::Error::other)?;
    assert_eq!(s.camera.distance, 8.);
    assert_eq!(s.profile().distance, 8.);
    a.flush(s.profile());
    assert_eq!(path.open().profile().distance, 8.);
    Ok(())
}

// The unassigned level is corrupt even when the zoom alone would have been
// clamped. The zoom never rescues a bad option byte.
#[test]
fn an_unassigned_level_with_an_old_zoom_is_still_corrupt_and_left_alone() -> io::Result<()> {
    let zoom = super::super::super::camera::Tuning::default().distance;
    for saved in [zoom.max + 4., zoom.min * 0.5] {
        let mut b = Profile {
            distance: saved,
            ..trip()
        }
        .bytes();
        b[5] |= 0b1_1000;
        let seal = checksum(&b[..PAYLOAD]).to_le_bytes();
        b[PAYLOAD..].copy_from_slice(&seal);
        assert_eq!(Profile::parse(&b), Err(Issue::Corrupt));
        let path = Folder::new()?;
        fs::write(path.0.join(FILE), &b)?;
        let a = path.open();
        assert_eq!(a.blocked(), Some(Issue::Corrupt));
        assert_eq!(fs::read(path.0.join(FILE))?, b);
    }
    Ok(())
}

#[test]
fn a_sealed_newer_save_is_never_opened_or_replaced() -> io::Result<()> {
    let mut newer = trip().bytes();
    newer[4] = 4;
    let seal = checksum(&newer[..PAYLOAD]).to_le_bytes();
    newer[PAYLOAD..].copy_from_slice(&seal);
    assert_eq!(Profile::parse(&newer), Err(Issue::Unknown));
    let path = Folder::new()?;
    fs::write(path.0.join(FILE), &newer)?;
    let mut a = path.open();
    assert_eq!(a.blocked(), Some(Issue::Unknown));
    assert_eq!(a.profile(), Profile::default());
    a.flush(trip());
    assert_eq!(fs::read(path.0.join(FILE))?, newer);
    assert!(!path.0.join(BACKUP).exists());
    Ok(())
}
