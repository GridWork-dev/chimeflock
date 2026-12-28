//! Application-level checks with the same event queue, picture, score and
//! save codec as play. There is no call to Archive::local in this module.
use cf_gameplay::flight::Species;
mod outing;
mod profile;
mod saves;
use super::{
    ASPECT, Cue, HZ, Impulse, Input, Key, LENGTH, Lesson, Performance, Phase, Place, Result, Score,
    Session, Sheet, feed, fs, vec2,
};
use crate::flight::{
    archive::{Archive, Profile, Record, RecordStore},
    panel::Panel,
    records::Records,
};
pub(in crate::flight) use profile::frame_profile;
use std::{
    path::PathBuf,
    time::{Instant, SystemTime, UNIX_EPOCH},
};

struct Scratch(PathBuf);
impl Scratch {
    fn create() -> Result<Self> {
        let root = PathBuf::from("target/flight");
        fs::create_dir_all(&root)?;
        let name = format!(
            "test-night-{}-{}",
            std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
        );
        let path = root.join(name);
        fs::create_dir(&path)?;
        Ok(Self(path))
    }
    fn read(&self) -> Archive {
        Archive::open(self.0.clone())
    }
    fn book(&self) -> RecordStore {
        RecordStore::open(self.0.clone())
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        for name in [
            Profile::NAME,
            Profile::PRIOR,
            Profile::LOCK,
            Records::NAME,
            Records::PRIOR,
            Records::LOCK,
        ] {
            let _ = fs::remove_file(self.0.join(name));
        }
        let _ = fs::remove_dir(&self.0);
    }
}

pub(in crate::flight) fn verify(sheet: &mut Sheet) -> Result<Session> {
    super::awning::crossing(None)?;
    super::turns::pair(None)?;
    let storage = Scratch::create()?;
    let mut disk = storage.read();
    let mut book = storage.book();
    let mut s = Session::welcome_with_records(
        disk.profile(),
        book.profile(),
        disk.combined_notice(&book, true),
    );
    let mut run = Performance::new(true);
    let mut score = Score::new();
    let mut buffer = [0f32; 800];
    let mut visited = Vec::new();
    let mut learned = Vec::new();
    let mut checkpoints = 0;
    let mut first_charge = None;
    let mut homecoming = None;
    let mut heard = Vec::new();
    let mut mask_fractured = false;
    let mut strips = false;
    let mut peak = 0.0f32;
    let mut joined = false;
    let mut lit = false;
    let mut wet = false;
    let mut tapped = false;
    let mut full = false;
    let mut called = false;
    for tick in 0..LENGTH {
        let (p, v) = run.step(&mut s, |cue, weight, pan| {
            called |= full && cue == Cue::Recall;
            score.play(cue, weight, pan);
            if !heard.contains(&cue) {
                heard.push(cue);
            }
        })?;
        let n = s.night.as_ref().ok_or("Missing first night")?;
        if !s.mouse_aim() {
            return Err("The campaign recording left Fly to aim".into());
        }
        if let Some((Impulse::Launch(wind), 0.)) = s.game.pulse() {
            tapped |= wind == 0.;
            full |= wind == 1. && n.progress.mixed() && !n.progress.finished;
        }
        if !visited.contains(&n.progress.place) {
            visited.push(n.progress.place);
        }
        if !learned.contains(&n.progress.lesson) {
            learned.push(n.progress.lesson);
        }
        if n.progress.mixed() {
            if let [Some(first), Some(last)] = n.brushed {
                strips |= s.game.groups[first] == Species::Starling
                    && s.game.groups[last] == Species::Beetle;
            }
            joined |= n.progress.finished;
        }
        mask_fractured |= n.broken();
        if !lit
            && n.ox
                .as_ref()
                .is_some_and(|o| (0.04..0.08).contains(&o.ring_age()))
        {
            sheet.check_accent(&s, p, v, super::super::LightCheck::Bell)?;
            lit = true;
        }
        if !wet
            && n.progress.place == Place::Aviary
            && !s.title
            && n.age > 1.82
            && s.world()
                .accent(p.time)
                .ripples
                .iter()
                .any(|r| r[3] > 0.18 && (0.115..0.155).contains(&r[2]))
        {
            sheet.check_accent(&s, p, v, super::super::LightCheck::Foot)?;
            wet = true;
        }
        if book.profile() != s.records {
            book.sync(s.records);
            let restored = storage.book();
            if restored.profile() != s.records
                || restored.record_note().is_some()
                || book.record_note().is_some()
            {
                return Err("Could not restore the festival journal".into());
            }
        }
        let profile = s.profile();
        if profile != disk.profile() {
            disk.sync(profile);
            let loaded = storage.read();
            if loaded.profile() != profile || loaded.notice().is_some() || disk.notice().is_some() {
                return Err(format!("Could not restore night checkpoint {checkpoints}").into());
            }
            let restored_book = storage.book();
            let mut restored = Session::welcome_with_records(
                loaded.profile(),
                restored_book.profile(),
                loaded.combined_notice(&restored_book, true),
            );
            super::tap(&mut restored, Key::Enter);
            if restored.profile() != profile
                || restored.title
                || restored.records != s.records
                || restored.game.groups != s.game.groups
            {
                return Err("Continue changed the colony or journal, or did not enter play".into());
            }
            if profile.journey.is_some_and(|p| p.place == Place::Square) {
                first_charge.get_or_insert(profile);
            }
            // Continue this same saved fitting through the green arch.
            // The film carries on through the gold arch to the procession.
            if profile
                .journey
                .is_some_and(|p| p.place == Place::Aviary && p.finished && p.mixed())
            {
                homecoming.get_or_insert(restored);
            }
            checkpoints += 1;
            sheet.render(&s, p, v);
        } else if tick % 120 == 0 {
            sheet.render(&s, p, v);
        }
        score.theme(s.theme());
        score.mix(p.velocity.length(), p.velocity.y, p.scatter, &mut buffer);
        for &sample in &buffer {
            if !sample.is_finite() {
                return Err("Non-finite sample in night mix".into());
            }
            peak = peak.max(sample.abs());
        }
    }
    run.check(&s)?;
    if !tapped || !full || !called {
        return Err("Missing tap, charged mixed takeoff or its recall".into());
    }
    eprintln!("PASS Campaign Launch. Tap, full wind-up and separate recall with Fly to aim.");
    let saved = storage.book().profile();
    if !(saved.kite && saved.toy && saved.parade && saved.lotus) || saved.encore {
        return Err(format!("Expected just the four first-visit stamps. Found {saved:?}").into());
    }
    eprintln!("PASS Four festival stamps restored on the first visit.");
    if !lit || !wet {
        return Err(format!("Missed material response. Ring {lit} Sole {wet}").into());
    }
    sheet.gpu.device.poll(wgpu::PollType::wait_indefinitely())?;
    let required_cues = [
        Cue::LaunchReady,
        Cue::Split,
        Cue::Recall,
        Cue::Answer,
        Cue::Sweep,
        Cue::Interrupt,
        Cue::Meet,
        Cue::Shell,
        Cue::Trust,
    ];
    if visited
        != [
            Place::Aviary,
            Place::Street,
            Place::Square,
            Place::Garden,
            Place::Canal,
        ]
        || learned != [Lesson::Charge, Lesson::Sweep, Lesson::Final]
        || checkpoints < 15
        || !strips
        || mask_fractured
        || !joined
        || !(0.04..=1.).contains(&peak)
        || !required_cues.iter().all(|c| heard.contains(c))
    {
        return Err(format!("First night checks failed. {visited:?} {learned:?} {checkpoints} checkpoints. Separate ribbon paths {strips}. Joined {joined}. Peak {peak:.3}, cues {heard:?}").into());
    }
    let charge = first_charge.ok_or("Missing first visit to the square")?;
    saves::exercise(&storage, charge, s.profile(), saved)?;
    eprintln!(
        "PASS First night. {} districts, recovery, mixed recall, {checkpoints} restored checkpoints.",
        visited.len()
    );
    eprintln!(
        "Both ribbons brushed by distinct species. {} different cues, peak {peak:.3}.",
        heard.len()
    );
    homecoming.ok_or_else(|| "No mixed homecoming to take to the ferry".into())
}

// The stills show the default nearby choice. The offscreen proof
// plays through the same loss twice and tries both exits.
pub(super) fn recovery(sheet: &mut Sheet) -> Result<()> {
    recover(Some(sheet), false).map(drop)
}

fn recover(mut sheet: Option<&mut Sheet>, home: bool) -> Result<Session> {
    let mut s = Session::welcome(Default::default(), None);
    let mut run = Performance::new(true);
    let mut missed = false;
    for _ in 0..120 * 42 {
        let (p, v) = run.step(&mut s, |_, _, _| {})?;
        if let Some(o) = s.night.as_ref().and_then(|n| n.ox.as_ref()) {
            if !missed && o.misses > 0 && o.time > 0.36 {
                if let Some(sheet) = sheet.as_deref_mut() {
                    sheet.save("night-miss.png", &s, p, v)?;
                }
                missed = true;
            }
            if o.lesson == Lesson::Sweep {
                break;
            }
        }
    }
    let learned = s.checkpoint.ok_or("No saved answer")?;
    if !missed || learned.lesson != Lesson::Sweep {
        return Err("The missed pass never reached recovery".into());
    }
    let mut hits = 0;
    for _ in 0..120 * 45 {
        let o = s
            .night
            .as_ref()
            .and_then(|n| n.ox.as_ref())
            .ok_or("Lost the sweep")?;
        let toward = o.sweep_point(0.5) - s.game.pose.feet;
        let mut input = Input::default();
        if matches!(o.phase, Phase::Pivot | Phase::Sweep) {
            input.movement = vec2(toward.x, -toward.z).clamp_length_max(1.);
        }
        if o.phase == Phase::Pivot && o.time < 0.015 {
            super::tap(&mut s, Key::Tab);
        }
        feed(&mut s, input, false);
        let (p, v) = s.advance(1. / f64::from(HZ), ASPECT, |cue, _, _| {
            if matches!(cue, Cue::Stumble | Cue::Crack) {
                hits += 1;
            }
        });
        if s.menu.is_some() && s.panel == Panel::Broken {
            feed(&mut s, Input::default(), false);
            let frozen = s.game.pose;
            for frame in 1..=90 {
                let (p, v) = s.advance(1. / 60., ASPECT, |_, _, _| {});
                if frame == 24
                    && let Some(sheet) = sheet.as_deref_mut()
                {
                    sheet.save("night-fracture.png", &s, p, v)?;
                }
            }
            if s.game.pose != frozen || s.recovering() {
                return Err("Mask break did not freeze the fight and show a choice".into());
            }
            if let Some(sheet) = sheet.as_deref_mut() {
                sheet.save("night-break.png", &s, p, v)?;
            }
            if hits != 3 || s.checkpoint != Some(learned) {
                return Err("Mask break lost the earlier answer".into());
            }
            let mut expected = learned;
            if home {
                expected.place = Place::Aviary;
                expected.upstream = false;
                super::runs::select(&mut s, crate::flight::panel::Choice::Home)?;
            } else {
                super::tap(&mut s, Key::Enter);
            }
            for _ in 0..99 {
                s.advance(1. / f64::from(HZ), ASPECT, |_, _, _| {});
            }
            let (p, v) = s.advance(0., ASPECT, |_, _, _| {});
            if s.menu.is_some()
                || s.checkpoint != Some(expected)
                || s.night
                    .as_ref()
                    .is_none_or(|n| n.mask != 3 || n.progress != expected)
                || s.game.groups != expected.groups
            {
                return Err("Recovery changed the saved lesson, colony, location or mask".into());
            }
            if let Some(sheet) = sheet {
                sheet.save("night-revive.png", &s, p, v)?;
            }
            if !home {
                eprintln!("Recovered nearby from three impacts with the charge answer intact.");
            }
            return Ok(s);
        }
    }
    Err(format!("The failure route did not reach a break after {hits} impacts").into())
}

fn timing(name: &str, times: &mut [f64]) -> Result<()> {
    if times.is_empty() {
        return Err(format!("No frames for {name}").into());
    }
    times.sort_by(f64::total_cmp);
    let mean = times.iter().sum::<f64>() / times.len() as f64;
    let q = |p: usize| times[(times.len() - 1) * p / 100];
    let slow = times.iter().filter(|&&t| t > 1000. / 60.).count();
    eprintln!(
        "{name:12} {:4} frames   mean {mean:5.2}   p50 {:5.2}   p95 {:5.2}   p99 {:5.2}   max {:6.2}   over 16.67 ms {slow}",
        times.len(),
        q(50),
        q(95),
        q(99),
        q(100)
    );
    Ok(())
}

pub(in crate::flight) fn benchmark() -> Result<()> {
    let mut sheet = Sheet::create(1920, 1080)?;
    let initial = sheet.moving_capacity();
    let mut peak_bytes = 0;
    let mut s = Session::welcome(Default::default(), None);
    let mut run = Performance::new(true);
    for _ in 0..16 {
        let (p, v) = s.advance(0., ASPECT, |_, _, _| {});
        sheet.render(&s, p, v);
    }
    sheet.gpu.device.poll(wgpu::PollType::wait_indefinitely())?;
    let mut bins: [Vec<f64>; 8] = std::array::from_fn(|_| Vec::new());
    let mut all = Vec::new();
    for _ in 0..LENGTH / 2 {
        let start = Instant::now();
        run.step(&mut s, |_, _, _| {})?;
        let (p, v) = run.step(&mut s, |_, _, _| {})?;
        sheet.render(&s, p, v);
        sheet.gpu.device.poll(wgpu::PollType::wait_indefinitely())?;
        let dt = start.elapsed().as_secs_f64() * 1000.;
        peak_bytes = peak_bytes.max(
            size_of_val(sheet.moving.vertices.as_slice())
                + size_of_val(sheet.moving.marks.as_slice()),
        );
        let n = s.night.as_ref().ok_or("No active journey")?;
        let bin = match n.progress.place {
            Place::Aviary if s.title => 0,
            Place::Aviary => 1,
            Place::Street => 2,
            Place::Square => match n.ox.as_ref().map(|o| o.phase) {
                Some(Phase::Pivot | Phase::Sweep) => 4,
                Some(Phase::Bow) | None => 5,
                _ => 3,
            },
            Place::Garden => 6,
            Place::Canal => 7,
            Place::Opera => return Err("First-night tour entered the theatre".into()),
        };
        bins[bin].push(dt);
        all.push(dt);
    }
    run.check(&s)?;
    eprintln!(
        "1920x1080 Printed, ms per frame with individual Metal completion. No display, readback, sound or disk."
    );
    for (i, name) in [
        "Title",
        "Aviary",
        "Street",
        "Charge",
        "Turn & sweep",
        "Bow & parade",
        "Garden",
        "Canal",
    ]
    .iter()
    .enumerate()
    {
        timing(name, &mut bins[i])?;
    }
    let (cpu, gpu) = sheet.moving_capacity();
    eprintln!(
        "Moving geometry peak {peak_bytes} bytes. CPU {} to {cpu}, Metal {} to {gpu} bytes.",
        initial.0, initial.1
    );
    timing("All", &mut all)?;
    outing::benchmark(&mut sheet)
}
