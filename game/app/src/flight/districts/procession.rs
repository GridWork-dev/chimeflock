//! Test complete district assemblies without a window or sound device.
use super::*;
use crate::flight::wake::Wake;
use cf_gameplay::flight::{
    Input,
    ceremony::Lesson,
    journey::{AWNING, Progress},
};

fn positions(draw: impl FnOnce(&mut Mesh)) -> Vec<Vec3> {
    let mut m = Mesh::default();
    draw(&mut m);
    let triangles = m.vertices.len() / 3;
    assert!(
        triangles > 0 && triangles <= 26_000,
        "{triangles} district triangles"
    );
    m.vertices
        .into_iter()
        .map(|v| Vec3::from(v.position))
        .collect()
}

fn frame(n: &Journey, g: &Flight, timed: bool) -> Vec<Vec3> {
    positions(|m| {
        moving(
            m,
            n,
            g,
            g.pose,
            Motion::NoParticles,
            &Wake::default(),
            if timed {
                Route::Timed(Waymark::default())
            } else {
                Route::Journey(Waymark::default())
            },
        )
    })
}

#[test]
fn the_lost_ox_rides_the_left_house_instead_of_hovering_in_the_invitation()
-> Result<(), &'static str> {
    let (mut n, mut g) = Journey::resume(Progress {
        place: Place::Square,
        fitted: true,
        through: true,
        wins: 1,
        lesson: Lesson::Final,
        ..Progress::default()
    });
    for _ in 0..3 {
        n.progress.toy = true;
        let rescued = frame(&n, &g, false);
        assert!(rescued.iter().all(|p| p.distance(REPLAY) > 0.9));
        let center = g.float_center().ok_or("Missing parade cart")?;
        let paper = positions(|m| aviary::mascot(m, center, n.age, &Wake::default()));
        let cart = positions(|m| pageant::float(m, center, n.age));
        assert!(rescued.windows(paper.len()).any(|v| v == paper));
        assert!(rescued.windows(cart.len()).any(|v| v == cart));
        n.progress.toy = false;
        let skipped = frame(&n, &g, false);
        assert_eq!(rescued.len(), skipped.len() + paper.len());
        assert!(skipped.windows(cart.len()).any(|v| v == cart));
        for _ in 0..300 {
            n.step(&mut g, Input::default(), false);
        }
    }
    Ok(())
}

#[test]
fn the_street_race_keeps_the_real_float_and_leaves_story_toys_and_chimes_at_home() {
    let (mut n, g) = Journey::resume(Progress {
        place: Place::Street,
        fitted: true,
        ..Progress::default()
    });
    let race = frame(&n, &g, true);
    for at in [TOY, AWNING] {
        let near = |p: &Vec3| p.distance(at) < 0.58;
        assert!(frame(&n, &g, false).iter().any(near));
        assert!(!race.iter().any(near), "Story object at {at:?} in a race");
    }
    let cart = positions(|m| pageant::float(m, cart(0.), 0.));
    assert!(race.windows(cart.len()).any(|v| v == cart));
    n.progress.through = true;
    n.progress.toy = true;
    assert!(frame(&n, &g, true) == race);
}

#[test]
fn the_canal_race_has_its_own_finish_and_no_story_exit_marker() {
    let (n, g) = Journey::resume(Progress {
        place: Place::Canal,
        fitted: true,
        through: true,
        wins: 1,
        lesson: Lesson::Final,
        ..Progress::default()
    });
    let marker = positions(|m| sill(m, GATE, 0., 4.2, Waymark::default()));
    assert!(frame(&n, &g, false).ends_with(&marker));
    assert!(!frame(&n, &g, true).ends_with(&marker));
}
