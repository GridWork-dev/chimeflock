//! Read the selected take and its controls independently of the scene list.
use super::{Area, GOLD, Hud, Inspection, SOFT, Session, Subject, WHITE, timecode};
use glam::{Vec2, vec2};

impl Hud {
    // Right-align a short run of live bindings. Reserve its actual width
    // before laying out the caption, including on the narrowest display.
    fn viewer_keys(&mut self, right: f32, y: f32, keys: &[(&str, &str)]) -> f32 {
        let width = |hud: &Self, key: &str, action: &str| {
            hud.keycap_width(key, 14.) + 6. + hud.width(action, 15., false)
        };
        let mut x = right;
        for &(key, action) in keys.iter().rev() {
            x -= width(self, key, action);
            let step = self.keycap(key, vec2(x, y), 14., GOLD);
            self.text(action, vec2(x + step + 6., y + 5.), 15., SOFT, false);
            x -= 13.;
        }
        x
    }

    fn viewer_caption(&mut self, at: Vec2, width: f32, caption: &str, status: bool) {
        let em = 16.;
        let color = if status { GOLD } else { SOFT };
        if self.width(caption, em, false) <= width {
            self.text(caption, at + vec2(0., 5.), em, color, false);
            return;
        }
        // Wrap at a word boundary. Short stage cues stay visible through
        // a seek, even alongside a long temporary notice.
        let split = caption.match_indices(' ').map(|(j, _)| j).min_by_key(|&j| {
            self.width(&caption[..j], em, false)
                .max(self.width(&caption[j + 1..], em, false)) as u32
        });
        if let Some(j) = split {
            let lines = [caption[..j].trim(), caption[j + 1..].trim()];
            let span = lines
                .iter()
                .map(|line| self.width(line, 1., false))
                .fold(1., f32::max);
            let size = (width / span).min(em);
            if size >= 13. || status {
                for (line, dy) in lines.into_iter().zip([-6., 15.]) {
                    self.text(line, at + vec2(0., dy), size, color, false);
                }
            }
        }
    }

    pub(super) fn viewer_deck(&mut self, s: &Session, i: &Inspection, area: Area) {
        let at = area.at;
        let right = at.x + area.size.x - 20.;
        let title = i.subject.name();
        let em = (245. / self.width(title, 1., true)).min(22.);
        self.text(title, at + vec2(70., 28.), em, WHITE, true);
        let source = if i.replay().is_some() {
            "Sound follows the pilot"
        } else {
            "Silent study"
        };
        self.text(source, at + vec2(70., 46.), 14., SOFT, false);

        let g = &s.gallery;
        let action = if i.playing { "Pause" } else { "Play" };
        let play = match (s.pad, g.open) {
            (true, true) => "Start",
            (true, false) => "A",
            _ => "Space",
        };
        let timed = i.subject.last_tick();
        let y = at.y + 30.;
        let left = if let Some(tip) = s.notice() {
            let em = (310. / self.width(tip, 1., false).max(1.)).min(15.);
            self.right(tip, right, y + 5., em, GOLD);
            right - self.width(tip, em, false) - 15.
        } else if g.typing && g.results().is_empty() {
            self.viewer_keys(right, y, &[("Esc", "Clear search")])
        } else if g.typing {
            let escape = if g.query.is_empty() { "Done" } else { "Clear" };
            self.viewer_keys(
                right,
                y,
                &[("Arrows", "Move"), ("Enter", "View"), ("Esc", escape)],
            )
        } else {
            let keys = if s.pad && g.open && g.results().is_empty() {
                [(play, action), ("D-pad", "Tabs"), ("A", "Clear search")]
            } else if s.pad && g.open {
                [(play, action), ("D-pad", "Browse"), ("A", "View")]
            } else if s.pad {
                [(play, action), ("D-pad", "Step"), ("X", "Scenes")]
            } else if g.open {
                [(play, action), ("Drag", "Orbit"), ("Scroll", "Zoom")]
            } else {
                [(play, action), ("Drag", "Orbit"), ("H", "Hide")]
            };
            self.viewer_keys(right, y, &keys[usize::from(timed.is_none())..])
        };
        let start = vec2(at.x + 336., y);
        self.viewer_caption(
            start,
            left - start.x,
            i.caption(),
            matches!(
                i.subject,
                Subject::Mend
                    | Subject::BellPractice
                    | Subject::Rival
                    | Subject::Bats
                    | Subject::RainGallery
                    | Subject::SilkSpider
                    | Subject::MovingSeam
                    | Subject::Encore
            ),
        );
        if let Some(end) = timed {
            let duration = if i.playing {
                format!("{}   /   {}", timecode(i.tick), timecode(end))
            } else {
                format!("Tick  {:03} of {end}", i.tick)
            };
            self.right(&duration, right, at.y + 73., 15., WHITE);
        } else {
            if !g.typing {
                let x = start.x;
                let step = self.keycap(play, vec2(x, at.y + 69.), 14., GOLD);
                self.text(
                    "Play slip",
                    vec2(x + step + 7., at.y + 74.),
                    15.,
                    SOFT,
                    false,
                );
            }
            self.right("Held pose", right, at.y + 73., 15., SOFT);
        }
    }
}
