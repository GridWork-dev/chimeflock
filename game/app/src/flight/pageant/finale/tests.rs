//! The staging is checked from the same state the rules hand over. Sessions
//! are synthetic and nothing opens a window or a sound device.
use super::*;
use crate::flight::{
    districts::{self, Motion, Route},
    guidance::Waymark,
    scene,
    session::Session,
    wake::Wake,
};
use cf_gameplay::flight::{
    DT, FLOAT_DEPTH, FLOAT_WIDTH, Flight, Input, Species,
    ceremony::Lesson,
    journey::{Chapter, DOUBLE_MARK, Lead, Outfit, Outing, REPLAY},
};
use glam::Vec2;
use winit::keyboard::KeyCode as Key;

fn home() -> Progress {
    Progress {
        place: Place::Square,
        fitted: true,
        through: true,
        wins: 2,
        lesson: Lesson::Final,
        trusted: true,
        finished: true,
        outing: Outing {
            chapter: Chapter::Home,
            ..Outing::default()
        },
        ..Progress::default()
    }
}

fn busy() -> Progress {
    let p = home();
    Progress {
        toy: true,
        outing: Outing {
            curve: true,
            tight: true,
            song: true,
            fish: true,
            roof: true,
            weaver: true,
            score: true,
            silk: true,
            encore: true,
            ..p.outing
        },
        ..p
    }
}

fn begin(p: Progress) -> (Journey, Flight) {
    assert!(p.valid());
    let (n, mut g) = Journey::resume(p);
    g.pose.feet = DANCE_MARK.with_y(0.);
    (n, g)
}

fn at(n: &mut Journey, act: Act, round: u8, age: f32) {
    n.finale = Some(Finale {
        act,
        age,
        clock: 20. + age,
        round,
        steps: 0,
        // An ordinary pace. Everyone had settled before the second step.
        walked: 1.,
    });
}

fn dance(n: &Journey) -> Dance {
    match Dance::of(n, 0., false) {
        Some(d) => d,
        None => unreachable!("the square is not gathered"),
    }
}

/// Ordinary input. A hurried player runs, launches the moment the square has
/// answered and calls at once. A patient one lets every act settle.
fn play(n: &mut Journey, g: &mut Flight, hurried: bool) {
    let mut input = Input::default();
    let mut strike = false;
    if let Some(f) = n.finale {
        let ready = hurried || f.age > 0.9;
        match f.act {
            Act::Waiting => strike = ready && n.dance_invitation(g, g.pose),
            Act::Steps if ready => {
                let pace = if hurried { 1. } else { 0.4 };
                input.movement = Vec2::Y * if g.pose.feet.z > 4. { pace } else { -pace };
            }
            Act::Leap if ready => {
                input.launch = g.grounded();
                input.held = true;
            }
            Act::Air => input.held = f.age < if hurried { 0.05 } else { 0.9 },
            _ => {}
        }
    }
    n.step(g, input, strike);
}

#[test]
fn nobody_jumps_however_the_player_times_the_acts() {
    for hurried in [false, true] {
        let (mut n, mut g) = begin(busy());
        let mut last: Option<(Dance, Vec3, f32)> = None;
        let mut acts = Vec::new();
        for _ in 0..6000 {
            play(&mut n, &mut g, hurried);
            let now = dance(&n);
            let act = now.finale.map(|f| (f.act, f.round));
            if acts.last() != Some(&act) {
                acts.push(act);
            }
            let (mask, t) = (g.pose.center(), n.age);
            if let Some((before, seen, then)) = last {
                let moved = seen.distance(mask);
                let close = |a: f32, b: f32, most: f32, what: &str| {
                    assert!((a - b).abs() < most, "{what} {a} to {b} in {act:?}");
                };
                let check = |a: Part, b: Part, who: &str| {
                    for i in 0..2 {
                        close(a.soles[i], b.soles[i], 0.13, who);
                    }
                    close(a.dip, b.dip, 0.13, who);
                    close(a.lift, b.lift, 0.13, who);
                    close(a.bow, b.bow, 0.05, who);
                };
                for (i, s) in CAST.iter().enumerate() {
                    let (a, b) = (before.guest(s, i, seen, then), now.guest(s, i, mask, t));
                    check(a.part, b.part, &format!("{:?}", s.who));
                    let step = a.feet.distance(b.feet);
                    assert!(step < 0.05 + 2.5 * moved, "{:?} slid {step}", s.who);
                    let turn = wrap(b.yaw - a.yaw).abs();
                    assert!(turn < 0.12, "{:?} spun {turn}", s.who);
                }
                for k in 0..40 {
                    let spot = vec3(12., 0., -28.);
                    let a = before.onlooker(k, spot, Vec3::Z, seen);
                    let b = now.onlooker(k, spot, Vec3::Z, mask);
                    check(a.part, b.part, "onlooker");
                    close(a.turned, b.turned, 0.05, "onlooker's turn");
                    assert!(a.feet.distance(b.feet) < 0.05, "onlooker {k}");
                }
                for i in 0..LANTERNS {
                    let (a, small, _) = afloat(&before, i, then, seen);
                    let (b, large, _) = afloat(&now, i, t, mask);
                    let drift = a.distance(b);
                    assert!(drift < 0.09 + 2.5 * moved, "paper {drift} in {act:?}");
                    close(small, large, 0.02, "paper size");
                }
                if let (Some(a), Some(b)) = (before.ox(seen), now.ox(mask)) {
                    close(a.dip, b.dip, 0.13, "ox");
                    close(a.rise, b.rise, 0.13, "ox");
                    close(a.meet, b.meet, 0.05, "bells");
                    assert!((a.taps[0] - b.taps[0]).abs() < 0.2, "hoof in {act:?}");
                    assert!((a.taps[1] - b.taps[1]).abs() < 0.2, "hoof in {act:?}");
                    assert!(a.gaze.distance(b.gaze) < 0.05 + 0.5 * moved, "{act:?}");
                } else if let Some(a) = before.ox(seen) {
                    // The procession takes over from a standing Ox.
                    let rest = guardian::Dancer::default();
                    assert!(a.gaze.length() < 0.01);
                    assert_eq!(
                        a,
                        guardian::Dancer {
                            gaze: a.gaze,
                            ..rest
                        }
                    );
                }
            }
            last = Some((now, mask, t));
        }
        // A hurried strike joins on the very first tick.
        assert_eq!(acts.len(), 11 - usize::from(hurried), "{acts:?}");
        assert_eq!(acts.last(), Some(&None));
    }
}

#[test]
fn the_ox_and_children_answer_first_and_the_whole_square_second() {
    let (mut n, _) = begin(busy());
    for round in 0..ROUNDS {
        // Every sole is home before the beat and planted on it.
        for (foot, land) in LANDINGS.into_iter().enumerate() {
            for (after, planted) in [(-0.36, 0.), (0., 1.)] {
                at(&mut n, Act::Echo, round, land + after);
                let d = dance(&n);
                for s in &CAST {
                    let first = round >= s.joins;
                    let sole = d.part(s.joins, 0.).soles[foot];
                    assert_eq!(sole, planted * f32::from(first), "{:?} {round}", s.who);
                }
                let row = d.onlooker(12, Vec3::NEG_Z * 28., Vec3::Z, Vec3::ZERO);
                assert!(round > 0 || row.part.soles == [0.; 2]);
            }
        }
        // The furthest guest finishes inside the answer, so an early launch
        // never cuts a gesture short.
        at(&mut n, Act::Echo, round, ECHO);
        let echo = dance(&n);
        at(&mut n, Act::Leap, round, 0.);
        let leap = dance(&n);
        for joins in [0, 1] {
            for delay in [0., RIPPLE] {
                assert_eq!(echo.part(joins, delay), leap.part(joins, delay));
            }
        }
        let ox = echo.ox(Vec3::ZERO).map(|o| o.taps);
        assert!(ox.is_some_and(|t| t.iter().all(|k| k.abs() < 1e-5)));
    }
}

#[test]
fn paper_leaves_the_paving_only_on_the_second_answer_and_follows_the_flock() {
    let (mut n, _) = begin(home());
    let ground = DANCE_MARK.with_y(1.16) + Vec3::Z * 6.;
    let mean = |n: &Journey, mask: Vec3| {
        let d = dance(n);
        (0..LANTERNS)
            .map(|i| afloat(&d, i, 3., mask).0)
            .sum::<Vec3>()
            / LANTERNS as f32
    };
    for (act, age) in [
        (Act::Waiting, 5.),
        (Act::Steps, 1.),
        (Act::Echo, ECHO),
        (Act::Leap, 1.),
        (Act::Air, 1.),
    ] {
        at(&mut n, act, 0, age);
        assert!(mean(&n, ground).y < 0.3, "{act:?}");
    }
    at(&mut n, Act::Echo, 1, LANDINGS[1]);
    assert!(mean(&n, ground).y < 0.3);
    at(&mut n, Act::Leap, 1, 0.);
    let waiting = mean(&n, ground);
    assert!((2.2..3.8).contains(&waiting.y));
    at(&mut n, Act::Air, 1, 1.);
    let aloft = mean(&n, vec3(9., 9., -12.));
    assert!(aloft.y > waiting.y + 3. && aloft.x > 2. && aloft.z < waiting.z - 3.);
    at(&mut n, Act::Close, ROUNDS, 8.5);
    let high = mean(&n, ground);
    assert!(high.y > 7. && high.z < waiting.z - 8., "{high}");
}

#[test]
fn the_ways_in_and_out_and_both_invitations_stay_clear() {
    let court = Place::Square.court();
    let seats = [-1., 1.]
        .into_iter()
        .flat_map(|s| (0..SEATS.len()).map(move |k| seat(s, k)));
    let guests = CAST.iter().map(|s| [s.at, s.rail]);
    let places: Vec<[Vec3; 2]> = guests.chain(seats).collect();
    for p in places.iter().flatten() {
        // The straight run from the south arch to the ring, around either
        // flank of the Ox and on to the north arch.
        assert!(p.x.abs() > 3.9, "in the lane at {p}");
        for mark in [REPLAY, DOUBLE_MARK] {
            assert!(p.distance(mark.with_y(0.)) > 5., "on a circle at {p}");
        }
        for s in &court.solids {
            let inside = p.cmpge(s.min.with_y(0.) - 0.4) & p.cmple(s.max + 0.4);
            assert!(!inside.all(), "inside a wall at {p}");
        }
    }
    // Nobody shares a spot, on the stage or beside the rail.
    for when in 0..2 {
        for (i, a) in places.iter().enumerate() {
            for b in &places[i + 1..] {
                let gap = a[when].distance(b[when]);
                assert!(gap > 1.05, "{} and {}", a[when], b[when]);
            }
        }
    }
    let (n, _) = begin(home());
    let d = dance(&n);
    for i in 0..LANTERNS {
        let (p, ..) = afloat(&d, i, 1., Vec3::Y * 50.);
        assert!(p.x.abs() > 2. && p.distance(REPLAY.with_y(0.)) > 5.);
    }
}

#[test]
fn everyone_makes_room_for_a_close_pass_and_a_low_flight() {
    let (mut n, _) = begin(busy());
    let wake = Wake::default();
    for (act, round, age) in [
        (Act::Waiting, 0, 3.),
        (Act::Echo, 1, LANDINGS[0]),
        (Act::Echo, 1, ECHO),
        (Act::Close, ROUNDS, 2.4),
    ] {
        at(&mut n, act, round, age);
        let d = dance(&n);
        let parade = n.sampled_parade(1.);
        for s in &CAST {
            let near = |mask: Vec3| {
                let mut m = Mesh::default();
                let visitor = aviary::Visitor {
                    mask,
                    wake: &wake,
                    reply: Default::default(),
                };
                draw(&mut m, &d, parade, 4., 4., true, visitor);
                let small = matches!(s.who, Who::Child(_));
                let body = s.at + Vec3::Y * if small { 0.75 } else { 1.16 };
                m.vertices
                    .iter()
                    .filter(|v| Vec3::from(v.position).distance(body) < 0.34)
                    .count()
            };
            assert!(near(Vec3::Y * 60.) > 12, "no {:?} in {act:?}", s.who);
            assert_eq!(near(s.at + Vec3::Y * 1.16), 0, "{:?} in {act:?}", s.who);
        }
    }
}

#[test]
fn the_guests_walk_home_clear_of_the_ox_and_the_lantern_houses() {
    // The dance is untimed, so the lantern house may be anywhere on its lap.
    let phases = (0..12).map(|k| 12. + k as f32 * (2. * PI / 0.42) / 12.);
    for (p, phase) in [home(), busy()]
        .into_iter()
        .flat_map(|p| phases.clone().map(move |t| (p, t)))
    {
        let (mut n, mut g) = begin(p);
        at(&mut n, Act::Close, ROUNDS, CLOSE - DT);
        n.opened_for = phase;
        g.pose.feet = vec3(0., 0., 26.);
        for tick in 0..60 * 120 {
            n.step(&mut g, Input::default(), false);
            if n.finale.is_some() {
                continue;
            }
            if tick % 6 != 0 {
                continue;
            }
            let d = dance(&n);
            let parade = n.sampled_parade(1.);
            let mask = g.pose.center();
            let cast = CAST
                .iter()
                .enumerate()
                .map(|(i, s)| d.guest(s, i, mask, n.age).feet);
            let row = (0..2).flat_map(|side| {
                // Whoever stayed by the arch is drawn there as always.
                let arch = Vec3::NEG_Z * 40.;
                (0..SEATS.len()).map(move |k| (side * 20 + 12 + k, arch))
            });
            let row = row.map(|(i, spot)| d.onlooker(i, spot, Vec3::Z, mask).feet);
            for feet in cast.chain(row) {
                let away = feet - parade.ox;
                assert!(
                    away.length() > 2.9,
                    "{feet} under the Ox at {:?}",
                    n.since_dance()
                );
                let cart = (feet - parade.cart).abs();
                assert!(
                    cart.x > FLOAT_WIDTH * 0.5 || cart.z > FLOAT_DEPTH * 0.5,
                    "{feet} in the lantern house at {phase} + {:?}",
                    n.since_dance()
                );
            }
        }
    }
}

#[test]
fn only_a_gathered_square_has_a_dance_to_draw() {
    for chapter in Chapter::ALL {
        let mut p = home();
        p.outing.chapter = chapter;
        let (n, _) = Journey::resume(p);
        assert_eq!(
            Dance::of(&n, 0., false).is_some(),
            chapter == Chapter::Home,
            "{chapter:?}"
        );
    }
    // A later visit and a finished rematch both bring back the plain square.
    let mut p = home();
    p.outing.danced = true;
    let (mut n, mut g) = Journey::resume(p);
    for _ in 0..240 {
        assert!(Dance::of(&n, 0., false).is_none());
        n.step(&mut g, Input::default(), false);
    }
    n.age = 0.;
    n.opened_for = 0.;
    for _ in 0..240 {
        n.step(&mut g, Input::default(), false);
        assert!(Dance::of(&n, 0., false).is_none());
    }
}

#[test]
fn each_deed_brings_company_and_the_fish_comes_only_once_mended() {
    let wake = Wake::default();
    let gathered = |p: Progress| {
        let (n, _) = begin(p);
        let d = dance(&n);
        let spot = Vec3::NEG_Z * 28.;
        let forward = (0..40)
            .filter(|&i| d.onlooker(i, spot, Vec3::Z, Vec3::ZERO).feet != spot)
            .count();
        let mut m = Mesh::default();
        let visitor = aviary::Visitor {
            mask: Vec3::ZERO,
            wake: &wake,
            reply: Default::default(),
        };
        draw(&mut m, &d, n.sampled_parade(1.), 1., 1., true, visitor);
        (forward, m.vertices.len())
    };
    let (few, plain) = gathered(home());
    let mut p = home();
    p.outing.fish = true;
    let (more, flown) = gathered(p);
    assert!(few == 6 && more == 7 && flown > plain);
    let (most, overhead) = gathered(busy());
    assert!(most == 16 && overhead > flown);
}

#[test]
fn guests_still_settling_finish_when_a_runner_steps_at_once() {
    let mut rushed = [0; 2];
    for round in [0, 1] {
        for lead in (40..90).step_by(3) {
            // The flock comes home while the Saint is already running.
            let (mut n, mut g) = begin(home());
            g.pose.feet.z = 20.;
            let run = Input {
                movement: Vec2::Y,
                ..Input::default()
            };
            for _ in 0..lead {
                n.step(&mut g, run, false);
            }
            at(&mut n, Act::Steps, round, 0.);
            let mut last = dance(&n);
            for _ in 0..100 {
                let before = n.finale;
                n.step(&mut g, run, false);
                let now = dance(&n);
                if let (Some(a), Some(b)) = (before, n.finale)
                    && (a.act, b.act) == (Act::Steps, Act::Echo)
                {
                    rushed[usize::from(round)] += u32::from(a.age < 0.3);
                }
                let mask = g.pose.center();
                for (i, s) in CAST.iter().enumerate() {
                    let pair = [&last, &now].map(|d| d.guest(s, i, mask, n.age).part);
                    let [a, b] = pair.map(|p| [p.soles[0], p.soles[1], p.dip, p.lift]);
                    for (a, b) in a.into_iter().zip(b) {
                        assert!((a - b).abs() < 0.13, "{:?} {round} {a} to {b}", s.who);
                    }
                }
                if let (Some(a), Some(b)) = (last.ox(mask), now.ox(mask)) {
                    for (a, b) in a.taps.into_iter().zip(b.taps) {
                        assert!((a - b).abs() < 0.3, "hoof {round} {a} to {b}");
                    }
                }
                last = now;
            }
        }
    }
    assert!(rushed.iter().all(|&k| k > 3), "{rushed:?}");
}

#[test]
fn the_crowd_never_jumps_when_the_card_closes() {
    // A straight run through the story leaves most of the row at the arch.
    for p in [home(), busy()] {
        let (mut n, mut g) = begin(p);
        let wake = Wake::default();
        let mut last: Option<Vec<Vec3>> = None;
        let mut after = 0;
        while after < 120 {
            play(&mut n, &mut g, false);
            after += u32::from(n.finale.is_none());
            if n.finale
                .is_some_and(|f| f.act != Act::Close || f.age < CLOSE - 0.2)
            {
                continue;
            }
            let mut m = Mesh::default();
            let visitor = aviary::Visitor {
                mask: vec3(0., 1.4, 9.),
                wake: &wake,
                reply: Default::default(),
            };
            let (d, parade) = (dance(&n), n.sampled_parade(1.));
            aviary::crowd(
                &mut m,
                n.age,
                n.opened_for,
                visitor,
                None,
                Some(parade),
                Some(&d),
            );
            let now: Vec<_> = m.vertices.iter().map(|v| v.position.into()).collect();
            if let Some(last) = &last {
                assert_eq!(last.len(), now.len());
                let far = last.iter().zip(&now).map(|(a, b)| a.distance(*b));
                let far = far.fold(0., f32::max);
                assert!(far < 0.25, "{far} m at {after} ticks after the card");
            }
            last = Some(now);
        }
        assert!(last.is_some_and(|v| v.len() > 1000));
    }
}

#[test]
fn the_two_ox_circles_rest_until_the_dance_is_done() {
    let (mut n, g) = begin(home());
    let wake = Wake::default();
    let lit = |n: &Journey, mark: Vec3| {
        let mut m = Mesh::default();
        let route = Route::Journey(Waymark::default());
        districts::moving(&mut m, n, &g, g.pose, Motion::Full, &wake, route);
        m.vertices
            .iter()
            .filter(|v| Vec3::from(v.position).distance(mark.with_y(0.)) < 3.4)
            .count()
    };
    for mark in [REPLAY, DOUBLE_MARK] {
        at(&mut n, Act::Waiting, 0, 1.);
        assert_eq!(lit(&n, mark), 0);
        // Tracking the rematch in the journal lights them again.
        n.progress.outing.pin = Lead::Ox;
        assert!(lit(&n, mark) > 100);
        at(&mut n, Act::Steps, 0, 1.);
        assert_eq!(lit(&n, mark), 0);
        n.progress.outing.pin = Lead::Story;
        n.progress.outing.danced = true;
        n.finale = None;
        assert!(lit(&n, mark) > 100);
        n.progress.outing.danced = false;
    }
}

#[test]
fn each_of_the_two_footfalls_opens_a_flower_where_it_landed() {
    let (mut n, mut g) = begin(home());
    let mut wake = Wake::default();
    let mut seen = [0; 2];
    for _ in 0..600 {
        play(&mut n, &mut g, false);
        let Some(f) = n.finale else { break };
        if f.act == Act::Leap {
            break;
        }
        // The session records the same contacts from the same tick.
        let step = (f.act == Act::Steps && f.steps == 1 && seen[0] == 0)
            || (f.act == Act::Echo && seen[1] == 0);
        wake.step(
            g.pose,
            cf_gameplay::flight::Events {
                step,
                ..Default::default()
            },
        );
        let d = dance(&n);
        let visitor = aviary::Visitor {
            mask: g.pose.center(),
            wake: &wake,
            reply: Default::default(),
        };
        for quiet in [false, true] {
            let mut m = Mesh::default();
            answers(&mut m, &d, g.pose.time, quiet, visitor);
            let expected = f.act == Act::Echo || f.steps == 1;
            if step {
                assert!(expected && !m.vertices.is_empty(), "quiet {quiet}");
                let far = m
                    .vertices
                    .iter()
                    .map(|v| Vec3::from(v.position).with_y(0.).distance(g.pose.feet))
                    .fold(0., f32::max);
                assert!(far < 1.6, "the flower opened {far} m away");
                seen[usize::from(f.act == Act::Echo)] += 1;
            } else if !expected {
                assert!(m.vertices.is_empty());
            }
        }
    }
    assert_eq!(seen, [2, 2]);
}

#[test]
fn steady_camera_holds_the_ring_and_the_childrens_practice_still() {
    let (mut n, _) = begin(home());
    let mut frame = |clock: f32, steady: bool| {
        n.finale = Some(Finale {
            clock,
            ..Finale::default()
        });
        let d = Dance::of(&n, 0., steady);
        let mut m = Mesh::default();
        let mut soles = [0.; 2];
        if let Some(d) = d {
            ring(&mut m, &d);
            soles = d.guest(&CAST[0], 0, Vec3::ZERO, clock).part.soles;
        }
        let shape: Vec<u8> = bytemuck::cast_slice(&m.vertices).to_vec();
        (shape, soles)
    };
    assert!(frame(0.2, true) == frame(1.7, true));
    let (a, b) = (frame(1., false), frame(4.1, false));
    assert!(a.0 != b.0 && a.1 != b.1);
}

#[test]
fn the_bells_light_the_square_once_as_they_touch() {
    let mut s = Session::default();
    s.resume_journey(home());
    let mut lit = Vec::new();
    for tick in 0..240 {
        let age = tick as f32 / 60.;
        if let Some(n) = &mut s.night {
            at(n, Act::Close, ROUNDS, age);
        }
        let a = s.world().accent(s.game.pose.time);
        if a.tint[3] > 0. {
            lit.push(age);
            let at = Vec3::from_slice(&a.source[..3]);
            assert_eq!(at, STAGE + guardian::MEETING);
            assert!(a.tint[0] > a.tint[1] && a.foil == [0.; 4]);
        }
    }
    let (first, last) = (lit.first().copied(), lit.last().copied());
    assert!(first.is_some_and(|t| (BELLS_MEET..BELLS_MEET + 0.02).contains(&t)));
    assert!(last.is_some_and(|t| t < BELLS_MEET + 0.72));
    // The light waits for the bronze itself.
    if let Some(n) = &mut s.night {
        at(n, Act::Close, ROUNDS, BELLS_MEET);
        let touching = dance(n).ox(Vec3::ZERO).map(|o| o.meet);
        at(n, Act::Close, ROUNDS, BELLS_MEET - 0.1);
        let nearly = dance(n).ox(Vec3::ZERO).map(|o| o.meet);
        assert!(touching == Some(1.) && nearly.is_some_and(|m| m < 0.99));
    }
}

#[test]
fn the_busiest_dance_fits_the_upload_reserved_before_flight() {
    let mut p = busy();
    p.groups = [Species::Beetle; 3];
    p.outing.outfit = Outfit {
        mask: 1,
        mantle: 1,
        sash: 1,
        dye: 1,
    };
    assert!(p.valid());
    let mut s = Session::default();
    s.resume_journey(p);
    let mut m = Mesh::moving();
    let capacity = m.vertices.capacity();
    let mut peak = 0;
    for tick in 0..300 {
        match tick {
            20 | 140 | 260 => {
                s.key(Key::ShiftLeft, true);
                s.key(Key::ShiftLeft, false);
            }
            90 | 210 => {
                s.key(Key::KeyK, true);
                s.key(Key::KeyK, false);
            }
            _ => {}
        }
        let (pose, view) = s.advance(f64::from(DT), 1.6, |_, _, _| {});
        if let Some(n) = &mut s.night {
            at(n, Act::Air, 1, tick as f32 * DT);
        }
        if tick % 6 == 0 {
            scene::animate(&mut m, s.world(), pose, view);
            peak = peak.max(m.vertices.len());
        }
    }
    assert_eq!(m.vertices.capacity(), capacity, "grew at {}", peak / 3);
    assert!(peak * size_of::<crate::flight::mesh::Vertex>() <= Mesh::MOVING_BYTES);
    assert!(peak > 36 * 1024 * 3, "only {} triangles", peak / 3);
}
