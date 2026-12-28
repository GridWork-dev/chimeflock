//! The viewer stills come through the same searchable controls and
//! the real input player. A renamed, empty or truncated study fails capture.
use super::{ASPECT, Key, Result, Session, Sheet};
use crate::flight::inspect::Subject;
use cf_gameplay::flight::journey::opera::reprise::EYE;
use glam::vec3;

pub(super) fn stills(sheet: &mut Sheet) -> Result<()> {
    use Subject::*;
    let mut s = Session::welcome(Default::default(), None);
    let saved = s.profile();
    s.key(Key::KeyI, true);
    for (subject, tick, name, clean) in [
        (WindCarp, 130, "index", false),
        (WindCarp, 170, "turn", true),
        (WindCarp, 267, "lantern", true),
        (WindCarp, 586, "trust", true),
        (Sleeve, 196, "sleeve", true),
        (Feint, 191, "feint", true),
        (Children, 180, "children", true),
        (Spectators, 228, "gallery", true),
        (Recovery, 2615, "recovery", true),
        (RiverBend, 260, "bend", true),
        (AwningWeaver, 151, "weaver", true),
        (Opera, 258, "opera", true),
        (MoonRopes, 807, "moon", true),
        (RainGallery, 193, "rise", true),
        (RainGallery, 290, "rain", true),
        (RainGallery, 369, "dive", true),
        (LanternBoat, 317, "boat", true),
        (RainGallery, 545, "west-rail", true),
        (SilkSpider, 322, "pearl", true),
        (SilkSpider, 545, "seam", true),
        (SilkSpider, 674, "mended", true),
        (MovingSeam, 507, "slip", true),
        (MovingSeam, 1148, "pull", true),
        (MovingSeam, 1354, "bow", true),
        (Pearl, 104, "keeper", true),
        (SilkTurn, 68, "anchor", true),
        (Encore, 651, "shadow", true),
        (Encore, 1168, "curtain", true),
        (Mend, 921, "mend", true),
    ] {
        s.hidden = false;
        s.key(Key::Slash, true);
        if !s.gallery.query.is_empty() {
            s.key(Key::Escape, true);
        }
        s.search_text(subject.name());
        s.key(Key::Enter, true);
        let i = s.inspect.as_mut().ok_or("Viewer unavailable from title")?;
        if i.subject != subject || i.subject.last_tick().is_none_or(|last| last < tick) {
            return Err(format!("Missing study {subject:?} at tick {tick}").into());
        }
        i.seek(tick);
        if i.tick != tick {
            return Err(format!("Study {subject:?} stopped at {} before {tick}", i.tick).into());
        }
        if !clean {
            // Enter focuses the performance. Restore the filter before
            // showing the search sheet, then clear it to show the index.
            s.key(Key::Tab, true);
            if !s.gallery.open || s.gallery.query.is_empty() {
                return Err("Tab did not restore the selected search".into());
            }
            let (pose, view) = s.advance(0., ASPECT, |_, _, _| {});
            sheet.save("viewer-search.png", &s, pose, view)?;
            s.key(Key::Backspace, true);
            s.key(Key::Escape, true);
            s.key(Key::ArrowDown, true);
            s.key(Key::ArrowDown, true);
            if s.searching()
                || !s.gallery.open
                || !s.gallery.query.is_empty()
                || s.inspect.as_ref().is_none_or(|i| i.subject != subject)
            {
                return Err("Opening the scene index changed the displayed take".into());
            }
        }
        if clean {
            s.key(Key::KeyH, true);
        }
        let (pose, view) = s.advance(0., ASPECT, |_, _, _| {});
        sheet.save(&format!("viewer-{name}.png"), &s, pose, view)?;
        // Extra study angles use exactly the same pose and materials as the
        // live take, including the position of the boat on this race tick.
        let mut angle = |label, aim, arm| {
            let mut lens = view;
            lens.eye = aim + arm;
            lens.aim = aim;
            sheet.save(label, &s, pose, lens)
        };
        if subject == Pearl {
            let center = EYE + vec3(0., 0.38, -1.);
            angle("viewer-maskwork.png", center, vec3(0., 0.32, 3.74))?;
            angle("viewer-lantern-back.png", center, vec3(2.19, 1.82, -2.9))?;
        }
        if subject == LanternBoat {
            angle("viewer-scull.png", view.aim, vec3(-2.84, 0.47, 0.79))?;
        }
    }
    s.key(Key::KeyI, true);
    if !s.title || s.inspect.is_some() || s.profile() != saved {
        return Err("The viewer changed the host session".into());
    }
    Ok(())
}
