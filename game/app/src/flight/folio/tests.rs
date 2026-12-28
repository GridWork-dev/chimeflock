use super::*;
use cf_gameplay::flight::Species;
use cf_gameplay::flight::journey::Chapter;
use gilrs::Button;
use winit::keyboard::KeyCode as Key;

#[test]
fn turning_the_pages_pauses_the_world_and_discards_a_fitting() {
    let mut s = Session::default();
    let p = Progress {
        fitted: true,
        through: true,
        wins: 1,
        lesson: cf_gameplay::flight::ceremony::Lesson::Final,
        ..Default::default()
    };
    s.resume_journey(p);
    let (_, view) = s.advance(0.018, 1.6, |_, _, _| {});
    let before = (
        s.game.pose.time,
        s.game.pose.feet,
        s.debt,
        s.camera.yaw,
        s.camera.distance,
    );
    s.key(Key::Enter, true);
    assert!(s.journal_open());
    s.key(Key::Digit3, true);
    s.key(Key::ArrowRight, true);
    assert_eq!(s.folio.outfit.mask, 1);
    assert_eq!(s.checkpoint, Some(p));
    for _ in 0..10 {
        s.advance(0.05, 1.6, |_, _, _| {});
    }
    for key in [Key::KeyI, Key::KeyO, Key::KeyH, Key::ShiftLeft] {
        s.key(key, true);
    }
    assert_eq!(s.root_panel(), Panel::Journey);
    assert!(s.journal_open() && !s.viewing() && !s.hidden);
    s.menu_button(Button::East);
    assert!(!s.journal_open() && s.menu.is_none());
    assert_eq!(s.checkpoint, Some(p));
    assert_eq!(
        (
            s.game.pose.time,
            s.game.pose.feet,
            s.debt,
            s.camera.yaw,
            s.camera.distance
        ),
        before
    );
    assert_eq!(s.presented.map(|v| v.eye), Some(view.eye));
}

use crate::flight::archive::{Profile, Record};
use glam::vec2;

fn returning(place: Place) -> Session {
    let mut s = Session::default();
    let p = Progress {
        fitted: true,
        through: true,
        wins: 1,
        lesson: cf_gameplay::flight::ceremony::Lesson::Final,
        trusted: true,
        finished: true,
        groups: [Species::Starling, Species::Beetle, Species::Starling],
        place,
        outing: cf_gameplay::flight::journey::Outing {
            chapter: Chapter::Audience,
            curve: true,
            ..Default::default()
        },
        ..Default::default()
    };
    assert!(p.valid());
    s.resume_journey(p);
    s.advance(0.03, 1.6, |_, _, _| {});
    s
}

fn tap(s: &mut Session, k: Key) {
    s.key(k, true);
    s.key(k, false);
}

fn click(s: &mut Session, size: Vec2, position: Vec2) {
    s.journal_click(Some(position / size), size, true);
    s.journal_click(Some(position / size), size, false);
}

#[test]
fn a_prepared_variation_is_confirmed_even_after_reading_another_move() {
    let mut s = returning(Place::Aviary);
    let initial = s.profile();
    s.open_journal();
    tap(&mut s, Key::Digit5);
    assert_eq!(s.folio.row, 4);
    s.menu_button(Button::DPadRight);
    s.menu_button(Button::DPadDown);
    assert!(s.folio.tight);
    assert_eq!(s.profile(), initial);
    s.menu_button(Button::South);
    assert_eq!(s.folio.page, Page::Techniques);
    assert!(s.checkpoint.is_some_and(|p| p.outing.tight));
    assert_eq!(Profile::parse(&s.profile().bytes()), Ok(s.profile()));
    s.menu_button(Button::DPadUp);
    s.menu_button(Button::DPadRight);
    s.menu_button(Button::West);
    assert!(s.folio.tight);
}

#[test]
fn a_remote_fitting_uses_earned_pieces_without_editing_the_flock_or_technique() {
    let mut s = returning(Place::Canal);
    let initial = s.profile();
    s.open_journal();
    tap(&mut s, Key::Digit3);
    for k in [Key::ArrowLeft, Key::ArrowDown, Key::ArrowLeft] {
        tap(&mut s, k);
    }
    // Mask #2 is earned, mantle #2 still belongs to the weaver.
    assert_eq!((s.folio.outfit.mask, s.folio.outfit.mantle), (2, 1));
    let look = s.folio.outfit;
    assert_eq!(s.profile(), initial);
    tap(&mut s, Key::Enter);
    let mut expected = initial;
    if let Some(p) = &mut expected.journey {
        p.outing.outfit = look;
    }
    for k in [
        Key::Digit4,
        Key::KeyD,
        Key::Enter,
        Key::Digit5,
        Key::KeyD,
        Key::Enter,
        Key::Escape,
    ] {
        tap(&mut s, k);
    }
    assert!(s.fitting().is_none() && s.menu.is_none());
    assert_eq!(s.profile(), expected);
    assert_eq!(s.night.as_ref().map(|n| n.progress), expected.journey);
    assert_eq!(Profile::parse(&expected.bytes()), Ok(expected));
}

#[test]
fn the_last_invitation_leaves_the_location_label_clear_and_all_rows_clickable() {
    let mut s = returning(Place::Aviary);
    let mut p = s.checkpoint.unwrap_or_default();
    p.outing.chapter = Chapter::Home;
    s.resume_journey(p);
    s.open_journal();
    tap(&mut s, Key::Digit2);
    assert_eq!(s.folio.rows(p), 12);
    for aspect in [4. / 3., 16. / 9., 21. / 9.] {
        let size = layout::extent(aspect);
        let b = Layout::new(size);
        let end = b.row(Page::Quests, s.folio.rows(p));
        assert!(end + 20. <= b.y + 508., "No gap before the location");
        for row in 0..s.folio.rows(p) {
            for off in [1., Layout::step(Page::Quests) - 1.] {
                click(
                    &mut s,
                    size,
                    vec2(b.x + 20., b.row(Page::Quests, row) + off),
                );
                assert_eq!(s.folio.row, row);
            }
        }
        assert_eq!(b.hit(&s.folio, p, false, vec2(b.x + 15., end + 1.)), None);
    }
}

#[test]
fn every_layout_uses_the_painted_tabs_arrows_and_undo_and_apply_controls() {
    for aspect in [4. / 3., 16. / 9., 21. / 9., 1.] {
        let mut s = returning(Place::Aviary);
        let initial = s.profile();
        let size = layout::extent(aspect);
        let b = Layout::new(size);
        s.open_journal();
        for page in Page::ALL {
            let (x, w) = b.tab(page);
            click(&mut s, size, vec2(x + w * 0.5, b.y + 44.));
            assert_eq!(s.folio.page, page);
            if matches!(page, Page::Map | Page::Quests) {
                continue;
            }
            let row = if page == Page::Techniques { 4 } else { 0 };
            let change = vec2(
                b.x + b.rail - 21.,
                b.row(page, row) + Layout::step(page) * 0.5,
            );
            click(&mut s, size, change);
            assert!(s.folio.changed(s.checkpoint.unwrap_or_default()));
            click(&mut s, size, vec2(b.x + b.rail - 43., b.y + 567.));
            assert!(!s.folio.changed(s.checkpoint.unwrap_or_default()));
            click(&mut s, size, change);
            click(&mut s, size, vec2(b.x + 46., b.y + 564.));
            assert_ne!(s.profile(), initial);
            assert!(!s.folio.changed(s.checkpoint.unwrap_or_default()));
        }
        click(&mut s, size, vec2(b.x + b.w - 43., b.y + 43.));
        assert!(s.menu.is_none());
        assert!(
            s.profile()
                .journey
                .is_some_and(|p| p.outing.outfit.mask == 1
                    && p.groups == [Species::Beetle, Species::Beetle, Species::Starling]
                    && p.outing.tight)
        );
        assert_eq!(Profile::parse(&s.profile().bytes()), Ok(s.profile()));
    }
}

#[test]
fn clicking_between_apply_and_undo_never_confirms_a_draft() {
    let mut s = returning(Place::Aviary);
    let original = s.profile();
    s.open_journal();
    for key in [Key::Digit3, Key::Digit4, Key::Digit5] {
        tap(&mut s, key);
        tap(&mut s, Key::ArrowRight);
        let p = s.checkpoint.unwrap_or_default();
        assert!(s.folio.changed(p));
        for aspect in [4. / 3., 16. / 9., 21. / 9.] {
            let size = extent(aspect);
            let b = Layout::new(size);
            for dx in [87.5, 85., 82.5] {
                let gap = vec2(b.x + b.rail - dx, b.y + 572.);
                click(&mut s, size, gap);
                assert_eq!(s.profile(), original, "{key:?}, {aspect}, {gap:?}");
                assert!(s.folio.changed(p));
                assert_eq!(s.folio.over, None);
            }
        }
    }
}

#[test]
fn the_spaces_between_the_portrait_controls_do_nothing() {
    let mut s = returning(Place::Aviary);
    s.open_journal();
    tap(&mut s, Key::Digit3);
    let size = extent(4. / 3.);
    let b = Layout::new(size);
    for gap in [164., 116.] {
        click(&mut s, size, vec2(b.x + b.w - gap, b.y + 570.));
        assert_eq!(s.folio.over, None);
        assert_eq!(s.folio.angle, 0.);
        assert!(!s.folio.flying);
    }
    for (button, change) in [(188., -1.), (140., 1.)] {
        let before = s.folio.angle;
        click(&mut s, size, vec2(b.x + b.w - button, b.y + 570.));
        assert!((s.folio.angle - before) * change > 0.);
    }
}

#[test]
fn the_wardrobe_camera_has_a_mouse_reset_without_an_outfit_draft() {
    let mut s = returning(Place::Aviary);
    let original = s.profile();
    s.open_journal();
    tap(&mut s, Key::Digit3);
    let size = extent(4. / 3.);
    let b = Layout::new(size);
    let reset = vec2(b.x + b.rail - 40., b.y + 570.);
    for key in [Key::Period, Key::KeyV, Key::Minus] {
        tap(&mut s, key);
        assert!(!s.folio.changed(s.checkpoint.unwrap_or_default()));
        s.journal_hover(Some(reset / size), size);
        assert_eq!(s.folio.over, Some(Hit::Undo), "{key:?}");
        click(&mut s, size, reset);
        assert_eq!((s.folio.angle, s.folio.zoom), (0., 0.));
        assert!(!s.folio.flying);
        assert_eq!(s.profile(), original);
    }
}

#[test]
fn clicking_above_or_between_the_adjusters_selects_without_changing() {
    let mut s = returning(Place::Aviary);
    s.open_journal();
    let size = extent(4. / 3.);
    let b = Layout::new(size);
    for (key, row) in [(Key::Digit3, 1), (Key::Digit4, 1), (Key::Digit5, 4)] {
        tap(&mut s, key);
        let y = b.row(s.folio.page, row) + Layout::step(s.folio.page) * 0.5;
        for (dx, dy) in [(39., 0.), (19., -23.), (58., 23.)] {
            click(&mut s, size, vec2(b.x + b.rail - dx, y + dy));
            assert_eq!(s.folio.row, row);
            assert_eq!(s.folio.over, Some(Hit::Row(row)));
            assert!(!s.folio.changed(s.checkpoint.unwrap_or_default()));
        }
    }
}

#[test]
fn invisible_arrows_do_not_consume_row_selection() {
    let mut s = returning(Place::Canal);
    s.open_journal();
    let size = layout::extent(1.6);
    let b = Layout::new(size);
    for (key, row) in [(Key::Digit4, 1), (Key::Digit5, 4)] {
        tap(&mut s, key);
        let pos = vec2(b.x + b.rail - 21., b.row(s.folio.page, row) + 25.);
        s.journal_hover(Some(pos / size), size);
        assert_eq!(s.folio.over, Some(Hit::Row(row)));
        click(&mut s, size, pos);
        assert!(s.folio.note.is_none());
    }
}

#[test]
fn gamepad_back_preserves_the_pause_row_and_does_not_replay_edges() {
    let mut s = returning(Place::Square);
    assert!(s.keys.bind_key(4, Key::Digit4));
    let before = s.profile();
    tap(&mut s, Key::Escape);
    s.menu_button(Button::DPadDown);
    let prior = s.menu;
    s.menu_button(Button::South);
    assert!(s.journal_open());
    tap(&mut s, Key::Digit4);
    assert_eq!(s.folio.page, Page::Colony);
    s.menu_button(Button::LeftTrigger);
    s.menu_button(Button::North);
    assert!(s.folio.flying);
    s.suspend();
    assert!(s.journal_open());
    s.menu_button(Button::East);
    assert_eq!((s.panel, s.menu), (Panel::Journey, prior));
    tap(&mut s, Key::Escape);
    s.advance(0.1, 1.6, |_, _, _| {});
    assert!(!s.game.slipping() && !s.gesture.charging());
    assert_eq!(s.profile(), before);
}

#[test]
fn an_unavailable_journal_does_not_open_over_an_exercise_viewer_or_break() {
    let mut s = Session::welcome(Profile::default(), None);
    s.open_journal();
    assert!(!s.journal_open());
    s.start_run(Place::Canal);
    s.open_journal();
    assert!(!s.journal_open());
    let mut s = returning(Place::Square);
    #[cfg(feature = "dev-viewer")]
    {
        tap(&mut s, Key::KeyI);
        assert!(s.viewing());
        s.open_journal();
        assert!(!s.journal_open());
        tap(&mut s, Key::KeyI);
    }
    if let Some(n) = &mut s.night {
        n.mask = 0
    }
    s.open_journal();
    assert!(!s.journal_open());
}

#[test]
fn switching_pages_keeps_drafts_but_confirms_only_the_active_page() {
    let mut s = returning(Place::Aviary);
    let initial = s.profile();
    s.open_journal();
    for k in [
        Key::Digit3,
        Key::KeyD,
        Key::Digit4,
        Key::KeyD,
        Key::Digit2,
        Key::ArrowDown,
        Key::ArrowDown,
        Key::Enter,
    ] {
        tap(&mut s, k);
    }
    let mut expected = initial;
    if let Some(p) = &mut expected.journey {
        p.outing.pin = Lead::Song
    }
    assert_eq!(s.profile(), expected);
    assert_eq!(Profile::parse(&s.profile().bytes()), Ok(expected));
    tap(&mut s, Key::Digit3);
    assert_eq!(s.folio.outfit.mask, 1);
    tap(&mut s, Key::Digit4);
    assert_eq!(s.folio.groups[0], Species::Beetle);
    tap(&mut s, Key::Escape);
    tap(&mut s, Key::Enter);
    assert_eq!(s.folio.outfit, Outfit::default());
    assert_eq!(s.folio.groups[0], Species::Starling);
    tap(&mut s, Key::Digit2);
    tap(&mut s, Key::Enter);
    assert_eq!(s.profile(), initial);
}

#[test]
fn locked_rows_keep_their_unlock_hint_and_the_button_points_to_the_teacher() {
    let mut s = Session::default();
    s.resume_journey(Progress::default());
    s.open_journal();
    for key in [Key::Digit3, Key::Digit4, Key::Digit5] {
        tap(&mut s, key);
        if key == Key::Digit5 {
            for _ in 0..4 {
                tap(&mut s, Key::KeyS);
            }
        }
        tap(&mut s, Key::KeyD);
        assert!(
            s.folio.note.is_none(),
            "A locked row must keep the original unlock hint"
        );
        if key != Key::Digit3 {
            tap(&mut s, Key::Enter);
            let place = if key == Key::Digit4 {
                Place::Garden
            } else {
                Place::Canal
            };
            assert_eq!((s.folio.page, s.folio.district()), (Page::Map, place));
        }
    }
    let mut s = returning(Place::Canal);
    s.open_journal();
    for key in [Key::Digit4, Key::Digit5] {
        tap(&mut s, key);
        tap(&mut s, Key::KeyA);
        assert!(s.folio.note.is_none());
        tap(&mut s, Key::Enter);
        assert_eq!(
            (s.folio.page, s.folio.district()),
            (Page::Map, Place::Aviary)
        );
    }
    tap(&mut s, Key::Digit5);
    tap(&mut s, Key::KeyS);
    tap(&mut s, Key::Enter);
    assert_eq!(
        (s.folio.page, s.folio.district()),
        (Page::Map, Place::Square)
    );
}

#[test]
fn a_moon_left_on_stage_still_points_to_the_hall_after_returning_home() {
    let mut p = returning(Place::Aviary).checkpoint.unwrap_or_default();
    p.outing.chapter = Chapter::Moon;
    assert_eq!(destination(p, Lead::Story), Place::Opera);
    p.outing.curve = false;
    assert_eq!(destination(p, Lead::Secret), Place::Canal);
    p.outing.curve = true;
    assert_eq!(destination(p, Lead::Secret), Place::Opera);
}

#[test]
fn wardrobe_keys_and_undo_take_the_camera_back_from_a_held_stick() {
    let mut s = returning(Place::Aviary);
    s.open_journal();
    tap(&mut s, Key::Digit3);
    for key in [
        Key::Period,
        Key::Comma,
        Key::Equal,
        Key::Minus,
        Key::KeyV,
        Key::KeyR,
    ] {
        s.inspect_fitting(vec2(0.84, 0.65));
        tap(&mut s, key);
        let framing = (s.folio.angle, s.folio.zoom);
        s.journal_view(0.1, 1.6);
        assert_eq!((s.folio.angle, s.folio.zoom), framing, "{key:?}");
    }
    s.inspect_fitting(Vec2::ONE);
    s.menu_button(Button::West);
    s.journal_view(0.1, 1.6);
    assert_eq!((s.folio.angle, s.folio.zoom), (0., 0.));
}

#[test]
fn a_drag_over_the_pose_button_releases_without_flipping_the_model() {
    let mut s = returning(Place::Aviary);
    s.open_journal();
    tap(&mut s, Key::Digit3);
    let size = layout::extent(1.6);
    let b = Layout::new(size);
    let pos = Some(vec2(b.x + b.w - 50., b.y + 568.) / size);
    s.journal_click(Some((b.art + b.span * 0.5) / size), size, true);
    s.journal_hover(pos, size);
    s.journal_click(pos, size, false);
    assert!(!s.folio.flying && !s.folio.dragging());
    assert_eq!(s.folio.over, Some(Hit::Pose));
    s.journal_click(pos, size, true);
    s.journal_click(pos, size, false);
    assert!(s.folio.flying);
    assert_eq!(s.folio.over, Some(Hit::Pose));
}

#[test]
fn both_wardrobe_poses_fit_the_art_area_before_zooming() {
    use crate::flight::{mesh::Mesh, scene};
    let mut s = returning(Place::Aviary);
    tap(&mut s, Key::Enter);
    tap(&mut s, Key::Digit3);
    let mut model = Mesh::default();
    for flying in [false, true] {
        s.folio.flying = flying;
        for aspect in [1., 0.75, 4. / 3., 16. / 9., 21. / 9.] {
            let size = extent(aspect);
            let layout = Layout::new(size);
            let mut low = size;
            let mut high = Vec2::ZERO;
            for i in 0..16 {
                s.folio.angle = std::f32::consts::TAU * i as f32 / 16.;
                s.folio.time = i as f32 * 0.31;
                s.folio.outfit.sash = (i % 3) as u8;
                let (p, v) = s.journal_view(0., aspect);
                scene::animate(&mut model, s.world(), p, v);
                let count = model.shadow_count() as usize;
                assert!(count > 100);
                let backdrop = model.vertices[count..]
                    .iter()
                    .map(|vertex| vertex.position[2])
                    .reduce(f32::min);
                let m = v.matrix();
                for vertex in &model.vertices[..count] {
                    assert!(backdrop.is_some_and(|depth| vertex.position[2] < depth));
                    let clip = m * Vec3::from_array(vertex.position).extend(1.);
                    assert!(clip.w > 0.);
                    let at = size
                        * (Vec2::splat(0.5)
                            + clip.truncate().truncate() / clip.w * vec2(0.5, -0.5));
                    low = low.min(at);
                    high = high.max(at);
                }
            }
            let margin = vec2(14., 12.);
            let start = layout.art - margin;
            let end = layout.art + layout.span + margin;
            assert!(
                low.cmpge(start).all() && high.cmple(end).all(),
                "{low:?} through {high:?} at {aspect}, flying={flying}"
            );
        }
    }
}

#[test]
fn clearing_tracking_explains_the_intermission_and_keeps_the_first_catch() {
    use cf_gameplay::flight::journey::opera::Act;
    let mut s = returning(Place::Opera);
    let mut p = s.checkpoint.unwrap_or_default();
    p.outing.chapter = Chapter::Home;
    p.outing.danced = true;
    p.outing.pin = Lead::Encore;
    assert!(p.valid());
    s.resume_journey(p);
    if let Some(n) = &mut s.night {
        n.age = 5.;
        n.hall.act = Act::East;
        n.hall.invitation = Some(0.);
        n.hall.pulls[1] = Some(2.);
    }
    s.open_journal();
    tap(&mut s, Key::Digit2);
    assert_eq!(s.folio.primary_label(p, false), "Clear tracking");
    tap(&mut s, Key::Enter);
    p.outing.pin = Lead::Story;
    assert_eq!(s.checkpoint, Some(p));
    assert!(s.night.as_ref().is_some_and(|n| {
        n.hall.intermission(Chapter::Home) && n.hall.pulls == [None, Some(2.)]
    }));
    assert_eq!(s.folio.note, Some("Duet paused. Free to roam."));
}

#[test]
fn after_the_dance_the_map_follows_only_a_pinned_detour() {
    let mut s = returning(Place::Aviary);
    let mut p = s.checkpoint.unwrap_or_default();
    p.outing.chapter = Chapter::Home;
    p.outing.danced = true;
    assert!(p.valid());
    s.resume_journey(p);
    s.open_journal();
    assert_eq!(s.folio.primary_label(p, false), "View quests");
    tap(&mut s, Key::Enter);
    assert_eq!((s.folio.page, s.folio.lead(p)), (Page::Quests, Lead::Story));
    assert_eq!(s.folio.primary_label(p, false), "Show on map");
    assert_eq!(s.checkpoint, Some(p));

    for _ in 0..4 {
        tap(&mut s, Key::ArrowUp);
    }
    assert_eq!(s.folio.lead(p), Lead::Ox);
    tap(&mut s, Key::Enter);
    let mut pinned = p;
    pinned.outing.pin = Lead::Ox;
    assert_eq!(s.checkpoint, Some(pinned));

    // The completed story is a place to revisit. Only the active quest
    // owns "Clear tracking", even when both cards are in the same book.
    for _ in 0..4 {
        tap(&mut s, Key::ArrowDown);
    }
    assert_eq!(s.folio.lead(pinned), Lead::Story);
    assert_eq!(s.folio.primary_label(pinned, false), "Show on map");
    tap(&mut s, Key::Enter);
    assert_eq!(
        (s.folio.page, s.folio.district()),
        (Page::Map, Place::Canal)
    );
    assert_eq!(s.checkpoint, Some(pinned));
    tap(&mut s, Key::Digit1);
    assert_eq!(s.folio.primary_label(pinned, false), "View tracked quest");
    tap(&mut s, Key::Enter);
    assert_eq!(s.folio.lead(pinned), Lead::Ox);
    assert_eq!(s.folio.primary_label(pinned, false), "Clear tracking");
    tap(&mut s, Key::Enter);
    assert_eq!(s.checkpoint, Some(p));
    tap(&mut s, Key::Digit1);
    assert_eq!(s.folio.primary_label(p, false), "View quests");
}

#[test]
fn the_sisters_landing_sends_the_story_to_the_square_until_it_dances() {
    let mut s = returning(Place::Aviary);
    let mut p = s.checkpoint.unwrap_or_default();
    p.outing.chapter = Chapter::Home;
    assert!(p.valid());
    let mut over = p;
    over.outing.danced = true;
    // The passage names the next arch from wherever the player is.
    for (place, step) in [
        (Place::Opera, "ferry back"),
        (Place::Canal, "north arch to the Aviary"),
        (Place::Aviary, "gold arch to Lantern Street"),
        (Place::Street, "gold arch to Festival Square"),
        (Place::Garden, "north arch to Silk Canal"),
        (Place::Square, "lit ring"),
    ] {
        let at = |p: Progress| Progress { place, ..p };
        assert_eq!(destination(at(p), Lead::Story), Place::Square);
        assert_eq!(tracked_quest(at(p)), Some(Lead::Story));
        assert!(current_action(at(p)).contains(step), "{place:?}");
        // The whole line fits under Continue.
        assert!(current_action(at(p)).len() <= 46, "{place:?}");
        assert_eq!(tracked_quest(at(over)), None);
        assert_eq!(passage(at(over), Lead::Story), None);
        assert!(current_action(at(over)).contains("Roam freely"));
        // A detour keeps its own way there, before and after.
        let pinned = |mut p: Progress| {
            p.outing.pin = Lead::Song;
            (destination(at(p), Lead::Song), current_action(at(p)))
        };
        assert_eq!(pinned(p), pinned(over), "{place:?}");
        assert_eq!(pinned(p).0, Place::Canal);
    }

    s.resume_journey(p);
    s.open_journal();
    tap(&mut s, Key::Digit2);
    assert_eq!(s.folio.lead(p), Lead::Story);
    tap(&mut s, Key::Enter);
    assert_eq!(
        (s.folio.page, s.folio.district()),
        (Page::Map, Place::Square)
    );
    // Dropping a detour returns to a story that still has somewhere to go.
    p.outing.pin = Lead::Song;
    s.resume_journey(p);
    s.open_journal();
    tap(&mut s, Key::Digit2);
    assert_eq!(s.folio.primary_label(p, false), "Follow story");
    tap(&mut s, Key::Enter);
    assert_eq!(s.folio.note, Some("Following the main story."));
}

#[test]
fn the_default_action_reviews_other_pages_before_dismissing_drafts() {
    for (edit, expected) in [
        (Key::Digit3, Page::Wardrobe),
        (Key::Digit4, Page::Colony),
        (Key::Digit5, Page::Techniques),
    ] {
        let mut s = returning(Place::Aviary);
        let initial = s.profile();
        s.open_journal();
        for k in [
            edit,
            Key::KeyD,
            if edit == Key::Digit4 {
                Key::Digit5
            } else {
                Key::Digit4
            },
        ] {
            tap(&mut s, k);
        }
        tap(&mut s, Key::Enter);
        assert!(s.journal_open(), "{expected:?}");
        assert_eq!(s.folio.page, expected);
        assert_eq!(s.profile(), initial);
        assert!(
            s.night
                .as_ref()
                .is_some_and(|n| s.folio.changed(n.progress))
        );
        tap(&mut s, Key::Escape);
        assert!(!s.journal_open());
        assert_eq!(s.profile(), initial);
    }
}

#[test]
fn undo_leaves_an_inert_space_at_both_window_sizes() {
    for aspect in [4. / 3., 16. / 9.] {
        let size = extent(aspect);
        let b = Layout::new(size);
        for key in [Key::Digit3, Key::Digit4, Key::Digit5] {
            let mut s = returning(Place::Aviary);
            s.open_journal();
            tap(&mut s, key);
            tap(&mut s, Key::ArrowRight);
            let here = vec2(b.x + b.rail - 40., b.y + 572.);
            assert!(s.folio.changed(s.checkpoint.unwrap_or_default()));
            click(&mut s, size, here);
            assert!(!s.folio.changed(s.checkpoint.unwrap_or_default()));
            assert_eq!(s.folio.over, None, "{key:?} at {size:?}");
            click(&mut s, size, here);
            assert!(s.journal_open() && !s.folio.flying);
        }
        assert_eq!(b.actions(true).next(), b.actions(false).next());
    }
}

#[cfg(feature = "dev-viewer")]
#[test]
fn watching_a_move_returns_to_the_exact_unconfirmed_book() -> Result<(), &'static str> {
    #[cfg(feature = "dev-viewer")]
    use crate::flight::inspect::Subject;
    for (row, subject) in [
        (2, Subject::Sleeve),
        (3, Subject::Feint),
        (4, Subject::RiverBend),
    ] {
        let mut s = returning(Place::Aviary);
        let mut p = s.checkpoint.ok_or("Missing adventure")?;
        p.outing.tight = true;
        s.resume_journey(p);
        let host = (s.game.pose, s.game.ticks, s.profile(), s.records);
        s.open_journal();
        for key in [
            Key::Digit3,
            Key::ArrowRight,
            Key::KeyV,
            Key::Digit4,
            Key::ArrowRight,
            Key::Digit5,
            Key::ArrowLeft,
        ] {
            tap(&mut s, key);
        }
        for _ in row..4 {
            tap(&mut s, Key::ArrowUp);
        }
        let book = |f: &Folio| {
            (
                f.page, f.row, f.outfit, f.groups, f.tight, f.flying, f.revision,
            )
        };
        let draft = book(&s.folio);
        assert!(
            [Page::Wardrobe, Page::Colony, Page::Techniques]
                .into_iter()
                .all(|page| s.folio.changed_on(page, p))
        );
        assert_eq!(s.folio.primary_label(p, true), "Prepare bend");
        match subject {
            Subject::Sleeve => tap(&mut s, Key::KeyV),
            Subject::Feint => s.menu_button(Button::North),
            _ => {
                let size = extent(4. / 3.);
                let (_, at, span) = Layout::new(size).watch();
                click(&mut s, size, at + span * 0.5);
            }
        }
        let viewer = s.inspect.as_ref().ok_or("Watch did not open")?;
        assert_eq!(viewer.subject, subject);
        assert!(viewer.replay().is_some() && viewer.playing && !s.gallery.open);
        s.advance(0.1, 1.6, |_, _, _| {});
        tap(&mut s, Key::Space);
        tap(&mut s, Key::Period);
        let viewer = s.inspect.as_mut().ok_or("Lost replay")?;
        assert_eq!(viewer.tick, 13);
        viewer.turn(vec2(0.2, -0.1));
        assert!(!viewer.following());
        tap(&mut s, Key::Escape);
        assert!(s.journal_open() && s.inspect.is_none());
        assert_eq!(book(&s.folio), draft);
        tap(&mut s, Key::Escape);
        assert!(s.menu.is_none());
        assert_eq!((s.game.pose, s.game.ticks, s.profile(), s.records), host);
    }
    Ok(())
}

#[test]
fn missing_takes_leave_find_the_carp_and_prepare_bend_available() -> Result<(), &'static str> {
    for learned in [false, true] {
        let mut s = returning(Place::Aviary);
        let mut p = s.checkpoint.ok_or("Missing adventure")?;
        p.outing.curve = learned;
        s.resume_journey(p);
        s.open_journal();
        tap(&mut s, Key::Digit5);
        if learned {
            tap(&mut s, Key::ArrowRight);
        } else {
            for _ in 0..4 {
                tap(&mut s, Key::ArrowDown);
            }
        }
        #[cfg(feature = "dev-viewer")]
        {
            let size = extent(16. / 9.);
            let (_, at, span) = Layout::new(size).watch();
            click(&mut s, size, at + span * 0.5);
        }
        tap(&mut s, Key::KeyV);
        s.menu_button(Button::North);
        assert!(!s.viewing() && s.journal_open());
        assert_eq!(
            s.folio.primary_label(p, true),
            if learned {
                "Prepare bend"
            } else {
                "Find the carp"
            }
        );
        tap(&mut s, Key::Enter);
        if learned {
            assert!(s.checkpoint.is_some_and(|saved| saved.outing.tight));
        } else {
            assert_eq!(s.folio.page, Page::Quests);
            assert_eq!(s.folio.lead(p), Lead::Carp);
        }
    }
    Ok(())
}
