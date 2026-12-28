use super::super::session::Session;
use super::*;
use cf_gameplay::flight::journey::Place;
use winit::keyboard::KeyCode as Key;
mod outing;

#[test]
fn steady_replays_keep_the_lens_level_without_changing_the_lap_or_its_cues()
-> Result<(), &'static str> {
    let mut host = Session::default();
    host.options.steady = true;
    host.key(Key::KeyI, true);
    let still = host.inspect.as_mut().ok_or("Missing viewer")?;
    let mut moving = hold(Vec3::ZERO, &Court::default());
    for part in [FreeFlight, FirstNight, BellPractice, Launch, WaterRun] {
        moving.select(part);
        still.select(part);
        let mut saw_zoom = false;
        let mut observations = vec![];
        let last = part.last_tick().ok_or("Missing track")?;
        for step in 0..last {
            moving.simulate();
            still.simulate();
            assert_eq!(moving.pose(), still.pose(), "{part:?} at step {step}");
            assert_eq!(moving.cues, still.cues, "{part:?} at step {step}");
            moving.cues.clear();
            still.cues.clear();
            if still
                .replay()
                .and_then(|s| s.night.as_ref())
                .is_some_and(|n| n.in_bow())
            {
                continue;
            }
            let lens = still.view(16. / 9.);
            let speed = moving.view(16. / 9.).fov.to_degrees();
            if speed > 56. {
                saw_zoom = true;
                assert!(
                    (lens.fov.to_degrees() - 55.).abs() < 0.01,
                    "{part:?} still zooms at step {step}: {lens:?}"
                );
            }
            if step.is_multiple_of(last / 3) {
                still.playing = false;
                observations.push((still.tick, still.pose(), still.view(16. / 9.).matrix()));
                still.playing = true;
            }
        }
        assert!(saw_zoom, "Missing moving camera reference for {part:?}");
        for (tick, pose, lens) in observations.into_iter().rev() {
            still.reset();
            still.seek(tick);
            assert_eq!(still.pose(), pose);
            assert_eq!(still.view(16. / 9.).matrix(), lens, "{part:?} at {tick}");
            assert!(still.cues.is_empty());
        }
    }
    Ok(())
}

#[test]
fn orbit_cycle_and_rewind_rebuild_the_same_motion() {
    let mut inspect = Inspection::new(
        Pose::default(),
        View {
            eye: Pose::default().center() + 5. * Vec3::Z,
            aim: Pose::default().center(),
            fov: 0.95,
            aspect: 1.6,
        },
        &Court::default(),
        false,
    );
    for _ in 0..Subject::ALL.len() {
        inspect.advance(0.1);
        inspect.turn(Vec2::new(1.3, 0.73));
        inspect.zoom(2.);
        let view = inspect.view(1.6);
        assert!(view.matrix().is_finite());
        assert!(view.eye.y > 0. && view.eye.distance(view.aim) > 0.1);
        inspect.cycle(1);
    }
    assert_eq!(inspect.subject, Moment);
    inspect.play();
    for _ in 0..22 {
        inspect.advance(0.1);
    }
    assert_eq!(inspect.subject, Motion);
    assert!(inspect.sample.slipping());
    let pose = inspect.sample.pose;
    inspect.nudge(-1);
    inspect.nudge(1);
    assert_eq!(pose, inspect.sample.pose);
    assert!(!inspect.playing);
}

fn hold(feet: Vec3, scenery: &Court) -> Inspection {
    let p = Pose {
        feet,
        ..Pose::default()
    };
    Inspection::new(
        p,
        View {
            eye: p.center() + 6. * Vec3::Z,
            aim: p.center(),
            fov: 0.95,
            aspect: 1.6,
        },
        scenery,
        false,
    )
}

#[test]
fn moment_keeps_the_live_post_but_not_the_study_bridge() {
    let mut court = Place::Aviary.court();
    let mut hold_post = hold(vec3(-3., 0., 0.), &court);
    court.solids.clear();
    hold_post.turn(Vec2::new(-PI * 0.5, 0.));
    let v = hold_post.view(1.6);
    assert!(v.eye.x < -0.6 && v.eye.x > -1.);
    let mut basin = hold(vec3(0., 0., -2.), &Place::Garden.court());
    basin.turn(Vec2::new(0., 1.35));
    assert!(basin.view(1.6).eye.y > 6.);
}

#[test]
fn chapter_samples_loop_and_step_in_their_own_district() -> Result<(), &'static str> {
    let mut i = hold(Vec3::ZERO, &Court::default());
    i.cycle(10);
    assert_eq!(i.subject, Square);
    assert!(i.night.is_none() && i.replay().is_none());
    for (subject, place) in [
        (Tailor, Place::Aviary),
        (Float, Place::Street),
        (Beetle, Place::Garden),
        (Mixed, Place::Aviary),
        (Bow, Place::Square),
    ] {
        i.cycle(1);
        assert_eq!(i.subject, subject);
        let n = i.night.as_ref().ok_or("Missing independent rehearsal")?;
        assert_eq!(n.progress.place, place);
        assert!(n.progress.valid());
        match subject {
            Tailor => assert!(!n.progress.fitted),
            Float => assert!(n.progress.toy && i.sample.float_center().is_some()),
            Beetle => assert!(!n.progress.trusted && !n.trust.following),
            Mixed => {
                assert!(n.progress.mixed() && n.flick[0] > 0.);
                assert_eq!(i.sample.home(), 0);
            }
            Bow => {
                let ox = n.ox.as_ref().ok_or("No bow")?;
                assert!(ox.bow() > 0.99 && ox.meet() > 0.99);
            }
            _ => return Err("Expected a chapter study"),
        }
        let saved = (n.progress, n.age, i.sample.pose);
        i.turn(Vec2::new(0.81, -0.08));
        i.zoom(1.);
        let orbit = (i.yaw, i.elevation, i.distance);
        i.nudge(-1);
        i.advance(0.1);
        i.nudge(1);
        let n = i
            .night
            .as_ref()
            .ok_or("Lost the rehearsal when scrubbing")?;
        assert!(!i.playing);
        assert_eq!(i.subject, subject);
        assert_eq!((n.progress, n.age, i.sample.pose), saved);
        assert_eq!((i.yaw, i.elevation, i.distance), orbit);
        let last = subject.clip().ok_or("Missing loop boundary")?.last;
        i.nudge(i32::from(last - i.tick));
        i.nudge(1);
        assert_eq!(i.tick, 0);
        i.nudge(-1);
        assert_eq!(i.tick, last);
        i.play();
        i.advance(0.1);
        assert!(i.tick < 15);
        assert_eq!(i.subject, subject);
    }
    i.cycle(1);
    assert_eq!(i.subject, Aviary);
    assert!(i.replay().is_some());
    i.select(Moment);
    assert!(i.replay().is_none() && i.night.is_none());
    Ok(())
}

#[test]
fn the_inspector_cannot_award_a_win_or_change_the_players_colony() -> Result<(), &'static str> {
    let mut s = Session::default();
    s.key(Key::Digit3, true);
    let (frozen, view) = s.advance(0.1, 1.6, |_, _, _| {});
    let checkpoint = s.checkpoint;
    let pose = s.game.pose;
    let ticks = s.game.ticks;
    let mut emitted = 0;
    s.key(Key::KeyI, true);
    // Continue backwards through the original five chapter bookmarks,
    // now followed in the catalogue by the playable Aviary.
    s.inspect
        .as_mut()
        .ok_or("Viewer did not open")?
        .select(Aviary);
    for district in [
        Place::Square,
        Place::Aviary,
        Place::Garden,
        Place::Street,
        Place::Aviary,
    ] {
        s.key(Key::KeyA, true);
        assert_eq!(s.world().place(), Some(district));
        for _ in 0..80 {
            s.advance(0.1, 1.6, |_, _, _| emitted += 1);
        }
        assert_eq!(s.checkpoint, checkpoint);
        assert_eq!((s.game.ticks, s.game.pose), (ticks, pose));
    }
    assert_eq!(emitted, 0);
    s.key(Key::KeyA, true);
    assert_eq!(s.world().place(), None);
    for _ in 0..10 {
        s.key(Key::KeyA, true);
    }
    let (held, restored) = s.advance(0.1, 1.6, |_, _, _| {});
    assert_eq!(held, frozen);
    assert_eq!(restored.matrix(), view.matrix());
    s.key(Key::Escape, true);
    assert_eq!(s.world().place(), Some(Place::Aviary));
    assert!(s.inspect.is_none());
    assert_eq!(s.checkpoint, checkpoint);
    Ok(())
}

#[test]
fn mixed_return_keeps_both_routes_in_the_frame() -> Result<(), &'static str> {
    let mut i = hold(Vec3::ZERO, &Court::default());
    i.select(Mixed);
    assert_eq!(i.subject, Mixed);
    i.rewind();
    i.playing = false;
    let mut strips = [false; 2];
    for _ in 0..Mixed.clip().ok_or("Missing balcony loop")?.last {
        i.simulate();
        let n = i.night.as_ref().ok_or("Missing balcony rehearsal")?;
        let p = i.pose();
        for aspect in [16. / 9., 1.6, 4. / 3., 1.] {
            let view = i.view(aspect);
            for point in p.flock.into_iter().chain([p.center()]) {
                let q = view.project(point).ok_or("Flock behind the camera")?;
                assert!(
                    (0.09..0.91).contains(&q.x) && (0.16..0.84).contains(&q.y),
                    "Return under the controls at tick {}, aspect {aspect}, screen {q:?}",
                    i.tick,
                );
            }
        }
        for (flick, active) in n.flick.into_iter().zip(&mut strips) {
            *active |= flick > 0.;
        }
    }
    assert_eq!(strips, [true; 2]);
    assert!(i.night.as_ref().is_some_and(|n| n.progress.finished));
    Ok(())
}

#[test]
fn chapter_cuts_and_seek_restore_the_exact_live_journey() -> Result<(), &'static str> {
    let mut study = hold(Vec3::ZERO, &Court::default());
    let mut complete = hold(Vec3::ZERO, &Court::default());
    complete.select(FirstNight);
    let mut offset = 0;
    for (part, place) in [
        (Aviary, Place::Aviary),
        (Street, Place::Street),
        (Festival, Place::Square),
        (Garden, Place::Garden),
        (Canal, Place::Canal),
        (Homecoming, Place::Aviary),
    ] {
        study.select(part);
        let last = part.last_tick().ok_or("Missing district")?;
        assert!(last > 120);
        for tick in [0, last / 2, last] {
            while complete.tick < offset + tick {
                complete.simulate();
            }
            complete.playing = false;
            study.seek(tick);
            let district = study.replay().ok_or("Missing district replay")?;
            let journey = complete.replay().ok_or("Missing long replay")?;
            let night = district.night.as_ref().ok_or("No chapter")?;
            assert!(night.progress.valid());
            assert_eq!(night.progress.place, place);
            assert_eq!(journey.checkpoint, district.checkpoint);
            assert_eq!(journey.game.pose, district.game.pose);
            assert_eq!(study.view(1.6).matrix(), complete.view(1.6).matrix());
            assert_eq!(district.records, journey.records);
            assert_eq!(
                district.wake.pressure(study.pose().center(), 4.),
                journey.wake.pressure(complete.pose().center(), 4.)
            );
        }
        study.nudge(1);
        assert_eq!(study.tick, 0);
        assert_eq!(
            study.replay().and_then(|s| s.checkpoint).map(|p| p.place),
            Some(place)
        );
        offset += last + 1;
    }
    assert_eq!(Some(offset - 1), FirstNight.last_tick());
    let final_pose = complete.pose();
    let final_view = complete.view(1.6);
    assert!(
        complete
            .replay()
            .and_then(|s| s.checkpoint)
            .is_some_and(|p| p.finished && p.toy && p.mixed() && p.wins == 1)
    );
    complete.seek(124);
    complete.seek(u16::MAX);
    assert_eq!(complete.pose(), final_pose);
    assert_eq!(complete.view(1.6).matrix(), final_view.matrix());
    Ok(())
}

#[test]
fn every_reel_runs_on_inputs_and_scrubs_silently() -> Result<(), &'static str> {
    use cf_gameplay::flight::{journey::CarpPhase, rival::Act};
    let mut i = hold(Vec3::ZERO, &Court::default());
    for part in [
        FreeFlight,
        BellPractice,
        Rival,
        Bats,
        Carry,
        Launch,
        Wingbeat,
        RoofRun,
        WaterRun,
        Inside,
        Wide,
        Sleeve,
        Feint,
        WindCarp,
        RiverBend,
        AwningWeaver,
        Opera,
        MoonRopes,
        Mend,
    ] {
        i.select(part);
        let last = part.last_tick().ok_or("Missing clip")?;
        let mut cues = Vec::new();
        let mut check = false;
        let mut feint = false;
        let mut marks = Vec::new();
        for _ in 0..last {
            i.advance(1. / f64::from(HZ));
            assert!(i.playing, "Replay failed at {part:?} {}", i.tick);
            i.drain_cues(|cue, weight, pan| {
                assert!(weight.is_finite() && pan.is_finite());
                cues.push(cue);
            });
            let s = i.replay().ok_or("Lost clip session")?;
            assert!(s.inspect.is_none());
            if i.tick == last / 3 || i.tick == last * 2 / 3 {
                marks.push((i.tick, s.game.pose, s.checkpoint, s.records));
            }
            if let Some(o) = s.night.as_ref().and_then(|n| n.ox.as_ref()) {
                check |= o.check_age().is_finite();
                feint |= o.feint_age().is_finite();
            }
        }
        assert_eq!(i.tick, last);
        assert!(!cues.is_empty(), "Missing {part:?} sound");
        let s = i.replay().ok_or("No live playback")?;
        match part {
            FreeFlight => assert!(crate::flight::route::passed(s)),
            BellPractice => {
                assert!(s.practice.is_some());
                for cue in [Cue::Interrupt, Cue::Answer, Cue::Strike] {
                    assert!(cues.contains(&cue));
                }
            }
            Bats => {
                assert_eq!(s.game.bats(), [false, false, true]);
                for cue in [Cue::BatFold, Cue::BatHome, Cue::Interrupt, Cue::Mend] {
                    assert!(cues.contains(&cue));
                }
            }
            Rival => {
                let bout = s.rival.as_ref().ok_or("Missing trial")?;
                assert_eq!((bout.rival.act, bout.rival.lights), (Act::Done, 3));
                // The chime sounds at a green light, and only there.
                for (cue, times) in [
                    (Cue::Jade, 3),
                    (Cue::Mend, 3),
                    (Cue::Stumble, 2),
                    (Cue::DanceBow, 1),
                ] {
                    let heard = cues.iter().filter(|&&c| c == cue).count();
                    assert_eq!(heard, times, "{cue:?}");
                }
            }
            Carry | Launch | Wingbeat => {
                assert!(s.comparison_done(), "Did not finish {part:?}");
                assert_eq!(cues.iter().filter(|&&cue| cue == Cue::Answer).count(), 2);
                assert!(cues.contains(&Cue::Meet));
            }
            RoofRun | WaterRun => {
                let run = s.run.as_ref().ok_or("Missing race")?;
                assert!(
                    run.complete(),
                    "Did not finish {part:?} after {} ticks",
                    run.ticks
                );
                assert_eq!(s.records.time(run.place), Some(run.ticks));
            }
            Inside | Wide => {
                assert!(cues.contains(&Cue::Answer));
                assert_eq!(cues.contains(&Cue::Interrupt), part == Inside);
            }
            Sleeve => assert!(check && cues.contains(&Cue::Check)),
            Feint => assert!(feint && cues.contains(&Cue::Feint)),
            WindCarp => {
                let n = s.night.as_ref().ok_or("No canal")?;
                assert_eq!(n.carp.phase(), CarpPhase::Trusted);
                assert_eq!(n.carp.passed(), 2);
                assert!(cues.contains(&Cue::CarpTurn) && cues.contains(&Cue::CarpTrust));
            }
            RiverBend => assert!(cues.contains(&Cue::Bend)),
            AwningWeaver => {
                assert_eq!(cues.iter().filter(|&&cue| cue == Cue::Fold).count(), 2);
                assert!(cues.contains(&Cue::Thread) && cues.contains(&Cue::Favor));
            }
            Opera => assert!(cues.contains(&Cue::Singer)),
            MoonRopes => assert!(cues.contains(&Cue::Rope) && cues.contains(&Cue::Moon)),
            Mend => {
                assert_eq!(cues.iter().filter(|&&cue| cue == Cue::Interrupt).count(), 2);
                assert_eq!(cues.iter().filter(|&&cue| cue == Cue::Mend).count(), 1);
            }
            _ => return Err("Unexpected reel"),
        }
        i.play();
        let pose = i.pose();
        let view = i.view(1.6);
        // Walk back across two sparse checkpoints, then use the same
        // inputs to reach the end with held controls and camera intact.
        for (tick, pose, checkpoint, records) in marks.into_iter().rev() {
            i.seek(tick);
            let s = i.replay().ok_or("Missing restored take")?;
            assert_eq!(
                (s.game.pose, s.checkpoint, s.records),
                (pose, checkpoint, records)
            );
        }
        i.seek(0);
        i.seek(last);
        assert_eq!(i.pose(), pose, "{part:?}");
        assert_eq!(i.view(1.6).matrix(), view.matrix(), "{part:?}");
        i.nudge(-1);
        i.nudge(1);
        assert_eq!(i.pose(), pose);
        let mut leaked = 0;
        i.drain_cues(|_, _, _| leaked += 1);
        assert_eq!(leaked, 0);
    }
    Ok(())
}

#[test]
fn manual_orbit_speed_and_recenter_never_steer_the_pilot() -> Result<(), &'static str> {
    let mut i = hold(Vec3::ZERO, &Court::default());
    let mut reference = hold(Vec3::ZERO, &Court::default());
    i.select(WaterRun);
    reference.select(WaterRun);
    let mut ticks = 0;
    for (rate, steps) in [(0.25, 3), (0.5, 6), (1., 12), (2., 24)] {
        i.set_rate(rate);
        for invalid in [f64::NAN, f64::INFINITY, -1., 10.] {
            i.set_rate(invalid);
            assert_eq!(i.rate(), rate);
        }
        i.advance(0.1);
        ticks += steps;
        assert_eq!(i.tick, ticks);
    }
    i.turn(Vec2::new(0.6, 0.24));
    i.zoom(2.);
    assert!(!i.following());
    for _ in 0..15 {
        i.advance(0.1);
    }
    let tick = i.tick;
    i.play();
    reference.seek(tick);
    assert_eq!(i.pose(), reference.pose());
    assert_ne!(i.view(1.6).matrix(), reference.view(1.6).matrix());
    i.recenter();
    assert!(i.following());
    assert_eq!(i.tick, tick);
    assert!(!i.playing);
    assert_eq!(i.view(1.6).matrix(), reference.view(1.6).matrix());
    Ok(())
}

#[test]
fn the_follow_lens_keeps_both_partners_in_sight() -> Result<(), &'static str> {
    let mut i = hold(Vec3::ZERO, &Court::default());
    for part in [Children, WindCarp, Sleeve, Feint, Inside, Wide] {
        i.select(part);
        i.playing = false;
        for _ in 0..part.last_tick().ok_or("Missing paired shot")? {
            let view = i.view(16. / 9.);
            let (points, scenery) = if let Some(s) = i.replay() {
                let n = s.night.as_ref().ok_or("Missing scene")?;
                let other = if part == WindCarp {
                    n.carp.position()
                } else {
                    n.ox.as_ref().ok_or("Missing Ox")?.origin() + Vec3::Y * 2.
                };
                ([i.pose().center(), other], &n.scenery)
            } else {
                (
                    crate::flight::aviary::CHILDREN.map(|at| at + Vec3::Y),
                    &i.sample.court,
                )
            };
            for point in points {
                let uv = view.project(point).ok_or("Partner fell behind the lens")?;
                assert!(
                    uv.min_element() > 0.08 && uv.max_element() < 0.92,
                    "{part:?} step {} cropped {point:?} at {uv:?}, {view:?}",
                    i.tick
                );
                let clear = scenery.camera_limit(point, view.eye, 0.06);
                assert!(
                    clear > 0.999,
                    "{part:?} step {} blocked at {:?} from {point:?} toward {view:?}",
                    i.tick,
                    point.lerp(view.eye, clear)
                );
            }
            i.simulate();
        }
    }
    Ok(())
}

#[test]
fn scrubbing_live_worlds_keeps_the_host_and_mixer_isolated() -> Result<(), &'static str> {
    let mut s = Session::default();
    s.resume_journey(Default::default());
    let before = (s.profile(), s.records, s.game.pose, s.game.ticks);
    s.key(Key::KeyI, true);
    let mut sounds = Vec::new();
    for part in [
        FirstNight,
        RoofRun,
        BellPractice,
        Rival,
        Bats,
        RiverBend,
        AwningWeaver,
        Opera,
        MoonRopes,
        Mend,
        Feint,
    ] {
        let i = s.inspect.as_mut().ok_or("Missing inspector")?;
        i.select(part);
        let end = part.last_tick().ok_or("Missing reel")?;
        i.seek(end);
        let scene = s.world();
        assert!(scene.effects.inspection);
        match part {
            FirstNight => assert!(scene.night.is_some_and(|n| n.progress.finished)),
            RoofRun => assert!(scene.run.is_some_and(|run| run.complete())),
            BellPractice => assert!(scene.practice.is_some()),
            Bats => assert!(scene.rival.is_some_and(|b| b.rival.lights == 1)),
            Rival => assert!(scene.rival.is_some_and(|b| b.rival.lights == 3)),
            RiverBend => assert!(scene.night.is_some_and(|n| n.progress.outing.curve)),
            AwningWeaver => assert!(scene.night.is_some_and(|n| n.progress.outing.weaver)),
            Opera => assert!(scene.night.is_some_and(|n| n.hall.invitation.is_some())),
            MoonRopes => assert!(
                scene
                    .night
                    .is_some_and(|n| n.hall.pulls.iter().all(Option::is_some))
            ),
            Mend => assert!(scene.night.is_some_and(|n| n.mended() && n.mask == 2)),
            Feint => assert!(scene.night.is_some_and(|n| n.ox.is_some())),
            _ => return Err("Unexpected replay"),
        }
        let expected = scene.game.pose;
        let (actual, _) = s.advance(0.1, 1.6, |cue, _, _| sounds.push(cue));
        assert_eq!(actual, expected);
        assert!(sounds.is_empty());
        assert_eq!((s.profile(), s.records, s.game.pose, s.game.ticks), before);
        let i = s.inspect.as_mut().ok_or("Lost viewer on seek")?;
        i.play();
        s.advance(1. / f64::from(HZ), 1.6, |cue, _, _| sounds.push(cue));
        assert_eq!(s.inspect.as_ref().map(|i| i.tick), Some(0));
        assert!(sounds.is_empty());
    }
    // The scout leaves on tick 116. Neither the previous trip across this
    // cue nor any of the other clips should be audible on resume.
    let i = s.inspect.as_mut().ok_or("Missing feint")?;
    i.seek(150);
    i.seek(116);
    i.play();
    s.advance(1. / f64::from(HZ), 1.6, |cue, _, _| sounds.push(cue));
    assert_eq!(sounds.iter().filter(|&&cue| cue == Cue::Feint).count(), 1);
    assert!(!sounds.contains(&Cue::Answer) && !sounds.contains(&Cue::Complete));
    s.key(Key::Escape, true);
    assert!(s.inspect.is_none());
    assert_eq!(s.world().place(), Some(Place::Aviary));
    assert_eq!((s.profile(), s.records, s.game.pose, s.game.ticks), before);
    Ok(())
}

#[test]
fn three_sweep_hits_freeze_the_mask_then_retry_the_learned_lesson() -> Result<(), &'static str> {
    use crate::flight::panel::Panel;
    use cf_gameplay::flight::ceremony::Lesson;
    let mut i = hold(Vec3::ZERO, &Court::default());
    i.select(Recovery);
    let learned = i.replay().and_then(|s| s.checkpoint).ok_or("No sweep")?;
    assert_eq!(learned.lesson, Lesson::Sweep);
    let mut impacts = Vec::new();
    let mut broken = Vec::new();
    let mut retry = None;
    let last = Recovery.last_tick().ok_or("Missing recovery")?;
    for _ in 0..last {
        i.advance(1. / f64::from(HZ));
        let tick = i.tick;
        i.drain_cues(|cue, _, _| {
            if matches!(cue, Cue::Stumble | Cue::Crack) {
                impacts.push((tick, cue));
            }
        });
        let s = i.replay().ok_or("No recovery session")?;
        assert_eq!(s.checkpoint, Some(learned));
        if s.panel == Panel::Broken && s.menu.is_some() {
            broken.push((tick, i.pose(), s.fracture_age));
        } else if !broken.is_empty() {
            retry.get_or_insert(tick);
        }
    }
    assert_eq!(
        impacts,
        [
            (400, Cue::Stumble),
            (1499, Cue::Stumble),
            (2567, Cue::Crack)
        ]
    );
    assert_eq!(broken.len(), 181);
    assert_eq!(retry, Some(last - 99));
    let (tick, held, age) = broken[48];
    assert!(broken.iter().all(|(_, pose, _)| *pose == held));
    assert!((age - 0.4).abs() < 0.001);
    i.seek(tick);
    let s = i.replay().ok_or("Lost fracture")?;
    assert_eq!((s.game.pose, s.fracture_age), (held, age));
    assert_eq!(s.panel, Panel::Broken);
    i.seek(impacts[2].0 + 195);
    let s = i.replay().ok_or("No retry")?;
    assert_eq!(s.checkpoint, Some(learned));
    assert!(s.menu.is_none() && s.night.as_ref().is_some_and(|n| n.mask == 3));
    Ok(())
}

#[test]
fn the_pose_and_both_partners_in_a_study_clear_the_viewer_controls() -> Result<(), &'static str> {
    use crate::flight::{
        folio::extent,
        gallery::{Gallery, Layout},
    };
    let mut i = hold(Vec3::ZERO, &Court::default());
    let mut gallery = Gallery::default();
    for (subject, tick) in [(Bow, 115), (Mixed, 83), (Saint, 0), (Motion, 119)] {
        i.select(subject);
        i.seek(tick);
        for aspect in [4. / 3., 16. / 9.] {
            let size = extent(aspect);
            let layout = Layout::new(size);
            for open in [true, false] {
                gallery.open = open;
                let (p, lens) = i.frame(aspect, &gallery, false);
                let stage = layout.stage(open);
                let check = |point| -> Result<(), &'static str> {
                    let screen = lens.project(point).ok_or("Behind viewpoint")? * size;
                    assert!(stage.contains(screen), "{subject:?} {open} at {screen:?}");
                    Ok(())
                };
                check(p.center())?;
                check(p.feet)?;
                if subject == Mixed {
                    for partner in p.flock {
                        check(partner)?;
                    }
                } else if subject == Bow {
                    let ox = i
                        .night
                        .as_ref()
                        .and_then(|n| n.ox.as_ref())
                        .ok_or("Missing Ox")?;
                    check(ox.origin() + Vec3::Y * 2.)?;
                }
                assert_eq!(
                    i.frame(aspect, &gallery, true).1.matrix(),
                    i.view(aspect).matrix()
                );
            }
        }
    }
    Ok(())
}
