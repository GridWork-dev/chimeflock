use super::*;
use cf_gameplay::flight::journey::{
    Hall, finale, lesson,
    opera::{Act, reprise},
    waters::LOOM,
};

#[test]
fn the_keeper_and_the_earned_turn_can_be_inspected_without_a_save() -> Result<(), &'static str> {
    let mut i = hold(Vec3::ZERO, &Court::default());
    i.select(Pearl);
    let keeper = i.night.as_ref().ok_or("Missing spider")?;
    assert!(keeper.progress.valid() && !keeper.progress.outing.silk);
    assert!(i.view(16. / 9.).eye.distance(reprise::EYE) < 3.);
    i.select(SilkTurn);
    let p = i.night.as_ref().ok_or("Missing colony")?.progress;
    assert!(p.valid() && p.outing.silk);
    let anchor = i.sample.silk_anchor(0).ok_or("No held corner")?;
    i.seek(79);
    assert_eq!(i.sample.silk_anchor(0), Some(anchor));
    i.seek(224);
    assert_eq!(i.sample.home(), 3);
    assert_eq!(i.sample.silk_anchor(0), None);
    i.seek(68);
    assert_eq!(i.sample.silk_anchor(0), Some(anchor));
    Ok(())
}

#[test]
fn the_pearl_stays_in_its_sling_in_the_default_study() -> Result<(), &'static str> {
    use crate::flight::{
        folio::extent,
        gallery::{Gallery, Layout},
        mesh::Mesh,
        silk,
    };
    let mut i = hold(Vec3::ZERO, &Court::default());
    i.select(Pearl);
    let mut m = Mesh::default();
    let mut gallery = Gallery::default();
    for tick in (0..519).step_by(27) {
        i.seek(tick);
        let age = i.night.as_ref().ok_or("Missing keeper")?.age;
        m.vertices.clear();
        silk::keeper(&mut m, reprise::EYE, age, 0., 0.);
        for aspect in [16. / 9., 4. / 3.] {
            let size = extent(aspect);
            for open in [true, false] {
                gallery.open = open;
                let stage = Layout::new(size).stage(open);
                let (_, camera) = i.frame(aspect, &gallery, false);
                for v in &m.vertices {
                    let point = Vec3::from_array(v.position);
                    let xy = size * camera.project(point).ok_or("Keeper behind lens")?;
                    assert!(
                        stage.contains(xy),
                        "Keeper behind controls at {tick}: {xy:?}, aspect {aspect}, list {open}"
                    );
                }
            }
            let camera = i.view(aspect);
            for v in &m.vertices {
                let point = Vec3::from_array(v.position);
                let uv = camera.project(point).ok_or("Keeper behind camera")?;
                assert!(
                    uv.min_element() > 0.033 && uv.max_element() < 0.967,
                    "tick {tick}: cropped {point:?} at {uv:?}"
                );
            }
        }
    }
    Ok(())
}

#[test]
fn the_boat_study_keeps_the_lantern_and_pilot_in_shot_across_a_rewind() -> Result<(), &'static str>
{
    use crate::flight::{
        folio::extent,
        gallery::{Gallery, Layout},
        opera,
    };
    let mut i = hold(Vec3::ZERO, &Court::default());
    i.select(LanternBoat);
    let mut gallery = Gallery::default();
    let mut seen = Vec::new();
    for tick in (0..LanternBoat.last_tick().ok_or("Missing lantern boat")?).step_by(7) {
        i.seek(tick);
        let night = i.night.as_ref().ok_or("Missing race")?;
        let at = opera::boat_position(night, &i.sample, i.pose());
        if tick > 140 {
            assert!(night.hall.boat_start.is_some() && at.z < 18.);
        }
        assert!(i.cues.is_empty());
        let view = i.view(16. / 9.);
        assert!((view.aim - at - Vec3::Y * 0.55).length() < 0.001);
        seen.push((tick, view.matrix()));
        for aspect in [4. / 3., 16. / 9.] {
            let size = extent(aspect);
            for open in [true, false] {
                gallery.open = open;
                let (_, v) = i.frame(aspect, &gallery, false);
                for target in [
                    vec3(0., 0.81, -1.19),
                    vec3(0., 1.41, -0.77),
                    vec3(0., 1.06, 0.46),
                    vec3(0., 0., 1.55),
                ] {
                    let xy = size * v.project(at + target).ok_or("Boat behind lens")?;
                    assert!(
                        Layout::new(size).stage(open).contains(xy),
                        "Cropped {target:?} at {tick}: {xy:?} aspect {aspect}, list {open}"
                    );
                }
            }
        }
    }
    for (tick, matrix) in seen.into_iter().rev().step_by(17) {
        i.seek(tick);
        assert_eq!(matrix, i.view(16. / 9.).matrix());
    }
    Ok(())
}

#[test]
fn a_muted_seek_shows_the_chip_and_the_spent_mend() {
    let mut i = hold(Vec3::ZERO, &Court::default());
    i.select(Mend);
    for (tick, caption) in [
        (0, "One mend per rematch."),
        (284, "Chip lost. Mend ready."),
        (921, "Chip restored. Mend spent."),
        (1320, "New crack. Mend spent."),
        (2675, "Second stop. No repair."),
        (284, "Chip lost. Mend ready."),
    ] {
        i.seek(tick);
        assert!(i.cues.is_empty());
        assert_eq!(i.caption(), caption, "tick {tick}");
    }
    i.select(RiverBend);
    assert_eq!(i.caption(), RiverBend.blurb());
}

fn obstructed(m: &crate::flight::mesh::Mesh, eye: Vec3, direction: Vec3) -> bool {
    m.vertices.chunks_exact(3).any(|tri| {
        let v = Vec3::from_array(tri[0].position);
        let a = Vec3::from_array(tri[1].position) - v;
        let b = Vec3::from_array(tri[2].position) - v;
        let cross = direction.cross(b);
        let determinant = a.dot(cross);
        if determinant.abs() < 1e-6 {
            return false;
        }
        let d = eye - v;
        let u = d.dot(cross) / determinant;
        let q = d.cross(a);
        let w = direction.dot(q) / determinant;
        let t = b.dot(q) / determinant;
        u >= 0. && w >= 0. && u + w <= 1. && (0.001..0.992).contains(&t)
    })
}

#[test]
fn the_held_corner_and_mask_stay_clear_of_the_aviary_silks() -> Result<(), &'static str> {
    use crate::flight::{aviary, districts};
    use cf_gameplay::flight::journey::Place;

    let mut i = hold(Vec3::ZERO, &Court::default());
    i.select(SilkTurn);
    let mut m = districts::bake(Some(Place::Aviary));
    let len = m.vertices.len();
    for tick in (0..=112).step_by(4) {
        i.seek(tick);
        let p = i.pose();
        let v = i.view(16. / 9.);
        m.vertices.truncate(len);
        aviary::streamers(&mut m, p.time, &Default::default());
        for target in [p.center(), p.flock[0]] {
            let uv = v.project(target).ok_or("Turn behind lens")?;
            assert!(
                uv.min_element() > 0.09 && uv.max_element() < 0.91,
                "Cropped at {tick} {uv:?}"
            );
            for delta in [Vec3::ZERO, Vec3::Y, Vec3::NEG_Y] {
                assert!(
                    !obstructed(&m, v.eye, target + delta * 0.4 - v.eye),
                    "Covered at {tick} {target:?} {delta:?}"
                );
            }
        }
    }
    Ok(())
}

// Decoration has no collision hull. Cast through the actual cloth and
// paper to catch a shot that would hide the landing behind a passed fan.
#[test]
fn the_gallery_lens_clears_the_fans_and_valances() -> Result<(), &'static str> {
    use crate::flight::{districts::Motion, mesh::Mesh, opera};
    let mut i = hold(Vec3::ZERO, &Court::default());
    i.select(RainGallery);
    let mut m = Mesh::default();
    let mut hidden = Vec::new();
    for tick in 0..RainGallery.last_tick().ok_or("Missing race")? {
        i.seek(tick);
        let s = i.replay().ok_or("Missing scene")?;
        let n = s.night.as_ref().ok_or("Missing hall")?;
        let p = i.pose();
        let eye = i.view(16. / 9.).eye;
        m.vertices.clear();
        opera::moving(&mut m, n, &s.game, p, Motion::Full, Default::default());
        let direction = p.center() + Vec3::Y * (0.44 * (1. - p.scatter)) - eye;
        if obstructed(&m, eye, direction) {
            hidden.push((tick, eye));
        }
    }
    assert!(hidden.is_empty(), "Mask hidden at {hidden:?}");
    Ok(())
}

#[test]
fn the_moving_lens_keeps_each_action_clear_across_the_outing() -> Result<(), &'static str> {
    let mut i = hold(Vec3::ZERO, &Court::default());
    for part in [
        RiverBend,
        AwningWeaver,
        Opera,
        MoonRopes,
        RainGallery,
        SilkSpider,
        MovingSeam,
        Encore,
        Mend,
        LastDance,
    ] {
        i.select(part);
        i.playing = false;
        for _ in 0..part.last_tick().ok_or("Missing second outing shot")? {
            let s = i.replay().ok_or("Missing scene")?;
            let n = s.night.as_ref().ok_or("Missing journey")?;
            let view = i.view(16. / 9.);
            let clear = |point: Vec3| -> Result<(), &'static str> {
                let uv = view.project(point).ok_or("Action behind the lens")?;
                assert!(
                    uv.min_element() > 0.08 && uv.max_element() < 0.92,
                    "{part:?} tick {} cropped {point:?} at {uv:?}, {view:?}",
                    i.tick
                );
                let limit = n.scenery.camera_limit(point, view.eye, 0.06);
                assert!(
                    limit > 0.999,
                    "{part:?} tick {} blocked at {:?} from {point:?} toward {view:?}",
                    i.tick,
                    point.lerp(view.eye, limit)
                );
                Ok(())
            };
            clear(i.pose().center())?;
            let mask = view.project(i.pose().center()).ok_or("Missing mask")?;
            let separate = |point: Vec3, spacing: f32| -> Result<(), &'static str> {
                let uv = view.project(point).ok_or("Missing partner")?;
                assert!(
                    (uv.x - mask.x).abs() > spacing,
                    "{part:?} tick {} overlaps the mask {mask:?} at {uv:?}",
                    i.tick
                );
                Ok(())
            };
            match part {
                RiverBend => {
                    clear(lesson::reed(n))?;
                    clear(n.carp.position())?;
                    clear(i.pose().flock[2])?;
                }
                AwningWeaver => {
                    clear(n.waters.weaver.knot())?;
                    clear(LOOM + Vec3::Y * 3.6)?;
                    if n.waters.weaver.checked() {
                        for side in [-1., 1.] {
                            separate(LOOM + Vec3::X * 3.94 * side, 0.07)?;
                        }
                    }
                }
                Opera => {
                    for side in [-1., 1.] {
                        let seat = Hall::SISTERS + Vec3::X * 1.86 * side;
                        clear(seat)?;
                        if n.hall.invitation.is_some() {
                            separate(seat, 0.10)?;
                        }
                    }
                }
                MoonRopes => {
                    if i.tick >= 780 {
                        clear(vec3(0., 8.4, -24.77))?;
                        clear(vec3(0., 0., -24.77))?;
                    } else if s.game.feint_group().is_some() || s.game.homing(2) {
                        clear(if i.tick < 345 { Hall::EAST } else { Hall::WEST })?;
                        clear(i.pose().flock[2])?;
                    }
                }
                RainGallery => {
                    if let Act::Race { gates, .. } = n.hall.act {
                        let at = reprise::GATES
                            .get(usize::from(gates))
                            .copied()
                            .unwrap_or(reprise::FINISH + Vec3::Y * 0.25);
                        if at.distance(i.pose().center()) < 5. {
                            clear(at)?;
                        }
                    }
                }
                SilkSpider | MovingSeam => {
                    if n.hall.act != Act::Idle {
                        clear(reprise::EYE)?;
                        clear(n.hall.keeper.seam())?;
                        clear(i.pose().flock[2])?;
                    }
                }
                Encore => {
                    if i.tick >= 1110 {
                        clear(vec3(0., 8.4, -24.77))?;
                        clear(vec3(0., 0., -24.77))?;
                    } else if s.game.feint_group().is_some() || s.game.homing(2) {
                        clear(if i.tick < 675 { Hall::WEST } else { Hall::EAST })?;
                        clear(i.pose().flock[2])?;
                    }
                }
                Mend => {
                    let ox = n.ox.as_ref().ok_or("Missing rematch")?;
                    let yoke = ox.origin() + Vec3::Y * 2.;
                    clear(yoke)?;
                    if ox.interrupt_age() < 0.1 {
                        separate(yoke, 0.19)?;
                    }
                }
                LastDance => {
                    // The stage stays in the shot from the walk in to the
                    // bow, except while the flight circles behind the lens.
                    let act = n.finale.map(|f| f.act);
                    if act != Some(finale::Act::Air) {
                        clear(n.parade() + Vec3::Y * 2.2)?;
                    }
                }
                _ => return Err("Unexpected second outing shot"),
            }
            i.simulate();
        }
    }
    Ok(())
}

#[test]
fn each_action_survives_a_detached_orbit_and_a_silent_reverse_seek() -> Result<(), &'static str> {
    let mut i = hold(Vec3::ZERO, &Court::default());
    for (part, tick) in [
        (RiverBend, 282),
        (AwningWeaver, 151),
        (Opera, 258),
        (MoonRopes, 639),
        (RainGallery, 545),
        (SilkSpider, 365),
        (MovingSeam, 1120),
        (Encore, 651),
        (Mend, 2675),
        (LastDance, 1200),
    ] {
        i.select(part);
        i.seek(tick);
        let pose = i.pose();
        let matrix = i.view(1.5).matrix();
        i.turn(Vec2::new(-0.67, 0.23));
        i.zoom(1.);
        let orbit = i.view(1.5).matrix();
        assert_ne!(orbit, matrix);
        i.seek(25);
        i.seek(tick);
        assert!(i.cues.is_empty() && !i.playing);
        assert_eq!(i.pose(), pose);
        assert_eq!(i.view(1.5).matrix(), orbit);
        i.recenter();
        assert_eq!(i.view(1.5).matrix(), matrix);
    }
    Ok(())
}

#[test]
fn the_bend_is_visible_beside_the_open_list() -> Result<(), &'static str> {
    check_stage(RiverBend, 216, 4. / 3., true)
}

#[test]
fn the_first_landing_is_visible_above_the_folded_transport() -> Result<(), &'static str> {
    check_stage(MoonRopes, 312, 16. / 9., false)
}

fn check_stage(part: Subject, tick: u16, aspect: f32, list: bool) -> Result<(), &'static str> {
    use crate::flight::{folio::extent, gallery::Layout};
    let mut s = Session::default();
    s.key(Key::KeyI, true);
    let i = s.inspect.as_mut().ok_or("No viewer")?;
    i.select(part);
    i.seek(tick);
    s.gallery.open = list;
    let (p, v) = s.advance(0., aspect, |_, _, _| {});
    let size = extent(aspect);
    let layout = Layout::new(size);
    for point in [p.center(), p.feet] {
        let at = size * v.project(point).ok_or("Behind lens")?;
        assert!(
            !list || !layout.list.contains(at),
            "{part:?} list covers {at:?}"
        );
        assert!(!layout.deck.contains(at), "{part:?} timeline covers {at:?}");
    }
    Ok(())
}

#[test]
fn follow_shots_clear_the_controls_before_and_after_folding() -> Result<(), &'static str> {
    use crate::flight::{
        folio::extent,
        gallery::{Gallery, Layout},
    };
    let mut i = hold(Vec3::ZERO, &Court::default());
    let mut gallery = Gallery::default();
    for part in [
        RiverBend,
        AwningWeaver,
        Opera,
        MoonRopes,
        RainGallery,
        SilkSpider,
        MovingSeam,
        Encore,
        Mend,
        LastDance,
        Sleeve,
        Feint,
    ] {
        i.select(part);
        for tick in 0..=part.last_tick().ok_or("Missing replay")? {
            i.seek(tick);
            let p = i.pose();
            for aspect in [4. / 3., 16. / 9.] {
                let size = extent(aspect);
                let layout = Layout::new(size);
                for open in [true, false] {
                    gallery.open = open;
                    let (visible, view) = i.frame(aspect, &gallery, false);
                    assert_eq!(visible, p);
                    let s = i.replay().ok_or("Missing replay")?;
                    let n = s.night.as_ref().ok_or("Missing journey")?;
                    let stage = layout.stage(open);
                    let check = |point: Vec3| -> Result<(), &'static str> {
                        let at = size * view.project(point).ok_or("Behind lens")?;
                        assert!(
                            stage.contains(at),
                            "{part:?} {tick} {aspect} list={open} {point:?} at {at:?} outside {stage:?}"
                        );
                        Ok(())
                    };
                    check(p.center())?;
                    check(p.feet)?;
                    match part {
                        RiverBend => {
                            check(lesson::reed(n))?;
                            check(n.carp.position())?;
                            check(p.flock[2])?;
                        }
                        MoonRopes if tick >= 780 => {
                            check(vec3(0., 8.4, -24.77))?;
                            check(vec3(0., 0., -24.77))?;
                        }
                        MoonRopes if s.game.feint_group().is_some() || s.game.homing(2) => {
                            check(if tick < 345 { Hall::EAST } else { Hall::WEST })?;
                            check(p.flock[2])?;
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    Ok(())
}

#[test]
fn orbit_starts_on_the_displayed_lens_and_survives_folding() {
    use crate::flight::gallery::Gallery;
    let mut i = hold(Vec3::ZERO, &Court::default());
    let mut g = Gallery::default();
    for (part, tick) in [(RiverBend, 216), (MoonRopes, 312)] {
        i.select(part);
        i.seek(tick);
        g.begin(part);
        let aspect = 4. / 3.;
        let (_, before) = i.frame(aspect, &g, false);
        i.turn(Vec2::new(0.0001, -0.0001));
        let (_, turned) = i.frame(aspect, &g, false);
        assert!(
            before.matrix().abs_diff_eq(turned.matrix(), 0.01),
            "{part:?} {before:?} {turned:?}"
        );
        i.turn(Vec2::new(-0.24, 0.18));
        let (_, manual) = i.frame(aspect, &g, false);
        assert_ne!(manual.matrix(), before.matrix());
        g.open = false;
        assert_eq!(i.frame(aspect, &g, false).1.matrix(), manual.matrix());
        assert_eq!(i.frame(aspect, &g, true).1.matrix(), manual.matrix());
        i.recenter();
        assert_eq!(
            i.frame(aspect, &g, true).1.matrix(),
            i.view(aspect).matrix()
        );
    }
}

#[test]
fn orbit_refits_the_composition_that_was_visible_at_detach() {
    use crate::flight::gallery::Gallery;
    let narrow = 4. / 3.;
    let wide = 16. / 9.;
    for (open, hidden) in [(true, false), (false, false), (true, true)] {
        let mut i = hold(Vec3::ZERO, &Court::default());
        let mut g = Gallery::default();
        i.select(MoonRopes);
        i.seek(312);
        g.begin(MoonRopes);
        g.open = open;
        i.frame(narrow, &g, hidden);
        i.turn(Vec2::new(-0.3, 0.15));
        let expected = i.frame(wide, &g, hidden).1;
        i.frame(narrow, &g, hidden);
        g.open = !open;
        let folded = i.frame(wide, &g, !hidden).1;
        assert_eq!(
            expected.matrix(),
            folded.matrix(),
            "open={open}, hidden={hidden}"
        );
    }
}

#[test]
fn manual_orbit_refits_on_resize_and_leaves_landing_tilt_behind() {
    use crate::flight::gallery::Gallery;
    let mut i = hold(Vec3::ZERO, &Court::default());
    let mut g = Gallery::default();
    i.select(MoonRopes);
    g.begin(MoonRopes);
    i.seek(312);
    let narrow = 4. / 3.;
    let wide = 16. / 9.;
    i.frame(narrow, &g, false);
    i.turn(Vec2::new(-0.3, 0.15));
    let arm = (i.yaw, i.elevation, i.distance);
    let (_, resized) = i.frame(wide, &g, false);
    let pose = i.pose();
    i.recenter();
    let (_, expected) = i.frame(wide, &g, false);
    assert!((resized.fov - expected.fov).abs() < 1e-5);
    assert_eq!(pose, i.pose());

    // A detached replay keeps the player's chosen arm across scrubs.
    // Compare to the same orbit acquired after the landing.
    g.open = false;
    i.frame(wide, &g, false);
    i.turn(Vec2::new(-0.3, 0.15));
    i.seek(800);
    let (_, scrubbed) = i.frame(wide, &g, false);
    assert_eq!(arm, (i.yaw, i.elevation, i.distance));
    i.recenter();
    i.frame(wide, &g, false);
    i.turn(Vec2::new(-0.3, 0.15));
    (i.yaw, i.elevation, i.distance) = arm;
    let (_, fresh) = i.frame(wide, &g, false);
    assert!(
        scrubbed.matrix().abs_diff_eq(fresh.matrix(), 1e-5),
        "{scrubbed:?} {fresh:?}"
    );
}
