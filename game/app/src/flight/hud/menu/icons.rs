//! Small folded silhouettes for the title actions. All fit the same
//! 24-point square and keep their meaning in the selected ink.
use super::{Choice, Hud, Vec2, vec2};

impl Hud {
    pub(super) fn menu_icon(&mut self, item: Choice, at: Vec2, ink: u32) {
        let line = |hud: &mut Hud, a: [f32; 2], b: [f32; 2]| {
            let a = at + Vec2::from_array(a);
            let b = at + Vec2::from_array(b);
            hud.stroke(a, b, 2., ink);
        };
        match item {
            Choice::New => {
                // An empty fold with a cross at its centre.
                for side in [-1., 1.] {
                    line(self, [side * 12., 0.], [0., -11.]);
                    line(self, [side * 12., 0.], [0., 11.]);
                }
                line(self, [-5., 0.], [5., 0.]);
                line(self, [0., -5.], [0., 5.]);
            }
            Choice::Continue => {
                // A pair of pinions made from two overlapping slips of paper.
                for side in [-1., 1.] {
                    self.stroke(at + vec2(10. * side, -5.), at + vec2(0., 2.), 3.8, ink);
                    line(self, [5. * side, 5.], [0., 9.]);
                }
                self.diamond(at - Vec2::Y * 6., 2.8, ink, 1.);
            }
            Choice::Practice => {
                for i in [-1., 1.] {
                    line(self, [i * 9., 8.], [0., -9.]);
                    line(self, [i * 9., 8.], [0., 4.]);
                }
                self.diamond(at, 2., ink, 1.);
            }
            #[cfg(feature = "dev-viewer")]
            Choice::Inspect => {
                for x in [-1., 1.] {
                    for y in [-1., 1.] {
                        line(self, [10. * x, 8. * y], [4. * x, 8. * y]);
                        line(self, [9. * x, 8. * y], [9. * x, 3. * y]);
                    }
                }
                self.diamond(at, 4.7, ink, 1.);
            }
            Choice::Settings => {
                for (x, y) in [(-4., -7.), (4., 0.), (-3., 7.)] {
                    line(self, [-10., y], [10., y]);
                    self.diamond(at + vec2(x, y), 3.5, ink, 1.);
                }
            }
            Choice::Quit => {
                line(self, [-8., -9.], [-8., 9.]);
                line(self, [-9., -9.], [1., -9.]);
                line(self, [-9., 9.], [1., 9.]);
                line(self, [-3., 0.], [10., 0.]);
                for y in [-5., 5.] {
                    line(self, [4., y], [10., 0.]);
                }
            }
            _ => {}
        }
    }
}
