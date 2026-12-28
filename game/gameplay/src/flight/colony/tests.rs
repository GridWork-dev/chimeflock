use super::*;
use crate::flight::Species;
use crate::flight::{DT, Input};
use glam::Vec2;

fn start(x: f32) -> Flight {
    Flight::at(vec3(x, 0., 10.), 0., Court { solids: Vec::new() })
}

fn pass(t: usize, release: usize) -> Input {
    Input {
        movement: Vec2::Y,
        launch: t == 0,
        held: t < release,
        ..Input::default()
    }
}

#[test]
fn replacing_a_cart_keeps_unrelated_geometry_and_all_three_player_routes() {
    let mut flight = Flight::default();
    flight.court.solids.push(panels(vec3(0., 0., 12.))[0]);
    let original = flight.court.solids.len();
    for tick in 0..120 {
        flight.set_float(Some(vec3(tick as f32 * DT, 0., 12.)));
        assert_eq!(flight.court.solids.len(), original + 3);
    }
    let extra = flight.court.solids[0];
    flight.court.solids.push(extra);
    flight.set_float(None);
    flight.set_float(None);
    assert_eq!(flight.court.solids.len(), original + 1);
    assert_eq!(flight.court.solids[original].min, extra.min);
    for (x, lift, should_cross) in [(0., 0., true), (3., 0., false), (3., 1., true)] {
        let mut g = start(x);
        g.set_float(Some(Vec3::ZERO));
        for t in 0..95 {
            g.step(Input {
                lift,
                ..pass(t, 120)
            });
            assert!(g.court.solids.iter().all(|s| !s.blocks(g.pose.feet, BODY)));
        }
        assert_eq!(g.pose.feet.z < -1.5, should_cross, "x={x}, lift={lift}");
    }
}

#[test]
fn a_moving_wall_pushes_the_mask_without_trapping_it() {
    let mut g = Flight::at(Vec3::ZERO, 0., Court { solids: Vec::new() });
    for tick in 0..100 {
        g.set_float(Some(Vec3::X * (tick as f32 * DT * 5.)));
        g.step(Input::default());
        assert!(g.court.solids.iter().all(|s| !s.blocks(g.pose.feet, BODY)));
    }
    assert!(g.pose.feet.x > 2.);
    for t in 0..35 {
        g.step(pass(t, 40));
    }
    assert!(g.pose.feet.z < -3.);
}

#[test]
fn the_cart_changes_the_last_arrival_without_steering_the_mask() {
    let mut free = start(-0.82);
    let mut divided = free.clone();
    let mut arrivals = [None; 2];
    let mut landed = [None; 2];
    for t in 0..160 {
        // Run slightly to the left of the opening and release just past it.
        let center = Vec3::X * ((t as f32 - 65.) * DT * 3.0);
        divided.set_float(Some(center));
        for (i, g) in [&mut free, &mut divided].into_iter().enumerate() {
            let e = g.step(pass(t, 74));
            if e.impact > 0. {
                assert!(landed[i].replace(t).is_none());
            }
            for point in g.pose.flock {
                for s in &g.court.solids {
                    assert!(
                        !point.cmpgt(s.min).all() || !point.cmplt(s.max).all(),
                        "tick {t}, point {point}, panel {s:?}"
                    );
                }
            }
            if e.wings != 0 && g.home() == 3 {
                assert!(g.homing(2));
                assert!(arrivals[i].replace(t).is_none());
            }
        }
        assert!(free.pose.feet.distance(divided.pose.feet) < 0.001);
    }
    assert_eq!(landed[0], landed[1]);
    assert!(
        arrivals[0].is_some() && arrivals[0] < landed[0] && landed[1] < arrivals[1],
        "arrivals {arrivals:?}, landings {landed:?}"
    );
}

#[test]
fn beetles_arc_later_without_altering_the_masks_bank_or_landing() {
    let mut birds = start(-2.4);
    let mut mixed = birds.clone();
    mixed.groups[2] = Species::Beetle;
    let mut spread = 0.0_f32;
    let mut arrival = [0; 2];
    for t in 0..220 {
        let input = Input {
            yaw: ((t as f32 - 56.) * 0.022).clamp(0., 1.6),
            lift: if t < 44 { 0.65 } else { 0. },
            ..pass(t, 76)
        };
        for (i, g) in [&mut birds, &mut mixed].into_iter().enumerate() {
            g.step(input);
            if t >= 76 && arrival[i] == 0 && g.pose.home[2] {
                arrival[i] = t;
            }
        }
        assert_eq!(birds.pose.feet, mixed.pose.feet, "feet diverged at {t}");
        assert_eq!(birds.pose.bank, mixed.pose.bank);
        assert_eq!(birds.grounded(), mixed.grounded());
        for i in 0..2 {
            // Home follows the changing collar as the last plate closes.
            if !birds.pose.home[i] {
                assert_eq!(birds.pose.flock[i], mixed.pose.flock[i]);
            }
        }
        if t >= 76 {
            spread = spread.max(birds.pose.flock[2].distance(mixed.pose.flock[2]));
        }
    }
    assert!(birds.grounded() && mixed.grounded());
    assert!(
        spread > 1.5 && arrival[0] > 76 && arrival[1] > arrival[0] + 5,
        "{spread}, {arrival:?}"
    );
}

#[test]
fn only_the_inbound_part_of_each_call_scores() {
    let mut g = start(0.);
    let mut replies = 0;
    for t in 0..160 {
        let before = g.pose;
        let e = g.step(pass(t, 64));
        replies += e.wings;
        for i in 0..3 {
            if g.homing(i) {
                assert!(!before.home[i] && t >= 64);
            }
            if !before.home[i] && g.pose.home[i] {
                assert!(g.homing(i));
            }
        }
        if t == 64 {
            assert!(g.homing(0) && !g.homing(1) && !g.homing(2));
        }
    }
    assert_eq!(replies, 3);
    assert!(!(0..=3).any(|i| g.homing(i)));
}

#[test]
fn the_inside_corner_of_a_moving_aperture_cannot_tow_a_group_away() {
    let mut p = vec3(-1.46, 1.16, 1.24);
    let to = vec3(-5., 1.16, -8.);
    for i in 0..75 {
        let delta = Vec3::X * (5.5 * DT);
        let wall = Obstacle::Cart(panels(delta * (i + 1) as f32));
        let q = wall.travel(wall.slide(p), to, 27. * DT);
        for s in wall.parts() {
            // Sweep in the moving panel's frame, including both end caps.
            assert_eq!(s.clearance(p + delta, q, 0.), 1.);
        }
        p = q;
    }
    assert_eq!(p, to);
}

#[test]
fn opening_roof_and_outer_face_connect_without_reversing_at_a_bend() {
    let wall = Obstacle::Cart(panels(Vec3::ZERO));
    for (mut from, to) in [
        (vec3(1.31, 1.17, -1.48), vec3(2.2, 2.12, 1.24)),
        (vec3(1.46, 2.48, -1.24), vec3(1.47, 4.76, 3.04)),
        (vec3(0., 2., 0.), vec3(0., 5., 0.)),
        (vec3(-5., 1., 0.), vec3(5., 1., 0.)),
    ] {
        for _ in 0..100 {
            let next = wall.travel(from, to, 0.17);
            for s in wall.parts() {
                assert_eq!(s.clearance(from, next, 0.), 1.);
            }
            from = next;
        }
        assert_eq!(from, to);
    }
}

#[test]
fn the_last_plate_can_return_before_landing_when_released_on_a_rise() {
    for rise in [false, true] {
        let mut g = start(-2.8);
        g.groups[2] = Species::Beetle;
        let mut arrived = false;
        for t in 0..160 {
            let mut input = pass(t, 74);
            if rise && (66..74).contains(&t) {
                input.lift = 0.5;
            }
            let e = g.step(input);
            if e.wings > 0 && g.home() == 3 {
                assert_eq!(!g.grounded(), rise);
                arrived = true;
            }
        }
        assert!(arrived && g.grounded());
    }
}

#[test]
fn one_call_along_the_same_post_flicks_a_second_strip_with_beetles() {
    let post = Solid {
        min: vec3(-0.6, 0., -0.6),
        max: vec3(0.6, 5., 0.6),
        kind: Kind::Pier,
    };
    for mixed in [false, true] {
        let mut g = Flight::at(vec3(-2.8, 0., 10.), 0., Court { solids: vec![post] });
        g.groups[2] = Species::original(mixed);
        let mut hit = [false; 2];
        for t in 0..160 {
            let before = g.pose;
            g.step(pass(t, 74));
            for i in 0..3 {
                assert_eq!(post.clearance(before.flock[i], g.pose.flock[i], 0.), 1.);
                if g.homing(i) {
                    for (k, x) in [-2.4, -6.].into_iter().enumerate() {
                        hit[k] |= g.pose.flock[i].distance(vec3(x, 1.8, -2.)) < 1.06;
                    }
                }
            }
        }
        assert_eq!(hit, [true, mixed]);
    }
}

#[test]
fn riding_the_roof_moves_the_camera_anchor_without_running_in_place() {
    let at = vec3(0., FLOAT_HEIGHT, 0.);
    let mut g = Flight::at(at, 0., Court { solids: Vec::new() });
    g.set_float(Some(Vec3::ZERO));
    assert!(g.step(Input::default()).impact > 0.);
    for t in 0..100 {
        let anchor = Vec3::X * (t as f32 * DT * 4.);
        g.set_float(Some(anchor));
        let e = g.step(Input::default());
        assert!(g.grounded() && !e.step && e.impact == 0.);
        assert!(g.pose.feet.distance(at + anchor) < 0.001);
        assert_eq!(g.pose.stride, 0.);
    }
}

#[test]
fn a_new_launch_cancels_an_outstanding_return_without_a_false_hit() {
    let mut g = start(0.);
    g.groups[2] = Species::Beetle;
    for t in 0..76 {
        g.step(pass(t, 64));
    }
    assert!(!g.pose.home[2] && !g.homing(2));
    let e = g.step(pass(0, 35));
    assert!(e.split && !e.recall && g.home() == 0);
    for t in 1..35 {
        g.step(pass(t, 35));
        assert!(!(0..3).any(|i| g.homing(i)));
    }
    let mut replies = 0;
    for t in 35..145 {
        replies += g.step(pass(t, 35)).wings;
    }
    assert_eq!(replies, 3);
    assert_eq!(g.home(), 3);
}
