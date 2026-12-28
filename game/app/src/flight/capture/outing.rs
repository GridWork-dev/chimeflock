//! Run with --outing-capture. Only synthetic sessions and the offscreen
//! target are involved, even on a machine that has a real adventure save.
use cf_gameplay::flight::Species;
mod dance;
mod detours;
mod proof;
mod reprise;
mod secrets;
pub(super) fn verify(sheet: &mut Sheet, homecoming: Session) -> Result<()> {
    let stamps = homecoming.records;
    if !(stamps.kite && stamps.toy && stamps.parade && stamps.lotus) || stamps.encore {
        return Err("Missing first-visit stamps at the Aviary".into());
    }
    proof::run(homecoming, |_, s| {
        let v = s.presented.ok_or("Missing outing camera")?;
        sheet.render(s, s.game.interpolated(s.debt as f32), v);
        Ok(())
    })?;
    eprintln!(
        "PASS Linked adventure. Continued the earned mixed colony through the ferry, with all four festival stamps intact."
    );

    detours::run()?;
    secrets::run()?;
    check_journal(sheet)
}
use super::{Key, Result, Session, Sheet, fs};
use crate::flight::{camera::View, folio::Page};
use cf_gameplay::flight::{
    ceremony::Lesson,
    journey::{Chapter, Outing, Place, Progress},
};
pub(in crate::flight) use dance::film;
use glam::vec3;

fn veteran(place: Place) -> Progress {
    Progress {
        place,
        fitted: true,
        through: true,
        toy: true,
        lesson: Lesson::Final,
        wins: 1,
        trusted: true,
        groups: [Species::Starling, Species::Beetle, Species::Starling],
        upstream: place == Place::Canal,
        finished: true,
        outing: Outing {
            chapter: Chapter::Audience,
            curve: true,
            song: true,
            fish: true,
            weaver: true,
            ..Outing::default()
        },
    }
}

fn at_the_side_gate() -> Session {
    let mut s = Session::default();
    s.resume_journey(Progress {
        outing: Outing::default(),
        ..veteran(Place::Aviary)
    });
    s
}

pub(in crate::flight) fn stills() -> Result<()> {
    fs::create_dir_all("target/flight")?;
    let mut sheet = Sheet::create(1600, 900)?;
    interface(&mut sheet)?;
    // Use the gameplay camera and hints as a second check on the staged views.
    sheet.resize(1280, 720);
    proof::run(at_the_side_gate(), |name, s| {
        let v = s.presented.ok_or("Missing outing camera")?;
        sheet.save(
            &format!("outing-play-{name}.png"),
            s,
            s.game.interpolated(s.debt as f32),
            v,
        )
    })?;
    settings(&mut sheet, &mut Session::default())
}

pub(super) fn interface(sheet: &mut Sheet) -> Result<()> {
    journal(sheet, false)?;
    journal(sheet, true)?;
    menu_stills(sheet)
}

fn journal(sheet: &mut Sheet, small: bool) -> Result<()> {
    let mut s = Session::default();
    let progress = veteran(Place::Aviary);
    s.resume_journey(progress);
    let _ = s.advance(0.02, 16. / 9., |_, _, _| {});
    s.key(Key::Enter, true);
    if !s.journal_open() {
        return Err("The adventure journal did not open".into());
    }
    let (w, h, suffix) = if small {
        (960, 720, "-small")
    } else {
        (1600, 900, "")
    };
    sheet.resize(w, h);
    let aspect = w as f32 / h as f32;
    for (page, key, name) in [
        (Page::Map, Key::Digit1, "map"),
        (Page::Quests, Key::Digit2, "quests"),
        (Page::Wardrobe, Key::Digit3, "wardrobe"),
        (Page::Colony, Key::Digit4, "colony"),
        (Page::Techniques, Key::Digit5, "techniques"),
    ] {
        s.key(key, true);
        if s.folio.page != page {
            return Err(format!("Journal missed {name}").into());
        }
        if page == Page::Wardrobe {
            s.key(Key::KeyR, true);
            for _ in 0..4 {
                s.key(Key::ArrowRight, true);
                s.key(Key::ArrowDown, true);
            }
        }
        let (p, v) = s.advance(0.04, aspect, |_, _, _| {});
        sheet.save(&format!("outing-{name}{suffix}.png"), &s, p, v)?;
        if page == Page::Wardrobe {
            s.key(Key::KeyV, true);
            let (p, v) = s.advance(0.04, aspect, |_, _, _| {});
            sheet.save(&format!("outing-mantle{suffix}.png"), &s, p, v)?;
        }
    }
    s.key(Key::Escape, true);
    if s.profile().journey != Some(progress) {
        return Err("Preview changed the adventure".into());
    }
    // The return visit has the longest quest rail and adds a third
    // silhouette to the flight diagram. Check both at the minimum width.
    let mut later = progress;
    later.outing.chapter = Chapter::Home;
    later.outing.rain_best = 417;
    later.outing.silk = true;
    later.groups[0] = Species::Spider;
    s.resume_journey(later);
    s.advance(0.025, aspect, |_, _, _| {});
    s.key(Key::Enter, true);
    s.key(Key::Digit2, true);
    for (lead, name) in [
        (cf_gameplay::flight::journey::Lead::Race, "crossing"),
        (cf_gameplay::flight::journey::Lead::Silk, "silk"),
        (cf_gameplay::flight::journey::Lead::Encore, "song"),
    ] {
        for _ in 0..s.folio.rows(later) {
            if s.folio.lead(later) == lead {
                break;
            }
            s.key(Key::ArrowDown, true);
        }
        if s.folio.lead(later) != lead {
            return Err(format!("Missing {lead:?}").into());
        }
        let (p, v) = s.advance(0.04, aspect, |_, _, _| {});
        sheet.save(&format!("outing-journal-{name}{suffix}.png"), &s, p, v)?;
    }
    s.key(Key::Digit4, true);
    let (p, v) = s.advance(0.04, aspect, |_, _, _| {});
    sheet.save(&format!("outing-three-groups{suffix}.png"), &s, p, v)?;
    if s.profile().journey != Some(later) {
        return Err("Reading a best time changed the flock".into());
    }
    Ok(())
}
fn settings(sheet: &mut Sheet, s: &mut Session) -> Result<()> {
    sheet.resize(1440, 810);
    for (name, place, eye, aim) in [
        (
            "ferry",
            Place::Canal,
            vec3(-1., 2., -22.),
            vec3(-5., 1.4, -16.),
        ),
        (
            "landing",
            Place::Canal,
            vec3(2., 4., 8.),
            vec3(9., 1.5, 16.),
        ),
        (
            "weaver",
            Place::Canal,
            vec3(-12.8, 2.4, -11.75),
            vec3(-13., 2.94, -4.),
        ),
        ("opera", Place::Opera, vec3(0., 3., 19.), vec3(0., 3., -8.)),
        ("stage", Place::Opera, vec3(5., 3., 4.), vec3(0., 3., -12.)),
        (
            "shoal",
            Place::Opera,
            vec3(-7., 6., 21.),
            vec3(-11., 1., 14.),
        ),
    ] {
        let mut visit = veteran(place);
        if place == Place::Canal {
            visit.outing = Outing::default();
        }
        s.resume_journey(visit);
        s.hidden = true;
        for _ in 0..25 {
            s.advance(1. / 30., 16. / 9., |_, _, _| {});
        }
        let pose = s.game.pose;
        let v = View {
            eye,
            aim,
            fov: 53f32.to_radians(),
            aspect: 16. / 9.,
        };
        sheet.save(&format!("outing-{name}.png"), s, pose, v)?;
    }
    Ok(())
}

fn check_journal(sheet: &mut Sheet) -> Result<()> {
    use crate::flight::folio::Layout;
    use gilrs::Button;
    let mut s = Session::default();
    s.resume_journey(veteran(Place::Canal));
    s.key(Key::ShiftLeft, true);
    s.key(Key::ShiftLeft, false);
    let (pose, v) = s.advance(0.08, 16. / 9., |_, _, _| {});
    if !s.game.slipping() {
        return Err("Could not enter journal in flight".into());
    }
    let before = s.profile();
    let clock = (s.game.ticks, s.debt);
    let (w, h) = (
        sheet.output.texture().width(),
        sheet.output.texture().height(),
    );
    let aspect = w as f32 / h as f32;
    s.key(Key::Enter, true);
    let mut previous = None;
    let mut high = 0;
    for page in Page::ALL {
        if !s.journal_open() || s.folio.page != page {
            return Err(format!("Unreachable page {page:?}").into());
        }
        let (p, view) = s.advance(0.05, aspect, |_, _, _| {});
        sheet.render(&s, p, view);
        high = high.max(sheet.hud.vertices.len());
        if sheet.renderer.caption_bytes() != super::Hud::RESERVED_BYTES as u64
            || !sheet.hud.within_reserve()
        {
            return Err(format!("Journal grew its first upload on {page:?}").into());
        }
        let bytes = sheet.pixels()?;
        if previous
            .replace(bytes.clone())
            .is_some_and(|prior: Vec<u8>| {
                prior
                    .iter()
                    .zip(&bytes)
                    .filter(|(a, b)| a.abs_diff(**b) > 8)
                    .count()
                    < bytes.len() / 100
            })
        {
            return Err(format!("No visible change on {page:?}").into());
        }
        if page == Page::Wardrobe {
            s.menu_button(Button::DPadRight);
            if s.fitting() == before.journey.map(|p| p.outing.outfit) {
                return Err("Controller missed the fitting".into());
            }
        }
        if page != Page::Techniques {
            s.menu_button(Button::RightTrigger);
        }
    }
    let size = sheet.hud.extent();
    let b = Layout::new(size);
    let pointer = Some(glam::vec2(b.x + b.w - 54., b.y + 46.) / size);
    s.journal_click(pointer, size, true);
    s.journal_click(pointer, size, false);
    if s.menu.is_some()
        || s.profile() != before
        || (s.game.ticks, s.debt) != clock
        || !s.game.slipping()
        || s.presented.map(|v| v.eye) != Some(v.eye)
        || s.game.interpolated(s.debt as f32).feet != pose.feet
    {
        return Err("The journal changed the paused flight, camera or profile".into());
    }
    eprintln!("PASS Journal. 5 pages, reversible fittings and a paused host.");
    eprintln!("Journal HUD peak {high} vertices, no buffer growth.");
    Ok(())
}

#[cfg(test)]
#[test]
fn opening_the_journal_never_reallocates_the_hud() -> Result<()> {
    let mut hud = crate::flight::hud::Hud::new()?;
    let initial = hud.vertices.capacity();
    let mut high = 0;
    for aspect in [1., 4. / 3., 16. / 9., 21. / 9.] {
        let mut s = at_the_side_gate();
        s.advance(0.02, aspect, |_, _, _| {});
        s.key(Key::Enter, true);
        for page in Page::ALL {
            assert_eq!(s.folio.page, page);
            let (p, v) = s.advance(0., aspect, |_, _, _| {});
            hud.draw(&s, p, v, false, false);
            let count = hud.vertices.len();
            eprintln!("{page:?} {aspect:.2}   {count} ink vertices");
            high = high.max(count);
            s.key(Key::KeyE, true);
        }
    }
    assert_eq!(
        hud.vertices.capacity(),
        initial,
        "HUD grew at a peak of {high} vertices"
    );
    Ok(())
}

fn menu_stills(sheet: &mut Sheet) -> Result<()> {
    use crate::flight::panel::{Choice, Panel};
    // Start from the same synthetic save at both sizes, then navigate with
    // ordinary selection events so a broken return path fails the captures.
    for (width, height, suffix) in [(1600, 900, ""), (960, 720, "-small")] {
        sheet.resize(width, height);
        let mut s = Session::welcome(Default::default(), None);
        if s.panel != Panel::First || s.menu != Some(0) {
            return Err("New game was not the first option".into());
        }
        let aspect = width as f32 / height as f32;
        let (p, v) = s.advance(0.04, aspect, |_, _, _| {});
        sheet.save(&format!("menu-new{suffix}.png"), &s, p, v)?;
        s.resume_journey(veteran(Place::Opera));
        s.front();
        let save = s.profile();
        s.key(Key::KeyI, true);
        let (p, v) = s.advance(0.04, aspect, |_, _, _| {});
        sheet.save(&format!("menu-viewer{suffix}.png"), &s, p, v)?;
        s.key(Key::Escape, true);
        for (choice, page, name) in [
            (None, Panel::Title, "continue"),
            (Some(Choice::Practice), Panel::Practice, "practice"),
            (Some(Choice::Back), Panel::Title, ""),
            (Some(Choice::Settings), Panel::Settings, "settings"),
            (Some(Choice::Controls), Panel::Controls, "controls"),
            (Some(Choice::Back), Panel::Settings, ""),
            (Some(Choice::Listen), Panel::Listen, "sound"),
            (Some(Choice::Back), Panel::Settings, ""),
            (Some(Choice::Back), Panel::Title, ""),
            (Some(Choice::New), Panel::Replace, "replace"),
            (Some(Choice::Back), Panel::Title, ""),
            (Some(Choice::Continue), Panel::Journey, "paused"),
        ] {
            if let Some(item) = choice {
                super::night::runs::select(&mut s, item)?;
                if item == Choice::Continue {
                    s.key(Key::Escape, true);
                }
            }
            if s.menu.is_none() || s.panel != page || s.profile() != save {
                return Err(format!("Menu path missed {page:?} or changed the save").into());
            }
            if !name.is_empty() {
                let (p, v) = s.advance(0.04, aspect, |_, _, _| {});
                sheet.save(&format!("menu-{name}{suffix}.png"), &s, p, v)?;
                if page == Panel::Controls {
                    s.move_selection(2);
                    sheet.save(&format!("menu-steering{suffix}.png"), &s, p, v)?;
                    s.pad = true;
                    sheet.save(&format!("menu-controller{suffix}.png"), &s, p, v)?;
                    s.pad = false;
                }
            }
        }
        for (key, name) in [(Key::Digit1, "chimes"), (Key::Digit2, "bell")] {
            let mut practice = Session::default();
            practice.key(key, true);
            let (p, v) = practice.advance(0.04, aspect, |_, _, _| {});
            sheet.save(&format!("practice-{name}{suffix}.png"), &practice, p, v)?;
        }
    }
    Ok(())
}
