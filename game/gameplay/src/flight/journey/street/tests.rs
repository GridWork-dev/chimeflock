use super::*;
use crate::flight::Species;
use crate::flight::course::Court;
use crate::flight::{
    Impulse, Input,
    ceremony::Lesson,
    journey::{CANOPY, Progress},
};
use glam::{Vec2, vec2};

/// Start both lines on the same paving, tap Launch where the float centers
/// and leave the gap with the wings open. No position or event injection.
fn approach(beetles: [bool; 3]) -> (Journey, Flight) {
    let (night, game, _) = through_float(beetles, false);
    assert!(night.progress.through && night.crossed_here && game.slipping());
    (night, game)
}

fn through_float(beetles: [bool; 3], call_at_gap: bool) -> (Journey, Flight, Tick) {
    let returning = beetles.contains(&true);
    let progress = Progress {
        place: Place::Street,
        fitted: true,
        through: returning,
        trusted: returning,
        lesson: if returning {
            Lesson::Final
        } else {
            Lesson::Charge
        },
        wins: u16::from(returning),
        groups: beetles.map(Species::original),
        ..Progress::default()
    };
    assert!(progress.valid());
    let (mut night, mut game) = Journey::resume(progress);
    let mut crossing = Tick::default();
    for t in 0..240 {
        let z = game.pose.feet.z;
        let gap = cart(night.age).z;
        let calling = call_at_gap && z + game.pose.velocity.z * crate::flight::DT <= gap;
        let tick = night.step(
            &mut game,
            Input {
                launch: t == 114,
                impulse: if t == 114 {
                    Impulse::Launch(0.)
                } else {
                    Impulse::None
                },
                held: t >= 114 && !calling,
                movement: Vec2::Y,
                ..Input::default()
            },
            false,
        );
        assert!(tick.flight.wall.is_none(), "float at {:?}", game.pose.feet);
        assert_eq!(tick.chime, None);
        if z > gap && game.pose.feet.z <= gap {
            crossing = tick;
        }
        if game.pose.feet.z < 3.25 {
            break;
        }
    }
    (night, game, crossing)
}

#[test]
fn calling_on_the_tick_through_the_float_still_counts_the_gap() {
    let (night, game, crossing) = through_float([false; 3], true);
    assert!(crossing.flight.recall && !game.slipping());
    assert_eq!(crossing.moment, Some(Moment::Gap));
    assert!(night.progress.through && night.crossed_here);
}

fn arch(night: &mut Journey, game: &mut Flight) {
    for _ in 0..420 {
        let d = GATE - game.pose.feet;
        let tick = night.step(
            game,
            Input {
                movement: vec2(d.x, -d.z),
                ..Input::default()
            },
            false,
        );
        assert!(
            tick.flight.wall.is_none(),
            "snagged at {:?}",
            game.pose.feet
        );
        assert_eq!(tick.chime, None);
        if tick.entered {
            break;
        }
    }
    assert_eq!(night.progress.place, Place::Square);
    assert!(night.progress.valid());
}

#[test]
fn the_dye_yard_line_keeps_the_paper_ox_and_reaches_the_same_gate() {
    let (mut night, mut game) = approach([false; 3]);
    let mut rescued = 0;
    for _ in 0..232 {
        let p = game.pose.feet;
        let pass = p.z > TOY.z;
        let tick = night.step(
            &mut game,
            Input {
                movement: vec2((TOY.x - p.x) * 0.4, if pass { 1. } else { 0.25 }),
                held: pass,
                ..Input::default()
            },
            false,
        );
        assert_eq!(tick.chime, None);
        rescued += usize::from(tick.moment == Some(Moment::PaperOx));
        if game.grounded() && game.home() == 3 {
            break;
        }
    }
    assert!(night.progress.toy && night.street.toy.is_some());
    assert_eq!(rescued, 1);
    assert!(night.street.jade.is_none());
    arch(&mut night, &mut game);
}

#[test]
fn the_upper_line_can_land_on_the_silk_and_run_off_its_far_edge() {
    // The second group fans out to the right. It cannot brush the
    // white chime to the left on this line, even when it carries beetles.
    for beetles in [
        [false; 3],
        [true, false, false],
        [false, false, true],
        [false, true, false],
    ] {
        let (mut night, mut game) = approach(beetles);
        let mut bells = Vec::new();
        let mut stepped = false;
        for _ in 0..215 {
            let p = game.pose.feet;
            let pass = p.z > AWNING.z - 0.35;
            let tick = night.step(
                &mut game,
                Input {
                    movement: vec2((AWNING.x - p.x) * 0.4, if pass { 1. } else { 0.36 }),
                    lift: f32::from(p.y < 5.8 && pass),
                    held: pass,
                    ..Input::default()
                },
                false,
            );
            assert!(tick.flight.wall.is_none(), "snagged {p:?}");
            if let Some(chime) = tick.chime {
                bells.push(chime);
            }
            stepped |= game.grounded() && (game.pose.feet.y - CANOPY.max.y).abs() < 0.001;
            if stepped && game.home() == 3 {
                break;
            }
        }
        assert!(stepped && !night.progress.toy, "{:?}", game.pose.feet);
        if beetles[0] || beetles[2] {
            assert_eq!(bells, [StreetChime::Jade, StreetChime::Shell]);
        } else {
            assert_eq!(bells, [StreetChime::Jade]);
        }
        arch(&mut night, &mut game);
    }
}

#[test]
fn skimming_under_the_same_frame_never_plays_a_high_note() {
    let (mut night, mut game) = approach([false, false, true]);
    let mut under = false;
    for _ in 0..154 {
        let p = game.pose.feet;
        let tick = night.step(
            &mut game,
            Input {
                movement: vec2((AWNING.x - p.x) * 0.4, 1.),
                held: p.z > AWNING.z,
                ..Input::default()
            },
            false,
        );
        assert!(tick.flight.wall.is_none() && tick.chime.is_none());
        assert!(!matches!(tick.moment, Some(Moment::HaveCompany)));
        under |= CANOPY.over(p, 0.) && p.y < 1.;
    }
    assert!(under && night.street.jade.is_none() && night.street.shell.is_none());
    arch(&mut night, &mut game);
}

// Each district arch rebuilds the flight. The run's tuning must survive.
#[test]
fn the_run_keeps_its_tuning_through_the_arch() {
    let (mut night, mut game) = approach([false; 3]);
    game.feel.lantern.flash = 60;
    game.feel.ox.bow = 4.5;
    arch(&mut night, &mut game);
    assert_eq!((game.feel.lantern.flash, game.feel.ox.bow), (60, 4.5));
}

// A layout reload between runs must not reach a run already in progress:
// the next district is built from the layout the run started with.
#[test]
fn the_run_keeps_its_layout_through_the_arch() {
    let mut started = crate::flight::layout::EMBEDDED;
    started.square.mirrored.tower.center[0] += 1.5;
    let (mut night, mut game) = approach([false; 3]);
    game.layout = started;
    // A reload now changes only what the next run will use.
    let reloaded = crate::flight::layout::EMBEDDED;
    arch(&mut night, &mut game);
    assert_eq!(night.progress.place, Place::Square);
    assert_eq!(game.layout, started);
    let same = |a: &Court, b: &Court| {
        a.solids.len() == b.solids.len()
            && a.solids
                .iter()
                .zip(&b.solids)
                .all(|(x, y)| x.min == y.min && x.max == y.max)
    };
    assert!(same(&night.scenery, &Place::Square.court_in(&started)));
    assert!(!same(&night.scenery, &Place::Square.court_in(&reloaded)));
}

#[test]
fn a_beetle_along_for_the_ride_needs_a_real_return_to_answer() {
    let (mut night, mut game) = approach([true, false, false]);
    let mut passed = false;
    let mut notes = Vec::new();
    for _ in 0..151 {
        let p = game.pose.feet;
        let tick = night.step(
            &mut game,
            Input {
                movement: vec2((AWNING.x - p.x) * 0.4, 1.),
                held: true,
                lift: f32::from(p.y < 5.8),
                ..Input::default()
            },
            false,
        );
        if let Some(chime) = tick.chime {
            notes.push(chime);
        }
        passed |= game.pose.flock[0].distance(StreetChime::Shell.at()) < 1.28;
    }
    assert!(passed && !game.homing(0));
    assert_eq!(notes, [StreetChime::Jade]);
    let (retry, _) = Journey::resume(night.progress);
    assert!(retry.street.jade.is_none() && retry.street.shell.is_none());
    assert!(retry.progress.through && retry.progress.mixed());
}
