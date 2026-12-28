//! The trial's camera away from the filmed route. It goes wherever a player
//! can stand or fly, look and turn, and never through anything.
use super::*;
use cf_gameplay::flight::{Flight, HALF_DEPTH, HALF_WIDTH, Input, RADIUS};
use glam::{Vec2, vec3};
use std::{collections::BTreeMap, f32::consts::TAU};

/// What is wrong with a picture, by name and by how much. Against a wall the
/// view the lens was `given` can already hang over the Saint or lean the
/// wrong way. The lens must not make that worse.
fn faults(court: &Court, v: View, given: View, mask: Vec3, ahead: Vec3) -> Vec<(String, f32)> {
    let mut out = Vec::new();
    for s in &court.solids {
        let deep = (v.eye - s.min).min(s.max - v.eye).min_element();
        if deep > 0. {
            out.push((format!("in {:?}", s.kind), deep));
        }
    }
    if v.eye.y < 0.1 {
        out.push(("under the floor".into(), 0.1 - v.eye.y));
    }
    let wall = (v.eye.x.abs() - HALF_WIDTH).max(v.eye.z.abs() - HALF_DEPTH);
    if wall > 0. {
        out.push(("outside".into(), wall));
    }
    let behind = |v: View| (mask - v.eye).dot(ahead);
    let past = behind(given).min(0.2) - behind(v);
    if past > 0.001 {
        out.push(("past the Saint".into(), past));
    }
    let faces = |v: View| (v.aim - v.eye).normalize().dot(ahead);
    let turned = faces(given).min(0.) - faces(v);
    if turned > 0.001 {
        out.push(("facing back".into(), turned));
    }
    out
}

/// Places a player can be, under, beside and on everything there is.
fn places(court: &Court) -> Vec<Vec3> {
    let mut at = Vec::new();
    for s in &court.solids {
        let (c, half) = (s.center(), s.size() * 0.5);
        for (x, z) in [
            (1., 0.),
            (-1., 0.),
            (0., 1.),
            (0., -1.),
            (1., 1.),
            (-1., -1.),
        ] {
            let gap = RADIUS + 0.05;
            let p = c + vec3(x * (half.x + gap), 0., z * (half.z + gap));
            at.push(p.with_y(0.));
            at.push(p.with_y(0.7));
        }
        at.push(c.with_y(s.max.y));
        at.push(c.with_y(s.max.y + 0.7));
        at.push(c.with_y(0.));
    }
    for (x, z) in [
        (1., 0.),
        (-1., 0.),
        (0., 1.),
        (0., -1.),
        (1., 1.),
        (-1., 1.),
        (1., -1.),
    ] {
        let edge = vec3(x * (HALF_WIDTH - RADIUS), 0., z * (HALF_DEPTH - RADIUS));
        at.extend([edge, edge.with_y(0.7), edge * 0.95]);
    }
    // The square is the same on both sides.
    at.retain(|p| p.x >= 0.);
    let body = |p: Vec3| {
        let mut g = Flight::at(p, 0., court.clone());
        let before = g.pose.feet;
        // A place nobody can be is not a place.
        g.step(Input::default());
        g.pose.feet.distance(before) < 0.2 && !court.solids.iter().any(|s| s.blocks(p, 1.85))
    };
    at.retain(|&p| p.x.abs() <= HALF_WIDTH && p.z.abs() <= HALF_DEPTH && body(p));
    at
}

#[test]
fn the_lens_never_enters_anything_anywhere_in_the_court() -> Outcome {
    let court = opening().game.court;
    let places = places(&court);
    assert!(places.len() > 50, "{} places", places.len());
    let mut found: BTreeMap<String, (f32, usize)> = BTreeMap::new();
    let mut seen = 0;
    for (n, &place) in places.iter().enumerate() {
        for turn in 0..3 {
            // Three ways apart, and other ones at the next place.
            let yaw = (turn * 5 + n * 3) as f32 * TAU / 16.;
            for pitch in [-9., 0., 9.] {
                let mut s = opening();
                s.rival.as_mut().ok_or("No trial")?.rival.lights = (n % 2) as u8;
                s.game = Flight::at(place, yaw, court.clone());
                s.camera.yaw = yaw;
                let look = Vec2::new(0., pitch);
                s.turn(look);
                for tick in 0..115_u16 {
                    // Take off, send, fly, look round half way.
                    if tick == 20 {
                        s.key(Key::ShiftLeft, true);
                    }
                    if tick == 22 {
                        s.key(Key::ShiftLeft, false);
                    }
                    if tick == 45 {
                        s.key(Key::KeyQ, true);
                    }
                    if (80..110).contains(&tick) {
                        s.turn(Vec2::new(0.06, 0.));
                    }
                    let (p, v) = s.advance(1. / f64::from(HZ), ASPECT, |_, _, _| {});
                    seen += 1;
                    let ahead = glam::Quat::from_rotation_y(s.camera.yaw) * Vec3::NEG_Z;
                    let bout = s.rival.as_ref().ok_or("Lost the trial")?;
                    let given = bout.seen.given.ok_or("No view")?;
                    for (what, by) in faults(&s.game.court, v, given, p.center(), ahead) {
                        let worst = found.entry(what).or_default();
                        *worst = (worst.0.max(by), worst.1 + 1);
                    }
                }
            }
        }
    }
    assert!(seen > 60_000, "{seen} pictures");
    assert!(found.is_empty(), "worst and pictures of {seen}: {found:#?}");
    Ok(())
}
