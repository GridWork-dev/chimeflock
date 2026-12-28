//! The last dance through the live pilot. One route feeds the recording,
//! its score, the offscreen proof and the stills.
use super::{
    super::{ASPECT, BufWriter, Cue, IsTerminal, Pose, Score, Sheet, View, Write, aim, feed, lens},
    Chapter, Place, Progress, Result, Session,
    proof::Trip,
};
use crate::flight::{guidance::prompt::brief, records::Records};
use cf_gameplay::flight::{
    DT, HZ,
    journey::{
        finale::{self, Act, Finale},
        rehearsal::outing::OutingReel,
    },
};

/// Resolve the reel's inputs into stick, trigger and button events, then
/// advance the game exactly as a redraw does.
fn step(s: &mut Session, tick: u16, play: impl FnMut(Cue, f32, f32)) -> Result<(Pose, View)> {
    let n = s.night.as_ref().ok_or("The dance left the journey")?;
    let (input, strike) = OutingReel::LastDance.input(tick, n, &s.game);
    let (yaw, tilt) = lens(s, n);
    aim(s, yaw, tilt, input);
    feed(s, input, strike);
    Ok(s.advance(1. / f64::from(HZ), ASPECT, play))
}

fn finale(s: &Session) -> Option<Finale> {
    s.night.as_ref().and_then(|n| n.finale)
}

fn danced(s: &Session) -> bool {
    finale(s).is_none() && s.checkpoint.is_some_and(|p| p.outing.danced)
}

/// Names a frame once, a moment after each act settles.
#[derive(Default)]
struct Shutter(Vec<&'static str>);

impl Shutter {
    const NAMES: [&str; 9] = [
        "dance-square",
        "dance-ring",
        "dance-steps",
        "dance-echo",
        "dance-leap",
        "dance-air",
        "dance-again",
        "dance-card",
        "dance-free",
    ];

    fn frame(&mut self, s: &Session) -> Option<&'static str> {
        let n = s.night.as_ref()?;
        let [square, ring, steps, echo, leap, air, again, card, free] = Self::NAMES;
        let name = match n.finale {
            Some(f) => match f.act {
                Act::Waiting if n.dance_invitation(&s.game, s.game.pose) => {
                    (s.game.pose.horizontal_speed() < 0.3).then_some(ring)
                }
                Act::Waiting => (f.age > 1.4).then_some(square),
                Act::Steps if f.round == 0 => (f.age > 0.5).then_some(steps),
                Act::Steps => (f.age > 0.9).then_some(again),
                Act::Echo if f.round == 0 => (f.age > 1.).then_some(echo),
                Act::Leap if f.round == 0 => (f.age > 0.4).then_some(leap),
                Act::Air if f.round == 0 => (f.age > 1.).then_some(air),
                Act::Close => (f.age > 2.6).then_some(card),
                _ => None,
            },
            None => n.since_dance().is_some_and(|t| t > 1.).then_some(free),
        }?;
        (!self.0.contains(&name)).then(|| {
            self.0.push(name);
            name
        })
    }
}

/// Come home on the ferry with the same save and follow nothing but the
/// story marker to the ring. Dance both rounds, bow and walk away free.
pub(super) fn run(
    home: Progress,
    records: Records,
    show: &mut impl FnMut(&str, &Session) -> Result<()>,
) -> Result<()> {
    let mut s = Session::default();
    s.records = records;
    s.resume_journey(home);
    let mut t = Trip {
        s,
        tick: 0,
        cues: Vec::new(),
    };
    t.stage(Place::Canal, Chapter::Home)?;
    for place in [Place::Aviary, Place::Street, Place::Square] {
        t.wait(60);
        for _ in 0..2400 {
            let at = t.s.goal(t.s.game.pose).at;
            let at = at.ok_or("The story lost its marker")?;
            let on = (at - t.s.game.pose.feet).with_y(0.);
            // Walk on through an arch instead of easing up to its sill.
            t.steer(on.normalize_or_zero() * on.length().max(3.));
            t.step();
            let here = t.s.night.as_ref().map(|n| n.progress.place);
            if here == Some(place) {
                break;
            }
        }
        t.steer(glam::Vec3::ZERO);
        t.stage(place, Chapter::Home)?;
    }
    t.check(
        finale(&t.s).is_some_and(|f| f.act == Act::Waiting),
        "find the square gathered",
    )?;

    let mut acts = Vec::new();
    let mut titles = Vec::new();
    let mut shutter = Shutter::default();
    let mut moved = 0.;
    for tick in 0..OutingReel::LastDance.ticks() {
        let before = t.s.game.pose.feet;
        let cues = &mut t.cues;
        step(&mut t.s, tick, |cue, _, _| cues.push(cue))?;
        t.tick += 1;
        if let Some(name) = shutter.frame(&t.s) {
            show(name, &t.s)?;
        }
        let n = t.s.night.as_ref().ok_or("Lost the square")?;
        let title = brief(&t.s, n, t.s.game.pose, true, true).plan.direction;
        if titles.last() != Some(&title.action) {
            titles.push(title.action);
        }
        if let Some(f) = n.finale {
            if acts.last() != Some(&(f.act, f.round)) {
                acts.push((f.act, f.round));
            }
            if f.act == Act::Close {
                moved += t.s.game.pose.feet.distance(before);
            }
        }
    }
    let round = |i| [Act::Steps, Act::Echo, Act::Leap, Act::Air].map(|act| (act, i));
    let mut expected = vec![(Act::Waiting, 0)];
    expected.extend(round(0));
    expected.extend(round(1));
    expected.push((Act::Close, finale::ROUNDS));
    t.check(acts == expected, &format!("dance both rounds ({acts:?})"))?;
    let words = [
        "Take two steps",
        "Watch the square",
        "Take to the air",
        "Bring the flock home",
    ];
    t.check(
        titles
            == [
                &["Join the dance"][..],
                &words,
                &words,
                &["A promise kept", "A night to roam"],
            ]
            .concat(),
        &format!("name each act once ({titles:?})"),
    )?;
    t.check(
        shutter.0 == Shutter::NAMES,
        &format!("show every act ({:?})", shutter.0),
    )?;
    t.check(moved > 1.5, "walk while the card is up")?;
    t.stage(Place::Square, Chapter::Home)?;
    t.check(
        danced(&t.s)
            && t.s.game.grounded()
            && t.s.game.home() == 3
            && t.s.records == records
            && t.s.night.as_ref().is_some_and(|n| n.mask == 3),
        "leave the square danced, unhurt and free",
    )?;
    eprintln!(
        "PASS Last dance. Story marker from the ferry home through three arches, both rounds, the closing card and a night to roam."
    );
    Ok(())
}

/// `--dance-reel` writes raw frames and `--dance-score` the stereo mix.
/// Both play the Scene viewer's route with the game's own camera and HUD.
pub(in crate::flight) fn film(audio_only: bool) -> Result<()> {
    let stdout = std::io::stdout();
    if stdout.is_terminal() {
        return Err("Use the recording tool for binary output".into());
    }
    let mut out = BufWriter::new(stdout.lock());
    let mut sheet = if audio_only {
        None
    } else {
        Some(Sheet::create(1600, 900)?)
    };
    let mut score = Score::new();
    let mut samples = [0f32; 800];
    let mut s = opening();
    let length = OutingReel::LastDance.ticks();
    for tick in 0..length {
        let mut sounds = Vec::new();
        let (p, v) = step(&mut s, tick, |cue, weight, pan| {
            sounds.push((cue, weight, pan));
        })?;
        if let Some(sheet) = &mut sheet {
            if tick % 2 == 1 {
                sheet.render(&s, p, v);
                out.write_all(&sheet.pixels()?)?;
            }
            continue;
        }
        for (cue, weight, pan) in sounds {
            if cue != Cue::Step {
                eprintln!("{:.3}s  {cue:?}", f32::from(tick) * DT);
            }
            score.play(cue, weight, pan);
        }
        score.theme(s.theme());
        score.mix(p.velocity.length(), p.velocity.y, p.scatter, &mut samples);
        let fade = (f32::from(tick) / 28.)
            .min(f32::from(length - 1 - tick) / 118.)
            .min(1.);
        for value in &mut samples {
            *value *= fade;
        }
        out.write_all(bytemuck::cast_slice(&samples))?;
    }
    out.flush()?;
    if !danced(&s) {
        return Err("The recording ended before the dance did".into());
    }
    eprintln!("The last dance. Two rounds, the shared bow and a night to roam.");
    Ok(())
}

fn opening() -> Session {
    let (n, game) = OutingReel::LastDance.start();
    let mut s = Session::default();
    s.checkpoint = Some(n.progress);
    s.enter_scene(n, game);
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::{
        folio::extent,
        guidance::Level,
        hud::{Hud, inside},
        inspect::Subject,
    };
    use glam::vec2;
    use std::path::Path;
    use winit::keyboard::KeyCode as Key;

    /// Windows from the game's usual shape to the narrowest and smallest.
    const SIZES: [(u32, u32); 3] = [(1280, 720), (960, 720), (680, 420)];

    #[test]
    fn the_recorded_route_finishes_with_live_controls_inside_its_length() -> Result<()> {
        let mut s = opening();
        let mut end = None;
        let mut shutter = Shutter::default();
        let length = OutingReel::LastDance.ticks();
        assert_eq!(u32::from(length) % HZ as u32, 0, "films run whole seconds");
        for tick in 0..length {
            let (p, v) = step(&mut s, tick, |_, _, _| {})?;
            assert!(p.feet.is_finite() && v.matrix().is_finite());
            assert!(s.menu.is_none() && !s.pad);
            shutter.frame(&s);
            if danced(&s) {
                end.get_or_insert(tick);
            }
        }
        assert_eq!(shutter.0, Shutter::NAMES);
        let tail = f32::from(length - end.ok_or("The dance never ended")?) / HZ;
        assert!((1. ..4.).contains(&tail), "{tail} s after the end");
        Ok(())
    }

    #[test]
    fn a_rematch_won_before_the_dance_points_at_the_dance() -> Result<()> {
        use cf_gameplay::flight::journey::{Lead, REPLAY, rehearsal::Tour};
        let mut home = OutingReel::LastDance.start().0.progress;
        (home.wins, home.outing.pin) = (1, Lead::Ox);
        let mut s = Session::default();
        s.resume_journey(home);
        s.game.pose.feet = REPLAY.with_y(0.);
        let mut tour = Tour::default();
        for tick in 0..6000 {
            let n = s.night.as_ref().ok_or("The rematch left the journey")?;
            let (input, strike) = if tick == 0 {
                Default::default()
            } else {
                tour.input(n, &s.game)
            };
            feed(&mut s, input, strike || tick == 0);
            s.advance(1. / f64::from(HZ), ASPECT, |_, _, _| {});
            if s.checkpoint.is_some_and(|p| p.wins == 2) {
                break;
            }
        }
        assert!(finale(&s).is_some_and(|f| f.act == Act::Waiting));
        assert_eq!(
            s.notice(),
            Some("Everyone is gathering for one last dance.")
        );
        Ok(())
    }

    #[test]
    fn a_retry_under_the_card_keeps_the_dance_in_the_save_and_the_journal() -> Result<()> {
        use crate::flight::folio::dance_due;
        let mut s = opening();
        let mut tick = 0;
        while !finale(&s).is_some_and(|f| f.act == Act::Close) {
            assert!(!s.danced().0);
            step(&mut s, tick, |_, _, _| {})?;
            tick += 1;
        }
        assert!(s.danced().0);
        assert!(!s.checkpoint.is_some_and(dance_due));
        s.restart();
        assert!(s.danced().0 && finale(&s).is_none());
        assert!(s.night.is_some_and(|n| n.progress.place == Place::Square));
        Ok(())
    }

    #[test]
    fn the_card_never_covers_the_saint_and_has_gone_before_the_end() -> Result<()> {
        let mut hud = Hud::new()?;
        for aspect in [4. / 3., 16. / 9., 21. / 9.] {
            let size = extent(aspect);
            let mut s = opening();
            let mut lit = Vec::new();
            for tick in 0..OutingReel::LastDance.ticks() {
                let (p, mut v) = step(&mut s, tick, |_, _, _| {})?;
                v.aspect = aspect;
                let Some(f) = finale(&s).filter(|f| f.act == Act::Close) else {
                    continue;
                };
                hud.draw(&s, p, v, true, false);
                // The lens may still aim a glide. Read the foot of the frame.
                let foot =
                    |i: &&cf_runtime::glyphs::Ink| (1. - i.p[1]) * 0.5 * size.y > size.y - 181.;
                let alpha = hud.vertices.iter().filter(foot).map(|i| i.rgba[3]).max();
                lit.push((f.age, alpha.unwrap_or(0)));
                // The serif line stands a little above its baseline.
                let card = vec2(size.x * 0.5 - 170., size.y - 98.);
                for point in [p.feet, p.center(), p.center() + glam::Vec3::Y * 0.7] {
                    let at = v.project(point).ok_or("The Saint left the lens")? * size;
                    assert!(
                        !inside(at, card, vec2(340., 98.)),
                        "{aspect:.2} at {:.2}s covers {at}",
                        f.age
                    );
                }
            }
            let ink = |low: f32, high: f32| {
                let band = lit.iter().filter(move |(age, _)| (low..high).contains(age));
                band.map(|&(_, alpha)| alpha)
            };
            assert!(ink(0., 0.5).all(|a| a == 0), "the last wings land first");
            assert!(ink(2., 6.5).all(|a| a == 255));
            assert!(ink(finale::CLOSE - 0.6, finale::CLOSE).all(|a| a == 0));
        }
        Ok(())
    }

    fn save(sheet: &mut Sheet, folder: &Path, name: &str, s: &Session) -> Result<()> {
        for (width, height) in SIZES {
            sheet.resize(width, height);
            let aspect = width as f32 / height as f32;
            let v = View {
                aspect,
                ..s.presented.ok_or("Missing camera")?
            };
            let p = s.game.interpolated(s.debt as f32);
            sheet.render(s, p, v);
            let path = folder.join(format!("{name}-{width}x{height}.png"));
            cf_runtime::readback::write_png(&path, width, height, &sheet.pixels()?)?;
            eprintln!("{}", path.display());
        }
        Ok(())
    }

    /// Every act at each window size, then the same act on a controller
    /// and at the two quieter levels, and the journal before and after.
    #[test]
    #[ignore = "writes stills to CF_FINALE_STILLS"]
    fn finale_stills() -> Result<()> {
        let folder = std::env::var_os("CF_FINALE_STILLS").ok_or("Set CF_FINALE_STILLS")?;
        let folder = Path::new(&folder);
        let mut sheet = Sheet::create(1280, 720)?;
        let mut s = opening();
        let mut shutter = Shutter::default();
        for tick in 0..OutingReel::LastDance.ticks() {
            step(&mut s, tick, |_, _, _| {})?;
            let Some(name) = shutter.frame(&s) else {
                continue;
            };
            save(&mut sheet, folder, name, &s)?;
            s.pad = true;
            save(&mut sheet, folder, &format!("{name}-pad"), &s)?;
            s.pad = false;
            for (level, tag) in [(Level::Light, "light"), (Level::Off, "off")] {
                s.options.guidance = level;
                save(&mut sheet, folder, &format!("{name}-{tag}"), &s)?;
            }
            s.options.guidance = Level::Full;
            if matches!(name, "dance-square" | "dance-free") {
                s.key(Key::Enter, true);
                for (key, page) in [(Key::Digit1, "map"), (Key::Digit2, "quests")] {
                    s.key(key, true);
                    save(&mut sheet, folder, &format!("{name}-{page}"), &s)?;
                }
                s.key(Key::Escape, true);
            }
        }
        // The same route through the Scene viewer's own lens and captions.
        let mut host = Session::default();
        host.key(Key::KeyI, true);
        host.gallery.begin(Subject::LastDance);
        host.gallery.open = false;
        let study = host.inspect.as_mut().ok_or("Missing viewer")?;
        study.select(Subject::LastDance);
        for tick in [200, 560, 800, 1160, 1640, 2000, 2500, 2900, 3500] {
            host.inspect.as_mut().ok_or("Missing viewer")?.seek(tick);
            sheet.resize(1280, 720);
            let (p, v) = host.advance(0., ASPECT, |_, _, _| {});
            sheet.render(&host, p, v);
            let path = folder.join(format!("viewer-{tick:04}-1280x720.png"));
            cf_runtime::readback::write_png(&path, 1280, 720, &sheet.pixels()?)?;
        }
        Ok(())
    }
}
