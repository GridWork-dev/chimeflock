//! A fast skirt of a roof or beam should keep the whole body on the
//! intended side. Exercise the regular steering and collision solver.
use super::*;
use crate::flight::{
    BODY, FLOAT_DEPTH, FLOAT_LINTEL, FLY, Flight, Form, Impulse, Input, RUN,
    journey::{CANOPY, Place, SIDE_GATE, quay_shops},
};
use glam::Vec2;

#[test]
fn thin_beams_stay_in_view_all_the_way_to_the_mouth() {
    for (name, place, lip, distance, speed) in [
        (
            "side gate",
            Place::Aviary,
            vec3(SIDE_GATE.x, 4.65, SIDE_GATE.z + 0.55),
            1.78,
            FLY,
        ),
        (
            "float",
            Place::Street,
            vec3(0., FLOAT_LINTEL, 5. + FLOAT_DEPTH / 2.),
            1.76,
            FLY,
        ),
        ("bridge", Place::Canal, vec3(0., 3.3, 1.9), 2.17, 26.),
    ] {
        let feet = lip + vec3(0., -BODY + 0.04, RADIUS + distance);
        let mut g = Flight::at(feet, 0., place.court());
        let float = name == "float";
        if float {
            g.set_float(Some(vec3(0., 0., 5.)));
        }
        let velocity = Vec3::NEG_Z * speed;
        let near = feet.with_z(lip.z + RADIUS + 0.15);
        assert!(
            g.court.skim_lintel(near, velocity).is_some(),
            "{name} at {near:?}"
        );
        g.pose.velocity = velocity;
        for t in 0..46 {
            if float {
                g.set_float(Some(vec3(0.014 * t as f32, 0., 5.)));
            }
            let tick = g.step(Input {
                held: true,
                launch: t == 0,
                movement: Vec2::Y,
                impulse: if name == "bridge" && t == 0 {
                    Impulse::Launch(1.)
                } else {
                    Impulse::None
                },
                ..Input::default()
            });
            let p = g.pose.feet;
            assert!(tick.wall.is_none(), "{name} caught beam at {p:?}, tick {t}");
            assert!(g.court.solids.iter().all(|s| !s.blocks(p, BODY)));
        }
        assert!(
            g.pose.feet.z < lip.z - 4. && g.pose.horizontal_speed() >= FLY - 0.1,
            "{name} stalled at {:?}",
            g.pose.feet
        );
    }
}

#[test]
fn a_blocked_mouth_cannot_tuck_even_if_the_far_side_is_clear() {
    let mut g = Flight::at(vec3(3., 2.02, 6.9), 0., Place::Street.court());
    g.set_float(Some(vec3(0., 0., 5.)));
    // The end of this look-ahead is already beyond the cart. Its
    // outside silk still bars the way under the lintel.
    assert_eq!(g.court.skim_lintel(g.pose.feet, Vec3::NEG_Z * 26.), None);
    assert_eq!(
        g.court
            .skim_lintel(g.pose.feet.with_x(0.).with_y(2.31), Vec3::NEG_Z * 26.),
        None
    );
}

#[test]
fn a_low_graze_keeps_speed_and_a_recall_can_land_on_the_lip() -> Result<(), &'static str> {
    let (base, height) = quay_shops(1.).nth(2).ok_or("missing roof")?;
    for (name, place, edge, stick) in [
        (
            "awning",
            Place::Street,
            vec3(6., CANOPY.max.y, CANOPY.max.z),
            Vec2::Y,
        ),
        ("bridge", Place::Canal, vec3(0., 4.1, 1.9), Vec2::Y),
        (
            "tiles",
            Place::Canal,
            vec3(20.6, height + 0.44, base.z),
            Vec2::X,
        ),
        ("stair", Place::Square, vec3(14., 0.48, 12.), Vec2::X),
    ] {
        for (held, offset) in [(true, 0.1), (false, 0.1), (true, 0.21)] {
            let travel = vec3(stick.x, 0., -stick.y);
            let feet = edge - travel * (RADIUS + 0.061) - Vec3::Y * offset;
            let mut g = Flight::at(feet, 0., place.court());
            g.form = Form::Slip(60);
            g.pose.velocity = travel * FLY;
            let e = g.step(Input {
                movement: stick,
                held,
                ..Input::default()
            });
            let p = g.pose.feet;
            let clean = offset < 0.2;
            assert_eq!(
                e.wall.is_none(),
                clean,
                "{name} held {held}, offset {offset} at {p:?}"
            );
            assert_eq!(g.pose.horizontal_speed() > 16., clean);
            assert_eq!(g.grounded(), !held && clean);
            assert_eq!(e.impact > 0., !held && clean);
            assert!(
                g.court.solids.iter().all(|s| !s.blocks(p, BODY)),
                "{name} at {p:?}"
            );
        }
    }
    Ok(())
}

fn box_at(kind: Kind, x: f32, y: f32, z: f32, top: f32) -> Solid {
    Solid {
        kind,
        min: vec3(x, y, z),
        max: vec3(1., top, 1.),
    }
}

#[test]
fn a_rejected_step_cannot_lift_the_other_axis() {
    let low = box_at(Kind::Step, 0., 0., -1., 0.26);
    let wall = box_at(Kind::Pier, 0., 0., -1., 4.);
    let high = box_at(Kind::Step, -1., 0., 0., 0.46);
    let feet = vec3(-0.33, 0., -0.33);
    for solids in [vec![low, wall, high], vec![wall, low, high]] {
        let mut g = Flight::at(feet, 0., Court { solids });
        g.pose.velocity = vec3(1., 0., 1.).normalize() * RUN;
        let e = g.step(Input {
            movement: Vec2::new(1., -1.),
            ..Input::default()
        });
        assert!(e.wall.is_some());
        assert_eq!(g.pose.feet, feet);
    }
}

#[test]
fn a_step_or_crest_needs_headroom_regardless_of_solid_order() {
    let low = box_at(Kind::Step, 0., 0., -1., 0.26);
    let ceiling = box_at(Kind::Deck, 0., 2.05, -1., 2.3);
    for airborne in [false, true] {
        for solids in [vec![ceiling, low], vec![low, ceiling]] {
            let feet = vec3(-0.33, if airborne { 0.16 } else { 0. }, 0.);
            let mut g = Flight::at(feet, 0., Court { solids });
            g.pose.velocity = Vec3::X * RUN;
            let e = g.step(Input {
                movement: Vec2::X,
                launch: airborne,
                held: airborne,
                ..Input::default()
            });
            assert!(e.wall.is_some());
            assert_eq!(g.pose.feet.x, feet.x);
            assert!(g.court.solids.iter().all(|s| !s.blocks(g.pose.feet, BODY)));
        }
    }
}
