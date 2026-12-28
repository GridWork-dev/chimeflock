//! Cut-paper shapes use the same atlas and draw call as the lettering.
//! The open wing, divided shell and missing collar are legible in grayscale.
use super::{DARK, GOLD, H, Hud, LEFT, RED, RIGHT, SOFT, WHITE};
use cf_gameplay::flight::Species;
use glam::{Vec2, vec2};

/// The one jade for a confirmed or ready action and the one coral for a
/// strike. Red stays with the mask, the crest and the knot.
pub(super) const JADE: u32 = 0x9bffdf;
pub(super) const CORAL: u32 = 0xff9979;

impl Hud {
    /// The four corners are in perimeter order. The two halves of a fold
    /// meet on the diagonal from the first corner to the third.
    pub(super) fn fold(&mut self, corners: [Vec2; 4], inks: [u32; 2], alpha: f32) {
        let blank = vec2(1., H as f32 - 2.);
        for (ink, points) in inks.into_iter().zip([[0, 1, 2], [2, 3, 0]]) {
            for p in points {
                self.vertices
                    .push(self.vertex(corners[p], blank, ink, alpha));
            }
        }
    }

    pub(super) fn chevron(&mut self, at: Vec2, dir: f32, ink: u32) {
        for y in [-5.4, 5.4] {
            self.stroke(at + vec2(-2.6 * dir, y), at + vec2(3. * dir, 0.), 2., ink);
        }
    }

    pub(super) fn rule(&mut self, y: f32) {
        self.plate(vec2(LEFT, y), vec2(RIGHT - LEFT - 16., 1.35), GOLD, 0.44);
        let end = vec2(RIGHT - 6., y + 0.5);
        self.diamond(end, 5., GOLD, 1.);
        self.diamond(end, 3.6, DARK, 1.);
        self.diamond(end, 1.7, RED, 1.);
    }

    /// Every occupied slot has a solid crest and a continuous hem. A
    /// departing group opens a gap under the folded wings. Shells retain
    /// the central seam even when the jade and gold inks look alike.
    pub(super) fn group_stamp(&mut self, at: Vec2, species: Species, home: bool) {
        let beetle = species == Species::Beetle;
        let color = match species {
            Species::Beetle => JADE,
            Species::Starling => GOLD,
            Species::Spider => 0xff9b87,
        };
        for side in [-1.0_f32, 1.] {
            let p = |x, y| at + vec2(side * x, y);
            let ink = if home { [color, WHITE] } else { [SOFT; 2] };
            let body = if species == Species::Spider {
                for (root, tip) in [(-3., -8.), (-1., -3.), (1., 3.), (3., 8.)] {
                    self.fold(
                        [
                            p(2., root - 0.9),
                            p(10., tip - 0.4),
                            p(11., tip + 1.),
                            p(2., root + 0.6),
                        ],
                        ink,
                        0.97,
                    );
                }
                [p(0., -7.), p(4.8, -2.), p(3.9, 4.), p(0., 8.)]
            } else if beetle {
                [p(1., -4.), p(6., -5.), p(9., 1.), p(1., 8.)]
            } else {
                [p(0., 1.), p(4., -5.), p(12., -7.), p(5., 3.)]
            };
            self.fold(body, ink, if home { 1. } else { 0.68 });
            if !home {
                let center = (body[0] + body[2]) * 0.5;
                self.fold(body.map(|v| v.lerp(center, 0.36)), [DARK; 2], 1.);
            }
            if home && species == Species::Starling {
                self.fold(
                    [p(0., -2.), p(2., 0.), p(3., 8.), p(0., 5.)],
                    [color; 2],
                    1.,
                );
            }
            self.box_at(
                p(10., 0.).x.min(p(5., 0.).x),
                at.y + 11.,
                5.,
                1.5,
                color,
                0.86,
            );
        }
        if beetle {
            self.diamond(at - Vec2::Y * 6.5, 2.9, if home { color } else { SOFT }, 1.);
        }
        if home {
            self.box_at(at.x - 5., at.y + 11., 10., 1.5, color, 1.);
        }
    }
}
