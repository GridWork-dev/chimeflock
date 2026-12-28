//! Time-critical inputs stay close to the mask. The edge of the screen
//! carries the running lesson and an off-camera answer remains visible.
use super::{
    DARK, GOLD, H, Hud, SOFT, Session, View, WHITE,
    paper::{CORAL, JADE},
};
use cf_gameplay::flight::{
    Pose,
    ceremony::{Ceremony, Phase},
};
use glam::{Vec2, vec2};

impl Hud {
    fn quill(&mut self, root: Vec2, tip: Vec2, ink: u32, a: f32) {
        let q = root.lerp(tip, 0.32);
        let wing = (tip - root).perp().normalize_or_zero() * 3.8;
        let v = |p, c| self.vertex(p, vec2(1., H as f32 - 2.), c, a);
        self.vertices.extend_from_slice(&[
            v(root, ink),
            v(q + wing, ink),
            v(tip, ink),
            v(root, WHITE),
            v(q - wing * 0.65, ink),
            v(tip, WHITE),
        ]);
    }

    pub(super) fn timing_word(&mut self, at: Vec2, key: &str, word: &str, c: u32) {
        let key_width = self.width(key, 16., false);
        let span = (key_width + 22. + self.width(word, 16., false)) * 0.5;
        let edge = span + 56.;
        let mut center = vec2(
            at.x.clamp(edge, self.size.x - edge),
            (at.y + 87.).clamp(190., self.size.y - 147.),
        );
        // On a steep bank the projected mask can reach the lower clamp
        // or pass above the aim point. Keep both silhouettes visible.
        if (center.y - at.y).abs() < 58. {
            // Keep the bottom line reserved for Strike just past a bell.
            // Offset the binding sideways instead of covering the mask.
            let offset = edge + 42.;
            center.x = if at.x + offset + edge <= self.size.x {
                at.x + offset
            } else {
                at.x - offset
            };
        }
        let lens = self.size * 0.5;
        if (center.x - lens.x).abs() < edge + 22. && (center.y - lens.y).abs() < 44. {
            center.y = lens.y + 44.;
        }
        let h = span + 14.;
        self.framed(center - vec2(h, 17.), vec2(h * 2., 34.), DARK, 0.96, c, 1.);
        for side in [-1., 1.] {
            let joint = center + Vec2::X * h * side;
            self.diamond(joint, 7., DARK, 0.97);
            self.diamond(joint, 4., c, 1.);
            for up in [-1., 1.] {
                self.quill(
                    joint + vec2(9. * side, 0.),
                    joint + vec2(33. * side, 10. * up),
                    c,
                    0.96,
                );
            }
        }
        let start = center + vec2(-span, 5.);
        self.text(key, start, 16., c, false);
        self.diamond(start + vec2(key_width + 11., -5.), 2.4, c, 0.65);
        self.text(word, start + vec2(key_width + 22., 0.), 16., WHITE, false);
    }

    // The meter on the left and the contact fan at the mask. The binding
    // beside the mask comes from the prompt decision in guidance.
    pub(super) fn exchange(&mut self, s: &Session, o: &Ceremony, p: Pose, v: View) {
        let loose = o.loose > 0.;
        if (o.active() && !o.answered) || o.phase == Phase::Pivot {
            let y = if s.options.guidance.words() {
                119.
            } else {
                90.
            };
            let x = 37.;
            // The meter keeps time. Only the lens announces a strike.
            let (fraction, color) = if loose {
                (o.rescue_fraction(), CORAL)
            } else if o.phase == Phase::Pivot {
                (o.progress(), if o.interrupted { JADE } else { GOLD })
            } else if o.release_now() {
                (1. - o.progress(), JADE)
            } else {
                (1. - o.progress(), GOLD)
            };
            let width = 190.;
            let value = fraction.clamp(0., 1.) * width;
            self.box_at(x, y - 1., width, 2., SOFT, 0.32);
            self.box_at(x, y - 1., value, 2., color, 1.);
            self.diamond(vec2(x + value, y), 4.3, color, 1.);
            if o.phase == Phase::Pivot {
                self.diamond(vec2(x + width, y), 5., color, 0.92);
                self.diamond(vec2(x + width, y), 3., DARK, 1.);
            }
        }
        let Some(uv) = v
            .project(p.center())
            .filter(|q| q.min_element() >= 0. && q.max_element() <= 1.)
        else {
            return;
        };
        if s.options.effects.particles && !s.options.steady {
            let lag = (s.game.pose.time - p.time).clamp(0., cf_gameplay::flight::DT);
            self.bell_impact(o, p, v, uv, lag);
        }
    }

    fn bell_impact(&mut self, o: &Ceremony, p: Pose, v: View, uv: Vec2, lag: f32) {
        let Some(hit) = o.last else {
            return;
        };
        // Let the later stop replace the ring instead of running two
        // fans through one another. Match the interpolated focus mark.
        let (ring_age, stop_age) = (o.ring_age(), o.interrupt_age());
        let t = (ring_age.min(stop_age) - lag).max(0.) / 0.42;
        if t >= 1. {
            return;
        }
        let at = uv * self.size;
        // The shoulder is local to the yoke. Open the fan on the side
        // where the contact actually appeared, even looking back at it.
        let side = v
            .project(hit.target)
            .map_or_else(
                || {
                    (v.aim - v.eye)
                        .cross(glam::Vec3::Y)
                        .dot(hit.target - p.center())
                },
                |target| target.x - uv.x,
            )
            .signum();
        let amplitude = 1. - t * t;
        let spread = 1. - (1. - t).powi(3);
        let mut cut = |a: Vec2, b: Vec2, color| {
            // Fade each stroke before it touches the cross on the lens.
            // The camera can put the mask on either side of that point.
            let lens = self.size * 0.5;
            let ray = b - a;
            let u = ((lens - a).dot(ray) / ray.length_squared().max(0.01)).clamp(0., 1.);
            let gap = lens.distance(a + ray * u);
            let alpha = ((gap - 28.) / 14.).clamp(0., 1.) * amplitude;
            if alpha > 0.01 && a.y.min(b.y) > 156. && a.y.max(b.y) < self.size.y - 116. {
                self.quill(a, b, color, alpha * 0.94);
            }
        };
        if stop_age <= ring_age {
            // Two short jade folds close in on the final arrival.
            for hand in [-1., 1.] {
                let pin = at + vec2(hand * (96. - 42. * spread), 0.);
                for up in [-1., 1.] {
                    cut(pin + vec2(22. * hand, 19. * up) * amplitude, pin, JADE);
                }
            }
        } else if hit.group.is_none() {
            // The sleeve leaves one paired, rising cut across the fan.
            for i in [0., 1.] {
                let base = at + vec2(side * (48. + 14. * i + 39. * spread), 26. - spread * 28.);
                cut(
                    base,
                    base + vec2(side * 24., -44. + 14. * i) * amplitude,
                    CORAL,
                );
            }
        } else {
            for j in [-1_f32, 0., 1.] {
                let a = j * 0.32;
                let d = vec2(a.cos() * side, a.sin());
                let base = at + d * (47. + 62. * spread + j * 3.);
                cut(base, base + d * (38. - 14. * j.abs()) * amplitude, GOLD);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::{Result, folio};
    use cf_gameplay::flight::ceremony::Contact;
    use glam::Vec3;

    #[test]
    fn the_binding_stays_clear_of_the_reticle_and_mask_on_a_steep_bank() -> Result<()> {
        let mut hud = Hud::new()?;
        for ratio in [1., 4. / 3., 21. / 9.] {
            hud.size = folio::extent(ratio);
            for y in (0..hud.size.y as u16).step_by(5) {
                let mask = vec2(hud.size.x * 0.5, f32::from(y));
                hud.vertices.clear();
                hud.timing_word(mask, "Left click / J", "Meet step", JADE);
                let center_y = (1. - hud.vertices[0].p[1]) * 0.5 * hud.size.y + 16.;
                assert!((center_y - hud.size.y * 0.5).abs() > 39.);
                assert!(
                    (center_y - mask.y).abs() > 51.
                        || hud.vertices.iter().all(|v| {
                            let x = (1. + v.p[0]) * 0.5 * hud.size.x;
                            (x - mask.x).abs() > 39. && (0. ..=hud.size.x).contains(&x)
                        })
                );
            }
        }
        Ok(())
    }

    #[test]
    fn a_rescue_cuts_across_the_fan_without_painting_over_the_reticle() -> Result<()> {
        let mut hud = Hud::new()?;
        let mut s = Session::default();
        s.options.steady = false;
        s.options.effects.particles = true;
        let p = s.game.pose;
        let mut c = Ceremony::default();
        c.answered = true;
        let mut shape = |group, offset| {
            let aim = p.center() + Vec3::X * offset;
            let v = View {
                aim,
                eye: aim + Vec3::Z * 5.,
                fov: 1.,
                aspect: 16. / 9.,
            };
            c.last = Some(Contact {
                target: p.center() + Vec3::X,
                at: p.center(),
                group,
                exposed: false,
                side: 1.,
                tick: 0,
            });
            hud.vertices.clear();
            hud.exchange(&s, &c, p, v);
            hud.vertices
                .iter()
                .map(|v| Vec2::from(v.p) * hud.size * 0.5)
                .collect::<Vec<_>>()
        };
        let fan = shape(Some(1), 0.);
        let cut = shape(None, 0.);
        assert!(!fan.is_empty() && !cut.is_empty() && fan != cut);
        for offset in [0.28, 0.39, 0.58] {
            for action in [None, Some(1)] {
                assert!(shape(action, offset).iter().all(|p| p.length() > 23.));
            }
        }
        Ok(())
    }
}
