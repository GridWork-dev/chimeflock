//! Test fractional coverage on the live caption pipeline. At 680 x 420 the
//! small left edge can fall entirely between two pixel centres and vanish.
use super::{Frame, Result, Session, Sheet};
use glam::{Vec2, vec2};

impl Sheet {
    pub(super) fn check_controls(&mut self) -> Result<()> {
        let mut s = Session::welcome(Default::default(), None);
        let original = (
            self.output.texture().width(),
            self.output.texture().height(),
        );
        for (w, h) in [
            (680, 420),
            (1360, 840),
            (960, 720),
            (1680, 720),
            (2880, 1800),
        ] {
            self.resize(w, h);
            let (p, v) = s.advance(0., w as f32 / h as f32, |_, _, _| {});
            self.render(&s, p, v);
            let size = self.hud.extent();
            let scale = h as f32 / size.y;
            let at = vec2(46., 144.);
            let span = vec2(430., 52.);
            // Isolate the actual button shape against a known backing.
            self.hud.vertices.clear();
            self.hud.framed(Vec2::ZERO, size, 0, 1., 0, 0.);
            // Green measures total coverage. Only the fine rim adds red.
            self.hud.framed(at, span, 0x00ff00, 1., 0xffff00, 1.);
            // A keycap with no border must have no red halo. A diagonal
            // passing through pixel centres must be as solid as a rule.
            let cap = vec2(52., 230.);
            self.hud
                .framed(cap, vec2(42., 25.), 0x00ff00, 1., 0xff0000, 0.);
            let start = (vec2(160., 236.) * scale).floor() + Vec2::splat(0.5);
            self.hud.stroke(
                start / scale,
                start / scale + Vec2::splat(46.),
                2.,
                0xffffff,
            );
            // Sweep the thin stem of a control label through a full pixel.
            // At the 1x minimum each tap covers several font texels.
            let stem = |i: u32| {
                let dx = i as f32 * 0.125;
                (vec2(230. + 25. * i as f32, 266.) * scale).floor() + vec2(dx, 0.)
            };
            for i in 0..8 {
                self.hud.text("I", stem(i) / scale, 15., 0xffffff, false);
            }
            self.renderer.frame(
                &self.gpu,
                self.output.destination(),
                Frame::new(s.world(), p, v, &self.moving, &self.hud),
            );
            let pixels = self.pixels()?;
            let sample = |pos: Vec2, channel: usize| {
                let [x, y] = pos.as_uvec2().to_array();
                pixels[((y * w + x) * 4) as usize + channel]
            };
            let origin = at * scale;
            let limit = (at + span) * scale;
            let left = (cap + Vec2::Y * 12.) * scale;
            if sample(left + Vec2::X * (21. * scale), 1) < 250
                || (-2..=2).any(|dx| sample(left + Vec2::X * dx as f32, 0) > 8)
            {
                return Err(format!("Stray border on a keycap at {w}x{h}").into());
            }
            if (4..20).any(|i| sample(start + Vec2::splat(i as f32), 1) < 251) {
                return Err(format!("Faded diagonal through a button at {w}x{h}").into());
            }
            let mut light = [0.; 8];
            for (i, value) in light.iter_mut().enumerate() {
                let base = stem(i as u32).floor();
                let row = base.y - (5. * scale).round();
                for dx in -1..(8. * scale).ceil() as i32 {
                    let l = f32::from(sample(vec2(base.x + dx as f32, row), 1)) / 255.;
                    *value += l * l;
                }
            }
            let low = light.into_iter().fold(f32::INFINITY, f32::min);
            let high = light.into_iter().fold(0., f32::max);
            if low < scale * 0.55 || low < 0.58 * high {
                return Err(format!("A label stem fades at {w}x{h}: {light:?}").into());
            }
            for x in [origin.x, limit.x] {
                for y in [origin.y, limit.y] {
                    let corner = vec2(x, y);
                    let along = ((origin + limit) * 0.5 - corner).signum();
                    if sample(corner + along * 0.5, 1) > 16 {
                        return Err(
                            format!("Square button corner at {w}x{h} near {corner:?}").into()
                        );
                    }
                    let mut soft = 0;
                    for i in 0..12 {
                        for j in 0..12 {
                            let pos = corner + along * vec2(i as f32, j as f32);
                            soft += usize::from((24..244).contains(&sample(pos, 1)));
                        }
                    }
                    if soft < 4 {
                        return Err(
                            format!("Unsmoothed button corner at {w}x{h} near {corner:?}").into(),
                        );
                    }
                }
            }
            for axis in [Vec2::X, Vec2::Y] {
                let along = axis.perp().abs();
                for end in [origin, limit] {
                    for i in
                        (origin.dot(along) + 14.).ceil() as u32..(limit.dot(along) - 14.) as u32
                    {
                        let point = axis * end.dot(axis) + along * i as f32;
                        if (-2..=2).all(|j| sample(point + axis * j as f32, 0) < 166) {
                            return Err(
                                format!("Lost a fine border at {w}x{h} near {point:?}").into()
                            );
                        }
                    }
                }
            }
        }
        self.resize(original.0, original.1);
        eprintln!(
            "PASS Smooth controls, fine borders, strokes and labels at 680x420, 1360x840, 960x720, 1680x720 and 2880x1800."
        );
        Ok(())
    }
}
