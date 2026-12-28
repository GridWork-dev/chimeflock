use super::*;
use crate::flight::Species;
use crate::flight::{
    Input,
    ceremony::Lesson,
    journey::{Outing, Place, Progress, rehearsal::outing},
};
use glam::{Vec2, vec2};

fn crosses(a: Vec3, b: Vec3, at: Vec3) -> bool {
    ropes::crossing(a, b, at).is_some_and(|p| p.distance_squared(at) < Hall::LIP.powi(2))
}

fn profile(chapter: Chapter) -> Progress {
    Progress {
        place: Place::Opera,
        fitted: true,
        through: true,
        lesson: Lesson::Final,
        wins: 1,
        trusted: true,
        finished: true,
        outing: Outing {
            chapter,
            ..Outing::default()
        },
        ..Progress::default()
    }
}

/// Fly up the audience side, stop five metres short of the silk, face the
/// stage and dispatch the third group. The test steers the mask only.
fn pull(n: &mut Journey, game: &mut Flight, at: Vec3, send: bool) -> Vec<OutingCue> {
    let mut cues = Vec::new();
    let prior = n.hall.pulls;
    for i in 0..345 {
        let mut input = outing::pull(i, game, at);
        input.feint &= send;
        let before = game.pose;
        let tick = n.step(game, input, false);
        assert!(tick.flight.wall.is_none(), "{i} {:?}", game.pose.feet);
        if let Some(cue) = tick.outing {
            if matches!(cue, OutingCue::East | OutingCue::Moon) {
                assert!(game.homing(2));
                assert!(crosses(before.flock[2], game.pose.flock[2], at));
            }
            cues.push(cue);
        }
        if i < 248 {
            assert_eq!(n.hall.pulls, prior);
        }
    }
    assert!(game.grounded() && game.home() == 3);
    cues
}

#[test]
fn both_catches_from_the_door_with_and_without_a_beetle() {
    for beetle in [false, true] {
        let mut start = profile(Chapter::Landing);
        start.groups[2] = Species::original(beetle);
        assert!(start.valid());
        let (mut n, mut game) = Journey::resume(start);
        for _ in 0..332 {
            let tick = n.step(
                &mut game,
                Input {
                    movement: vec2(0., 1.),
                    ..Input::default()
                },
                false,
            );
            assert!(tick.outing.is_none());
        }
        assert_eq!(
            n.step(&mut game, Input::default(), true).outing,
            Some(OutingCue::Audience)
        );
        assert_eq!(pull(&mut n, &mut game, Hall::EAST, true), [OutingCue::East]);
        assert!(n.progress.valid());
        assert_eq!(n.progress.outing.chapter, Chapter::East);
        let saved = n.progress;
        assert_eq!(pull(&mut n, &mut game, Hall::WEST, true), [OutingCue::Moon]);
        assert!(n.hall.pulls.iter().all(Option::is_some));
        let (mut n, mut game) = Journey::resume(saved);
        assert_eq!(goal(&n, Lead::Story).0, Hall::WEST);
        assert_eq!(
            pull(&mut n, &mut game, Hall::WEST, false),
            [OutingCue::Miss]
        );
        assert_eq!(n.progress.outing.chapter, Chapter::East);
        assert_eq!(pull(&mut n, &mut game, Hall::WEST, true), [OutingCue::Moon]);
        assert!(n.progress.valid());
        assert_eq!(n.progress.outing.chapter, Chapter::Moon);
        assert_eq!(goal(&n, Lead::Story).0, EXIT);
    }
}

#[test]
fn no_pull_from_the_mask_a_short_call_or_the_other_side_of_the_rim() {
    let c = Hall::EAST;
    assert!(!crosses(c - Vec3::X, c + Vec3::X, c));
    assert!(!crosses(c, c + Vec3::Z, c));
    assert!(!crosses(c + vec3(1.96, 0., -1.), c + vec3(1.96, 0., 1.), c));
    assert!(crosses(c + vec3(1.94, 0., -1.), c + vec3(1.94, 0., 1.), c));
    for hurried in [false, true] {
        let (mut n, _) = Journey::resume(profile(Chapter::Audience));
        let mut game = Flight::at(c + vec3(0., -1., 1.), 0., court());
        for i in 0..130 {
            let tick = n.step(
                &mut game,
                Input {
                    movement: vec2(0., 1.),
                    held: !hurried || i < 2,
                    launch: i == 0,
                    feint: i == 0,
                    ..Input::default()
                },
                false,
            );
            assert_ne!(tick.outing, Some(OutingCue::East));
        }
        assert_eq!(n.progress.outing.chapter, Chapter::Audience);
        assert!(game.pose.feet.z < c.z);
    }
}

#[test]
fn skim_climb_and_a_real_return_lift_the_music() {
    let (mut n, _) = Journey::resume(profile(Chapter::Landing));
    let mut g = Flight::at(vec3(-11., 0., 20.), 0., court());
    let mut cues = Vec::new();
    for i in 0..200 {
        let split = n.hall.split.is_some();
        let rise = (3.15 - g.pose.center().y) * 0.8;
        let call = n.hall.lift.is_some_and(|start| n.age - start > 0.115);
        let tick = n.step(
            &mut g,
            Input {
                launch: i == 0,
                held: !call,
                movement: vec2(0., 1.),
                lift: if split { rise } else { 0. },
                ..Input::default()
            },
            false,
        );
        if let Some(cue) = tick.outing {
            cues.push(cue);
            if cue == OutingCue::Score {
                assert!((0..3).any(|i| g.homing(i)));
                break;
            }
        }
    }
    assert_eq!(
        cues,
        [OutingCue::Flash, OutingCue::Thread, OutingCue::Score]
    );
    assert!(n.progress.outing.score && n.progress.valid());
    assert_eq!(n.progress.outing.chapter, Chapter::Landing);
}

#[test]
fn the_echo_spills_once_and_hovering_above_the_shoal_is_safe() {
    for echo in [false, true] {
        let (mut n, _) = Journey::resume(profile(Chapter::Landing));
        let pos = if echo {
            vec3(-6.45, 0., 20.)
        } else {
            vec3(-11., 3., 14.)
        };
        let mut g = Flight::at(pos, 0., court());
        let mut cues = Vec::new();
        for i in 0..180 {
            let tick = n.step(
                &mut g,
                Input {
                    launch: i == 0,
                    held: cues.is_empty(),
                    movement: vec2(0., f32::from(echo)),
                    hover: !echo,
                    ..Input::default()
                },
                false,
            );
            if let Some(cue) = tick.outing {
                cues.push(cue);
            }
        }
        assert!(!n.progress.outing.score);
        if echo {
            assert_eq!(cues, [OutingCue::Spill]);
            assert!(g.grounded() && g.home() == 3);
        } else {
            assert!(cues.is_empty());
        }
    }
}

#[test]
fn a_false_wake_ends_the_glass_attempt_without_a_second_miss() {
    let (mut n, _) = Journey::resume(profile(Chapter::Audience));
    let mut g = Flight::at(Hall::WING.with_y(0.), 0., court());
    let mut cues = Vec::new();
    let mut recalls = 0;
    for t in 0..300 {
        // Leave the scout at the case and skim west through the echo.
        // Keep holding so only the shoal can recall the flock.
        let tick = n.step(
            &mut g,
            Input {
                launch: t == 0,
                held: true,
                feint: t == 8,
                hover: t < 60,
                movement: if t < 60 { Vec2::ZERO } else { Vec2::NEG_X },
                ..Input::default()
            },
            false,
        );
        if t == 59 {
            assert!(n.hall.sending && n.hall.turned() == 2);
        }
        recalls += usize::from(tick.flight.recall);
        if let Some(cue) = tick.outing {
            cues.push(cue);
        }
    }
    assert_eq!(cues, [OutingCue::Spill]);
    assert_eq!((recalls, g.home()), (1, 3));
    assert!(!n.hall.sending && n.hall.vane_miss.is_none());
    assert_eq!(n.hall.turned(), 0);
    assert_eq!(n.progress, profile(Chapter::Audience));
}

#[test]
fn only_one_outward_bend_can_turn_all_three_vanes() {
    for (lesson, tight, bend, beetle) in [
        (false, false, true, false),
        (true, false, false, false),
        (true, false, true, false),
        (true, true, true, false),
        (true, false, true, true),
        (true, true, true, true),
    ] {
        let mut p = profile(Chapter::Audience);
        p.groups[2] = Species::original(beetle);
        p.outing.curve = lesson;
        p.outing.tight = tight;
        let (mut n, _) = Journey::resume(p);
        let mut g = Flight::at(Hall::WING.with_y(0.), 0., court());
        g.groups = p.groups;
        let mut turned = 0;
        // The beetle starts farther outside the mask after a long hover.
        let settle = if beetle { 120 } else { 0 };
        for i in -settle..145 {
            let tick = n.step(
                &mut g,
                Input {
                    launch: i == -settle,
                    held: i < 120,
                    hover: true,
                    feint: i == 8,
                    feint_held: bend && (8..if tight { 68 } else { 25 }).contains(&i),
                    movement: vec2(if i == 12 { 0.22 } else { 0. }, 0.),
                    ..Input::default()
                },
                false,
            );
            turned = turned.max(n.hall.vanes);
            if tick.outing == Some(OutingCue::Secret) {
                assert!(g.slipping() && g.feint_bent());
            }
        }
        assert_eq!(
            turned,
            if lesson && bend { 3 } else { 2 },
            "{lesson} {tight} {bend} {beetle}"
        );
        assert_eq!(n.progress.outing.secret, lesson && bend);
        assert!(n.progress.valid());
    }
}

#[test]
fn an_early_call_cannot_spend_the_scouts_outward_drift() {
    let at = Hall::EAST;
    let (mut n, _) = Journey::resume(profile(Chapter::Audience));
    let mut game = Flight::at(at + vec3(0., -1., 5.), 0., court());
    let mut crossed = false;
    let mut cues = Vec::new();
    for i in 0..140 {
        let before = game.pose;
        let tick = n.step(
            &mut game,
            Input {
                launch: i == 0,
                held: i < 17,
                hover: true,
                feint: i == 0,
                ..Input::default()
            },
            false,
        );
        if tick.flight.recall {
            assert!(!tick.flight.short_slip && before.flock[2].z > at.z);
        }
        crossed |= game.homing(2) && crosses(before.flock[2], game.pose.flock[2], at);
        if let Some(cue) = tick.outing {
            cues.push(cue)
        }
    }
    assert!(crossed, "the delayed group must cross on its way back");
    assert_eq!(cues, [OutingCue::Miss]);
    assert_eq!(n.progress.outing.chapter, Chapter::Audience);
}

#[test]
fn leaving_the_sheet_in_the_air_drops_it_in_the_next_row() {
    let (mut n, _) = Journey::resume(profile(Chapter::East));
    let mut game = Flight::at(vec3(-11., 0., 20.), 0., court());
    let mut cues = Vec::new();
    let initial = n.hall.page(n.age, false);
    for i in 0..590 {
        let lift = if n.hall.split.is_some() {
            (3.1 - game.pose.center().y) * 0.8
        } else {
            0.
        };
        let tick = n.step(
            &mut game,
            Input {
                launch: i == 0,
                held: true,
                lift,
                movement: vec2(0., 1.),
                ..Input::default()
            },
            false,
        );
        if let Some(cue) = tick.outing {
            cues.push(cue)
        }
    }
    assert_eq!(cues, [OutingCue::Flash, OutingCue::Thread, OutingCue::Miss]);
    assert!(!n.progress.outing.score && n.hall.split.is_none() && n.hall.lift.is_none());
    assert!(n.hall.page(n.age, false).z < initial.z - 1.);
    assert_eq!(goal(&n, Lead::Story).0, Hall::WEST);
}

#[test]
fn the_rain_gallery_and_both_boxes_hold_a_landing_and_do_not_cover_the_rings() {
    let scene = court();
    for (from, altitude) in [
        (vec3(0., 16., 21.), 12.),
        (vec3(-16.7, 8., 0.), 5.),
        (vec3(16.7, 8., 0.), 5.),
    ] {
        let mut game = Flight::at(from, 0., scene.clone());
        for _ in 0..100 {
            game.step(Input::default());
        }
        assert!(game.grounded());
        assert!((game.pose.feet.y - altitude).abs() < 0.001);
    }
    let look = vec3(0., 14., 18.4);
    for point in [Hall::EAST, Hall::WEST, Hall::SISTERS] {
        assert_eq!(scene.camera_limit(look, point, 0.13), 1.);
    }
    for side in [-1., 1.] {
        let from = vec3(side * 8., 4., 5.);
        let to = vec3(side * 8., 11., 5.);
        let clearance = scene.camera_limit(from, to, 0.15);
        assert_eq!(clearance < 1., side > 0.);
    }
}

/// Park just short of the silk, then send at stage height. A neutral
/// recall lets the mask descend even when the scout is still coasting.
fn hover_at(chapter: Chapter, beetle: bool, offset: Vec3) -> (Journey, Flight) {
    let mut start = profile(chapter);
    start.groups = [
        Species::Starling,
        Species::original(!beetle),
        Species::original(beetle),
    ];
    let (mut n, _) = Journey::resume(start);
    let at = if chapter == Chapter::Audience {
        Hall::EAST
    } else {
        Hall::WEST
    };
    let mut g = Flight::at(at + offset - Vec3::Y * 1.02, 0., court());
    g.groups = start.groups;
    for t in 0..=100 {
        n.step(
            &mut g,
            Input {
                launch: t == 0,
                held: true,
                hover: true,
                feint: t == 100,
                ..Input::default()
            },
            false,
        );
    }
    assert!(g.feint_group().is_some());
    (n, g)
}

fn call(n: &mut Journey, g: &mut Flight) -> bool {
    let chapter = n.progress.outing.chapter;
    for _ in 0..150 {
        n.step(g, Input::default(), false);
        if g.home() == 3 {
            return n.progress.outing.chapter != chapter;
        }
    }
    assert_eq!(g.home(), 3);
    false
}

#[test]
fn the_loop_opens_only_for_a_neutral_return_that_really_catches() {
    for chapter in [Chapter::Audience, Chapter::East] {
        for beetle in [false, true] {
            for distance in [2.94, 4.94] {
                let (mut n, mut g) = hover_at(chapter, beetle, Vec3::Z * distance);
                let mut first = None;
                let mut windows = 0;
                for t in 1..=128 {
                    n.step(
                        &mut g,
                        Input {
                            held: true,
                            hover: true,
                            ..Input::default()
                        },
                        false,
                    );
                    if n.hall.aligned {
                        first.get_or_insert(t);
                    }
                    let Some(start) = first else { continue };
                    if ![0, 24, 48, 90].contains(&(t - start)) {
                        continue;
                    }
                    let caught = call(&mut n.clone(), &mut g.clone());
                    assert_eq!(
                        n.hall.aligned,
                        caught,
                        "{chapter:?}, beetle={beetle}, {distance} m, delay {}",
                        t - start
                    );
                    if distance > 4. || chapter == Chapter::East || t == start {
                        assert!(caught);
                    }
                    windows += 1;
                }
                assert_eq!(windows, 4, "missing pull prompt at {distance} m");
            }
        }
    }
}

/// Why the story goal asks for another try.
fn reason(n: &Journey) -> Option<Adjustment> {
    match goal(n, Lead::Story).1 {
        Objective::PullEastAgain(a) | Objective::PullWestAgain(a) | Objective::AdjustReturn(a) => {
            Some(a)
        }
        _ => None,
    }
}

#[test]
fn the_retry_names_the_crossing_that_missed() {
    for (offset, delay, correction) in [
        (vec3(0., 0., 2.94), 43, Adjustment::Low),
        (vec3(0., 4., 4.94), 85, Adjustment::High),
        (vec3(0., 0., 4.94), 5, Adjustment::Near),
        (vec3(3.2, 0., 4.94), 85, Adjustment::Wide),
    ] {
        let (mut n, mut g) = hover_at(Chapter::Audience, true, offset);
        for _ in 0..delay {
            n.step(
                &mut g,
                Input {
                    held: true,
                    hover: true,
                    ..Input::default()
                },
                false,
            );
        }
        assert!(!n.hall.aligned);
        if g.pose.flock.iter().any(|p| p.z < Hall::EAST.z) {
            assert_eq!(reason(&n), Some(correction), "{offset:?}");
        } else {
            assert!(n.hall.setup.is_none());
        }
        assert!(!call(&mut n, &mut g));
        assert_eq!(reason(&n), Some(correction), "{offset:?}");
        assert_eq!(
            n.hall.low_pass(Hall::EAST).is_some(),
            n.hall.retry == Adjustment::Low
        );
    }
}

#[test]
fn a_mask_drifting_into_the_loop_needs_room_even_after_the_scout_has_passed() {
    let (mut n, mut g) = hover_at(Chapter::Audience, true, Vec3::Z * 0.25);
    for _ in 0..85 {
        n.step(
            &mut g,
            Input {
                held: true,
                hover: true,
                ..Input::default()
            },
            false,
        );
    }
    g.pose.velocity.z = -1.5;
    n.step(
        &mut g,
        Input {
            held: true,
            hover: true,
            ..Input::default()
        },
        false,
    );
    assert!(g.pose.flock[2].z < Hall::EAST.z - 0.18);
    assert!(g.pose.center().z > Hall::EAST.z + 0.18);
    assert!(!n.hall.aligned);
    assert_eq!(reason(&n), Some(Adjustment::Room));
    assert!(!call(&mut n, &mut g));
    assert_eq!(n.hall.retry, Adjustment::Room);
}

#[test]
fn a_live_strafe_asks_for_a_steady_line_before_the_call() {
    let (mut n, mut g) = hover_at(Chapter::Audience, false, Vec3::Z * 5.);
    for _ in 0..80 {
        n.step(
            &mut g,
            Input {
                held: true,
                hover: true,
                ..Input::default()
            },
            false,
        );
    }
    assert!(n.hall.aligned);
    n.step(
        &mut g,
        Input {
            held: true,
            movement: Vec2::X,
            ..Input::default()
        },
        false,
    );
    assert!(!n.hall.aligned);
    assert!(n.hall.setup.is_some());
    for _ in 0..50 {
        n.step(
            &mut g,
            Input {
                held: true,
                hover: true,
                ..Input::default()
            },
            false,
        );
    }
    assert!(n.hall.aligned && call(&mut n, &mut g));
}
