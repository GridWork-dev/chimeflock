use super::*;
use crate::flight::{Result, hud::feedback::letters};
use cf_gameplay::flight::{ceremony::Lesson, journey::Outing};

const PAGES: [Vec2; 5] = [
    vec2(532., 500.),
    vec2(515., 512.),
    vec2(515., 780.),
    vec2(830., 512.),
    vec2(994., 500.),
];

#[test]
fn landmarks_and_nameplates_select_the_same_place() {
    let origin = vec2(406., 120.);
    for size in PAGES {
        let map = Layout::new(size);
        for place in PLACES {
            let anchor = origin + map.at(place);
            for offset in [Vec2::ZERO, vec2(0., -45.) * map.unit, vec2(0., 26.)] {
                assert_eq!(hit(origin, size, anchor + offset), Some(place));
            }
        }
        for cursor in [origin, origin + size, Vec2::ZERO, Vec2::NAN] {
            assert_eq!(hit(origin, size, cursor), None);
        }
    }
}

#[test]
fn route_directions_change_at_the_bow_and_landing() {
    use Place::*;
    let mut p = Progress::default();
    assert_eq!(route(p, Aviary), Route::Later);
    p.fitted = true;
    assert_eq!(route(p, Aviary), Route::Forward);
    p.place = Street;
    assert_eq!(route(p, Street), Route::Later);
    p.through = true;
    assert_eq!(route(p, Street), Route::Forward);
    assert_eq!(route(p, Square), Route::Later);
    assert_eq!(route(p, Garden), Route::Later);
    assert_eq!(route(p, Canal), Route::Later);
    p.wins = 1;
    p.lesson = Lesson::Final;
    assert!(p.valid());
    assert_eq!(route(p, Square), Route::Forward);
    assert_eq!(route(p, Canal), Route::Both);
    assert_eq!(route(p, Garden), Route::Both);
    p.trusted = true;
    p.finished = true;
    assert_eq!(route(p, Opera), Route::Later);
    p.outing.chapter = Chapter::Landing;
    assert_eq!(route(p, Opera), Route::Both);
}

#[test]
fn names_unlock_and_the_full_print_stays_inside_the_journal() -> Result<()> {
    let mut hud = Hud::new()?;
    let origin = vec2(406., 120.);
    for size in PAGES {
        hud.size = size + origin + vec2(39., 88.);
        for place in PLACES {
            for (chapter, tracked) in [
                (Chapter::Start, Some(Place::Canal)),
                (Chapter::Landing, Some(Place::Opera)),
                (Chapter::Home, None),
            ] {
                let p = Progress {
                    place: Place::Canal,
                    fitted: true,
                    through: true,
                    lesson: Lesson::Final,
                    wins: 1,
                    trusted: true,
                    finished: true,
                    outing: Outing {
                        chapter,
                        ..Default::default()
                    },
                    ..Default::default()
                };
                assert!(p.valid());
                hud.vertices.clear();
                draw(
                    &mut hud,
                    origin,
                    size,
                    p,
                    place,
                    tracked,
                    Some(Place::Square),
                );
                let count = hud.vertices.len();
                assert!(count < 45_000, "{size:?} emitted {count} vertices");
                let text = letters(&hud, origin.y..origin.y + size.y);
                assert_eq!(
                    text.contains("DrownedOpera"),
                    chapter >= Chapter::Landing,
                    "{text}"
                );
                let map = Layout::new(size);
                let reach = hud.width(name(p, place), map.em, true) * 0.5 + 14.;
                for dx in [-reach, reach] {
                    let tip = origin + map.at(place) + vec2(dx, 26.);
                    assert_eq!(
                        hit(origin, size, tip),
                        Some(place),
                        "Nameplate tip for {place:?} on {size:?}"
                    );
                }
                inside(&hud, origin, size);
            }
        }
    }
    Ok(())
}

fn inside(hud: &Hud, origin: Vec2, size: Vec2) {
    for vertex in &hud.vertices {
        let local = (Vec2::from(vertex.p) * vec2(0.5, -0.5) + Vec2::splat(0.5)) * hud.size - origin;
        assert!(
            local.min_element() >= -0.01 && (size - local).min_element() >= -0.01,
            "{local:?} escapes {size:?}"
        );
    }
}

#[test]
fn each_ticket_is_a_single_bounded_landscape() -> Result<()> {
    let mut hud = Hud::new()?;
    let origin = vec2(393., 119.);
    for size in [
        vec2(476., 185.),
        vec2(532., 184.),
        vec2(790., 185.),
        vec2(994., 185.),
    ] {
        hud.size = origin + size + Vec2::splat(35.);
        for place in PLACES {
            hud.vertices.clear();
            postcard(&mut hud, origin, size, place);
            inside(&hud, origin, size);
            assert!(!hud.vertices.is_empty() && hud.vertices.len() < 30_000);
        }
    }
    Ok(())
}
