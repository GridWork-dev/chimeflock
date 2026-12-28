//! The three gestures share the same square. Show the next physical input
//! close to the action, and leave a count of actual contacts on pause.
use super::{GOLD, Hud, LEFT, SOFT, Session, WHITE, paper::JADE};
use crate::flight::comparison::{Comparison, Style, Visit};
use glam::vec2;

impl Hud {
    pub(super) fn style_card(&mut self, s: &Session, index: usize) {
        let Some(&style) = Style::ALL.get(index) else {
            return;
        };
        let y = self.size.y * 0.5 + 42.;
        let grip = if s.pad { "RT" } else { s.keys.key_name(4) };
        let call = if s.pad {
            s.keys.recall_pad_name()
        } else {
            "Right click"
        };
        let (line, steps) = match style {
            Style::Carry => (
                "Ride the return",
                [
                    (grip, "Hold to fly"),
                    ("Release", "Surge ahead and recall the flock"),
                ],
            ),
            Style::Launch => (
                "Spring into flight",
                [
                    (grip, "Hold to build speed. Release to fly."),
                    (call, "Call the flock home"),
                ],
            ),
            Style::Wingbeat => (
                "Set your own rhythm",
                [
                    (grip, "Tap to fly. Tap again for speed."),
                    (call, "Call the flock home"),
                ],
            ),
        };
        self.title(line, "B E L L   O X     /     O N E   P A S S", LEFT, y);
        for (i, (key, effect)) in steps.into_iter().enumerate() {
            let h = y + 71. + i as f32 * 27.;
            self.text(key, vec2(LEFT, h), 16., GOLD, false);
            self.text(effect, vec2(LEFT + 106., h), 16., WHITE, false);
        }
        self.text(
            if s.pad {
                "Use the right stick to climb and dive."
            } else {
                "Aim the mouse up to climb, down to dive."
            },
            vec2(LEFT, y + 143.),
            16.,
            SOFT,
            false,
        );
        self.text(
            "Ring both bells in one pass. Story progress is safe.",
            vec2(LEFT, y + 169.),
            16.,
            SOFT,
            false,
        );
    }

    pub(super) fn pass_record(&mut self, test: &Comparison) {
        let x = self.size.x - 365.;
        let y = self.size.y * 0.5 - 219.;
        let a = &test.answers;
        self.wash(
            vec2(x - 128., 0.),
            vec2(x - 24., self.size.y),
            [0., 0.9, 0.9, 0.],
        );
        self.wash(vec2(x - 24., 0.), self.size, [0.9, 0.97, 0.97, 0.9]);
        self.title(
            if test.double_turn {
                "Double turn"
            } else {
                test.style.name()
            },
            "T H I S   P A S S",
            x,
            y,
        );
        self.box_at(x, y + 59., 302., 1., GOLD, 0.38);
        for (i, (what, count)) in [
            ("Bells rung", a.rings),
            ("Charges stopped", a.stops),
            ("Grazes saved", a.rescues),
            ("Short recalls", a.short),
        ]
        .into_iter()
        .enumerate()
        {
            let h = y + 101. + i as f32 * 39.;
            self.text(what, vec2(x, h), 17., WHITE, false);
            self.right(
                &count.to_string(),
                x + 299.,
                h,
                20.,
                if count == 0 { SOFT } else { GOLD },
            );
        }
        let note = if test.double_turn {
            if a.complete {
                ["The charge stopped.", "Try the other line."]
            } else {
                [
                    "Recall through the raised bell",
                    "or meet the hoof and launch low.",
                ]
            }
        } else if a.complete && test.visits == [Visit::Bow; 3] {
            [
                "Three bows in one visit.",
                "Which turn felt most like yours?",
            ]
        } else if a.complete {
            [
                "Try a different way to fly.",
                "The opening charge stays the same.",
            ]
        } else if a.short > 0 {
            [
                "Give the flock room to trail you.",
                "Call it back through the bell.",
            ]
        } else if a.stops > 0 {
            ["You stopped the charge.", "Turn to meet the far bell."]
        } else {
            [
                "Stay in the air until all three",
                "groups return to stop the charge.",
            ]
        };
        for (i, line) in note.iter().enumerate() {
            self.text(line, vec2(x, y + 273. + i as f32 * 25.), 16., SOFT, false);
        }
        if test.double_turn {
            return;
        }
        self.text("T H I S   V I S I T", vec2(x, y + 354.), 14., GOLD, false);
        self.box_at(x, y + 366., 302., 1., GOLD, 0.38);
        for (j, style) in Style::ALL.into_iter().enumerate() {
            let (label, tone) = match test.visits[j] {
                Visit::New => ("Untried", SOFT),
                Visit::Tried => ("Tried", WHITE),
                Visit::Bow => ("Shared bow", JADE),
            };
            let at = y + 394. + j as f32 * 26.;
            self.text(
                style.name(),
                vec2(x, at),
                16.,
                if style == test.style { GOLD } else { WHITE },
                false,
            );
            self.right(label, x + 299., at, 16., tone);
        }
    }
}
