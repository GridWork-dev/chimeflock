use super::*;
#[cfg(feature = "dev-viewer")]
use crate::flight::inspect::Subject;
use cf_gameplay::flight::{
    Species,
    ceremony::Lesson,
    journey::{Chapter, Outfit, Outing, Place},
};

const SIZES: [Vec2; 3] = [vec2(960., 720.), vec2(960., 1280.), vec2(1680., 720.)];

// Everything earned and every errand done: the fullest the book gets.
fn home() -> Progress {
    let p = Progress {
        place: Place::Aviary,
        fitted: true,
        through: true,
        lesson: Lesson::Final,
        wins: 2,
        trusted: true,
        finished: true,
        groups: [Species::Spider, Species::Beetle, Species::Starling],
        outing: Outing {
            chapter: Chapter::Home,
            curve: true,
            song: true,
            fish: true,
            roof: true,
            weaver: true,
            score: true,
            secret: true,
            rain_best: 1,
            silk: true,
            encore: true,
            outfit: Outfit {
                mask: 2,
                mantle: 2,
                sash: 2,
                dye: 2,
            },
            ..Default::default()
        },
        ..Default::default()
    };
    assert!(p.valid());
    p
}

// A page as it opens, with nothing drafted.
fn book(p: Progress, page: Page) -> Folio {
    Folio {
        page,
        outfit: p.outing.outfit,
        groups: p.groups,
        tight: p.outing.tight,
        ..Default::default()
    }
}

#[test]
fn a_home_journey_gives_every_row_its_own_target() {
    let p = home();
    for size in SIZES {
        let b = Layout::new(size);
        for (page, rows) in [
            (Page::Map, 6),
            (Page::Quests, 12),
            (Page::Wardrobe, 4),
            (Page::Colony, 3),
            (Page::Techniques, 6),
        ] {
            let f = book(p, page);
            assert_eq!(f.rows(p), rows, "{page:?}");
            let hit = |at| b.hit(&f, p, true, at);
            let mut floor = b.y + 95.;
            for row in 0..rows {
                let (at, span) = b.row_area(page, row);
                assert!(at.y - floor >= 1.4, "{page:?} {row} crowds its neighbor");
                floor = at.y + span.y;
                for dy in [1., span.y * 0.5, span.y - 1.] {
                    assert_eq!(
                        hit(at + vec2(28., dy)),
                        Some(Hit::Row(row)),
                        "{page:?} {row} {dy}"
                    );
                }
                assert_eq!(hit(at + vec2(28., span.y + 0.5)), None, "{page:?} {row}");
                assert_eq!(hit(vec2(b.x + b.rail + 1., at.y + span.y * 0.5)), None);
            }
            assert!(floor < b.y + 548., "{page:?} runs into its command");
        }
    }
}

#[test]
fn wardrobe_colony_and_bend_arrows_change_only_live_rows() {
    let p = home();
    let away = Progress {
        place: Place::Canal,
        ..p
    };
    assert!(away.valid());
    let cases: [(Progress, Page, bool, &[usize]); 7] = [
        (p, Page::Wardrobe, false, &[0, 1, 2, 3]),
        (p, Page::Colony, true, &[0, 1, 2]),
        (p, Page::Colony, false, &[]),
        (p, Page::Techniques, false, &[4]),
        (away, Page::Techniques, true, &[]),
        (p, Page::Map, true, &[]),
        (p, Page::Quests, true, &[]),
    ];
    for size in SIZES {
        let b = Layout::new(size);
        for (p, page, can_fit, live) in cases {
            let f = book(p, page);
            for row in 0..f.rows(p) {
                let [(less, left), (more, right)] = b.adjusters(page, row);
                assert_eq!((less, more), (-1, 1));
                assert!(left.x < right.x);
                for (dir, center) in [(less, left), (more, right)] {
                    let expected = if live.contains(&row) {
                        Hit::Change(row, dir)
                    } else {
                        Hit::Row(row)
                    };
                    assert_eq!(
                        b.hit(&f, p, can_fit, center),
                        Some(expected),
                        "{page:?} {row} {dir}"
                    );
                }
                assert_eq!(
                    b.hit(&f, p, can_fit, left.lerp(right, 0.5)),
                    Some(Hit::Row(row)),
                    "{page:?} {row} between the arrows"
                );
            }
        }
    }
}

#[cfg(feature = "dev-viewer")]
#[test]
fn watch_is_a_target_only_for_a_move_with_a_take() {
    let p = home();
    for size in SIZES {
        let b = Layout::new(size);
        let (_, at, span) = b.watch();
        for tight in [false, true] {
            let takes = [
                None,
                None,
                Some(Subject::Sleeve),
                Some(Subject::Feint),
                (!tight).then_some(Subject::RiverBend),
                None,
            ];
            for (row, take) in takes.into_iter().enumerate() {
                let f = Folio {
                    row,
                    tight,
                    ..book(p, Page::Techniques)
                };
                let hit = |point| b.hit(&f, p, false, point);
                assert_eq!(f.watch(p), take, "{row} {tight}");
                assert_eq!(
                    hit(at + span * 0.5),
                    take.map(|_| Hit::Watch),
                    "{row} {tight}"
                );
                assert_eq!(hit(at + Vec2::ONE), None);
                assert_eq!(hit(at + vec2(-2., span.y * 0.5)), None);
            }
        }
    }
}

#[test]
fn portrait_controls_and_undo_keep_inert_gaps() -> Result<(), &'static str> {
    let p = home();
    for size in SIZES {
        let b = Layout::new(size);
        let f = book(p, Page::Wardrobe);
        let hit = |point| b.hit(&f, p, false, point);
        let portrait = b.portrait();
        assert_eq!(
            portrait.map(|(command, ..)| command),
            [Hit::Turn(-1), Hit::Turn(1), Hit::Pose]
        );
        for (command, at, span) in portrait {
            assert_eq!(hit(at + span * 0.5), Some(command));
            assert_eq!(hit(at + Vec2::ONE), None, "{command:?}");
            assert_eq!(hit(at + vec2(span.x * 0.5, -2.)), Some(Hit::Preview));
        }
        for pair in portrait.windows(2) {
            let (_, at, span) = pair[0];
            let next = pair[1].1.x;
            assert!(next - (at.x + span.x) >= 3.9);
            let gap = vec2((at.x + span.x + next) * 0.5, at.y + span.y * 0.5);
            assert_eq!(hit(gap), None, "{gap:?}");
        }

        for page in [Page::Wardrobe, Page::Colony, Page::Techniques] {
            let saved = book(p, page);
            let mut draft = book(p, page);
            match page {
                Page::Wardrobe => draft.outfit = Outfit::default(),
                Page::Colony => draft.groups = [Species::Starling; 3],
                _ => draft.tight ^= true,
            }
            let mut keys = b.actions(true);
            let (_, apply, wide) = keys.next().ok_or("Missing Apply")?;
            let (_, undo, small) = keys.next().ok_or("Missing Undo")?;
            let gap = undo.x - (apply.x + wide.x);
            assert!(gap >= 5.9, "{gap}");
            let between = vec2(undo.x - gap * 0.5, undo.y + small.y * 0.5);
            for (f, offered) in [(&saved, None), (&draft, Some(Hit::Undo))] {
                let hit = |point| b.hit(f, p, true, point);
                assert_eq!(hit(apply + wide * 0.5), Some(Hit::Apply), "{page:?}");
                assert_eq!(hit(undo + small * 0.5), offered, "{page:?}");
                assert_eq!(hit(between), None, "{page:?}");
            }
        }
    }
    Ok(())
}

#[test]
fn journal_gaps_and_rounded_corners_never_turn_into_commands() {
    let p = Progress::default();
    let mut f = Folio::default();
    for size in [vec2(960., 720.), vec2(960., 1280.), vec2(1680., 720.)] {
        let b = Layout::new(size);
        for (hit, at, span) in b.navigation().chain(b.actions(false)) {
            assert_eq!(b.hit(&f, p, false, at + span * 0.5), Some(hit));
            assert_eq!(b.hit(&f, p, false, at + Vec2::ONE), None);
            assert_eq!(
                b.hit(&f, p, false, at + vec2(span.x + 2., span.y * 0.5)),
                None
            );
        }
        for page in Page::ALL {
            f.page = page;
            for row in 0..f.rows(p) {
                let (at, size) = b.row_area(page, row);
                let hit = |point| b.hit(&f, p, true, point);
                assert_eq!(hit(at + size * 0.5), Some(Hit::Row(row)));
                assert_eq!(hit(at + Vec2::ONE), None);
                assert_eq!(hit(at + vec2(28., size.y + 0.5)), None);
                if f.editable(row, p, true) {
                    for (dir, center) in b.adjusters(page, row) {
                        assert_eq!(hit(center), Some(Hit::Change(row, dir)));
                        let corner = center - Vec2::splat(Layout::ADJUSTER_RADIUS - 1.);
                        assert_eq!(hit(corner), Some(Hit::Row(row)));
                    }
                }
            }
        }
    }
}
