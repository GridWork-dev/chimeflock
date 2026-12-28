//! A fixed point on the lens. The two wings indicate lift, coral wings
//! carry the one strike signal and a second pair only opens on a scored
//! contact. The charge gauge below is the only indicator of draw.
use super::{
    Answer, DARK, GOLD, Hud, Pose, Session, WHITE,
    paper::{CORAL, JADE},
};
use crate::flight::guidance::lens::{Strike, strike};
use glam::{Vec2, vec2};

const PULSE: f32 = 0.32;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Mark {
    Aim,
    Strike(Strike),
    Ring,
    Stop,
}

/// Draw from the result of the simulation. A click, a prediction, a loose
/// bell out of reach or a lens passing over a target cannot confirm a hit.
fn feedback(s: &Session, p: Pose) -> Option<(Mark, f32)> {
    let lag = (s.game.pose.time - p.time).clamp(0., cf_gameplay::flight::DT);
    // A timed route keeps a Journey for the underlying street scenery.
    if let Some(r) = &s.run {
        return (r.flash() > 0.).then_some((Mark::Ring, ((1. - r.flash()) * 0.45 - lag).max(0.)));
    }
    if let Some(n) = &s.night {
        if let Some(o) = &n.ox {
            // A buffered tap and the physical reach are two stages of
            // the same coral wings, read from the live pose even on a
            // redraw interpolated from the preceding tick.
            if let Some(stage) = strike(s) {
                return Some((Mark::Strike(stage), 0.));
            }
            let stop = o.interrupt_age();
            let ring = o.ring_age();
            if stop <= ring && stop < PULSE + lag {
                return Some((Mark::Stop, (stop - lag).max(0.)));
            }
            return Some((Mark::Ring, (ring - lag).max(0.)));
        }
        if n.progress.place != cf_gameplay::flight::journey::Place::Street {
            return None;
        }
        let hit = n.street.shell.or(n.street.jade)?;
        return Some((Mark::Ring, (n.age - hit - lag).max(0.)));
    }
    if let Some(d) = &s.practice {
        if let Some(stage) = strike(s) {
            return Some((Mark::Strike(stage), 0.));
        }
        let contact = d.effects.ring_time()?;
        return Some(if d.drill.answer == Answer::Interrupt {
            (Mark::Stop, (d.drill.time - lag).max(0.))
        } else {
            (Mark::Ring, (p.time - contact).max(0.))
        });
    }
    s.game.last_chime?;
    Some((Mark::Ring, (1. - s.game.resonance - lag).max(0.)))
}

impl Hud {
    pub(super) fn focus(&mut self, s: &Session, p: Pose) {
        if s.hidden
            || !s.options.guidance.marks()
            || s.title
            || s.viewing()
            || s.comparison_done()
            || s.night
                .as_ref()
                .is_some_and(|n| n.in_bow() || n.broken() || n.ending > 1.5)
        {
            return;
        }
        // The closing card stands where the gauge would open.
        if s.gesture.charging() && !s.night.as_ref().is_some_and(super::night::closing) {
            self.charge_wings(s.gesture.wind);
        }
        let pilot = s.mouse_aim() && (s.gesture.charging() || s.game.slipping() || p.scatter > 0.1);
        let (mark, age) = match feedback(s, p) {
            Some((result, t)) if t < PULSE => (result, t),
            _ if pilot => (Mark::Aim, 0.),
            _ => return,
        };
        let at = self.size * 0.5;
        let t = age / PULSE;
        let active = matches!(mark, Mark::Ring | Mark::Stop);
        let (ink, alpha) = match mark {
            Mark::Aim => (WHITE, 0.9),
            // Both stages stay opaque over the dark keyline. Coral against
            // that keyline measures at least 8.2:1 on red, gold, lantern
            // and ivory backgrounds. The stage reads from the shape alone.
            Mark::Strike(Strike::Ready) => (CORAL, 1.),
            Mark::Strike(Strike::Reach) => (CORAL, 1.),
            Mark::Ring => (GOLD, 1. - t.powi(3)),
            Mark::Stop => (JADE, 1. - t.powi(3)),
        };
        // The core is fixed, including while the camera clears a wall.
        // A dark keyline keeps the point visible on both bronze and sky.
        let core = if pilot { 1. } else { alpha };
        self.diamond(at, 3.85, DARK, 0.96 * core);
        self.diamond(at, 2.2, WHITE, core);

        // Mirror the two folds of the paper collar. Draw closes the gap.
        // The side tips lift in a climb and trail below the point in a dive.
        let flare = if s.options.steady {
            0.
        } else {
            1. - (1. - t).powi(3)
        };
        let gap = if active { 4.4 + flare * 4.6 } else { 6.8 };
        let length = match mark {
            _ if active => 10. - 4. * flare,
            Mark::Strike(Strike::Ready) => 4.2,
            _ => 5.6,
        };
        // A buffered strike folds the coral wings halfway. They open fully
        // once the sleeve is in reach, so the stage survives grayscale.
        let angle = match mark {
            Mark::Aim => -0.06 - s.aim_lift * 0.80,
            Mark::Strike(Strike::Ready) => 0.34,
            Mark::Strike(Strike::Reach) => 0.68,
            Mark::Ring => -0.78,
            Mark::Stop => 0.,
        };
        let axis = Vec2::from_angle(angle);
        let width = if active { 2.2 } else { 1.46 };
        // Coral meets red cloth at only 2.9:1, so the strike wings stand
        // on a wider dark backing with a soft halo. Folded and open then
        // keep their outline in motion as well as in a still.
        let backing: &[(f32, u32, f32)] = match mark {
            Mark::Strike(_) => &[(3., DARK, 0.5), (1.9, DARK, 1.), (0., ink, 1.)],
            _ => &[(1.36, DARK, 1.), (0., ink, 1.)],
        };
        for side in [-1., 1.] {
            for sign in [-1., 1.] {
                if sign > 0. && !active {
                    continue;
                }
                let dir = match mark {
                    Mark::Stop if sign > 0. => vec2(0., side),
                    _ => axis * vec2(side, -sign),
                };
                let mid = at + dir * (gap + length * 0.36);
                let start = at + dir * gap;
                let end = at + dir * (gap + length);
                for &(extra, tone, share) in backing {
                    let n = dir.perp() * (width + extra);
                    self.fold(
                        [start - dir * extra, mid + n, end + dir * extra, mid - n],
                        [tone; 2],
                        alpha * share,
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::{Result, gesture::Style};
    use cf_gameplay::flight::HZ;
    use winit::keyboard::KeyCode as Key;

    // Count only solid paper inside 22 virtual pixels of the optical
    // axis. This uses the actual draw path, including all early returns.
    fn center(hud: &mut Hud, s: &mut Session, ratio: f32, ink: u32) -> usize {
        let (p, v) = s.advance(0., ratio, |_, _, _| {});
        hud.draw(s, p, v, true, false);
        hud.vertices
            .iter()
            .filter(|vert| {
                let delta = Vec2::from_array(vert.p) * hud.size * 0.5;
                delta.length() < 22.
                    && vert.rgba[..3] == ink.to_be_bytes()[1..]
                    && vert.rgba[3] > 64
            })
            .count()
    }

    #[test]
    fn the_center_holds_on_the_lens_without_prompts_and_hides_with_guides() -> Result<()> {
        let mut h = Hud::new()?;
        let mut s = Session::default();
        s.options.guidance = crate::flight::guidance::Level::Light;
        assert_eq!(center(&mut h, &mut s, 1.6, WHITE), 0);
        s.key(Key::ShiftLeft, true);
        for _ in 0..42 {
            s.advance(1. / f64::from(HZ), 1.6, |_, _, _| {});
        }
        assert!(s.gesture.charging());
        assert!(center(&mut h, &mut s, 1.6, WHITE) >= 6);
        s.key(Key::ShiftLeft, false);
        for ratio in [4. / 3., 16. / 9., 2.4] {
            s.mouse_look(vec2(0.226, -0.24), 0.);
            s.advance(0.03, ratio, |_, _, _| {});
            assert!(center(&mut h, &mut s, ratio, WHITE) >= 6);
            let tip = vec2(0., -2.2);
            assert!(
                h.vertices
                    .iter()
                    .any(
                        |v| (Vec2::from_array(v.p) * h.size * vec2(0.5, -0.5)).distance(tip) < 0.01
                    )
            );
        }
        s.options.guidance = crate::flight::guidance::Level::Off;
        assert_eq!(center(&mut h, &mut s, 1.6, WHITE), 0);
        s.options.guidance = crate::flight::guidance::Level::Light;
        s.hidden = true;
        assert_eq!(center(&mut h, &mut s, 1.6, WHITE), 0);
        s.hidden = false;
        s.records.free_look = true;
        assert_eq!(center(&mut h, &mut s, 1.6, WHITE), 0);
        Ok(())
    }

    #[test]
    fn wings_read_the_next_input_while_winding_even_between_steps() -> Result<()> {
        let mut h = Hud::new()?;
        for rate in [30, 60, 120, 144, 240] {
            for invert in [false, true] {
                for tilt in [-0.86, 0., 0.86] {
                    let mut s = Session::default();
                    s.options.invert = invert;
                    s.key(Key::ShiftLeft, true);
                    s.advance(0.02, 1.6, |_, _, _| {});
                    s.mouse_look(vec2(0., if invert { -tilt } else { tilt }), 0.);
                    let (p, _) = s.advance(1. / f64::from(rate), 1.6, |_, _, _| {});
                    assert!(s.gesture.charging() && s.game.grounded());
                    h.vertices.clear();
                    h.focus(&s, p);
                    // The charge gauge below the lens is also ivory.
                    let tip = h
                        .vertices
                        .iter()
                        .filter(|v| v.rgba[..3] == WHITE.to_be_bytes()[1..])
                        .map(|v| Vec2::from_array(v.p) * h.size * vec2(0.5, -0.5))
                        .filter(|at| at.length() < 40.)
                        .max_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))
                        .ok_or("The focus disappeared during wind-up")?;
                    assert!(
                        if tilt == 0. {
                            tip.y.abs() < 1.1
                        } else {
                            tip.y * tilt > 4.
                        },
                        "{rate} Hz, tilt {tilt}, inverted {invert} gave {tip}"
                    );
                }
            }
        }
        Ok(())
    }

    #[test]
    fn no_flight_mark_over_the_ending() -> Result<()> {
        let mut h = Hud::new()?;
        let mut s = Session::default();
        s.resume_journey(Default::default());
        s.key(Key::ShiftLeft, true);
        let (p, _) = s.advance(0.05, 1.6, |_, _, _| {});
        h.focus(&s, p);
        assert!(!h.vertices.is_empty());
        h.vertices.clear();
        s.night.as_mut().ok_or("Missing journey")?.ending = 4.;
        h.focus(&s, p);
        assert!(h.vertices.is_empty());
        Ok(())
    }

    #[test]
    fn only_a_close_graze_offers_the_strike_and_it_closes_at_contact() -> Result<()> {
        let mut rehearsal = crate::flight::rehearsal::Rehearsal::default();
        let mut s = Session::default();
        let mut h = Hud::new()?;
        let (mut invited, mut rescued) = (false, false);
        for frame in 0..(18 * HZ as usize) {
            let (p, _, _) = rehearsal.step(&mut s, frame, |_, _, _| {})?;
            let d = &s.practice.as_ref().ok_or("Lost the exercise")?.drill;
            if d.answer == Answer::Loose {
                assert_eq!(
                    feedback(&s, p).is_some_and(|(m, _)| m == Mark::Strike(Strike::Reach)),
                    d.in_reach(s.game.pose)
                );
                if d.in_reach(s.game.pose) {
                    assert!(center(&mut h, &mut s, 1.6, CORAL) >= 12);
                    invited = true;
                }
            } else if d.answer == Answer::Rescue && !rescued {
                assert_eq!(center(&mut h, &mut s, 1.6, CORAL), 0);
                assert!(center(&mut h, &mut s, 1.6, GOLD) >= 12);
                rescued = true;
            }
        }
        assert!(invited && rescued);
        Ok(())
    }

    #[test]
    fn a_buffered_invitation_is_not_proof_of_sleeve_reach() -> Result<()> {
        use cf_gameplay::flight::{
            ceremony::REACH,
            journey::{Place, Progress},
        };
        use glam::Vec3;
        let mut s = Session::default();
        s.resume_journey(Progress {
            fitted: true,
            through: true,
            place: Place::Square,
            ..Default::default()
        });
        let o = s
            .night
            .as_mut()
            .and_then(|n| n.ox.as_mut())
            .ok_or("Missing Ox")?;
        o.loose = 0.9;
        let at = o.target() - Vec3::Y * 1.16;
        let mut live = Pose {
            feet: at + Vec3::X * (REACH + 0.21),
            velocity: Vec3::NEG_X * 12.,
            ..Default::default()
        };
        assert!(o.strike_now(live) && !o.in_reach(live));
        s.game.pose = live;
        // A buffered tap folds the wings halfway. It is not proof of reach.
        let ready = Some((Mark::Strike(Strike::Ready), 0.));
        let reach = Some((Mark::Strike(Strike::Reach), 0.));
        assert_eq!(feedback(&s, live), ready);
        let previous = live;
        live.feet.x -= 0.24;
        s.game.pose = live;
        assert_eq!(feedback(&s, previous), reach);
        s.game.pose = previous;
        assert_eq!(feedback(&s, live), ready);
        // Both stages are opaque coral over a dark keyline. Only the shape
        // tells them apart, so the folded stage survives red and gold.
        let mut h = Hud::new()?;
        let mut wings = |s: &Session, p: Pose| {
            h.vertices.clear();
            h.focus(s, p);
            h.vertices
                .iter()
                .filter(|v| v.rgba[..3] == CORAL.to_be_bytes()[1..])
                .map(|v| (v.rgba[3], Vec2::from_array(v.p)))
                .collect::<Vec<_>>()
        };
        // Here `previous` is the closing pose and `live` is inside reach.
        s.game.pose = previous;
        let folded = wings(&s, previous);
        s.game.pose = live;
        let open = wings(&s, live);
        assert!(!folded.is_empty() && !open.is_empty());
        assert!(folded.iter().chain(&open).all(|(a, _)| *a == 255));
        let span = |w: &[(u8, Vec2)]| w.iter().map(|(_, p)| p.length()).fold(0., f32::max);
        assert!(
            span(&folded) < span(&open),
            "{} {}",
            span(&folded),
            span(&open)
        );
        // A solid dark backing reaches at least two pixels past the coral
        // at each stage, wider than the one-pixel keyline of other marks.
        let px = h.size * 0.5;
        let mut reach = |s: &Session, p: Pose| {
            h.vertices.clear();
            h.focus(s, p);
            let span = |ink: u32, solid: bool| {
                h.vertices
                    .iter()
                    .filter(|v| {
                        v.rgba[..3] == ink.to_be_bytes()[1..] && (!solid || v.rgba[3] == 255)
                    })
                    .map(|v| (Vec2::from_array(v.p) * px).length())
                    .fold(0., f32::max)
            };
            (
                span(DARK, true) - span(CORAL, false),
                span(DARK, false) - span(CORAL, false),
            )
        };
        for p in [previous, live] {
            s.game.pose = p;
            let (solid, halo) = reach(&s, p);
            assert!(solid >= 1.8 && halo >= 2.8, "{solid} {halo}");
        }
        Ok(())
    }

    #[test]
    fn each_timed_gate_pulses_even_with_the_street_or_canal_underneath() -> Result<()> {
        use cf_gameplay::flight::{journey::Place, lantern::rehearsal::Pilot};
        let mut h = Hud::new()?;
        for (place, expected) in [(Place::Street, 7), (Place::Canal, 8)] {
            let mut s = Session::default();
            s.start_run(place);
            let mut pilot = Pilot::default();
            let mut heard = 0;
            for _ in 0..2200 {
                let input = pilot.input(s.run.as_ref().ok_or("Lost the race")?, &s.game);
                let mut rang = false;
                s.fly_run(input, &mut |cue, _, _| {
                    rang |= cue == crate::flight::sound::Cue::Ring
                });
                if rang {
                    heard += 1;
                    assert!(
                        center(&mut h, &mut s, 1.6, GOLD) >= 12,
                        "Missing {place:?} ring {heard}"
                    );
                }
                if heard == expected {
                    break;
                }
            }
            assert_eq!(heard, expected);
        }
        Ok(())
    }

    #[test]
    fn a_miss_cannot_flash_a_hit_and_a_stop_outlasts_the_gold_ring() -> Result<()> {
        let mut h = Hud::new()?;
        for bank in [false, true] {
            let mut s = Session::default();
            s.options.guidance = crate::flight::guidance::Level::Light;
            s.options.steady = bank;
            s.options.effects.particles = false;
            s.compare(Style::Launch);
            s.key(Key::KeyW, true);
            s.key(Key::ShiftLeft, true);
            s.key(Key::ShiftLeft, false);
            s.queue(crate::flight::input::Action::Strike, 0.);
            s.advance(0.02, 1.6, |_, _, _| {});
            assert_eq!(center(&mut h, &mut s, 1.6, GOLD), 0);
            assert_eq!(center(&mut h, &mut s, 1.6, JADE), 0);
            s = Session::default();
            s.options.guidance = crate::flight::guidance::Level::Light;
            s.options.steady = bank;
            s.options.effects.particles = false;
            for t in 0..900 {
                crate::flight::rehearsal::return_line(&mut s, t, bank);
                s.advance(1. / f64::from(HZ), 1.6, |_, _, _| {});
                match t + 1 {
                    823 => assert_eq!(center(&mut h, &mut s, 1.6, GOLD), 0),
                    824 => assert!(center(&mut h, &mut s, 1.6, GOLD) >= 12),
                    834 => assert_eq!(center(&mut h, &mut s, 1.6, JADE) >= 12, bank),
                    899 => {
                        assert_eq!(center(&mut h, &mut s, 1.6, GOLD), 0);
                        assert_eq!(center(&mut h, &mut s, 1.6, JADE), 0);
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }

    #[test]
    fn a_full_draw_shows_on_the_gauge_alone_and_hides_with_guidance_off() -> Result<()> {
        use crate::flight::guidance::Level;
        let mut h = Hud::new()?;
        for level in Level::ALL {
            let mut s = Session::default();
            s.options.guidance = level;
            s.key(Key::ShiftLeft, true);
            for _ in 0..HZ as usize {
                s.advance(1. / f64::from(HZ), 1.6, |_, _, _| {});
            }
            assert!(s.gesture.charging() && s.gesture.wind >= 1.);
            // The lens keeps ivory. Only the gauge turns jade at full draw.
            assert_eq!(center(&mut h, &mut s, 1.6, JADE), 0, "{level:?}");
            let knot = vec2(0., h.size.y * 0.5 - 65.);
            let gauge = h.vertices.iter().any(|v| {
                let at = Vec2::from_array(v.p) * h.size * vec2(0.5, -0.5);
                at.distance(knot) < 12. && v.rgba[..3] == JADE.to_be_bytes()[1..]
            });
            assert_eq!(gauge, level.marks(), "{level:?}");
        }
        Ok(())
    }

    #[test]
    fn an_off_screen_goal_uses_the_one_arrow_everywhere() -> Result<()> {
        use glam::Vec3;
        let mut h = Hud::new()?;
        let p = Pose::default();
        let view = crate::flight::camera::View {
            eye: p.center() + Vec3::Z * 4.,
            aim: p.center(),
            aspect: 4. / 3.,
            fov: 1.,
        };
        let behind = p.center() + Vec3::new(3., 0., 12.);
        h.guide(view, p, behind, false);
        let pin = h.vertices.clone();
        h.vertices.clear();
        h.bearing(view, p, behind);
        assert!(!pin.is_empty());
        assert!(bytemuck::cast_slice::<_, u8>(&pin) == bytemuck::cast_slice::<_, u8>(&h.vertices));
        Ok(())
    }
}
