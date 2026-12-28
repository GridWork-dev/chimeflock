//! Real local files in the test folder only. Never touch an installed save.
use super::*;

#[test]
fn first_night_files_and_lock_are_ignored_and_left_untouched() -> io::Result<()> {
    let path = Folder::new()?;
    let old = path.0.join("first-night.cf");
    let prior = path.0.join("first-night.previous");
    let lock = path.0.join(".writing");
    // Frozen output of First Night v1 for the synthetic Canal trip. The
    // adventure codec is free to change without invalidating this fixture.
    let legacy = [
        b'C', b'F', b'N', b'T', 1, // Header
        219, 1, 0, 0, 128, 63, 205, 204, 204, 64, // Settings
        0, 1, 2, 3, 11, 5, 6, 7, 8, 9, 3, 1, 2, 0, // Bindings
        5, 63, 3, 0, 2, 6, // Journey
        140, 206, 171, 233, // Checksum
    ];
    assert_eq!(checksum(&legacy[..35]).to_le_bytes(), legacy[35..]);
    fs::write(&old, legacy)?;
    fs::write(&prior, legacy)?;
    fs::write(&lock, b"first-night")?;
    let guard = File::open(&lock)?;
    guard.try_lock()?;

    let mut story = path.open();
    assert_eq!(story.profile(), Profile::default());
    assert_eq!(story.notice(), None);
    story.sync(trip());
    let latest = Profile {
        distance: 5.,
        ..trip()
    };
    story.sync(latest);
    assert_eq!(story.notice(), None);
    assert_eq!(path.open().profile(), latest);
    assert_eq!(fs::read(path.0.join("adventure.cf"))?, latest.bytes());
    assert_eq!(fs::read(path.0.join("adventure.previous"))?, trip().bytes());
    assert!(path.0.join(".adventure-writing").is_file());
    assert_eq!(fs::read(&old)?, legacy);
    assert_eq!(fs::read(&prior)?, legacy);
    assert_eq!(fs::read(&lock)?, b"first-night");
    Ok(())
}

#[test]
fn an_oversized_file_keeps_its_sibling_playable_and_both_read_only() -> io::Result<()> {
    for (bad, good) in [(FILE, BACKUP), (BACKUP, FILE)] {
        let path = Folder::new()?;
        let mut damaged = trip().bytes();
        damaged.resize(SNAPSHOT_LIMIT + 2, 0);
        fs::write(path.0.join(bad), &damaged)?;
        fs::write(path.0.join(good), trip().bytes())?;
        let mut a = path.open();
        assert_eq!(a.profile(), trip());
        assert_eq!(a.blocked(), Some(Issue::Corrupt));
        // An edit beyond the sampled prefix must not be overwritten.
        damaged[SNAPSHOT_LIMIT + 1] = 1;
        fs::write(path.0.join(bad), &damaged)?;
        a.flush(Profile::default());
        assert_eq!(fs::read(path.0.join(bad))?, damaged);
        assert_eq!(fs::read(path.0.join(good))?, trip().bytes());
    }
    Ok(())
}

#[test]
fn neither_future_copy_is_replaced_even_when_the_other_copy_is_valid() -> io::Result<()> {
    for (newer, known) in [(FILE, BACKUP), (BACKUP, FILE)] {
        let path = Folder::new()?;
        let future = b"CFAV\x04future";
        fs::write(path.0.join(newer), future)?;
        fs::write(path.0.join(known), trip().bytes())?;
        let mut a = path.open();
        assert_eq!(a.blocked(), Some(Issue::Unknown));
        if known == FILE {
            assert_eq!(a.profile(), trip());
        } else {
            assert_eq!(a.profile(), Profile::default());
        }
        a.flush(Profile {
            distance: 5.,
            ..trip()
        });
        assert_eq!(fs::read(path.0.join(newer))?, future);
        assert_eq!(fs::read(path.0.join(known))?, trip().bytes());
    }
    Ok(())
}

#[test]
fn one_busy_lock_keeps_the_newest_checkpoint_and_the_last_intact_backup() -> io::Result<()> {
    let path = Folder::new()?;
    let mut a = path.open();
    let first = trip();
    a.sync(first);
    let guard = File::open(path.0.join(Profile::LOCK))?;
    guard.try_lock()?;
    a.sync(Profile {
        distance: 6.,
        ..first
    });
    assert_eq!(path.open().profile(), first);
    assert!(a.notice().is_some());
    drop(guard);
    let latest = Profile {
        distance: 8.,
        ..first
    };
    a.sync(latest);
    assert_eq!(a.notice(), None);
    assert_eq!(path.open().profile(), latest);
    assert_eq!(fs::read(path.0.join(BACKUP))?, first.bytes());
    Ok(())
}

#[test]
fn the_writer_rechecks_both_files_after_lock_contention() -> io::Result<()> {
    let path = Folder::new()?;
    for name in [FILE, BACKUP] {
        let mut a = path.open();
        let guard = File::create(path.0.join(Profile::LOCK))?;
        guard.try_lock()?;
        a.sync(trip());
        assert_eq!(a.blocked(), None);
        let other = Profile {
            distance: 6.,
            ..trip()
        }
        .bytes();
        fs::write(path.0.join(name), &other)?;
        drop(guard);
        a.flush(trip());
        assert_eq!(a.blocked(), Some(Issue::Changed));
        assert_eq!(fs::read(path.0.join(name))?, other);
        fs::remove_file(path.0.join(name))?;
    }
    Ok(())
}

#[test]
fn a_failed_open_retries_on_exit_without_touching_the_other_slot() -> io::Result<()> {
    let path = Folder::new()?;
    let mut book = RecordStore::open(path.0.clone());
    let record = Records {
        best: [720, 930],
        ..Records::default()
    };
    let lock = path.0.join(Records::LOCK);
    fs::create_dir(&lock)?;
    book.sync(record);
    assert!(book.record_note().is_some());
    assert!(!path.0.join(Records::NAME).exists());
    fs::remove_dir(&lock)?;
    book.flush(record);
    assert_eq!(book.record_note(), None);
    assert_eq!(RecordStore::open(path.0.clone()).profile(), record);
    assert!(!path.0.join(FILE).exists());
    Ok(())
}

#[test]
fn a_failed_rename_removes_only_its_own_temporary_file() -> io::Result<()> {
    let path = Folder::new()?;
    let old = path.0.join(".staging-interrupted");
    fs::write(&old, b"earlier")?;
    fs::create_dir(path.0.join(FILE))?;
    assert!(replace(&path.0, FILE, b"partial").is_err());
    assert_eq!(fs::read(old)?, b"earlier");
    assert_eq!(fs::read_dir(&path.0)?.count(), 2);
    Ok(())
}

#[test]
fn interrupted_files_from_an_earlier_process_do_not_exhaust_the_save_names() -> io::Result<()> {
    let path = Folder::new()?;
    for n in 0..=32 {
        fs::write(
            path.0.join(format!(".staging-{}-{n}", std::process::id())),
            b"old",
        )?;
    }
    replace(&path.0, FILE, &trip().bytes())?;
    assert_eq!(path.open().profile(), trip());
    assert_eq!(fs::read_dir(&path.0)?.count(), 34);
    Ok(())
}

#[test]
fn a_repaired_pair_dismisses_once_when_the_player_leaves_the_title() -> io::Result<()> {
    let path = Folder::new()?;
    fs::write(path.0.join(BACKUP), trip().bytes())?;
    fs::write(path.0.join(Records::PRIOR), Records::default().bytes())?;
    let mut a = path.open();
    let mut book = RecordStore::open(path.0.clone());
    let mut levels = LevelStore::open(path.0.clone());
    let mut note = a.combined_notice(&book, true);
    assert_eq!(note, Some("Checkpoint and records restored."));
    a.sync(a.profile());
    book.sync(book.profile());
    assert!(!a.update_notice(&mut book, &mut levels, true, &mut note));
    a.update_notice(&mut book, &mut levels, false, &mut note);
    assert_eq!(note, None);
    a.update_notice(&mut book, &mut levels, true, &mut note);
    assert_eq!(note, None);
    Ok(())
}

#[test]
fn a_paused_retry_redraws_only_when_the_notice_changes() -> io::Result<()> {
    let path = Folder::new()?;
    let mut a = path.open();
    let mut book = RecordStore::open(path.0.clone());
    let mut levels = LevelStore::open(path.0.clone());
    let guard = File::create(path.0.join(Profile::LOCK))?;
    guard.try_lock()?;
    let mut note = None;
    a.sync(trip());
    assert!(a.update_notice(&mut book, &mut levels, false, &mut note));
    assert_eq!(note, Some(issue_note(Issue::Busy)));
    assert!(!a.update_notice(&mut book, &mut levels, false, &mut note));
    drop(guard);
    a.sync(trip());
    assert!(a.update_notice(&mut book, &mut levels, false, &mut note));
    assert_eq!(note, None);
    assert!(!a.update_notice(&mut book, &mut levels, false, &mut note));
    Ok(())
}

#[test]
fn the_title_reports_both_a_restored_checkpoint_and_a_blocked_route_book() -> io::Result<()> {
    let path = Folder::new()?;
    fs::write(path.0.join(FILE), b"torn")?;
    fs::write(path.0.join(BACKUP), trip().bytes())?;
    fs::write(path.0.join(Records::NAME), b"CFRL\x02future")?;
    let mut a = path.open();
    let book = RecordStore::open(path.0.clone());
    let opening = Some("Checkpoint restored. Records are temporary.");
    assert_eq!(a.combined_notice(&book, true), opening);
    a.sync(a.profile());
    assert_eq!(a.notice(), None);
    assert_eq!(a.combined_notice(&book, true), opening);
    assert_eq!(a.combined_notice(&book, false), book.record_note());
    assert!(
        book.record_note()
            .is_some_and(|n| n.contains("flight steering"))
    );
    assert_eq!(fs::read(path.0.join(Records::NAME))?, b"CFRL\x02future");
    Ok(())
}

#[test]
fn a_busy_writer_defers_repeated_attempts_and_saves_the_latest_after_backoff() -> io::Result<()> {
    let path = Folder::new()?;
    let mut a = path.open();
    let guard = File::create(path.0.join(Profile::LOCK))?;
    guard.try_lock()?;
    a.sync(trip());
    let before = Instant::now();
    a.sync(trip());
    assert!(
        a.retry_at()
            .is_some_and(|due| due >= before + Duration::from_millis(150))
    );
    drop(guard);
    // Force both sides of the retry boundary without sleeping in the test.
    let latest = Profile {
        distance: 8.88,
        ..trip()
    };
    a.set_retry_at(Some(Instant::now() + Duration::from_secs(3600)));
    a.sync(latest);
    assert!(!path.0.join(FILE).exists());
    a.set_retry_at(Some(Instant::now()));
    a.sync(latest);
    assert_eq!(a.notice(), None);
    assert_eq!(path.open().profile(), latest);
    Ok(())
}

#[test]
fn cancelling_a_deferred_first_save_does_not_install_an_empty_profile() -> io::Result<()> {
    let path = Folder::new()?;
    let mut a = path.open();
    let lock = path.0.join(Profile::LOCK);
    fs::create_dir(&lock)?;
    let before = Instant::now();
    let mut settings = a.profile();
    settings.options.muted = true;
    a.sync(settings);
    assert!(
        a.retry_at()
            .is_some_and(|due| due >= before + Duration::from_secs(1))
    );
    fs::remove_dir(&lock)?;
    a.flush(Profile::default());
    assert_eq!(a.notice(), None);
    assert!(!path.0.join(FILE).exists());
    Ok(())
}

#[test]
fn a_route_repair_survives_the_title_but_does_not_hide_a_story_conflict() -> io::Result<()> {
    let path = Folder::new()?;
    let winner = trip();
    let mut stale = path.open();
    path.open().sync(winner);
    stale.sync(Profile {
        distance: 5.,
        ..winner
    });
    fs::write(path.0.join(Records::PRIOR), Records::default().bytes())?;
    let mut book = RecordStore::open(path.0.clone());
    book.sync(book.profile());
    assert_eq!(
        stale.combined_notice(&book, true),
        Some("Checkpoint read-only. Records restored.")
    );
    assert_eq!(
        stale.combined_notice(&book, false),
        Some(issue_note(Issue::Changed))
    );
    assert_eq!(
        path.open().combined_notice(&book, true),
        Some(RECORDS_RESTORED)
    );
    assert_eq!(path.open().combined_notice(&book, false), None);
    assert_eq!(path.open().profile(), winner);
    Ok(())
}

#[test]
fn retrying_directory_sync_never_rotates_the_backup_twice() -> io::Result<()> {
    let path = Folder::new()?;
    let mut a = path.open();
    let previous = trip();
    let latest = Profile {
        distance: 7.7,
        ..previous
    };
    a.sync(previous);
    a.sync(latest);
    // Both renames are visible but the directory's final sync is pending.
    a.set_retry_at(Some(Instant::now()));
    a.sync(latest);
    assert_eq!(a.notice(), None);
    assert_eq!(fs::read(path.0.join(BACKUP))?, previous.bytes());
    assert_eq!(path.open().profile(), latest);
    Ok(())
}
