use super::*;
use crate::flight::{
    Result,
    guidance::{objective, plan},
};
use cf_gameplay::flight::Species;
use cf_gameplay::flight::{
    DT, FLOAT_DEPTH, FLOAT_OPENING, Kind, Solid, ceremony::Ceremony, journey::Progress,
};
use glam::vec3;

fn square() -> Session {
    let mut s = Session::default();
    s.resume_journey(Progress {
        place: Place::Square,
        through: true,
        fitted: true,
        ..Progress::default()
    });
    s
}

#[test]
fn a_charging_notice_reserves_the_whole_bell_marker() -> Result<()> {
    use winit::keyboard::KeyCode;
    let mut s = square();
    let mut hud = Hud::new()?;
    s.tell("Sound off");
    let at = vec2(hud.size.x * 0.5, hud.size.y - 115.);
    hud.hidden_bell(&s, at);
    assert!(!hud.vertices.is_empty());
    hud.vertices.clear();
    s.key(KeyCode::ShiftLeft, true);
    s.advance(f64::from(DT), 16. / 9., |_, _, _| {});
    assert!(s.gesture.charging() && s.notice().is_some());
    hud.hidden_bell(&s, at);
    assert!(hud.vertices.is_empty());
    hud.hidden_bell(&s, at - vec2(0., 12.));
    assert!(!hud.vertices.is_empty());
    Ok(())
}

fn ox(s: &mut Session) -> Result<&mut Ceremony> {
    s.night
        .as_mut()
        .and_then(|n| n.ox.as_mut())
        .ok_or_else(|| "Missing Ox".into())
}

fn sightline(target: Vec3, through: Vec3) -> View {
    View {
        eye: target.lerp(through, 1.5),
        aim: target,
        fov: 1.,
        aspect: 4. / 3.,
    }
}

// Compare the marks at Light with guidance off, excluding the cursor.
// Neither level draws words, so only marks can change the count.
fn marked(hud: &mut Hud, s: &mut Session, p: Pose, v: View) -> Result<bool> {
    hud.size = vec2(960., 720.);
    let n = s.night.as_ref().ok_or("Missing square")?;
    let mut count = |s: &Session| {
        hud.vertices.clear();
        hud.journey(s, n, p, v, true);
        hud.vertices.len()
    };
    let level = s.options.guidance;
    s.options.guidance = crate::flight::guidance::Level::Off;
    let quiet = count(s);
    s.options.guidance = crate::flight::guidance::Level::Light;
    let marked = count(s) > quiet;
    // Leave the last drawn frame at the level the caller chose.
    s.options.guidance = level;
    count(s);
    Ok(marked)
}

// The arrow is gold ink beside its pin. The words and their frame are not.
fn arrow(hud: &mut Hud, s: &Session, p: Pose, v: View, to: Vec3) -> Result<bool> {
    hud.size = vec2(960., 720.);
    let n = s.night.as_ref().ok_or("Missing square")?;
    hud.vertices.clear();
    hud.journey(s, n, p, v, true);
    let pin = hud.bearing_position(super::super::toward_chime(v, p, to));
    Ok(hud.vertices.iter().any(|ink| {
        let at = vec2(1. + ink.p[0], 1. - ink.p[1]) * 0.5 * hud.size;
        ink.rgba[..3] == GOLD.to_be_bytes()[1..] && at.distance(pin) < 24.
    }))
}

#[test]
fn feint_help_leaves_time_for_a_new_group_to_reach_the_ox() -> Result<()> {
    use super::super::feedback::letters;
    use cf_gameplay::flight::{Flight, Input};
    let mut hud = Hud::new()?;
    let mut s = square();
    s.game = Flight::at(vec3(3.45, 0., -1.1), 0., Place::Square.court());
    s.game.step(Input {
        launch: true,
        held: true,
        hover: true,
        ..Input::default()
    });
    assert!(s.game.slipping());
    for (left, invite) in [(1.5, true), (0.6, false)] {
        let o = ox(&mut s)?;
        o.lesson = Lesson::Final;
        o.time = o.duration() - left;
        // A scout already out may still pull the Ox in either case.
        assert!(o.taking_bait());
        let n = s.night.as_ref().ok_or("Missing square")?;
        hud.vertices.clear();
        hud.strip(|h| h.actions(&s, n, s.game.pose, true));
        let words = letters(&hud, 658. ..720.);
        assert_eq!(words.contains("Feintlow"), invite, "{left} s: {words}");
        assert!(words.contains("Recall"), "{words}");
    }
    Ok(())
}

#[test]
fn only_the_cart_can_hide_a_lit_bell() -> Result<()> {
    let mut hud = Hud::new()?;
    let mut s = square();
    let p = s.game.pose;
    let o = ox(&mut s)?;
    let bell = o.target();
    let cart = o.float().with_y(bell.y);
    let through = |x| sightline(bell, cart + Vec3::X * x);
    for x in [-3., 3.] {
        assert!(marked(&mut hud, &mut s, p, through(x))?, "panel {x}");
    }
    let gap = through(FLOAT_OPENING / 2. - 0.18);
    assert!(!marked(&mut hud, &mut s, p, gap)?, "clear opening");
    for (height, covered) in [(3.55, false), (3.9, true), (4.24, true), (4.7, false)] {
        let v = sightline(bell, cart.with_y(height));
        assert_eq!(marked(&mut hud, &mut s, p, v)?, covered, "height {height}");
    }
    let close = bell + Vec3::Z * 1.5;
    for kind in [Kind::Ox, Kind::Tower, Kind::Pier] {
        s.game.court.solids.push(Solid {
            min: close - Vec3::ONE,
            max: close + Vec3::ONE,
            kind,
        });
        assert!(
            !marked(&mut hud, &mut s, p, sightline(bell, close))?,
            "{kind:?}"
        );
        s.game.court.solids.pop();
    }
    Ok(())
}

#[test]
fn the_marker_tracks_the_rendered_tick_at_the_inner_post() -> Result<()> {
    let mut hud = Hud::new()?;
    let mut s = square();
    let before = s.game.pose;
    let o = ox(&mut s)?;
    let bell = o.target();
    // The right post slides clear of this ray between the two frames.
    let post = o.float() + vec3(FLOAT_OPENING / 2. + 0.02, bell.y, -FLOAT_DEPTH / 2.);
    let v = sightline(bell, post);
    o.ticks = 1;
    o.time = DT;
    let cart = o.float();
    s.game.set_float(Some(cart));
    s.game.pose.time = DT;
    let after = s.game.pose;
    assert!(marked(&mut hud, &mut s, before, v)?);
    assert!(!marked(&mut hud, &mut s, after, v)?);
    Ok(())
}

#[test]
fn the_last_wing_does_not_invite_a_launch_that_cancels_the_crossing() -> Result<()> {
    use super::super::feedback::letters;
    use cf_gameplay::flight::{Flight, Input, ceremony::Lesson};
    let mut hud = Hud::new()?;
    let mut s = square();
    let o = Ceremony::new(Lesson::Sweep, 1.);
    let start = o.sweep_point(0.06).with_y(0.) - Vec3::Z * 9.;
    let duration = (o.duration() / DT).round() as usize;
    *ox(&mut s)? = o;
    s.game = Flight::at(start, 0., s.game.court);
    for _ in 0..duration {
        s.travel(Input::default(), false, false, &mut |_, _, _| {});
    }
    assert_eq!(ox(&mut s)?.phase, Phase::Sweep);
    let mut home = false;
    for t in 0..110 {
        s.travel(
            Input {
                launch: t == 0,
                held: t < 34,
                movement: -Vec2::Y * if t < 34 { 1. } else { 0.8 },
                ..Input::default()
            },
            false,
            false,
            &mut |_, _, _| {},
        );
        if ox(&mut s)?.carrying_sweep() {
            home |= s.game.home() == 3;
            let n = s.night.as_ref().ok_or("Missing square")?;
            for pad in [false, true] {
                s.pad = pad;
                hud.vertices.clear();
                hud.strip(|h| h.actions(&s, n, s.game.pose, true));
                let text = letters(&hud, 658. ..720.);
                assert!(
                    text.contains("Crossthesweep") && !text.contains("tofly"),
                    "{t}: {text}"
                );
            }
        }
    }
    assert!(
        home,
        "the mask should still need to cross after the last arrival"
    );
    Ok(())
}

#[test]
fn a_saved_sweep_still_needs_a_slip_to_cross() -> Result<()> {
    use super::super::feedback::letters;
    use crate::flight::gesture::Style;
    let mut hud = Hud::new()?;
    for (mode, verb) in [
        (None, "Taptofly"),
        (Some(Style::Launch), "Taptofly"),
        (Some(Style::Carry), "Holdtofly"),
        (Some(Style::Wingbeat), "Taptofly"),
    ] {
        let mut s = square();
        if let Some(style) = mode {
            s.compare(style);
        }
        let o = ox(&mut s)?;
        o.phase = Phase::Sweep;
        o.answered = true;
        o.rescued = true;
        for pad in [false, true] {
            s.pad = pad;
            hud.vertices.clear();
            let n = s.night.as_ref().ok_or("Missing square")?;
            hud.strip(|h| h.actions(&s, n, s.game.pose, true));
            let text = letters(&hud, 658. ..720.);
            let key = if pad { "RT" } else { "Shift" };
            assert!(text.contains(&format!("{key}{verb}")), "{mode:?}: {text}");
            assert!(text.contains("Cross") && !text.contains("Clear"), "{text}");
        }
    }
    Ok(())
}

#[test]
fn a_rung_sweep_does_not_send_the_mask_backwards() -> Result<()> {
    let mut hud = Hud::new()?;
    let mut s = square();
    let p = s.game.pose;
    let o = ox(&mut s)?;
    o.phase = Phase::Sweep;
    let mut away = sightline(o.target(), o.target() + Vec3::Z * 3.);
    away.aim = away.eye + Vec3::Z;
    assert!(marked(&mut hud, &mut s, p, away)?);
    ox(&mut s)?.answered = true;
    assert!(!marked(&mut hud, &mut s, p, away)?);
    let o = ox(&mut s)?;
    o.phase = Phase::Pivot;
    o.answered = false;
    assert!(marked(&mut hud, &mut s, p, away)?);
    Ok(())
}

#[test]
fn a_hidden_bell_does_not_touch_the_notice_band() -> Result<()> {
    let mut hud = Hud::new()?;
    let mut s = square();
    let p = s.game.pose;
    let o = ox(&mut s)?;
    let bell = o.target();
    let mut v = sightline(bell, o.float() + vec3(3., bell.y, 0.));
    v.aim.y += v.eye.distance(bell) * (v.fov * 0.5).tan() * (630. / 360. - 1.);
    assert!(marked(&mut hud, &mut s, p, v)?);
    s.tell("Follow the lanterns");
    assert!(!marked(&mut hud, &mut s, p, v)?);
    Ok(())
}

#[test]
fn the_hit_fan_follows_the_bronze_when_the_view_reverses() -> Result<()> {
    use cf_gameplay::flight::ceremony::Contact;
    let mut hud = Hud::new()?;
    let mut s = square();
    s.options.effects.particles = true;
    s.options.steady = false;
    let p = s.game.pose;
    let o = ox(&mut s)?;
    o.answered = true;
    o.last = Some(Contact {
        target: p.center() + Vec3::X,
        at: p.center() + Vec3::X,
        group: Some(0),
        exposed: false,
        side: 1.,
        tick: o.ticks,
    });
    let o = o.clone();
    for side in [-1., 1.] {
        let v = sightline(p.center(), p.center() + Vec3::Z * 4. * side);
        hud.vertices.clear();
        hud.exchange(&s, &o, p, v);
        assert!(!hud.vertices.is_empty());
        assert!(hud.vertices.iter().all(|v| v.p[0] * side > 0.));
    }
    Ok(())
}

#[test]
fn strike_prompt_uses_the_input_pose_even_between_steps() -> Result<()> {
    use super::super::feedback::letters;
    use cf_gameplay::flight::ceremony::REACH;
    let mut hud = Hud::new()?;
    let mut s = square();
    let o = ox(&mut s)?;
    o.loose = DT;
    let bell = o.target();
    let n = s.night.as_ref().ok_or("Missing square")?;
    for delta in [-0.02, 0.02] {
        let mut p = s.game.pose;
        p.feet += bell + Vec3::X * (REACH - delta) - p.center();
        s.game.pose = p;
        s.game.pose.feet.x += delta * 2.;
        let v = sightline(p.center(), p.center() + Vec3::Z * 4.);
        hud.vertices.clear();
        hud.journey(&s, n, p, v, true);
        assert_eq!(letters(&hud, 150. ..600.).contains("Strike"), delta < 0.);
    }
    Ok(())
}

#[test]
fn bearing_does_not_paint_over_an_actionable_strike() -> Result<()> {
    let mut hud = Hud::new()?;
    let mut s = square();
    let o = ox(&mut s)?;
    o.loose = 0.4;
    let bell = o.target();
    // Just past the shoulder, the bell is behind the eye and still in
    // reach. The bottom arrow and the clamped strike word share a line.
    s.game.pose.feet += bell - vec3(0., 0.58, 2.4) - s.game.pose.center();
    let p = s.game.pose;
    let eye = bell - Vec3::Z * 0.4;
    let v = View {
        eye,
        aim: eye - Vec3::Z,
        aspect: 4. / 3.,
        fov: 1.,
    };
    assert!(!arrow(&mut hud, &s, p, v, bell)?);
    assert!(super::super::feedback::letters(&hud, 550. ..590.).contains("Strike"));
    // Without the word at the mask, the arrow returns.
    s.options.guidance = crate::flight::guidance::Level::Light;
    assert!(arrow(&mut hud, &s, p, v, bell)?);
    assert!(marked(&mut hud, &mut s, p, v)?);
    Ok(())
}

#[test]
fn homecoming_returns_the_hud_to_the_flock_when_nothing_is_pinned() -> Result<()> {
    use super::super::feedback::letters;
    use cf_gameplay::flight::journey::{Chapter, Lead, Outing};
    let mut hud = Hud::new()?;
    let mut s = Session::default();
    for (chapter, danced, pin, label) in [
        (Chapter::Moon, false, Lead::Story, "Apromiseattheferry"),
        (Chapter::Home, false, Lead::Story, "Apromiseattheferry"),
        (Chapter::Home, false, Lead::Fish, "Afishofpaper"),
        (Chapter::Home, true, Lead::Story, "Mixedcolony"),
        (Chapter::Home, true, Lead::Fish, "Afishofpaper"),
    ] {
        let state = Progress {
            place: Place::Canal,
            through: true,
            fitted: true,
            finished: true,
            trusted: true,
            lesson: Lesson::Final,
            wins: 1,
            groups: [Species::Starling, Species::Beetle, Species::Starling],
            outing: Outing {
                chapter,
                danced,
                pin,
                ..Outing::default()
            },
            ..Progress::default()
        };
        assert!(state.valid());
        s.resume_journey(state);
        let n = s.night.as_ref().ok_or("missing outing")?;
        hud.vertices.clear();
        hud.marks(&s, n, s.game.pose, false);
        let caption = letters(&hud, 12. ..58.);
        assert!(caption.contains(label), "{pin:?} {chapter:?} {caption}");
    }
    Ok(())
}

#[test]
fn the_sleeve_binding_waits_for_an_actionable_pass_in_every_style() -> Result<()> {
    use super::super::{Style, feedback::letters};
    let mut hud = Hud::new()?;
    hud.size = vec2(960., 720.);
    for style in [
        None,
        Some(Style::Launch),
        Some(Style::Carry),
        Some(Style::Wingbeat),
    ] {
        let mut s = square();
        if let Some(style) = style {
            s.compare(style);
        }
        let o = ox(&mut s)?;
        o.loose = 0.7;
        let at = o.target() - Vec3::Y * 1.16;
        let n = s.night.as_ref().ok_or("Missing journey")?;
        for near in [false, true] {
            s.game.pose.feet = at + Vec3::X * if near { 2. } else { 6. };
            hud.vertices.clear();
            hud.strip(|h| h.actions(&s, n, s.game.pose, true));
            let hints = letters(&hud, 640. ..720.);
            assert_eq!(hints.contains("Leftclick"), near, "{style:?} {hints}");
            assert!(near || hints.contains("Facebell"), "{hints}");
        }
    }
    Ok(())
}

#[test]
fn travel_keeps_the_objective_and_brings_help_back_on_hesitation() -> Result<()> {
    use super::super::feedback::letters;
    use cf_gameplay::flight::journey::Tick;
    let mut hud = Hud::new()?;
    let mut s = Session::default();
    s.resume_journey(Progress {
        place: Place::Street,
        fitted: true,
        ..Default::default()
    });
    let p = s.game.pose;
    let v = sightline(p.center() - Vec3::Z * 5., p.center());
    for _ in 0..2 {
        let mut tick = Tick::default();
        tick.flight.recall = true;
        s.coach.observe(tick, 0, false);
        for _ in 0..480 {
            s.coach.observe(Tick::default(), 3, false);
        }
    }
    for (idle, help) in [(0., false), (2., true)] {
        s.idle = idle;
        marked(&mut hud, &mut s, p, v)?;
        let n = s.night.as_ref().ok_or("Missing street")?;
        let d = objective(&s, n, p);
        let header = letters(&hud, 0. ..115.);
        assert!(header.contains(&d.action.replace(' ', "")), "{header}");
        assert_eq!(header.contains(&d.sub.replace(' ', "")), help, "{header}");
        assert_eq!(!letters(&hud, 640. ..720.).is_empty(), help);
    }
    Ok(())
}

#[test]
fn the_muted_rematch_uses_words_for_the_closed_and_open_beat() -> Result<()> {
    use super::super::feedback::letters;
    use cf_gameplay::flight::journey::rehearsal::outing::OutingReel;
    let mut hud = Hud::new()?;
    let reel = OutingReel::MovingSeam;
    let (mut n, mut g) = reel.start();
    let mut s = Session::default();
    s.options.guidance = crate::flight::guidance::Level::Light;
    s.options.muted = true;
    s.options.steady = true;
    let mut seen = [false; 2];
    for i in 0..reel.ticks() {
        let (input, invite) = reel.input(i, &n, &g);
        n.step(&mut g, input, invite);
        if n.hall.act != Act::Braced || !n.hall.keeper.aligned {
            continue;
        }
        let open = n.hall.stitch_ready;
        hud.vertices.clear();
        hud.marks(&s, &n, g.pose, false);
        let headline = letters(&hud, 18. ..52.);
        let expected = if open { "3/3Recall" } else { "3/3Wait" };
        assert!(headline.contains(expected), "{i}: {headline}");
        assert!(hud.vertices.iter().any(|v| {
            (53. ..96.).contains(&((1. - v.p[1]) * hud.size.y * 0.5))
                && v.edge[3] != 0
                && v.rgba[..3] == (if open { JADE } else { GOLD }).to_be_bytes()[1..]
        }));
        seen[usize::from(open)] = true;
    }
    assert_eq!(seen, [true; 2]);
    Ok(())
}

#[test]
fn the_arrow_and_focus_share_the_goal_through_the_pivot() -> Result<()> {
    let mut hud = Hud::new()?;
    let mut s = square();
    let o = ox(&mut s)?;
    o.phase = Phase::Pivot;
    let ahead = o.sweep_point(0.18);
    let start = o.sweep_point(0.);
    // Stand between the two points and look across the arc. One lies
    // off the left edge and the other off the right.
    let along = (ahead - start).with_y(0.).normalize_or_zero();
    s.game.pose.feet = start.lerp(ahead, 0.5).with_y(0.);
    let p = s.game.pose;
    let eye = p.center() + Vec3::Y;
    let v = View {
        eye,
        aim: eye + Vec3::Y.cross(along),
        fov: 1.,
        aspect: 4. / 3.,
    };
    let n = s.night.as_ref().ok_or("Missing square")?;
    assert_eq!(plan(&s, n, p).goal.at, Some(ahead));
    assert_eq!(s.focus_point(), Some(ahead));
    let pins = [ahead, start].map(|to| hud.bearing_position(super::super::toward_chime(v, p, to)));
    assert!(pins[0].distance(pins[1]) > 48., "{pins:?}");
    assert!(arrow(&mut hud, &s, p, v, ahead)?);
    assert!(!arrow(&mut hud, &s, p, v, start)?);
    Ok(())
}

// A closing pass inside the buffer, not yet in reach, with the mask on screen.
fn buffered_strike() -> Result<(Session, Pose, View)> {
    use cf_gameplay::flight::ceremony::REACH;
    let mut s = square();
    let o = ox(&mut s)?;
    o.loose = 0.9;
    let at = o.target() - Vec3::Y * 1.16;
    s.game.pose = Pose {
        feet: at + Vec3::X * (REACH + 0.21),
        velocity: Vec3::NEG_X * 12.,
        ..s.game.pose
    };
    let p = s.game.pose;
    let v = sightline(p.center(), p.center() + vec3(0., 1.2, 5.));
    Ok((s, p, v))
}

#[test]
fn a_loose_bell_shows_one_strike_signal_at_each_level() -> Result<()> {
    use super::super::feedback::letters;
    use crate::flight::guidance::{
        Level,
        lens::{Strike, strike},
    };
    let mut hud = Hud::new()?;
    let (mut s, p, v) = buffered_strike()?;
    assert_eq!(strike(&s), Some(Strike::Ready));
    let lens = |hud: &Hud| {
        hud.vertices
            .iter()
            .filter(|ink| {
                let at = vec2(ink.p[0], ink.p[1]) * hud.size * 0.5;
                at.length() < 22. && ink.rgba[..3] == super::super::paper::CORAL.to_be_bytes()[1..]
            })
            .count()
    };
    for (level, words) in [(Level::Full, 1), (Level::Light, 0), (Level::Off, 0)] {
        s.options.guidance = level;
        hud.draw(&s, p, v, true, false);
        let all = letters(&hud, 0. ..720.);
        // The title keeps the approach. The word at the mask is the only text.
        assert_eq!(all.matches("Strike").count(), words, "{level:?}: {all}");
        assert!(letters(&hud, 0. ..115.).contains("loosebell") || level != Level::Full);
        assert_eq!(lens(&hud) > 0, level.marks(), "{level:?}");
    }
    Ok(())
}

#[test]
fn the_rescue_meter_keeps_one_coral_whether_or_not_a_strike_is_open() -> Result<()> {
    let mut hud = Hud::new()?;
    let (mut s, p, v) = buffered_strike()?;
    let meter = |hud: &Hud| {
        hud.vertices
            .iter()
            .filter(|ink| {
                let at = vec2(1. + ink.p[0], 1. - ink.p[1]) * 0.5 * hud.size;
                (36. ..240.).contains(&at.x) && (114. ..124.).contains(&at.y)
            })
            .map(|ink| [ink.rgba[0], ink.rgba[1], ink.rgba[2]])
            .collect::<Vec<_>>()
    };
    hud.draw(&s, p, v, true, false);
    let open = meter(&hud);
    s.game.pose.velocity = -s.game.pose.velocity;
    assert!(crate::flight::guidance::lens::strike(&s).is_none());
    hud.draw(&s, s.game.pose, v, true, false);
    let closed = meter(&hud);
    let coral = super::super::paper::CORAL.to_be_bytes();
    assert!(open.contains(&[coral[1], coral[2], coral[3]]), "{open:?}");
    assert_eq!(open, closed);
    Ok(())
}

#[test]
fn the_goal_stays_readable_muted_still_and_without_particles() -> Result<()> {
    use crate::flight::guidance::Level;
    let mut hud = Hud::new()?;
    let mut s = Session::default();
    s.resume_journey(Progress {
        place: Place::Street,
        fitted: true,
        through: true,
        ..Progress::default()
    });
    s.options.muted = true;
    s.options.steady = true;
    s.options.effects.particles = false;
    let p = s.game.pose;
    let n = s.night.as_ref().ok_or("Missing street")?;
    let to = plan(&s, n, p).goal.at.ok_or("Missing goal")?;
    // Facing away, the one arrow still points home at Full and Light.
    let away = sightline(p.center(), p.center() + (to - p.center()).with_y(0.) * 0.5);
    for level in Level::ALL {
        s.options.guidance = level;
        assert_eq!(
            arrow(&mut hud, &s, p, away, to)?,
            level.marks(),
            "{level:?}"
        );
        // The objective title stays at every level.
        let title = plan(&s, n, p).direction.action.replace(' ', "");
        hud.vertices.clear();
        hud.journey(&s, n, p, away, true);
        assert!(super::super::feedback::letters(&hud, 0. ..115.).contains(&title));
    }
    Ok(())
}

#[test]
fn a_live_strike_quiets_the_sub_line_instead_of_asking_to_watch_for_it() -> Result<()> {
    use super::super::feedback::letters;
    use crate::flight::guidance::lens::{Strike, strike};
    let mut hud = Hud::new()?;
    let (mut s, p, v) = buffered_strike()?;
    let n = s.night.as_ref().ok_or("Missing square")?;
    for stage in [Strike::Ready, Strike::Reach] {
        if stage == Strike::Reach {
            s.game.pose.feet.x -= 0.24;
        }
        assert_eq!(strike(&s), Some(stage));
        let n = s.night.as_ref().ok_or("Missing square")?;
        let d = objective(&s, n, s.game.pose);
        assert_eq!((d.action, d.sub), ("Catch the loose bell", ""));
        hud.draw(&s, s.game.pose, v, true, false);
        let header = letters(&hud, 0. ..115.);
        assert!(header.contains("Catchtheloosebell"), "{header}");
        assert!(
            !header.contains("coral") && !header.contains("Strike"),
            "{header}"
        );
    }
    // Leaving the bell closes the signal and the approach words return.
    let _ = (n, p);
    s.game.pose.velocity = -s.game.pose.velocity;
    s.game.pose.feet.x += 0.24;
    assert_eq!(strike(&s), None);
    let n = s.night.as_ref().ok_or("Missing square")?;
    let d = objective(&s, n, s.game.pose);
    assert!(
        d.action != "Catch the loose bell" && !d.sub.is_empty(),
        "{}",
        d.action
    );
    Ok(())
}
