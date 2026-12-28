//! Compact bindings read the same way on a moving street and a still page.
use super::{DARK, Hud};
use glam::{Vec2, vec2};

// Same contour as hud.wgsl. Keep the feather outside the hit target.
pub(in crate::flight) fn inside(point: Vec2, at: Vec2, size: Vec2) -> bool {
    let half = size * 0.5;
    let r = 8_f32.min(half.min_element() * 0.44);
    let q = (point - at - half).abs() - half + Vec2::splat(r);
    point.is_finite() && size.min_element() > 0. && q.max(Vec2::ZERO).length_squared() <= r * r
}

impl Hud {
    pub(super) fn plate(&mut self, at: Vec2, size: Vec2, ink: u32, alpha: f32) {
        self.framed(at, size, ink, alpha, ink, 0.);
    }

    /// A single quad carries both edges of the border. Two virtual units
    /// of overscan leave room for the last partial pixel at minimum scale.
    pub(in crate::flight) fn framed(
        &mut self,
        at: Vec2,
        size: Vec2,
        fill: u32,
        alpha: f32,
        edge: u32,
        line: f32,
    ) {
        if size.min_element() <= 0. {
            return;
        }
        let half = size * 0.5;
        let [_, r, g, b] = edge.to_be_bytes();
        let width = 1 + (line * 16.).round().clamp(0., 254.) as u8;
        self.round_quad(at + half, half, Vec2::X, fill, alpha, [r, g, b, width]);
    }

    pub(in crate::flight) fn stroke(&mut self, a: Vec2, b: Vec2, width: f32, ink: u32) {
        let line = b - a;
        let Some(along) = line.try_normalize() else {
            return;
        };
        let [_, r, g, b0] = ink.to_be_bytes();
        self.round_quad(
            (a + b) * 0.5,
            vec2(line.length() + width * 0.55, width) * 0.5,
            along,
            ink,
            1.,
            [r, g, b0, 1],
        );
    }

    fn round_quad(
        &mut self,
        center: Vec2,
        half: Vec2,
        axis: Vec2,
        fill: u32,
        alpha: f32,
        edge: [u8; 4],
    ) {
        let radius = half + Vec2::splat(2.);
        let corner = |offset: Vec2| {
            let mut v = self.vertex(
                center + axis * offset.x + axis.perp() * offset.y,
                Vec2::ZERO,
                fill,
                alpha,
            );
            v.uv = offset.to_array();
            v.edge = edge;
            v
        };
        let tl = corner(-radius);
        let tr = corner(vec2(radius.x, -radius.y));
        let bl = corner(vec2(-radius.x, radius.y));
        let br = corner(radius);
        self.vertices.extend_from_slice(&[tl, tr, bl, tr, br, bl]);
    }

    pub(super) fn keycap_width(&self, label: &str, em: f32) -> f32 {
        (self.width(label, em, false) + 14.).max(25.)
    }

    /// Anchor at the left edge and vertical centre. Return the advance so
    /// remapped keys and gamepad labels can be laid out without fixed cells.
    pub(super) fn keycap(&mut self, label: &str, at: Vec2, em: f32, ink: u32) -> f32 {
        let w = self.keycap_width(label, em);
        let size = vec2(w, em + 10.);
        let top = at - Vec2::Y * size.y * 0.5;
        let (fill, line) = if ink == DARK {
            (super::GOLD, 0xffe8b4)
        } else {
            (0x10242e, 0x836c49)
        };
        self.framed(top, size, fill, 1., line, 1.15);
        self.text(
            label,
            at + vec2((w - self.width(label, em, false)) * 0.5, em * 0.32),
            em,
            ink,
            false,
        );
        w
    }
}

// Keep a clear sightline between the two fields. The backing ends just
// beyond the longest line, even on a bright rooftop or a narrow display.
impl Hud {
    pub(super) fn objective_field(&mut self, width: f32, bottom: f32) {
        self.plate(
            vec2(20., 15.),
            vec2(width.ceil() + 34., bottom - 15.),
            DARK,
            0.938,
        );
    }

    pub(super) fn status_field(&mut self, width: f32, bottom: f32) {
        let width = width.ceil() + 34.;
        self.plate(
            vec2(self.size.x - width - 20., 15.),
            vec2(width, bottom - 15.),
            DARK,
            0.938,
        );
    }

    pub(super) fn run_in(
        &mut self,
        text: &str,
        at: Vec2,
        span: f32,
        em: f32,
        ink: u32,
        serif: bool,
    ) {
        let w = self.width(text, em, serif).max(1.);
        self.text(text, at, em * (span / w).min(1.), ink, serif);
    }

    pub(super) fn hints(&mut self, pairs: &[(&str, &str)]) {
        use super::{GOLD, WHITE};
        if pairs.is_empty() {
            return;
        }
        let available = self.size.x - 64.;
        let spaces = pairs.len().saturating_sub(1) as f32;
        let measure = |em: f32| {
            pairs
                .iter()
                .map(|(key, action)| {
                    self.keycap_width(key, em - 1.) + 8. + self.width(action, em, false)
                })
                .sum::<f32>()
        };
        let mut em = 17.;
        let mut used = measure(em);
        // Give up space between prompts before reducing type for long bindings.
        while used + 12. * spaces > available && em > 12. {
            em -= 0.5;
            used = measure(em);
        }
        let gap = ((available - used) / spaces.max(1.)).clamp(8., 25.);
        // Long remaps should never push the last prompt outside its plate.
        // Allocate a proportional text slot if spacing alone cannot fit.
        let fixed: f32 = pairs
            .iter()
            .map(|(k, _)| self.keycap_width(k, em - 1.) + 8.)
            .sum();
        let type_scale =
            ((available - fixed - gap * spaces) / (used - fixed).max(1.)).clamp(0., 1.);
        used = fixed + (used - fixed) * type_scale;
        let width = used + gap * spaces;
        let mut x = (self.size.x - width) * 0.5;
        let y = self.size.y - 33.;
        self.framed(
            vec2(x - 14., y - 19.),
            vec2(width + 28., 38.),
            DARK,
            0.958,
            0x37505a,
            1.,
        );
        for (key, action) in pairs {
            x += self.keycap(key, vec2(x, y), em - 1., GOLD) + 8.;
            self.text(
                action,
                vec2(x, y + em * type_scale * 0.32),
                em * type_scale,
                WHITE,
                false,
            );
            x += self.width(action, em * type_scale, false) + gap;
        }
    }
}
