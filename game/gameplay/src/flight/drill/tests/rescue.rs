//! Tiny scripted paths are relative to the moving bronze, so a change in
//! the shoulder's swing cannot hide a shorter or longer strike window.
use super::*;
use crate::flight::ceremony;

fn loose() -> Drill {
    Drill {
        answer: Answer::Loose,
        loose: RESCUE,
        ..Drill::default()
    }
}

fn offset(d: &Drill, tick: u16, delta: Vec3) -> Pose {
    let time = f32::from(tick) * DT;
    let mut p = Pose {
        time,
        ..Pose::default()
    };
    p.feet += d.target(time) + delta - p.center();
    p.flock = [p.center(); 3];
    p
}

#[test]
fn the_strike_invitation_uses_the_same_reach_as_the_charge() {
    let d = loose();
    for (distance, near) in [
        (ceremony::REACH - 0.01, true),
        (ceremony::REACH + 0.01, false),
    ] {
        let p = offset(&d, 0, Vec3::X * distance);
        assert_eq!(d.in_reach(p), near);
    }
}

#[test]
fn one_deliberate_press_covers_exactly_a_tenth_of_a_second() {
    for delay in [12_u16, 13] {
        let mut d = loose();
        let position = |d: &Drill, tick: u16| {
            let delta = f32::from(delay) - f32::from(tick) - 0.5;
            offset(d, tick, Vec3::X * (ceremony::REACH + 0.1 * delta))
        };
        let mut hits = vec![];
        for tick in 1..=16 {
            let a = position(&d, tick - 1);
            let b = position(&d, tick);
            let f = d.step(a, b, Events::default(), tick == 1);
            assert_eq!(f.ring, f.rescue);
            assert!(!f.interrupt);
            if f.ring {
                hits.push(tick);
            }
        }
        if delay == 12 {
            assert_eq!(hits, [12]);
        } else {
            assert!(hits.is_empty());
            assert!(
                d.step(position(&d, 16), position(&d, 17), Events::default(), true)
                    .rescue
            );
        }
    }
}

#[test]
fn the_sleeve_can_clip_the_moving_rim_between_two_outside_poses() {
    for (height, brushes) in [
        (ceremony::REACH - 0.001, true),
        (ceremony::REACH + 0.001, false),
    ] {
        let mut d = loose();
        let a = offset(&d, 0, vec3(0., height, -0.09));
        let b = offset(&d, 1, vec3(0., height, 0.09));
        assert!(!d.in_reach(a) && !d.in_reach(b));
        let f = d.step(a, b, Events::default(), true);
        assert_eq!((f.rescue, f.ring, f.interrupt), (brushes, brushes, false));
    }
}

#[test]
fn a_second_committed_recall_does_not_cancel_or_refresh_a_graze() {
    let mut pass = Pass::new();
    pass.fly(84);
    for i in 0..60 {
        pass.step(
            Input {
                land: i == 0,
                ..Input::default()
            },
            false,
        );
    }
    assert_eq!(pass.drill.answer, Answer::Loose);
    pass.fly(26);
    assert!(pass.drill.is_set_up(pass.game.pose));
    let remaining = pass.drill.loose;
    let result = pass.step(Input::default(), false);
    assert!(pass.drill.recall.is_some());
    assert_eq!(result, Feedback::default());
    assert_eq!(pass.drill.answer, Answer::Loose);
    assert_eq!(pass.drill.loose, remaining - DT);
}

#[test]
fn the_new_return_can_answer_a_live_graze_once_by_flock_or_sleeve() {
    for strike in [true, false] {
        let mut d = loose();
        d.recall = Some(Recall::default());
        let mut a = offset(&d, 0, Vec3::X * (CLEAN + 0.05));
        a.home[0] = false;
        let b = offset(&d, 1, Vec3::X * (CLEAN - 0.05));
        let f = d.step(a, b, Events::default(), strike);
        assert!(f.ring);
        assert_eq!((f.rescue, f.interrupt), (strike, !strike));
        assert_eq!(d.loose, 0.);
        assert!(!d.step(b, b, Events::default(), true).ring);
    }
}

#[test]
fn a_press_cannot_leak_into_the_next_brush() {
    let mut d = loose();
    d.loose = DT;
    // The first graze expires as a second flock's last group comes home.
    d.recall = Some(Recall {
        age: 34,
        landed: true,
        brushed: true,
    });
    let mut a = offset(&d, 0, Vec3::Z * (REACH + 0.14));
    a.home[2] = false;
    let b = offset(&d, 1, Vec3::Z * (REACH + 0.04));
    let c = offset(&d, 2, Vec3::Z * (REACH - 0.06));
    assert!(d.step(a, b, Events::default(), true).graze);
    assert_eq!(d.step(b, c, Events::default(), false), Feedback::default());
    assert!(d.step(c, c, Events::default(), true).rescue);
}
