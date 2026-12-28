//! Guidance marks in the world obey the level. Each check draws one mark
//! at Light and at Off from the same state and expects it only at Light.
use super::{Mesh, View, World, carp, flock, sleeve};
use crate::flight::{gpu::Effects, guidance::Level, wake::Wake};
use cf_gameplay::flight::{
    Flight, Input, Pose,
    ceremony::rehearsal::DuelReel,
    journey::{CarpPhase, CarpReel, Journey},
};
use glam::{Vec2, Vec3};

fn world<'a>(n: &'a Journey, g: &'a Flight, wake: &'a Wake, guidance: Level) -> World<'a> {
    World {
        study: Default::default(),
        game: g,
        title: false,
        fitting: None,
        night: Some(n),
        wake,
        run: None,
        practice: None,
        #[cfg(feature = "dev-viewer")]
        rival: None,
        effects: Effects::default(),
        steady: false,
        guidance,
        wind: 0.,
        // Keep the route strength fixed so only the level differs.
        route_help: 1.,
        stage: Default::default(),
    }
}

fn behind(p: Pose) -> View {
    let mask = p.center();
    View {
        eye: mask + Vec3::Z * 5. + Vec3::Y,
        aim: mask,
        fov: 1.,
        aspect: 1.6,
    }
}

#[test]
fn the_meet_step_notches_leave_with_guidance_off() {
    let reel = DuelReel::Check;
    let (progress, ticks) = reel.start();
    let (mut n, mut g) = Journey::resume(progress);
    let wake = Wake::default();
    let mut seen = false;
    for tick in 0..ticks {
        let (input, invite) = reel.input(tick, &n, &g);
        n.step(&mut g, input, invite);
        if !n.ox.as_ref().is_some_and(|o| o.check_open(&g)) {
            continue;
        }
        let count = |level| {
            let mut m = Mesh::default();
            sleeve::draw(&mut m, world(&n, &g, &wake, level), g.pose, behind(g.pose));
            m.vertices.len()
        };
        assert!(count(Level::Light) > count(Level::Off), "tick {tick}");
        assert_eq!(count(Level::Light), count(Level::Full));
        seen = true;
    }
    assert!(seen);
}

#[test]
fn the_feint_plumes_leave_with_guidance_off() {
    let mut progress = CarpReel::start().0.progress;
    progress.outing.curve = true;
    let (mut n, mut g) = Journey::resume(progress);
    let mut seen = false;
    for tick in 0..60 {
        n.step(
            &mut g,
            Input {
                launch: tick == 0,
                held: true,
                feint: tick == 0,
                feint_held: true,
                hover: true,
                movement: Vec2::X * (0.22 * f32::from(tick == 10)),
                ..Input::default()
            },
            false,
        );
        let p = g.pose;
        let count = |guide| {
            let mut m = Mesh::default();
            let level = if guide { Level::Light } else { Level::Off };
            flock::draw(&mut m, &g, p, behind(p), p.center(), true);
            let mark = crate::flight::guidance::Waymark::new(level, true, p.time);
            flock::feint(&mut m, &g, p, behind(p), p.center(), mark);
            m.vertices.len()
        };
        if tick > 12 {
            assert!(count(true) > count(false), "tick {tick}");
            seen = true;
        }
    }
    assert!(seen);
}

#[test]
fn the_live_carp_gate_frame_leaves_with_guidance_off() {
    let (mut n, mut g) = CarpReel::start();
    let mut reel = CarpReel::default();
    let wake = Wake::default();
    let mut seen = false;
    for _ in 0..CarpReel::TICKS {
        let input = reel.input(&n, &g);
        n.step(&mut g, input, false);
        if n.carp.phase() != CarpPhase::Follow
            || n.carp.waiting_for_carp()
            || n.carp.retry_lamps().is_some()
        {
            continue;
        }
        let count = |level| {
            let mut m = Mesh::moving();
            carp::draw(&mut m, world(&n, &g, &wake, level), g.pose);
            m.vertices.len()
        };
        assert!(count(Level::Light) > count(Level::Off));
        seen = true;
    }
    assert!(seen);
}
