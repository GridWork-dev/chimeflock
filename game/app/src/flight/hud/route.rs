//! Both ticks use lift after the steering dead zone. The white one follows
//! the visible mouse preview, independent of the pitch offset from Focus.
use super::{DARK, GOLD, Hud, Pose, Session, View, WHITE};
use cf_gameplay::flight::{HOOP_RADIUS, cruising_lift};
use glam::{Vec2, Vec3, vec2};

impl Hud {
    pub(super) fn bearing_position(&self, dir: Vec2) -> Vec2 {
        self.size * (Vec2::splat(0.5) + dir * vec2(0.416, 0.283))
    }

    pub(super) fn opening(&mut self, s: &Session, v: View, p: Pose, target: Vec3) {
        let delta = target - p.center();
        let horizontal = delta.with_y(0.);
        let range = horizontal.length();
        let projection = v.project(target);
        let visible = projection.is_some_and(|q| q.min_element() > 0.06 && q.max_element() < 0.94);
        if !visible {
            self.bearing(v, p, target);
        }
        // Never suggest a dive through the ground or a climb behind
        // the pilot. The turn arrow alone brings that opening back.
        let rise = delta.y.atan2(range.max(0.5));
        if delta.y.abs() < 1.15
            || rise.abs() < 0.11
            || range < 1.
            || horizontal.dot(v.aim - v.eye) < 0.
        {
            if visible {
                self.guide(v, p, target, true);
            }
            return;
        }
        let Some(uv) = projection else { return };
        let strength = s.fade(p).route;
        if strength <= 0. {
            return;
        }
        let label = if rise > 0. { "Climb" } else { "Dive" };
        let words = s.options.guidance.words() && strength > 0.48;
        let gauge = s.mouse_aim();
        let width =
            36. + if words {
                self.width(label, 16., false) + 6.
            } else {
                0.
            } + if gauge { 22. } else { 0. };
        let span = vec2(width, 34.);
        let center = uv * self.size;
        let side = (v.aim - v.eye).cross(Vec3::Y).normalize_or_zero();
        let radius = [side, Vec3::Y, -Vec3::Y]
            .into_iter()
            .filter_map(|axis| v.project(target + axis * HOOP_RADIUS))
            .map(|rim| ((rim - uv) * self.size).length())
            .fold(30., f32::max);
        // Keep the cue clear of the scoring hole, the mask and reticle.
        // Never cover the objective, the clocks or the notice strip.
        let clearance = radius * 1.27 + 14.;
        let right = center.x + clearance;
        let left = center.x - clearance - width;
        let mid = self.size.x * 0.5;
        let at = if !visible {
            // Inset along the bearing so the cue follows the same edge
            // and crosses directly overhead without switching sides.
            let dir = super::toward_chime(v, p, target);
            self.bearing_position(dir) - dir * (span * 0.5 + 28.) - span * 0.5
        } else if right + width <= self.size.x - 26.
            && (left < 26. || right > mid + 54. || right + width < mid - 54.)
        {
            vec2(right, center.y - 17.)
        } else if left >= 26. {
            vec2(left, center.y - 17.)
        } else {
            // Already crossing. A chip inside the hoop would cover the approach.
            return;
        };
        let at = at.clamp(vec2(26., 151.), self.size - vec2(width + 26., 174.));
        let first = self.vertices.len();
        self.framed(at, span, DARK, 0.94, 0x977041, 1.1);
        let base = at + vec2(18., 17.);
        for side in [-1., 1.] {
            let dy = rise.signum();
            self.stroke(
                base + vec2(side * 6., 3. * dy),
                base - Vec2::Y * 4. * dy,
                2.5,
                GOLD,
            );
        }
        if words {
            self.text(label, at + vec2(32., 22.5), 16., WHITE, false);
        }
        if gauge {
            let axis = at + vec2(width - 17., 17.);
            self.stroke(axis - Vec2::Y * 9., axis + Vec2::Y * 9., 1.4, 0x728187);
            // Give a shallow climb and a level line distinct marks at 1x.
            let tick = |lift: f32| axis - Vec2::Y * lift.signum() * lift.abs().sqrt() * 9.;
            let mark = tick(cruising_lift(delta.y / range));
            let aim = tick(s.aim_lift);
            self.stroke(mark - Vec2::X * 6., mark, 2.8, GOLD);
            self.stroke(aim, aim + Vec2::X * 6., 2.8, WHITE);
        }
        for ink in &mut self.vertices[first..] {
            ink.rgba[3] = (f32::from(ink.rgba[3]) * (0.42 + strength * 0.58)) as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::hud::{Result, feedback::letters};
    use cf_gameplay::flight::journey::Place;

    #[test]
    fn the_slope_is_suggested_without_covering_the_opening_or_steering() -> Result<()> {
        let mut hud = Hud::new()?;
        hud.size = vec2(960., 720.);
        let mut s = Session::default();
        s.start_run(Place::Street);
        let p = s.game.pose;
        let pitch = s.camera.elevation;
        for (y, label) in [(6., "Climb"), (-6., "Dive")] {
            let target = p.center() + glam::vec3(0., y, -10.);
            let view = View {
                eye: p.center() + Vec3::Z * 4.,
                aim: target,
                aspect: 4. / 3.,
                fov: 55f32.to_radians(),
            };
            hud.vertices.clear();
            hud.opening(&s, view, p, target);
            assert_eq!(letters(&hud, 0. ..720.), label);
            assert!(hud.vertices.iter().all(|v| {
                let [x, y] = v.p;
                x.abs() > 0.2 && x.abs() < 1. && y.abs() < 0.6
            }));
        }
        assert_eq!(s.camera.elevation, pitch);
        Ok(())
    }

    #[test]
    fn a_shallow_dive_needs_real_lift_and_uses_the_visible_mouse_preview() -> Result<()> {
        let mut hud = Hud::new()?;
        hud.size = vec2(960., 720.);
        let mut s = Session::default();
        s.start_run(Place::Street);
        let p = s.game.pose;
        let target = p.center() + glam::vec3(0., -2., -13.);
        let view = View {
            eye: p.center() + Vec3::Z * 4.,
            aim: target,
            aspect: 4. / 3.,
            fov: 0.94,
        };
        let mut gap = |s: &Session| -> Result<f32> {
            hud.vertices.clear();
            hud.opening(s, view, p, target);
            let ticks = hud
                .vertices
                .last_chunk::<12>()
                .ok_or("missing pitch ticks")?;
            Ok((ticks[0].p[1] - ticks[6].p[1]).abs() * hud.size.y * 0.5)
        };
        let level = crate::flight::camera::LEVEL - s.camera.elevation;
        s.mouse_look(vec2(0., level + 0.153), 0.);
        s.advance(1. / 480., 4. / 3., |_, _, _| {});
        assert_eq!(s.aim_lift, 0.);
        assert!(gap(&s)? > 3.);
        let pitch = s.camera.elevation;
        s.mouse_look(vec2(0., 0.144), 0.);
        s.advance(1. / 480., 4. / 3., |_, _, _| {});
        assert_eq!(pitch, s.camera.elevation);
        assert!(s.aim_lift < -0.15 && gap(&s)? < 0.1);
        Ok(())
    }

    #[test]
    fn an_overhead_chip_stays_with_its_arrow_across_the_center_line() -> Result<()> {
        let mut hud = Hud::new()?;
        hud.size = vec2(960., 720.);
        let mut s = Session::default();
        s.start_run(Place::Street);
        let p = s.game.pose;
        let view = View {
            eye: p.center() + Vec3::Z * 4.,
            aim: p.center(),
            aspect: 4. / 3.,
            fov: 0.94,
        };
        for (dx, dy) in [(0.1, 12.), (0.1, -12.), (20., 5.)] {
            for sign in [-1., 1.] {
                let target = p.center() + glam::vec3(sign * dx, dy, -10.);
                hud.vertices.clear();
                hud.opening(&s, view, p, target);
                let chip = hud
                    .vertices
                    .chunks_exact(6)
                    .find(|q| q[0].edge[3] > 1)
                    .ok_or("missing chip")?;
                let center = (Vec2::from(chip[0].p) + Vec2::from(chip[4].p)) * 0.25;
                assert!(center.x * sign >= 0., "cue on opposite side: {center}");
                if dx < 1. {
                    assert!(center.x.abs() < 0.01 && center.y * dy.signum() > 0.1);
                }
            }
        }
        Ok(())
    }

    #[test]
    fn a_controller_retry_keeps_learned_help_and_the_frozen_view_respects_it() -> Result<()> {
        use winit::keyboard::KeyCode as Key;
        for pad in [true, false] {
            let mut s = Session::default();
            s.pad = pad;
            s.start_run(Place::Street);
            s.prior_best = Some(680);
            if pad {
                use crate::flight::input::Action;
                s.queue(Action::Axis(gilrs::Axis::LeftStickY, 1.), 0.);
            } else {
                s.key(Key::KeyW, true);
            }
            s.advance(1. / 60., 4. / 3., |_, _, _| {});
            assert_eq!(s.idle, 0.);
            let learned = s.world().route_help;
            assert!((learned - 0.36).abs() < 0.001, "pad={pad}: {learned}");
            #[cfg(feature = "dev-viewer")]
            {
                use crate::flight::inspect::Subject;
                s.key(Key::KeyI, true);
                assert_eq!(s.inspect.as_ref().map(|i| i.subject), Some(Subject::Moment));
                assert_eq!(s.world().route_help, learned);
                for subject in [Subject::RoofRun, Subject::RainGallery, Subject::WindCarp] {
                    s.inspect.as_mut().ok_or("missing study")?.select(subject);
                    assert!(s.world().route_help > 0.);
                    s.options.guidance = crate::flight::guidance::Level::Off;
                    assert_eq!(s.world().route_help, 0., "{subject:?}");
                    s.options.guidance = crate::flight::guidance::Level::Full;
                }
            }
        }
        Ok(())
    }

    #[test]
    fn a_familiar_route_gets_full_help_after_focus_then_fades_again() {
        let mut s = Session::default();
        s.start_run(Place::Canal);
        s.prior_best = Some(620);
        s.idle = 0.;
        let quiet = s.fade(s.game.pose).route;
        assert!((0.3..0.45).contains(&quiet));
        s.coach.route_step(false, true);
        assert_eq!(s.fade(s.game.pose).route, 1.);
        for _ in 0..300 {
            s.coach.route_step(false, false);
        }
        assert_eq!(s.fade(s.game.pose).route, quiet);
        s.coach.route_step(true, false);
        assert_eq!(s.fade(s.game.pose).route, 1.);
        s.options.guidance = crate::flight::guidance::Level::Off;
        assert_eq!(s.fade(s.game.pose).route, 0.);
    }
}
