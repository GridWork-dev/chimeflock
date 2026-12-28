//! The timed First Night route stays identical. Each extra sample starts
//! after its scene has loaded, with its own warm frames and fresh times.
use super::super::tap;
use super::{ASPECT, HZ, Instant, Key, Result, Session, Sheet, timing};
use crate::flight::{folio::Page, inspect::Subject};
use cf_gameplay::flight::journey::{Chapter, opera::Beat, rehearsal::outing::OutingReel};

const REPLAYS: &[(&str, Subject)] = &[
    ("Carp bend", Subject::RiverBend),
    ("Awning", Subject::AwningWeaver),
    ("Sisters", Subject::Opera),
    ("Moon ropes", Subject::MoonRopes),
    ("Rain gallery", Subject::RainGallery),
    ("Silk spiders", Subject::SilkSpider),
    ("Moving seam", Subject::MovingSeam),
    ("Second song", Subject::Encore),
    ("Last dance", Subject::LastDance),
];

fn scenes(mut draw: impl FnMut(&str, &mut Session, u16, f64) -> Result<()>) -> Result<()> {
    // Use the viewer's authored lenses, including its transport. The masks,
    // flock and scenery move in the real simulation, two ticks per frame.
    for &(name, subject) in REPLAYS {
        let mut s = Session::default();
        tap(&mut s, Key::KeyI);
        let study = s.inspect.as_mut().ok_or("Missing viewer")?;
        study.select(subject);
        s.gallery.begin(subject);
        s.gallery.open = false;
        let frames = subject.last_tick().ok_or("Missing outing replay")? / 2;
        draw(name, &mut s, frames, 2. / f64::from(HZ))?;
        let step = s
            .inspect
            .as_ref()
            .is_some_and(|i| i.playing && i.tick == 2 * frames);
        let n = s.world().night.ok_or("Missing outing simulation")?;
        let o = n.progress.outing;
        let earned = match subject {
            Subject::RiverBend => o.curve,
            Subject::AwningWeaver => o.weaver,
            Subject::Opera => o.chapter == Chapter::Audience,
            Subject::MoonRopes => o.chapter == Chapter::Moon,
            Subject::RainGallery => o.rain_best > 0,
            Subject::SilkSpider => o.silk,
            Subject::MovingSeam => {
                n.hall.keeper.rematch && n.hall.last_result(n.age) == Some(Beat::Mended)
            }
            Subject::Encore => o.encore,
            Subject::LastDance => o.danced && n.finale.is_none(),
            _ => false,
        };
        if !step || !earned {
            return Err(format!("{name} did not complete its timed action").into());
        }
    }

    // A static map redraw is a cost per request. Only the wardrobe is
    // animated in a paused window, capped to 30 Hz. No frame advances play.
    let mut s = Session::default();
    s.resume_journey(OutingReel::MoonRopes.start().0.progress);
    s.advance(1. / 60., ASPECT, |_, _, _| {});
    let saved = s.profile();
    let frozen = s.game.ticks;
    for (name, key, page) in [
        ("Map redraw", Key::Enter, Page::Map),
        ("Wardrobe", Key::Digit3, Page::Wardrobe),
        ("Open cloak", Key::KeyV, Page::Wardrobe),
    ] {
        tap(&mut s, key);
        draw(name, &mut s, 120, 1. / 30.)?;
        if !s.journal_open()
            || s.folio.page != page
            || s.folio.flying != (key == Key::KeyV)
            || s.game.ticks != frozen
            || s.profile() != saved
        {
            return Err(format!("{name} did not preserve the paused scene").into());
        }
    }
    Ok(())
}

pub(super) fn benchmark(sheet: &mut Sheet) -> Result<()> {
    eprintln!(
        "Second outing, separate samples. {} in-engine replays followed by journal redraws.",
        REPLAYS.len()
    );
    let reserved = sheet.moving_capacity();
    let mut peak = 0;
    scenes(|name, s, frames, dt| {
        let mut times = Vec::with_capacity(usize::from(frames));
        let (p, v) = s.advance(0., ASPECT, |_, _, _| {});
        for _ in 0..8 {
            sheet.render(s, p, v);
        }
        sheet.gpu.device.poll(wgpu::PollType::wait_indefinitely())?;
        for _ in 0..frames {
            let start = Instant::now();
            let (p, v) = s.advance(dt, ASPECT, |_, _, _| {});
            sheet.render(s, p, v);
            sheet.gpu.device.poll(wgpu::PollType::wait_indefinitely())?;
            times.push(start.elapsed().as_secs_f64() * 1000.);
            peak = peak.max(
                size_of_val(sheet.moving.vertices.as_slice())
                    + size_of_val(sheet.moving.marks.as_slice()),
            );
        }
        let actual = sheet.moving_capacity();
        if reserved != actual {
            return Err(format!(
                "{name} grew moving geometry from {reserved:?} to {actual:?} CPU/Metal bytes"
            )
            .into());
        }
        timing(name, &mut times)
    })?;
    eprintln!(
        "Outing moving geometry peak {peak} bytes. CPU {} and Metal {} bytes unchanged.",
        reserved.0, reserved.1
    );
    Ok(())
}

#[test]
fn timed_scenes_advance_replays_but_preserve_paused_play() -> Result<()> {
    assert!(scenes(|_, _, _, _| Ok(())).is_err());
    let mut rematch = false;
    scenes(|_, s, frames, dt| {
        rematch |= s
            .inspect
            .as_ref()
            .is_some_and(|i| i.subject == Subject::MovingSeam);
        for _ in 0..frames {
            s.advance(dt, ASPECT, |_, _, _| {});
        }
        Ok(())
    })?;
    assert!(rematch, "include the moving seam in the measured replays");
    Ok(())
}
