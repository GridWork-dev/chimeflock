use super::*;
use cf_gameplay::flight::ceremony::Lesson;
use cf_gameplay::flight::journey::{Outing, Progress};

pub(super) fn check(m: &Mesh, budget: usize) {
    let count = m.vertices.len() / 3;
    assert!(count > 0 && count < budget, "{count} triangles");
    assert!(m.material == Material::Timber);
    assert!(
        m.vertices
            .iter()
            .all(|vertex| Vec3::from_array(vertex.position).is_finite())
    );
}

#[test]
fn house_and_mobile_rig_stay_in_budget_and_the_moon_touches_the_mirror() {
    let mut m = Mesh::default();
    bake(&mut m);
    check(&m, 80_000);
    let house = m.vertices.len() / 3;
    let mut peak = 0;
    for (chapter, low) in [
        (Chapter::Landing, 5.16),
        (Chapter::East, 2.58),
        (Chapter::Moon, 0.),
    ] {
        let (mut n, g) = Journey::resume(Progress {
            place: Place::Opera,
            fitted: true,
            through: true,
            trusted: true,
            finished: true,
            lesson: Lesson::Final,
            wins: 1,
            outing: Outing {
                chapter,
                ..Outing::default()
            },
            ..Progress::default()
        });
        for stamp in [None, Some(0.3)] {
            n.age = 0.78;
            n.hall.pulls = match chapter {
                Chapter::East => [stamp, None],
                Chapter::Moon => [None, stamp],
                _ => [None; 2],
            };
            n.hall.split = stamp;
            n.hall.turns = [stamp; 3];
            n.progress.outing.secret = stamp.is_some();
            n.progress.outing.curve = stamp.is_some();
            for motion in [Motion::Full, Motion::NoParticles, Motion::Reduced] {
                m.vertices.clear();
                moving(&mut m, &n, &g, g.pose, motion, Waymark::default());
                check(&m, 22_000);
                peak = peak.max(m.vertices.len() / 3);
                if stamp.is_none() {
                    let min = m
                        .vertices
                        .iter()
                        .map(|v| v.position)
                        .filter(|[x, _, z]| x.abs() <= 4. && (*z + 24.77).abs() < 0.001)
                        .map(|p| p[1])
                        .fold(f32::INFINITY, f32::min);
                    assert!(
                        (min - WATER - low).abs() < 0.001,
                        "{chapter:?} lowest point {min}"
                    );
                }
            }
        }
    }
    eprintln!("Drowned Opera triangles. House {house}, moving peak {peak}.");
}

#[test]
fn the_sisters_keep_their_places_across_a_pause_and_walk_back_for_another_song() {
    use cf_gameplay::flight::{
        Input,
        journey::{opera::Act, rehearsal::outing::OutingReel},
    };
    let reel = OutingReel::Encore;
    let (mut n, mut g) = reel.start();
    let pose = |n: &Journey| {
        let mut m = Mesh::default();
        sisters::draw(&mut m, n, n.age, Hall::SISTERS, false);
        m.vertices
            .into_iter()
            .map(|v| Vec3::from_array(v.position))
            .collect::<Vec<_>>()
    };
    let same = |before: Vec<Vec3>, after: Vec<Vec3>| {
        assert_eq!(before.len(), after.len());
        assert!(before.iter().zip(after).all(|(p, q)| p.distance(q) < 0.01));
    };
    for t in 0..reel.ticks() {
        let (input, strike) = reel.input(t, &n, &g);
        n.step(&mut g, input, strike);
        if t == 651 {
            let mut rest = n.clone();
            assert!(rest.hall.pause_song());
            same(pose(&n), pose(&rest));
        }
    }
    assert!(n.progress.outing.encore);
    let end = pose(&n);
    g.pose.feet = Hall::SISTERS.with_y(0.);
    let swapped = n.hall.swapped;
    n.step(&mut g, Input::default(), true);
    assert_eq!(n.hall.act, Act::West);
    assert_ne!(n.hall.swapped, swapped);
    same(end, pose(&n));
}

#[test]
fn the_sisters_answer_only_a_live_moon_with_the_score_already_found() {
    use crate::flight::sound::SCORE_TAPS;
    let (mut n, g) = Journey::resume(Progress {
        place: Place::Opera,
        fitted: true,
        through: true,
        trusted: true,
        finished: true,
        lesson: Lesson::Final,
        wins: 1,
        outing: Outing {
            chapter: Chapter::Moon,
            ..Default::default()
        },
        ..Default::default()
    });
    let projected = |n: &Journey, t: f32, steady: bool| {
        let mut m = Mesh::default();
        sisters::draw(&mut m, n, t, g.pose.center(), steady);
        m.vertices
            .into_iter()
            .map(|v| v.position)
            .collect::<Vec<_>>()
    };
    let frame = |n: &Journey, t| projected(n, t, false);
    let [a, b] = SCORE_TAPS;
    for (age, respond) in [
        (0.6, false),
        (1.11, true),
        (a, true),
        (b, true),
        (2.75, false),
    ] {
        n.hall.pulls[1] = Some(0.);
        n.hall.recovered = None;
        n.progress.outing.score = false;
        let ordinary = frame(&n, age);
        let still = projected(&n, age, true);
        n.progress.outing.score = true;
        let recovered = frame(&n, age);
        assert_eq!(recovered != ordinary, respond, "response at {age}");
        let held = projected(&n, age, true);
        assert_eq!(held != still, respond, "held fan at {age}");
        if respond {
            assert!(
                held != recovered,
                "the quiet pose should suppress the wrist taps"
            );
        }
        n.hall.recovered = Some(0.2);
        assert!(frame(&n, age) == ordinary, "late score at {age}");
        assert!(
            projected(&n, age, true) == still,
            "late quiet score at {age}"
        );
    }
    n.hall.pulls[1] = None;
    n.hall.recovered = None;
    let resumed = frame(&n, a);
    n.progress.outing.score = false;
    assert!(frame(&n, a) == resumed);
}

// Each piece index names the solid of the hall's court it stands for, so a
// part is fitted onto the right box.
#[test]
fn every_piece_index_names_its_solid() {
    use cf_gameplay::flight::{Kind, layout::OPERA};
    let court = Place::Opera.court();
    let at = |i: usize| (court.solids[i].kind, court.solids[i].center());
    let v = |c: [f32; 3]| Vec3::from_array(c);
    let mirror = |c: [f32; 3], s: f32| vec3(s * c[0], c[1], c[2]);
    let near = |(k, c): (Kind, Vec3), kind: Kind, want: Vec3| {
        assert_eq!(k, kind);
        assert!(c.distance(want) < 1e-4, "{c} against {want}");
    };
    near(
        at(piece::BACK_WALL),
        Kind::Tower,
        v(OPERA.solid.back_wall.center),
    );
    near(
        at(piece::FRONT_WALL),
        Kind::Tower,
        v(OPERA.solid.front_wall.center),
    );
    near(at(piece::FLIES), Kind::Deck, v(OPERA.solid.flies.center));
    near(
        at(piece::DOOR_STEP),
        Kind::Terrace,
        v(OPERA.solid.door_step.center),
    );
    near(
        at(piece::CASE_LID),
        Kind::Deck,
        v(OPERA.solid.case_lid.center),
    );
    let m = OPERA.mirrored;
    for s in [-1., 1.] {
        near(
            at(piece::side_wall(s)),
            Kind::Tower,
            mirror(m.side_wall.center, s),
        );
        near(
            at(piece::low_gallery(s)),
            Kind::Deck,
            mirror(m.low_gallery.center, s),
        );
        near(
            at(piece::high_gallery(s)),
            Kind::Deck,
            mirror(m.high_gallery.center, s),
        );
        near(
            at(piece::proscenium(s)),
            Kind::Pier,
            mirror(m.proscenium.center, s),
        );
        let seat = OPERA.sister_seat;
        near(
            at(piece::seat(s)),
            Kind::Terrace,
            vec3(s * seat.x, seat.y, OPERA.place.sisters[2]),
        );
    }
    let posts = OPERA.case_posts;
    for (x, px) in posts.x.into_iter().enumerate() {
        for (z, pz) in posts.z.into_iter().enumerate() {
            near(
                at(piece::case_post(x, z)),
                Kind::Pier,
                vec3(px, posts.y, pz),
            );
        }
    }
}
