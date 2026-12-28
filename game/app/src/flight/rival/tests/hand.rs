//! The trial under real keys and a real mouse, through the whole session.
use super::*;
use glam::Vec2;

/// One flight from the start: launch, send, turn the mouse and maybe call.
#[derive(Clone, Copy, Debug)]
struct Hands {
    lights: u8,
    species: Species,
    /// Radians to the left, begun at a tick and spread over some more.
    turn: [f32; 3],
    /// W stays down through the call.
    push: bool,
}

/// The ticks on which the light was green, and whether the call caught.
fn fly(hands: Hands, call: Option<u16>) -> Outcome<(Vec<u16>, bool)> {
    let mut s = opening();
    s.game.groups = [hands.species; 3];
    let r = &mut s.rival.as_mut().ok_or("No trial")?.rival;
    r.lights = hands.lights;
    let [far, at, over] = hands.turn;
    let mut green = Vec::new();
    s.key(Key::KeyW, hands.push);
    for tick in 0..600_u16 {
        s.key(Key::ShiftLeft, tick == 60);
        if tick == 85 {
            s.key(Key::KeyQ, true);
            s.key(Key::KeyQ, false);
        }
        let t = f32::from(tick);
        if (at..at + over).contains(&t) {
            // Never quite even, as a hand is not.
            let uneven = 1. + 0.6 * (t * 1.9).sin();
            s.turn(Vec2::new(-far / over * uneven, 0.));
        }
        if call == Some(tick) {
            s.key(Key::KeyK, true);
        }
        s.advance(1. / f64::from(HZ), ASPECT, |_, _, _| {});
        let r = &s.rival.as_ref().ok_or("Lost the trial")?.rival;
        if r.gate.is_some_and(|g| g.ready) {
            green.push(tick);
        }
        if r.lights > hands.lights {
            return Ok((green, true));
        }
        if call.is_some_and(|call| tick > call + 200) {
            break;
        }
    }
    Ok((green, false))
}

#[test]
fn a_call_on_green_catches_through_the_real_controls() -> Outcome {
    let mut calls = [0; 2];
    for (species, push) in Species::ALL.into_iter().zip([false, true, false]) {
        for (n, (lights, far, at, over)) in [
            (0, 0., 150., 1.),
            (0, 0.6, 150., 10.),
            (0, -0.6, 175., 40.),
            (1, 1.1, 150., 12.),
            (1, 1.3, 150., 35.),
            (1, -1.1, 150., 12.),
            (1, -1.3, 150., 35.),
            // Still turning, or only starting to, while the light is on.
            (0, 1.2, 185., 60.),
            (0, -1.2, 200., 20.),
            (1, 1.5, 165., 70.),
            (1, 1.4, 190., 25.),
        ]
        .into_iter()
        .enumerate()
        {
            let hands = Hands {
                lights,
                species,
                turn: [far, at, over],
                push: push != (n % 2 == 0),
            };
            let (green, caught) = fly(hands, None)?;
            assert!(!caught, "caught without a call");
            // The first, the last and some between.
            let picks = [0., 0.35, 0.7, 1.].map(|share: f32| {
                let last = green.len().saturating_sub(1);
                green.get((last as f32 * share) as usize).copied()
            });
            for tick in picks.into_iter().flatten() {
                calls[usize::from(lights)] += 1;
                let (_, caught) = fly(hands, Some(tick + 1))?;
                assert!(caught, "green at {tick} and no catch, {hands:?}");
            }
        }
    }
    assert!(calls.iter().all(|&n| n > 20), "{calls:?}");
    Ok(())
}

#[test]
fn a_launch_at_once_flies_the_way_the_saint_faces() {
    let mut s = opening();
    let (from, ahead) = (s.game.pose.feet, s.game.pose.forward());
    s.key(Key::ShiftLeft, true);
    s.advance(1. / f64::from(HZ), ASPECT, |_, _, _| {});
    s.key(Key::ShiftLeft, false);
    for _ in 0..80 {
        s.advance(1. / f64::from(HZ), ASPECT, |_, _, _| {});
    }
    let way = (s.game.pose.feet - from).with_y(0.);
    assert!(way.dot(ahead) > 6., "it only went {way}");
    assert!(way.cross(ahead).length() < 0.5, "it went {way}");
}

#[test]
fn no_launch_is_offered_while_a_bird_can_still_bite() -> Outcome {
    let mut late = 0;
    // The robe takes up the line that starts nearest to where it stands.
    for x in [11., -11., 9., -8.] {
        let mut s = opening();
        s.game.groups = [Species::Beetle; 3];
        let r = &mut s.rival.as_mut().ok_or("No trial")?.rival;
        r.lights = 2;
        r.act = Act::Caught;
        r.pose.feet = Vec3::new(x, 0., if x == 11. { 18. } else { 22. });
        let mut take = Take(Pilot::new(10));
        for _ in 0..1500 {
            take.step(&mut s, |_, _, _| {});
            let bout = s.rival.as_ref().ok_or("Lost the trial")?;
            let bites = bout.rival.bird.is_some_and(|b| b.homing);
            late += u16::from(bites && bout.rival.act == Act::Open);
            assert!(
                !bites || step(&s, bout) == Step::Leave,
                "{:?}",
                bout.rival.act
            );
        }
    }
    assert!(late > 0, "its bird was always home as it landed");
    Ok(())
}
