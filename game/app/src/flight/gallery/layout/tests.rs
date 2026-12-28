use super::*;
use crate::flight::inspect::Subject;

const SIZES: [Vec2; 3] = [vec2(960., 720.), vec2(960., 1280.), vec2(1680., 720.)];

// Every control answers at its center, stands apart from its neighbors
// and, apart from the square timeline, leaves its corner inert.
fn targets(layout: &Layout, g: &Gallery, timed: bool) -> Vec<(Button, Area)> {
    let mut controls: Vec<(Button, Area)> = Vec::new();
    layout.each(g, timed, |button, area| {
        if button != Panel {
            controls.push((button, area));
        }
    });
    let mut priors: Vec<(Button, Area)> = Vec::new();
    for &(button, area) in &controls {
        assert_eq!(layout.hit(g, timed, area.center()), Some(button));
        if button != Seek {
            assert!(area.size.min_element() >= 34., "{button:?} {area:?}");
            // The folded Scenes button floats on the scene itself.
            let backing = (g.open || button != Browse).then_some(Panel);
            assert_eq!(
                layout.hit(g, timed, area.at + Vec2::ONE),
                backing,
                "{button:?}"
            );
        }
        for &(other, prior) in &priors {
            let gap = (area.at - (prior.at + prior.size)).max(prior.at - (area.at + area.size));
            assert!(gap.max_element() >= 3.9, "{button:?} {other:?} {gap:?}");
        }
        priors.push((button, area));
    }
    controls
}

#[test]
fn viewer_buttons_are_disjoint_and_leave_their_rounded_corners_inert() {
    let mut g = Gallery::default();
    g.begin(Subject::FirstNight);
    g.query = "a".into();
    g.refresh();
    for size in SIZES {
        let layout = Layout::new(size);
        assert_eq!(layout.hit(&g, true, Vec2::NAN), None);
        let controls = targets(&layout, &g, true);
        g.open = false;
        g.study.grid = true;
        let grid = targets(&layout, &g, true);
        assert_eq!(grid.iter().filter(|(b, _)| matches!(b, Look(_))).count(), 7);
        g.study.grid = false;
        g.tuning = true;
        assert_eq!(
            targets(&layout, &g, true)
                .iter()
                .filter(|(b, _)| matches!(b, Adjust(..)))
                .count(),
            10
        );
        g.tuning = false;
        g.open = true;
        assert!(
            controls
                .iter()
                .any(|(button, _)| matches!(button, RowPlay(_)))
        );
        assert!(controls.iter().any(|(button, _)| *button == Clear));
        assert_eq!(
            controls
                .iter()
                .filter(|(button, _)| matches!(button, Effect(_)))
                .count(),
            4
        );
    }
}

#[test]
fn a_folded_or_untimed_viewer_drops_exactly_the_targets_it_hides() {
    let mut g = Gallery::default();
    g.begin(Subject::FirstNight);
    for size in SIZES {
        let layout = Layout::new(size);
        for open in [true, false] {
            g.open = open;
            let timed = targets(&layout, &g, true);
            let held = targets(&layout, &g, false);
            let scrubs = |button: Button| matches!(button, Nudge(_) | Seek);
            assert_eq!(timed.iter().filter(|(b, _)| scrubs(*b)).count(), 3);
            assert_eq!(held.len(), timed.len() - 3);
            for &(button, area) in &timed {
                let expected = if scrubs(button) { Panel } else { button };
                assert_eq!(
                    layout.hit(&g, false, area.center()),
                    Some(expected),
                    "{button:?}"
                );
            }

            // The stage is what is left for the camera: no control on it.
            let stage = layout.stage(open);
            assert_eq!(layout.hit(&g, true, stage.center()), None);
            for &(button, area) in &timed {
                let over =
                    area.at.cmplt(stage.at + stage.size) & stage.at.cmplt(area.at + area.size);
                assert!(!over.all(), "{button:?} covers the stage");
            }

            if !open {
                assert_eq!(layout.hit(&g, true, layout.list.center()), None);
                let buttons: Vec<Button> = timed.iter().map(|&(b, _)| b).collect();
                assert_eq!(
                    buttons,
                    [
                        Browse,
                        #[cfg(feature = "dev-viewer")]
                        Tune,
                        #[cfg(feature = "dev-viewer")]
                        Compare,
                        Effect(0),
                        Effect(1),
                        Effect(2),
                        Effect(3),
                        Sound,
                        Follow,
                        Exit,
                        Play,
                        Reset,
                        Nudge(-1),
                        Nudge(1),
                        Seek,
                        Speed,
                    ]
                );
            }
        }
    }
}

#[test]
fn paging_reaches_every_scene_and_an_empty_search_leaves_no_rows() {
    let mut g = Gallery::default();
    g.begin(Subject::Moment);
    let count = g.results().len();
    assert!(count > 2 * ROWS, "Needs a first, middle and last page");
    for size in SIZES {
        let layout = Layout::new(size);
        g.query.clear();
        g.refresh();
        let mut seen = Vec::new();
        loop {
            let found = targets(&layout, &g, true);
            let mut items = Vec::new();
            let mut replays = Vec::new();
            let mut arrows = Vec::new();
            for &(button, area) in &found {
                match button {
                    Item(index) => {
                        items.push(index);
                        let below = vec2(area.center().x, area.at.y + area.size.y + 2.);
                        assert_eq!(layout.hit(&g, true, below), Some(Panel));
                    }
                    RowPlay(index) => {
                        replays.push(index);
                        let beside = vec2(area.at.x - 2., area.center().y);
                        assert_eq!(layout.hit(&g, true, beside), Some(Panel));
                    }
                    Page(dir) => arrows.push(dir),
                    _ => {}
                }
            }
            assert_eq!(items, (g.start..g.start + ROWS).collect::<Vec<_>>());
            assert_eq!(
                replays,
                items
                    .iter()
                    .copied()
                    .filter(|&i| g.results()[i].is_replay())
                    .collect::<Vec<_>>()
            );
            let more = g.start + ROWS < count;
            let expected: Vec<i32> = (g.start > 0)
                .then_some(-1)
                .into_iter()
                .chain(more.then_some(1))
                .collect();
            assert_eq!(arrows, expected, "from {}", g.start);
            seen.extend(items);
            if !more {
                break;
            }
            g.page(ROWS as i32);
        }
        // The last page overlaps its neighbor, so count each scene once.
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen, (0..count).collect::<Vec<_>>());

        g.query = "zzzz".into();
        g.refresh();
        assert!(g.results().is_empty());
        let found = targets(&layout, &g, true);
        assert!(
            !found
                .iter()
                .any(|(b, _)| matches!(b, Item(_) | RowPlay(_) | Page(_)))
        );
        assert!(found.iter().any(|(b, _)| *b == Clear));
        assert_eq!(
            layout.hit(&g, true, layout.list.at + vec2(60., 170.)),
            Some(Panel)
        );
    }
}
