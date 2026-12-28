//! Only a scratch profile is ever opened. Continue is exercised through the
//! title menu, independently of the live rehearsal that earned the checkpoint.
use super::{
    ASPECT, Action, HZ, Impulse, Input, Key, LENGTH, Performance, Place, Result, Session, feed,
    right_click, tap,
};
use crate::flight::{
    archive::{Archive, Profile, Record},
    panel::{
        Choice::{self, *},
        Panel,
    },
};
use cf_gameplay::flight::{ceremony::Lesson, journey::SIDE_GATE};
use gilrs::Button;
use std::{
    fs,
    path::{Path, PathBuf},
};

struct Scratch(PathBuf);
impl Scratch {
    fn new(name: &str) -> Result<Self> {
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/night-tests");
        fs::create_dir_all(&base)?;
        let path = base.join(format!("resume-{name}-{}", std::process::id()));
        fs::create_dir(&path)?;
        Ok(Self(path))
    }
    fn open(&self) -> Archive {
        Archive::open(self.0.clone())
    }
    fn title(&self) -> Session {
        let a = self.open();
        Session::welcome(a.profile(), a.notice())
    }
    fn first_save(&self) -> (Archive, Session) {
        let mut a = self.open();
        let mut s = self.title();
        tap(&mut s, Key::Enter);
        a.sync(s.profile());
        (a, s)
    }
    fn resume(&self) -> Session {
        let mut s = self.title();
        assert_eq!(s.panel, Panel::Title);
        tap(&mut s, Key::Enter);
        assert!(!s.title && s.menu.is_none());
        s
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn tick(s: &mut Session) {
    s.advance(1. / f64::from(HZ), ASPECT, |_, _, _| {});
}
fn choose(s: &mut Session, choices: &[Choice]) -> Result<()> {
    for item in choices {
        let row = s.panel.rows().iter().position(|x| x == item);
        let row = row.ok_or("missing choice")?;
        let here = s.menu.ok_or("menu closed")?;
        s.move_selection(row as i32 - here as i32);
        tap(s, Key::Enter);
    }
    Ok(())
}

#[test]
fn a_torn_header_has_no_version_and_can_use_the_previous_checkpoint() -> Result<()> {
    let temp = Scratch::new("recovery")?;
    let (mut archive, mut s) = temp.first_save();
    let saved = s.profile();
    tap(&mut s, Key::KeyM);
    archive.sync(s.profile());
    fs::write(temp.0.join(Profile::NAME), b"CFAV")?;
    assert_eq!(temp.resume().profile(), saved);
    Ok(())
}

#[test]
fn a_newer_backup_appearing_during_play_is_left_untouched() -> Result<()> {
    let temp = Scratch::new("other-version")?;
    let (mut archive, mut s) = temp.first_save();
    let saved = s.profile();
    let backup = temp.0.join(Profile::PRIOR);
    let future = b"CFAV\x04future";
    fs::write(&backup, future)?;
    s.scroll(1.);
    archive.sync(s.profile());
    assert_eq!(fs::read(&backup)?, future);
    assert!(archive.notice().is_some());
    let mut reopened = temp.open();
    assert_eq!(reopened.profile(), saved);
    reopened.flush(s.profile());
    assert!(reopened.notice().is_some());
    assert_eq!(fs::read(backup)?, future);
    assert_eq!(temp.open().profile(), saved);
    Ok(())
}

fn customize(temp: &Scratch) -> Result<Profile> {
    let mut s = temp.title();
    let original = s.camera.distance;
    choose(&mut s, &[Settings, Picture, Zoom, Motion, Back])?;
    choose(&mut s, &[Controls, Look, Keys, Bind(4)])?;
    tap(&mut s, Key::KeyG);
    choose(&mut s, &[Bind(0)])?;
    tap(&mut s, Key::Escape);
    assert_eq!(s.panel, Panel::Keys);
    assert_eq!(s.keys.key(Key::KeyW), Some(Key::KeyW));
    tap(&mut s, Key::Escape);
    assert_eq!(s.panel, Panel::Controls);
    assert!(s.keys.bind_pad(0, Button::West));
    assert!(s.options.steady && s.options.sensitivity > 1. && s.camera.distance > original);
    Ok(s.profile())
}

#[test]
fn continue_restores_each_earned_checkpoint_and_the_upstream_shortcut() -> Result<()> {
    let temp = Scratch::new("continue")?;
    let mut archive = temp.open();
    let mut expected = customize(&temp)?;
    archive.sync(expected);
    let mut s = temp.title();
    assert_eq!(s.panel, Panel::First);
    let mut run = Performance::new(false);
    for _ in 0..LENGTH {
        run.step(&mut s, |_, _, _| {})?;
        let p = s.night.as_ref().ok_or("journey ended early")?.progress;
        if s.title || Some(p) == archive.profile().journey {
            continue;
        }
        assert_eq!(s.checkpoint, Some(p));
        archive.sync(s.profile());
        assert_eq!(archive.notice(), None);
        let mut next = temp.resume();
        expected.journey = Some(p);
        assert_eq!(next.profile(), expected);
        let n = next.night.as_ref().ok_or("lost journey")?;
        assert_eq!(n.progress, p);
        assert_eq!(next.game.groups, p.groups);
        let lesson = (p.place == Place::Square && !p.opened()).then_some(p.lesson);
        assert_eq!(n.ox.as_ref().map(|o| o.lesson), lesson);
        if lesson == Some(Lesson::Sweep) {
            // Only the isolated sweep resumes beyond the rolling float.
            assert_eq!(next.game.pose.feet, glam::vec3(3., 0., -12.));
            assert!((next.camera.yaw - 135_f32.to_radians()).abs() < 1e-4);
        } else {
            assert_eq!(next.game.pose.feet, p.place.spawn(p.upstream).0);
        }
        next.key(Key::KeyG, true);
        tick(&mut next);
        assert!(!next.game.slipping(), "Took off before release at {p:?}");
        next.key(Key::KeyG, false);
        tick(&mut next);
        assert!(next.game.slipping(), "Cannot launch after continuing {p:?}");
    }
    run.check(&s)?;

    // Leave home by the side gate. The same canal now faces the other way.
    tap(&mut s, Key::Escape);
    choose(&mut s, &[Home])?;
    for _ in 0..1200 {
        let d = SIDE_GATE - s.game.pose.feet;
        let movement = glam::vec2(d.x, -d.z).clamp_length_max(1.);
        let i = Input {
            movement,
            ..Input::default()
        };
        feed(&mut s, i, false);
        tick(&mut s);
        if s.checkpoint.is_some_and(|p| p.upstream) {
            break;
        }
    }
    archive.sync(s.profile());
    let mut canal = temp.resume();
    let p = canal.checkpoint.ok_or("lost canal")?;
    assert!(p.upstream && p.place == Place::Canal);
    assert_eq!(canal.game.pose.feet, Place::Canal.spawn(true).0);
    assert!(canal.camera.yaw.cos() < -0.99);
    tap(&mut canal, Key::Escape);
    choose(&mut canal, &[Home])?;
    let p = canal.checkpoint.ok_or("lost return home")?;
    assert!(p.place == Place::Aviary && p.finished && p.mixed() && !p.upstream);
    Ok(())
}

#[test]
fn new_game_requires_confirmation_and_keeps_controls_and_camera() -> Result<()> {
    let temp = Scratch::new("replace")?;
    let mut archive = temp.open();
    let mut expected = customize(&temp)?;
    let mut s = Session::welcome(expected, None);
    let mut run = Performance::new(false);
    for _ in 0..LENGTH {
        run.step(&mut s, |_, _, _| {})?;
        if s.checkpoint.is_some_and(|p| p.fitted) {
            break;
        }
    }
    let saved = s.profile();
    assert!(saved.journey.is_some_and(|p| p.fitted));
    archive.sync(saved);
    let mut s = temp.title();
    choose(&mut s, &[New])?;
    assert_eq!(s.panel, Panel::Replace);
    tap(&mut s, Key::Enter); // Default is to keep the current night.
    assert_eq!(s.panel, Panel::Title);
    assert_eq!(s.profile(), saved);
    choose(&mut s, &[New, Confirm])?;
    archive.sync(s.profile());
    let mut fresh = temp.resume();
    expected.journey = Some(Default::default());
    assert_eq!(fresh.profile(), expected);
    assert_eq!(fresh.keys.button(Button::South), Button::West);
    let jump = fresh.keys.button(Button::West);
    fresh.queue(Action::Button(jump, true), 0.);
    tick(&mut fresh);
    assert!(!fresh.game.grounded());
    tap(&mut fresh, Key::KeyR);
    tap(&mut fresh, Key::ShiftLeft);
    tick(&mut fresh);
    assert!(!fresh.game.slipping());
    fresh.key(Key::KeyG, true);
    for _ in 0..HZ as usize / 2 {
        tick(&mut fresh);
        assert!(!fresh.game.slipping());
    }
    fresh.key(Key::KeyG, false);
    tick(&mut fresh);
    assert_eq!(fresh.game.pulse(), Some((Impulse::Launch(1.), 0.)));
    // Wind and flight are distinct. Releasing the remapped key leaves
    // the mask aloft until a separate right click calls the flock.
    for _ in 0..HZ as usize / 4 {
        tick(&mut fresh);
        assert!(fresh.game.slipping());
    }
    right_click(&mut fresh);
    tick(&mut fresh);
    assert!(!fresh.game.slipping());
    Ok(())
}
