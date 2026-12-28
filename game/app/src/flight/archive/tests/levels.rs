//! Sound levels live beside the adventure. No save made before they existed
//! may change or lose anything because of them.
use super::*;
use crate::flight::{
    levels::{Levels, Volume},
    panel::{Choice, Panel},
    session::Session,
};

const QUIET: Levels = Levels([Volume::Off, Volume::Low, Volume::Medium]);

fn levels(path: &Folder) -> LevelStore {
    LevelStore::open(path.0.clone())
}

// Frozen output of the version 1 and 3 writers for trip(). Version 2 has the
// length of version 3 and the two guidance toggles of version 1.
const V1: [u8; 46] = [
    67, 70, 65, 86, 1, 219, 1, 0, 0, 128, 63, 205, 204, 204, 64, 0, 1, 2, 3, 11, 5, 6, 7, 8, 9, 3,
    1, 2, 0, 5, 63, 3, 0, 2, 6, 0, 0, 0, 0, 0, 0, 0, 153, 223, 54, 126,
];
const V3: [u8; 50] = [
    67, 70, 65, 86, 3, 195, 1, 0, 0, 128, 63, 205, 204, 204, 64, 0, 1, 2, 3, 11, 5, 6, 7, 8, 9, 3,
    1, 2, 0, 5, 63, 3, 0, 2, 6, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 219, 255, 58, 31,
];
fn v2() -> Vec<u8> {
    let mut bytes = V3[..PAYLOAD].to_vec();
    bytes[4..6].copy_from_slice(&[2, V1[5]]);
    bytes.extend(checksum(&bytes).to_le_bytes());
    bytes
}

#[test]
fn every_old_save_opens_at_full_and_a_level_change_never_touches_it() -> io::Result<()> {
    let book = Records {
        best: [913, 977],
        free_look: true,
        toy: true,
        lotus: true,
        ..Records::default()
    };
    let earlier = Records {
        best: [924, 0],
        ..book
    };
    for old in [V1.to_vec(), v2(), V3.to_vec()] {
        // The backup is a different, older checkpoint of the same version.
        let mut prior = old.clone();
        prior[34] = 1;
        let end = prior.len() - 4;
        let seal = checksum(&prior[..end]).to_le_bytes();
        prior[end..].copy_from_slice(&seal);
        let path = Folder::new()?;
        let files = [
            (FILE, old.clone()),
            (BACKUP, prior.clone()),
            (Records::NAME, book.bytes()),
            (Records::PRIOR, earlier.bytes()),
        ];
        for (name, bytes) in &files {
            fs::write(path.0.join(name), bytes)?;
        }
        let mut story = path.open();
        let mut route = RecordStore::open(path.0.clone());
        let mut slot = levels(&path);
        assert_eq!((story.profile(), route.profile()), (trip(), book));
        assert_eq!(slot.profile(), Levels::default());

        // Launching writes nothing at all.
        let mut s = Session::welcome_with_records(story.profile(), route.profile(), None);
        s.levels = slot.profile();
        let mut note = None;
        let mut sync = |s: &Session| {
            story.sync(s.profile());
            route.sync(s.records);
            slot.sync(s.levels);
            story.update_notice(&mut route, &mut slot, s.title, &mut note);
            assert_eq!(note, None);
        };
        sync(&s);
        assert_eq!(fs::read_dir(&path.0)?.count(), files.len());

        s.panel = Panel::Sound;
        for (row, presses) in [(1, 3), (2, 2), (3, 1)] {
            s.menu = Some(row);
            for _ in 0..presses {
                s.choose(-1, false);
                sync(&s);
            }
        }
        assert_eq!(s.levels, QUIET);
        for (name, bytes) in &files {
            assert_eq!(&fs::read(path.0.join(name))?, bytes, "{name}");
        }
        assert_eq!(levels(&path).profile(), QUIET);
        assert_eq!(path.open().profile(), trip());

        // The backup still opens the older checkpoint with its settings.
        fs::remove_file(path.0.join(FILE))?;
        let mut expected = trip();
        if let Some(j) = &mut expected.journey {
            j.groups = [Species::Beetle, Species::Starling, Species::Starling];
        }
        assert_eq!(path.open().profile(), expected);
        assert_eq!(levels(&path).profile(), QUIET);
    }
    Ok(())
}

#[test]
fn levels_outlive_a_new_game_every_activity_and_a_torn_file() -> io::Result<()> {
    let path = Folder::new()?;
    levels(&path).sync(QUIET);
    let mut s = Session::welcome(trip(), None);
    s.levels = levels(&path).profile();
    for choice in [Choice::New, Choice::Confirm] {
        s.menu = s.panel.rows().iter().position(|c| *c == choice);
        s.choose(1, true);
    }
    assert!(!s.title);
    assert_eq!(s.levels, QUIET, "new game");
    s.start_run(Place::Canal);
    assert_eq!(s.levels, QUIET, "timed run");
    s.compare(crate::flight::gesture::Style::Launch);
    assert_eq!(s.levels, QUIET, "comparison");
    s.double_turn();
    assert_eq!(s.levels, QUIET, "encore");
    s.reset();
    assert_eq!(s.levels, QUIET, "retry");
    s.front();
    assert_eq!(s.levels, QUIET, "title");

    let louder = Levels([Volume::Full; 3]);
    levels(&path).sync(louder);
    fs::write(path.0.join(Levels::NAME), b"CFSL\x01torn")?;
    let mut restored = levels(&path);
    assert_eq!(restored.profile(), QUIET);
    let mut story = path.open();
    let mut book = RecordStore::open(path.0.clone());
    let mut note = None;
    restored.sync(QUIET);
    story.update_notice(&mut book, &mut restored, true, &mut note);
    assert_eq!(note, Some("Restored your sound levels."));
    story.update_notice(&mut book, &mut restored, false, &mut note);
    assert_eq!(note, None);
    assert_eq!(levels(&path).profile(), QUIET);
    Ok(())
}

#[test]
fn every_level_byte_is_checked_and_a_newer_file_is_never_replaced() -> io::Result<()> {
    for codes in 0..64u8 {
        let codes = [codes & 3, codes >> 2 & 3, codes >> 4];
        let saved = Levels::from_codes(codes);
        assert_eq!(saved.map(|l| Levels::parse(&l.bytes())), saved.map(Ok));
    }
    let bytes = QUIET.bytes();
    for i in 0..bytes.len() {
        let mut bad = bytes.clone();
        bad[i] ^= 1;
        assert!(Levels::parse(&bad).is_err(), "byte {i}");
        assert!(Levels::parse(&bytes[..i]).is_err());
    }
    // A sealed file with a step this build does not have.
    let mut high = bytes[..8].to_vec();
    high[6] = 4;
    high.extend(checksum(&high).to_le_bytes());
    assert_eq!(Levels::parse(&high), Err(Issue::Corrupt));

    // An intact backup must not talk this build into replacing a newer file.
    let path = Folder::new()?;
    let future = b"CFSL\x02future";
    fs::write(path.0.join(Levels::NAME), future)?;
    fs::write(path.0.join(Levels::PRIOR), &bytes)?;
    let mut slot = levels(&path);
    assert_eq!(slot.blocked(), Some(Issue::Unknown));
    slot.sync(QUIET);
    slot.flush(QUIET);
    assert_eq!(fs::read(path.0.join(Levels::NAME))?, future);
    assert_eq!(fs::read(path.0.join(Levels::PRIOR))?, bytes);
    // The journey still saves, and the title says what is temporary.
    let mut story = path.open();
    let mut book = RecordStore::open(path.0.clone());
    story.sync(trip());
    let mut note = None;
    story.update_notice(&mut book, &mut slot, true, &mut note);
    assert_eq!(note, Some("Sound levels are temporary."));
    assert_eq!(path.open().profile(), trip());
    Ok(())
}
