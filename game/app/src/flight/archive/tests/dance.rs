//! The closing dance is remembered beside the adventure, never inside it.
use super::*;
use crate::flight::session::Session;

fn finished() -> Profile {
    let mut p = trip();
    if let Some(j) = &mut p.journey {
        j.finished = true;
        j.outing.chapter = Chapter::Home;
    }
    p
}
fn dance(path: &Folder) -> DanceStore {
    DanceStore::open(path.0.clone())
}
fn open(path: &Folder) -> Session {
    let mut s = Session::welcome(path.open().profile(), None);
    s.remember_dance(dance(path).profile());
    s
}
fn mark(s: &mut Session) {
    if let Some(p) = &mut s.checkpoint {
        p.outing.danced = true;
    }
}

#[test]
fn a_finished_dance_survives_a_restart_and_never_stops_the_adventure_saving() -> io::Result<()> {
    let path = Folder::new()?;
    path.open().sync(finished());
    let before = fs::read(path.0.join(FILE))?;

    // Opening an adventure from before the dance writes nothing.
    let mut s = open(&path);
    assert_eq!(s.danced(), Danced(false));
    let (mut story, mut last) = (path.open(), dance(&path));
    story.sync(s.profile());
    last.sync(s.danced());
    assert!(!path.0.join(Danced::NAME).exists());
    assert_eq!(fs::read(path.0.join(FILE))?, before);

    // The dance writes its own file. The adventure keeps saving after it.
    mark(&mut s);
    story.sync(s.profile());
    last.sync(s.danced());
    assert_eq!(fs::read(path.0.join(FILE))?, before);
    s.camera.distance += 0.5;
    story.sync(s.profile());
    assert_eq!(story.notice(), None);
    assert_ne!(fs::read(path.0.join(FILE))?, before);

    let again = open(&path);
    assert_eq!(again.danced(), Danced(true));
    assert!(again.checkpoint.is_some_and(|p| p.valid()));
    Ok(())
}

#[test]
fn a_new_game_an_older_backup_or_a_torn_file_lets_the_square_gather_again() -> io::Result<()> {
    let path = Folder::new()?;
    path.open().sync(finished());
    dance(&path).sync(Danced(true));
    assert_eq!(open(&path).danced(), Danced(true));

    // A checkpoint from before the ferry home cannot have danced.
    path.open().sync(trip());
    let s = open(&path);
    assert_eq!(s.danced(), Danced(false));
    dance(&path).sync(s.danced());
    path.open().sync(finished());
    assert_eq!(open(&path).danced(), Danced(false));

    // Lose the file entirely and only the dance comes back.
    dance(&path).sync(Danced(true));
    for name in [Danced::NAME, Danced::PRIOR] {
        fs::write(path.0.join(name), b"CFLD\x01torn")?;
    }
    let s = open(&path);
    assert_eq!(s.danced(), Danced(false));
    assert_eq!(s.profile(), finished());
    Ok(())
}

#[test]
fn a_refused_adventure_leaves_its_dance_alone() -> io::Result<()> {
    // A newer build's adventure opens as an empty one that never saves.
    for body in [&b"CFAV\x7ftomorrow"[..], b"torn"] {
        let path = Folder::new()?;
        dance(&path).sync(Danced(true));
        let kept = fs::read(path.0.join(Danced::NAME))?;
        for name in [FILE, BACKUP] {
            fs::write(path.0.join(name), body)?;
        }
        let mut story = path.open();
        assert!(story.blocked().is_some());
        let s = open(&path);
        assert_eq!(s.danced(), Danced(false));
        let mut last = dance(&path);
        last.follow(&mut story, s.danced(), false);
        last.follow(&mut story, s.danced(), true);
        assert_eq!(fs::read(path.0.join(Danced::NAME))?, kept);
    }
    // Another copy took over the adventure. Its dance is its own.
    let path = Folder::new()?;
    path.open().sync(finished());
    let (mut stale, mut last) = (path.open(), dance(&path));
    let mut s = open(&path);
    let mut other = finished();
    other.distance += 1.;
    path.open().sync(other);
    mark(&mut s);
    // The dance changes nothing in the adventure, so only a look at the
    // file itself can tell.
    stale.sync(s.profile());
    assert_eq!(stale.blocked(), None);
    last.follow(&mut stale, s.danced(), true);
    assert_eq!(stale.blocked(), Some(Issue::Changed));
    assert!(!path.0.join(Danced::NAME).exists());
    // A healthy adventure carries it along.
    let mut story = path.open();
    dance(&path).follow(&mut story, Danced(true), false);
    assert_eq!(dance(&path).profile(), Danced(true));
    Ok(())
}

#[test]
fn the_dance_waits_for_an_adventure_still_being_saved_or_repaired() -> io::Result<()> {
    let path = Folder::new()?;
    path.open().sync(finished());
    dance(&path).sync(Danced(true));
    let (mut story, mut last) = (path.open(), dance(&path));
    // Another program holds the lock while the player confirms New game.
    let guard = fs::File::create(path.0.join(Profile::LOCK))?;
    guard.lock()?;
    story.sync(trip());
    assert!(story.pending());
    last.follow(&mut story, Danced(false), false);
    assert_eq!(dance(&path).profile(), Danced(true));
    drop(guard);
    story.flush(trip());
    assert!(!story.pending());
    last.follow(&mut story, Danced(false), false);
    assert_eq!(dance(&path).profile(), Danced(false));

    // A torn adventure plays its backup and is repaired first.
    path.open().sync(finished());
    fs::write(path.0.join(FILE), b"torn")?;
    let mut story = path.open();
    assert!(story.recovered());
    let mut last = dance(&path);
    last.follow(&mut story, Danced(true), true);
    assert_eq!(dance(&path).profile(), Danced(false));
    story.sync(story.profile());
    last.follow(&mut story, Danced(true), true);
    assert_eq!(dance(&path).profile(), Danced(true));
    Ok(())
}

#[test]
fn a_newer_dance_file_is_left_alone() -> io::Result<()> {
    let path = Folder::new()?;
    let future = b"CFLD\x02tomorrow".to_vec();
    fs::write(path.0.join(Danced::NAME), &future)?;
    let mut store = dance(&path);
    store.sync(Danced(true));
    assert_eq!(fs::read(path.0.join(Danced::NAME))?, future);
    for value in [false, true] {
        assert_eq!(Danced::parse(&Danced(value).bytes()), Ok(Danced(value)));
    }
    Ok(())
}
