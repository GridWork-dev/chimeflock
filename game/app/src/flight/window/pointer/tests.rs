use super::*;
use crate::flight::folio::Layout;
use cf_gameplay::flight::Species;
use cf_gameplay::flight::journey::{Chapter, DOCK, Place, Progress};

#[test]
fn double_clicking_back_cannot_start_a_second_action_in_a_different_panel()
-> crate::flight::Result<()> {
    use crate::flight::{hud::Hud, panel::Choice};
    let mut hud = Hud::new()?;
    let now = Instant::now();
    let p = Progress {
        place: Place::Street,
        fitted: true,
        ..Default::default()
    };
    assert!(p.valid());
    for panel in [Panel::Practice, Panel::Settings] {
        for aspect in [1., 4. / 3., 16. / 9., 21. / 9.] {
            let mut s = Session::default();
            s.resume_journey(p);
            s.pause(true);
            s.panel = panel;
            let (pose, view) = s.advance(0., aspect, |_, _, _| {});
            hud.draw(&s, pose, view, false, false);
            let size = hud.extent();
            let back = (0..size.y as usize)
                .map(|y| Vec2::new(120., y as f32))
                .filter(|point| {
                    hud.menu_at(panel, *point / size)
                        .is_some_and(|(row, _)| panel.rows()[row] == Choice::Back)
                })
                .collect::<Vec<_>>();
            assert!(back.len() >= 32);
            for point in [back[2], back[back.len() / 2], back[back.len() - 3]] {
                let mut mouse = Pointer::default();
                s.panel = panel;
                s.menu = Some(0);
                let expected = s.profile();
                for when in [now, now + Duration::from_millis(138)] {
                    mouse.position = Some(point / size);
                    click(&mut mouse, &mut s, &hud, when);
                }
                assert_eq!(s.profile(), expected, "{panel:?} at {point}");
                assert_eq!(s.panel, Panel::Journey);
                assert_eq!(s.menu, Some(Panel::Journey.home_row(panel)));
            }
        }
    }
    #[cfg(feature = "dev-viewer")]
    {
        let mut s = Session::default();
        let mut mouse = Pointer::default();
        s.pause(true);
        s.panel = Panel::Listen;
        let first = s.audio.index;
        for _ in 0..2 {
            mouse.position = Some(Vec2::new(120., hud.extent().y * 0.5 - 164.) / hud.extent());
            click(&mut mouse, &mut s, &hud, now);
        }
        assert_eq!(
            s.audio.index,
            first + 2,
            "repeated adjustments remain instant"
        );
    }
    Ok(())
}

fn click(mouse: &mut Pointer, s: &mut Session, hud: &Hud, at: Instant) {
    let mut last = at;
    mouse.press(
        s,
        hud,
        MouseButton::Left,
        s.want_mouse && s.menu.is_none(),
        at,
        &mut last,
    );
    mouse.release(s, hud, MouseButton::Left, at, &mut last);
}

fn outing(place: Place) -> Session {
    let mut s = Session::default();
    let p = Progress {
        fitted: true,
        through: true,
        wins: 1,
        lesson: cf_gameplay::flight::ceremony::Lesson::Final,
        trusted: true,
        finished: true,
        groups: [Species::Starling, Species::Beetle, Species::Starling],
        place,
        outing: cf_gameplay::flight::journey::Outing {
            chapter: Chapter::Audience,
            curve: true,
            ..Default::default()
        },
        ..Default::default()
    };
    assert!(p.valid());
    s.resume_journey(p);
    s.advance(0.03, 1.6, |_, _, _| {});
    s
}

fn draw(s: &mut Session, hud: &mut Hud) -> Vec2 {
    let (pose, view) = s.advance(0., 1.6, |_, _, _| {});
    hud.draw(s, pose, view, false, false);
    hud.extent()
}

#[test]
fn a_double_click_may_open_a_wardrobe_draft_but_not_wear_it() -> crate::flight::Result<()> {
    let mut hud = Hud::new()?;
    let mut mouse = Pointer::default();
    let mut s = outing(Place::Aviary);
    let initial = s.profile();
    s.open_journal();
    for key in [Key::Digit3, Key::KeyD, Key::Digit4] {
        s.key(key, true);
        s.key(key, false);
    }
    assert_eq!(s.folio.page, Page::Colony);
    let size = draw(&mut s, &mut hud);
    let layout = Layout::new(size);
    mouse.position = Some(Vec2::new(layout.x + 42., layout.y + 574.) / size);
    let now = Instant::now();
    for elapsed in [0, 150] {
        click(
            &mut mouse,
            &mut s,
            &hud,
            now + Duration::from_millis(elapsed),
        );
        assert_eq!(s.folio.page, Page::Wardrobe);
        assert_eq!(
            s.profile(),
            initial,
            "unexpected outfit change at {elapsed}ms"
        );
    }
    click(&mut mouse, &mut s, &hud, now + Duration::from_millis(600));
    assert_ne!(s.profile(), initial);
    Ok(())
}

#[test]
fn closing_an_overlay_at_the_dock_requires_another_gesture_to_board() -> crate::flight::Result<()> {
    let mut hud = Hud::new()?;
    let now = Instant::now();
    for key in [
        Key::Enter,
        #[cfg(feature = "dev-viewer")]
        Key::KeyI,
        Key::Escape,
    ] {
        for captured in [true, false] {
            let mut s = outing(Place::Canal);
            s.game.pose.feet = DOCK.with_y(0.);
            assert!(s.night.as_ref().is_some_and(|n| n.at_boat(s.game.pose)));
            s.want_mouse = captured;
            s.key(key, true);
            s.key(key, false);
            let size = draw(&mut s, &mut hud);
            let point = match key {
                Key::Enter => {
                    let layout = Layout::new(size);
                    Vec2::new(layout.x + layout.w - 50., layout.y + 44.)
                }
                Key::KeyI => Vec2::new(size.x - 60., 43.),
                _ => Vec2::new(145., size.y * 0.5 - 164.),
            };
            let mut mouse = Pointer {
                position: Some(point / size),
                ..Default::default()
            };
            click(&mut mouse, &mut s, &hud, now);
            assert!(s.menu.is_none() && !s.viewing(), "{key:?}");
            if s.want_mouse {
                mouse.position = None;
            }
            click(&mut mouse, &mut s, &hud, now + Duration::from_millis(112));
            s.advance(0.03, 1.6, |_, _, _| {});
            assert!(
                !s.night.as_ref().is_some_and(|n| n.in_passage()),
                "boarded after {key:?}"
            );
            click(&mut mouse, &mut s, &hud, now + Duration::from_millis(680));
            s.advance(0.03, 1.6, |_, _, _| {});
            assert!(s.night.as_ref().is_some_and(|n| n.in_passage()));
        }
    }
    Ok(())
}

#[test]
fn resuming_and_turning_the_camera_allows_an_immediate_strike() -> crate::flight::Result<()> {
    let mut hud = Hud::new()?;
    let mut s = outing(Place::Canal);
    s.game.pose.feet = DOCK.with_y(0.);
    s.want_mouse = true;
    s.pause(true);
    let size = draw(&mut s, &mut hud);
    let now = Instant::now();
    let mut mouse = Pointer {
        position: Some(Vec2::new(145., size.y * 0.5 - 164.) / size),
        ..Default::default()
    };
    click(&mut mouse, &mut s, &hud, now);
    assert!(s.menu.is_none() && s.want_mouse);
    mouse.position = None;
    for _ in 0..5 {
        mouse.aim(Vec2::X * 2.);
    }
    click(&mut mouse, &mut s, &hud, now + Duration::from_millis(64));
    s.advance(0.03, 1.6, |_, _, _| {});
    assert!(s.night.as_ref().is_some_and(|n| n.in_passage()));
    Ok(())
}

#[test]
fn a_second_click_only_follows_story_when_deliberate() -> crate::flight::Result<()> {
    use crate::flight::{
        archive::{Profile, Record},
        folio::Hit,
    };
    use cf_gameplay::flight::journey::Lead;
    let mut hud = Hud::new()?;
    let now = Instant::now();
    for aspect in [4. / 3., 16. / 9.] {
        for millis in [88, 126, 242, 411, 610] {
            let mut s = outing(Place::Aviary);
            s.open_journal();
            for key in [Key::Digit2, Key::ArrowDown, Key::ArrowDown] {
                s.key(key, true);
            }
            let (pose, view) = s.advance(0., aspect, |_, _, _| {});
            hud.draw(&s, pose, view, false, false);
            let size = hud.extent();
            let (_, at, span) = Layout::new(size)
                .actions(false)
                .find(|a| a.0 == Hit::Apply)
                .ok_or("No primary command")?;
            let mut mouse = Pointer {
                position: Some((at + 0.5 * span) / size),
                ..Default::default()
            };
            click(&mut mouse, &mut s, &hud, now);
            assert_eq!(s.checkpoint.map(|p| p.outing.pin), Some(Lead::Song));
            click(
                &mut mouse,
                &mut s,
                &hud,
                now + Duration::from_millis(millis),
            );
            let saved = Profile::parse(&s.profile().bytes()).map_err(|_| "Invalid journey")?;
            let deliberate = millis == 610;
            assert_eq!(
                saved.journey.map(|p| p.outing.pin),
                Some(if deliberate { Lead::Story } else { Lead::Song }),
                "{aspect} at {millis}ms"
            );
            assert_eq!(s.folio.revision, 1 + u32::from(deliberate));
        }
    }
    Ok(())
}

#[test]
fn arrow_edits_repeat_but_double_undo_never_closes_or_flips_the_book() -> crate::flight::Result<()>
{
    use crate::flight::folio::Hit;
    let mut hud = Hud::new()?;
    let now = Instant::now();
    for aspect in [4. / 3., 16. / 9.] {
        for page in [Key::Digit3, Key::Digit4, Key::Digit5] {
            for delay in [88, 126, 242, 411] {
                let mut s = outing(Place::Aviary);
                s.open_journal();
                s.key(page, true);
                let progress = s.checkpoint.ok_or("No checkpoint")?;
                let (pose, view) = s.advance(0., aspect, |_, _, _| {});
                hud.draw(&s, pose, view, false, false);
                let size = hud.extent();
                let layout = Layout::new(size);
                let (_, right) = layout.adjusters(s.folio.page, s.folio.row)[1];
                let mut mouse = Pointer {
                    position: Some(right / size),
                    ..Default::default()
                };
                click(&mut mouse, &mut s, &hud, now);
                assert!(s.folio.changed(progress));
                if page != Key::Digit3 {
                    click(&mut mouse, &mut s, &hud, now + Duration::from_millis(88));
                    assert!(!s.folio.changed(progress));
                    click(&mut mouse, &mut s, &hud, now + Duration::from_millis(168));
                    assert!(s.folio.changed(progress));
                }
                let (_, at, span) = layout
                    .actions(true)
                    .find(|a| a.0 == Hit::Undo)
                    .ok_or("No undo")?;
                mouse.position = Some((at + 0.5 * span) / size);
                for millis in [600, 600 + delay] {
                    click(
                        &mut mouse,
                        &mut s,
                        &hud,
                        now + Duration::from_millis(millis),
                    );
                    assert!(
                        s.journal_open() && !s.folio.flying && !s.folio.changed(progress),
                        "{page:?} at {millis}ms"
                    );
                }
            }
        }
    }
    Ok(())
}

#[test]
fn skipping_the_shatter_cannot_also_choose_the_button_underneath() -> crate::flight::Result<()> {
    let mut hud = Hud::new()?;
    let now = Instant::now();
    for (row, delay) in [88, 126, 242, 411].into_iter().enumerate() {
        let mut s = outing(Place::Square);
        s.pause(true);
        s.panel = Panel::Broken;
        s.fracture_age = 0.;
        assert!(s.recovering());
        let size = draw(&mut s, &mut hud);
        let position = (0..size.y as usize)
            .map(|y| Vec2::new(120., y as f32) / size)
            .find(|&point| {
                hud.menu_at(Panel::Broken, point)
                    .is_some_and(|(i, _)| i == row)
            })
            .ok_or("Missing recovery row")?;
        let mut mouse = Pointer {
            position: Some(position),
            ..Default::default()
        };
        click(&mut mouse, &mut s, &hud, now);
        assert!(!s.recovering());
        click(&mut mouse, &mut s, &hud, now + Duration::from_millis(delay));
        assert_eq!((s.panel, s.menu, s.quit), (Panel::Broken, Some(0), false));
    }
    Ok(())
}
