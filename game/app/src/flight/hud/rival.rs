//! Paper for the robe's trial. Which step it describes is decided there.
use super::{
    DARK, GOLD, Hud, SOFT, Session, WHITE,
    paper::{CORAL, JADE},
};
use glam::{Vec2, vec2};

impl Hud {
    pub(in crate::flight) fn rival_heading(&mut self, line: &str, exchange: &str) {
        self.objective_field(self.width(line, 27., true).max(219.), 90.);
        self.title(line, exchange, 36., 39.);
    }

    /// Lamps lit on the robe over the whole parts of the mask.
    pub(in crate::flight) fn rival_status(
        &mut self,
        s: &Session,
        [lit, lamps]: [u8; 2],
        [whole, parts]: [u8; 2],
    ) {
        self.training_status(s, 176., 72.);
        let right = self.size.x - 36.;
        for (y, word, count, all, ink) in [
            (41., "Robe", lit, lamps, GOLD),
            (72., "Mask", whole, parts, WHITE),
        ] {
            self.right(word, right - 104., y, 15., SOFT);
            for i in 0..all {
                let at = vec2(right - 72. + f32::from(i) * 30., y - 5.);
                self.diamond(at, 10., ink, 0.95);
                if i >= count {
                    self.diamond(at, 8., DARK, 1.);
                }
            }
        }
    }

    pub(in crate::flight) fn rival_keys(&mut self, pairs: &[(&str, &str)]) {
        self.hints(pairs);
    }

    /// The call itself is twice the size, beside the ring that turned green.
    /// `call` says which way the robe is not, up or down the picture.
    pub(in crate::flight) fn rival_key_at(
        &mut self,
        at: Vec2,
        key: &str,
        word: &str,
        coral: bool,
        call: Option<f32>,
    ) {
        let at = at * self.size;
        let Some(way) = call else {
            let ink = if coral { CORAL } else { JADE };
            return self.timing_word(at, key, word, ink);
        };
        const TYPE: f32 = 32.;
        let keyed = self.width(key, 20., false);
        let span = (keyed + 26. + self.width(word, TYPE, false)) * 0.5 + 24.;
        let center = vec2(
            at.x.clamp(span + 20., self.size.x - span - 20.),
            (at.y + 118. * way).clamp(150., self.size.y - 150.),
        );
        self.framed(
            center - vec2(span, 30.),
            vec2(span * 2., 60.),
            JADE,
            1.,
            WHITE,
            2.,
        );
        let start = center + vec2(24. - span, 11.);
        self.text(key, start - Vec2::Y * 3., 20., DARK, false);
        self.text(word, start + vec2(keyed + 26., 0.), TYPE, DARK, false);
    }
}
