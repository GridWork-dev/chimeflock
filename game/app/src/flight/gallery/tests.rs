use super::*;
use crate::flight::session::Session;
use glam::vec2;
use winit::keyboard::KeyCode as Key;

#[test]
fn every_input_replay_is_listed_even_when_it_also_names_a_place() -> Result<(), &'static str> {
    let mut session = Session::default();
    session.key(Key::KeyI, true);
    let mut count = 0;
    let view = session.inspect.as_mut().ok_or("No viewer")?;
    for scene in Subject::ALL {
        assert_eq!(ORDER.iter().filter(|s| **s == scene).count(), 1);
        view.select(scene);
        let recorded = view.replay().is_some();
        assert_eq!(Filter::Replays.matches(scene), recorded, "{scene:?}");
        assert_eq!(Filter::Details.matches(scene), !recorded && scene != Square);
        count += usize::from(recorded);
    }
    assert_eq!(count, 32);
    assert!(Filter::Places.matches(Opera) && Filter::Replays.matches(Opera));
    assert_eq!(Sleeve.name(), "Sleeve check");
    Ok(())
}

#[test]
fn exact_titles_come_before_keyword_matches() {
    let mut gallery = Gallery::default();
    for scene in Subject::ALL {
        gallery.query = scene.name().to_ascii_lowercase();
        gallery.refresh();
        assert_eq!(gallery.results().first(), Some(&scene), "{scene:?}");
    }
    gallery.query = "lantern boat".into();
    gallery.refresh();
    assert_eq!(gallery.results(), &[LanternBoat, RainGallery]);
}

#[test]
fn the_second_outing_is_searchable_by_story_place_and_gesture() {
    let mut gallery = Gallery::default();
    for (filter, query, found) in [
        (
            Filter::All,
            "second outing",
            &[RiverBend, AwningWeaver, Opera, MoonRopes, LastDance, Mend][..],
        ),
        (Filter::Places, "sisters", &[Opera]),
        (
            Filter::Replays,
            "opera",
            &[
                Opera,
                MoonRopes,
                RainGallery,
                SilkSpider,
                MovingSeam,
                Encore,
            ],
        ),
        (Filter::Replays, "boat race", &[RainGallery]),
        (Filter::Replays, "spider anchor", &[SilkSpider]),
        (Filter::Replays, "keeper rematch", &[MovingSeam]),
        (Filter::Details, "spider anchor", &[SilkTurn]),
        (Filter::Details, "spider pearl", &[Pearl]),
        (Filter::Details, "crane scull", &[LanternBoat]),
        (Filter::Replays, "encore", &[Encore]),
        (Filter::Replays, "sleeve strike", &[Sleeve]),
        (Filter::Replays, "sleeve check", &[Sleeve]),
        (Filter::Replays, "carp feint", &[RiverBend]),
        (Filter::Replays, "sleeve knot", &[AwningWeaver]),
        (Filter::Replays, "ox repair", &[Mend]),
        (Filter::All, "last dance", &[LastDance]),
        (Filter::All, "finale", &[LastDance]),
        (Filter::Replays, "ending", &[LastDance]),
        (Filter::Replays, "empty hood", &[Rival]),
    ] {
        gallery.filter = filter;
        gallery.query = query.into();
        gallery.refresh();
        assert_eq!(gallery.results(), found, "{query}");
    }
}

#[test]
fn the_active_row_play_button_pauses_and_resumes_without_resetting_the_take()
-> Result<(), &'static str> {
    let mut s = Session::welcome(Default::default(), None);
    s.key(Key::KeyI, true);
    s.advance(0.1, 1.6, |_, _, _| {});
    let tick = s.inspect.as_ref().ok_or("No take")?.tick;
    let size = vec2(960., 720.);
    let layout = Layout::new(size);
    let mut icon = None;
    layout.each(&s.gallery, true, |button, rect| {
        if button == Button::RowPlay(s.gallery.cursor) {
            icon = Some(rect.center() / size);
        }
    });
    assert!(icon.is_some());
    s.gallery_move(icon, size);
    for playing in [false, true] {
        s.gallery_click(icon, size, true);
        s.gallery_click(icon, size, false);
        let i = s.inspect.as_ref().ok_or("No take")?;
        assert_eq!((i.subject, i.tick, i.playing), (FirstNight, tick, playing));
        assert_eq!(s.gallery.over, Some(Button::RowPlay(s.gallery.cursor)));
    }
    Ok(())
}

#[test]
fn searching_does_not_replace_a_scene_until_confirmed() -> Result<(), &'static str> {
    let mut s = Session::default();
    s.front();
    s.key(Key::KeyI, true);
    let inspect = |s: &Session| s.inspect.as_ref().map(|i| i.subject).ok_or("missing scene");
    assert_eq!(inspect(&s)?, FirstNight);
    let before = s.profile();
    s.key(Key::Slash, true);
    for k in [
        Key::KeyM,
        Key::KeyO,
        Key::KeyI,
        Key::KeyV,
        Key::Space,
        Key::Digit1,
    ] {
        s.key(k, true);
    }
    assert_eq!(inspect(&s)?, FirstNight);
    assert_eq!(before, s.profile());
    s.search_text("caRP WIND");
    assert_eq!(s.gallery.results(), [WindCarp]);
    s.key(Key::Enter, true);
    assert_eq!(inspect(&s)?, WindCarp);
    assert!(s.menu.is_none());
    s.key(Key::Escape, true);
    assert_eq!(s.panel, s.root_panel());
    assert!(s.menu.is_some() && s.inspect.is_none() && s.title);
    assert_eq!(before, s.profile());
    Ok(())
}

#[test]
fn timeline_is_silent_clamped_and_does_not_steer_the_host() -> Result<(), &'static str> {
    let mut s = Session::default();
    s.key(Key::KeyI, true);
    s.key(Key::Slash, true);
    s.search_text("carp trust");
    s.key(Key::Enter, true);
    let size = vec2(960., 720.);
    let layout = Layout::new(size);
    let at = layout.rail.center() / size;
    let before = s.game.pose;
    s.gallery_click(Some(at), size, true);
    let i = s.inspect.as_ref().ok_or("viewer")?;
    let end = i.subject.last_tick().ok_or("timed clip")?;
    assert_eq!(i.tick, end / 2);
    assert!(!i.held && !i.playing);
    s.gallery_move(Some(vec2(1.1, 0.)), size);
    assert_eq!(s.inspect.as_ref().map(|i| i.tick), Some(end));
    s.gallery_move(Some(vec2(-0.1, 0.)), size);
    s.gallery_click(None, size, false);
    let mut cues = 0;
    s.advance(0.1, 1.5, |_, _, _| cues += 1);
    assert_eq!(s.inspect.as_ref().map(|i| i.tick), Some(0));
    assert_eq!(cues, 0);
    assert_eq!(s.game.pose.feet, before.feet);
    assert_eq!(s.game.pose.time, before.time);
    Ok(())
}

#[test]
fn preview_lighting_is_local_to_one_visit_for_every_kind_of_scene() -> Result<(), &'static str> {
    let mut s = Session::default();
    s.options.effects.bloom = false;
    let before = s.profile();
    s.key(Key::KeyI, true);
    assert!(!s.world().effects.bloom);
    s.key(Key::KeyB, true);
    let size = vec2(960., 720.);
    let mut targets = Vec::new();
    Layout::new(size).each(&s.gallery, false, |button, area| {
        if matches!(button, Button::Effect(1..=3)) {
            targets.push(area.center() / size);
        }
    });
    assert_eq!(targets.len(), 3);
    for point in targets {
        s.gallery_click(Some(point), size, true);
        s.gallery_click(Some(point), size, false);
    }
    for subject in [Moment, Guardian, WindCarp, FirstNight] {
        s.inspect.as_mut().ok_or("no viewer")?.select(subject);
        let e = s.world().effects;
        assert!(e.bloom && !e.reflections && !e.rim && !e.particles);
        assert_eq!(s.profile(), before, "viewer toggles leaked to the save");
    }
    s.key(Key::Escape, true);
    assert_eq!(s.world().effects, before.options.effects);
    s.key(Key::KeyI, true);
    assert_eq!(s.world().effects, before.options.effects);
    Ok(())
}

#[test]
fn empty_search_cannot_fire_a_shortcut_or_close_the_catalogue() {
    let mut s = Session::default();
    s.key(Key::KeyI, true);
    s.key(Key::Slash, true);
    s.search_text("xxoxxx");
    assert!(s.gallery.results().is_empty());
    s.key(Key::Enter, true);
    s.key(Key::KeyM, true);
    assert!(s.searching() && !s.options.muted);
    s.key(Key::Escape, true);
    s.search_text("bell  ");
    s.key(Key::ArrowDown, true);
    let selected = s.gallery.results().get(1).copied();
    assert!(selected.is_some());
    s.search_text("\r");
    s.key(Key::Enter, true);
    assert_eq!(s.inspect.as_ref().map(|i| i.subject), selected);
    assert!(!s.searching());
}

#[test]
fn a_held_title_frame_keeps_the_rendered_portrait_and_its_clock() -> Result<(), &'static str> {
    let mut s = Session::default();
    s.front();
    let (before, lens) = s.advance(0.08, 1.5, |_, _, _| {});
    assert!(before.time > 0.);
    s.key(Key::KeyI, true);
    assert!(!s.world().title);
    s.inspect.as_mut().ok_or("no viewer")?.select(Moment);
    let (frozen, view) = s.advance(0.1, 1.5, |_, _, _| {});
    assert!(s.world().title);
    assert_eq!(frozen, before);
    assert_eq!(view.matrix(), lens.matrix());
    Ok(())
}

#[test]
fn every_visible_button_has_its_own_target_on_a_narrow_and_wide_display() {
    for size in [vec2(960., 720.), vec2(960., 1280.), vec2(1680., 720.)] {
        let mut g = Gallery::default();
        g.begin(FirstNight);
        g.query = "a".into();
        g.refresh();
        let layout = Layout::new(size);
        for (open, tuning, tailoring) in [
            (true, false, false),
            (false, false, false),
            (false, true, false),
            (false, true, true),
        ] {
            g.open = open;
            g.tuning = tuning;
            g.tailoring = tailoring;
            for timed in [true, false] {
                layout.each(&g, timed, |button, area| {
                    assert!(area.at.cmpge(glam::Vec2::ZERO).all());
                    assert!((area.at + area.size).cmple(size).all());
                    if button != Button::Panel {
                        assert_eq!(layout.hit(&g, timed, area.center()), Some(button));
                    }
                });
            }
        }
    }
}

#[test]
fn every_animated_subject_can_step_without_leaving_its_own_scene() -> Result<(), &'static str> {
    let mut s = Session::default();
    s.key(Key::KeyI, true);
    for subject in ORDER.into_iter().filter(|scene| *scene != Moment) {
        let i = s.inspect.as_mut().ok_or("missing viewer")?;
        i.select(subject);
        let tick = i.tick;
        i.nudge(1);
        assert_eq!(i.subject, subject);
        assert_eq!(i.tick, tick + 1);
        assert!(!i.playing);
        i.nudge(-1);
        assert_eq!(i.subject, subject);
        assert_eq!(i.tick, tick);
    }
    Ok(())
}

#[test]
fn a_hidden_list_never_consumes_input_and_paging_keeps_search_focus() {
    let mut s = Session::default();
    s.key(Key::KeyI, true);
    s.key(Key::Slash, true);
    s.search_text("a");
    s.key(Key::PageDown, true);
    assert!(s.searching() && s.gallery.start > 0);
    s.key(Key::Enter, true);
    let held = s.inspect.as_ref().map(|i| i.subject);
    s.key(Key::KeyH, true);
    s.key(Key::Backspace, true);
    s.key(Key::ArrowRight, true);
    assert!(s.hidden && !s.searching());
    assert!(s.controls.orbit().x > 0.);
    s.key(Key::ArrowRight, false);
    s.key(Key::Enter, true);
    assert_eq!(s.inspect.as_ref().map(|i| i.subject), held);
    s.key(Key::Tab, true);
    assert!(s.gallery.open && !s.hidden);
}

#[test]
fn losing_focus_or_visiting_the_sound_desk_never_opens_the_host_pause_menu()
-> Result<(), &'static str> {
    use gilrs::Button as Pad;
    for title in [false, true] {
        let mut s = Session::default();
        if title {
            s.front();
        } else {
            s.start_run(cf_gameplay::flight::journey::Place::Canal);
            s.key(Key::KeyW, true);
            s.advance(0.08, 1.6, |_, _, _| {});
            assert!(s.run.as_ref().is_some_and(|r| r.ticks > 0));
        }
        let host = (
            s.profile(),
            s.game.pose,
            s.game.ticks,
            s.run.as_ref().map(|r| r.ticks),
        );
        s.key(Key::KeyI, true);
        s.inspect.as_mut().ok_or("viewer")?.select(Feint);
        s.advance(0.08, 1.6, |_, _, _| {});
        s.suspend();
        assert!(s.menu.is_none());
        let i = s.inspect.as_ref().ok_or("viewer lost")?;
        let tick = i.tick;
        assert!(tick > 0 && !i.playing);
        assert!(s.reel_audio().is_some_and(|(_, on)| !on));
        s.key(Key::KeyO, true);
        assert!(s.listening());
        s.key(Key::Escape, true);
        assert!(s.menu.is_none());
        s.advance(0.1, 1.6, |_, _, _| {});
        assert_eq!(s.inspect.as_ref().map(|i| i.tick), Some(tick));
        s.gallery_pad(Pad::Start);
        assert!(s.inspect.as_ref().is_some_and(|i| i.playing));
        s.gallery_pad(Pad::Start);
        assert!(s.inspect.as_ref().is_some_and(|i| !i.playing));
        s.key(Key::KeyR, true);
        s.gallery_pad(Pad::Select);
        assert_eq!(
            s.inspect.as_ref().map(|i| (i.subject, i.tick)),
            Some((Feint, 0))
        );
        assert_eq!(
            (
                s.profile(),
                s.game.pose,
                s.game.ticks,
                s.run.as_ref().map(|r| r.ticks)
            ),
            host
        );
    }
    Ok(())
}

#[test]
fn a_new_take_cuts_previous_audio_even_when_a_redraw_straddles_the_end() -> Result<(), &'static str>
{
    let mut s = Session::default();
    s.key(Key::KeyI, true);
    let i = s.inspect.as_mut().ok_or("viewer")?;
    i.select(Feint);
    i.seek(Feint.last_tick().ok_or("no ending")? - 2);
    i.play();
    let before = s.reel_audio();
    let mut heard = Vec::new();
    s.advance(0.1, 1.6, |cue, _, _| heard.push(cue));
    assert_ne!(
        before,
        s.reel_audio(),
        "loop still shares the last take's mixer"
    );
    assert_eq!(s.inspect.as_ref().map(|i| i.tick), Some(9));
    assert_eq!(
        heard
            .iter()
            .filter(|&&cue| cue == crate::flight::sound::Cue::Split)
            .count(),
        1
    );
    Ok(())
}

#[test]
fn keyboard_confirmation_clears_the_view_without_losing_the_filter() {
    let mut s = Session::default();
    s.key(Key::KeyI, true);
    s.key(Key::Slash, true);
    s.search_text("carp trust");
    let chosen = s.gallery.results().first().copied();
    assert!(chosen.is_some());
    s.key(Key::Enter, true);
    assert_eq!(s.inspect.as_ref().map(|i| i.subject), chosen);
    assert!(!s.gallery.open && !s.searching());
    s.key(Key::Tab, true);
    assert!(s.gallery.open && !s.searching());
    assert_eq!(s.gallery.query, "carp trust");
}

#[cfg(feature = "dev-viewer")]
#[test]
fn compare_holds_the_tick_and_only_a_single_print_leaves_the_viewer() {
    let mut s = Session::default();
    s.key(Key::KeyI, true);
    let profile = s.profile();
    let tick = s.inspect.as_ref().map(|i| i.tick);
    s.key(Key::KeyC, true);
    assert!(s.world().study.grid);
    s.key(Key::Digit5, true);
    assert!(!s.world().study.grid);
    assert_eq!(s.world().study.pick, 5);
    assert_eq!(tick, s.inspect.as_ref().map(|i| i.tick));
    s.key(Key::KeyC, true);
    s.key(Key::KeyI, true);
    assert!(!s.world().study.grid);
    assert_eq!(s.world().study.pick, 5);
    assert_eq!(s.profile(), profile);
    s.resume_journey(Default::default());
    assert_eq!(s.world().study.pick, 5);
}

#[cfg(feature = "dev-viewer")]
#[test]
fn switching_plates_keeps_the_tick_and_only_saves_on_request() {
    let mut s = Session::default();
    s.key(Key::KeyI, true);
    s.key(Key::KeyU, true);
    assert!(s.gallery.tuning && !s.gallery.open);
    let tick = s.inspect.as_ref().map(|i| i.tick);
    s.key(Key::ArrowRight, true);
    assert_eq!(s.world().study.tuning.banks[0][0], 11);
    s.key(Key::KeyJ, true);
    assert_eq!(s.world().study.tuning.light(), [1.; 4]);
    s.key(Key::ArrowLeft, true);
    s.key(Key::KeyR, true);
    assert_eq!(s.world().study.tuning.light(), [1.; 4]);
    assert_eq!(tick, s.inspect.as_ref().map(|i| i.tick));
    assert!(s.gallery.preset.is_none());
    s.key(Key::KeyJ, true);
    s.key(Key::KeyS, true);
    assert!(matches!(s.gallery.preset, Some((true, _))));
    s.key(Key::KeyI, true);
    assert!(s.inspect.is_none());
    assert_eq!(s.world().study.tuning.banks[0][0], 11);
}

#[test]
fn saint_samples_hold_the_cut_and_colony_away_from_live_play() -> Result<(), &'static str> {
    use cf_gameplay::flight::Species;
    let mut s = Session::default();
    let original = s.game.pose;
    for key in [Key::KeyI, Key::KeyU, Key::KeyK, Key::KeyB] {
        s.key(key, true);
    }
    let cloak = s.inspect.as_ref().ok_or("missing cloak")?;
    let (tick, p) = (cloak.tick, cloak.pose());
    assert!(s.gallery.tailoring && !cloak.playing && (0.35..0.65).contains(&p.scatter));
    s.key(Key::ArrowLeft, true);
    assert!(!s.world().study.tuning.cut(false).revised);
    assert_eq!(s.inspect.as_ref().map(|i| i.pose()), Some(p));
    s.key(Key::KeyJ, true);
    assert!(s.world().study.tuning.cut(false).revised);
    for expected in [
        [Species::Beetle; 3],
        [Species::Spider; 3],
        Species::ALL,
        [Species::Starling; 3],
    ] {
        s.key(Key::KeyV, true);
        let i = s.inspect.as_ref().ok_or("missing take")?;
        assert_eq!(i.tick, tick);
        assert_eq!(i.sample.groups, expected);
        s.key(Key::KeyL, true);
        let i = s.inspect.as_ref().ok_or("missing landing")?;
        assert!(i.pose().landing > 0. && !i.playing);
        s.key(Key::KeyB, true);
    }
    assert_eq!(s.game.pose, original);
    assert_eq!(s.game.groups, [Species::Starling; 3]);
    Ok(())
}
