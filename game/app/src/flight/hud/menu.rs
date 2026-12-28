//! The title, pause and settings screens share one column. The same rectangle
//! is used for paint, pointer selection and the dead space between actions.
mod details;
mod icons;
mod label;

use super::{
    ARROW, Choice, DARK, FlightKeys, GOLD, Hud, LEFT, PAPER, Panel, RIGHT, SOFT, Session, Style,
    VALUE, WHITE, district, paper::JADE, runs,
};
use glam::{Vec2, vec2};
use label::Tail;

const EDGE: f32 = LEFT - 10.;
const END: f32 = RIGHT + 10.;
const INSET: f32 = EDGE + 16.;
const END_LABEL: f32 = END - 17.;
const TILE: u32 = 0x112835;
const RIM: u32 = 0x4a636d;
const FOCUS: u32 = 0x203844;
const WARN: u32 = 0xff977b;

struct Button {
    top: Vec2,
    span: Vec2,
    y: f32,
}

impl Button {
    fn contains(&self, point: Vec2) -> bool {
        super::inside(point, self.top, self.span)
    }
}

fn title(page: Panel) -> bool {
    matches!(page, Panel::Title | Panel::First)
}

fn chapter(s: &Session) -> &'static str {
    if s.checkpoint.is_some_and(|p| p.finished) {
        "T H E   S E C O N D   O U T I N G"
    } else {
        "T H E   F I R S T   N I G H T"
    }
}

impl Hud {
    // Use the same two kinds of action across menus, the journal and the viewer.
    // Hover lifts the fill so it stays visible on an already focused control.
    pub(super) fn ink_button(&mut self, at: Vec2, size: Vec2, focused: bool, hover: bool) {
        if focused || hover {
            let fill = if hover { 0x2b4652 } else { FOCUS };
            self.framed(at, size, fill, 1., GOLD, 1.65);
        } else {
            self.framed(at, size, TILE, 1., RIM, 1.2);
        }
    }

    pub(super) fn gold_button(&mut self, at: Vec2, size: Vec2, hover: bool) {
        self.framed(
            at,
            size,
            if hover { WHITE } else { GOLD },
            1.,
            0xffe1a4,
            1.2,
        );
    }

    pub(super) fn row_zero(&self, panel: Panel) -> f32 {
        // New game and the destructive confirmation cannot share a target.
        self.size.y * 0.5
            + match panel {
                Panel::Replace => 32.,
                Panel::First => -120.,
                Panel::Keys => -178.,
                Panel::Title => -140.,
                Panel::Settings | Panel::Practice => -145.,
                _ => -164.,
            }
    }
    pub(super) fn row_center(&self, panel: Panel, index: usize) -> f32 {
        let mut y = self.row_zero(panel) + panel.step() * index as f32;
        // Leave air between resume, trip-changing choices and exits.
        if panel == Panel::Journey {
            for boundary in [Choice::Reset, Choice::Title] {
                if panel.rows()[..=index].contains(&boundary) {
                    y += 10.;
                }
            }
        }
        y
    }
    fn button(&self, panel: Panel, index: usize) -> Button {
        let step = panel.step();
        let y = self.row_center(panel, index);
        let gap = if title(panel) {
            9.
        } else if step < 40. {
            4.
        } else {
            6.
        };
        let height = step - gap;
        Button {
            top: vec2(EDGE, y - height * 0.5),
            span: vec2(END - EDGE, height),
            y,
        }
    }

    pub fn menu_at(&self, page: Panel, uv: Vec2) -> Option<(usize, i32)> {
        let point = uv * self.size;
        if !point.is_finite() {
            return None;
        }
        let index = (0..page.rows().len()).find(|&i| self.button(page, i).contains(point))?;
        // A click on the value or label advances. Only the left arrow retreats.
        let dir = if (point.x - (VALUE - ARROW)).abs() <= 17. {
            -1
        } else {
            1
        };
        Some((index, dir))
    }

    pub(super) fn menu(&mut self, s: &Session, chosen: usize, silent: bool) {
        self.menu_heading(s, silent);
        for (i, &choice) in s.panel.rows().iter().enumerate() {
            self.menu_row(s, choice, i, i == chosen, silent);
        }
        self.menu_details(s, chosen, silent);
    }

    fn menu_heading(&mut self, s: &Session, silent: bool) {
        let mid = self.size.y * 0.5;
        let w = self.size.x;
        let h = self.size.y;
        // Taper the ink before the starling's face at the narrowest aspect.
        self.wash(Vec2::ZERO, self.size, [0.38, 0.015, 0.015, 0.38]);
        let fade = (w * 0.5 + 60.).min(700.);
        self.wash(Vec2::ZERO, vec2(PAPER, h), [0.995, 0.968, 0.968, 0.995]);
        self.wash(vec2(PAPER, 0.), vec2(fade, h), [0.968, 0., 0., 0.968]);
        let y = mid - 281.;
        if title(s.panel) {
            self.crest(LEFT, y);
            self.text(chapter(s), vec2(LEFT + 42., y), 13.5, GOLD, false);
            self.text(
                s.panel.heading(),
                vec2(LEFT - 2., mid - 204.),
                65.,
                WHITE,
                true,
            );
            self.rule(mid - 177.);
        } else {
            let section = match s.panel {
                Panel::Controls | Panel::Picture | Panel::Sound => "SETTINGS",
                #[cfg(feature = "dev-viewer")]
                Panel::Listen => "SETTINGS",
                Panel::Keys | Panel::Pad => "SETTINGS   /   CONTROLS",
                Panel::Square | Panel::Pass => "PRACTICE   /   PAUSED",
                Panel::Styles | Panel::Runs => "PRACTICE",
                Panel::Trial => "LANTERN RUNS   /   PAUSED",
                Panel::Journey => "CHIMEFLOCK   /   PAUSED",
                Panel::Broken | Panel::Finish => "FESTIVAL SQUARE",
                _ => "CHIMEFLOCK",
            };
            self.diamond(vec2(LEFT + 6., y - 5.), 6., GOLD, 1.);
            self.text(section, vec2(LEFT + 23., y), 13.5, GOLD, false);
            self.run_in(
                if s.panel == Panel::Finish && s.comparison.as_ref().is_some_and(|c| c.double_turn)
                {
                    "Charge stopped"
                } else {
                    s.panel.heading()
                },
                vec2(LEFT - 1., mid - 231.),
                RIGHT - LEFT,
                39.,
                WHITE,
                true,
            );
            self.rule(mid - 209.);
        }
        if !s.panel.rows().contains(&Choice::Audio) && (silent || s.options.muted) {
            self.right(
                if silent { "No audio" } else { "Sound off" },
                RIGHT - 3.,
                y,
                14.,
                SOFT,
            );
        }
    }

    fn menu_row(
        &mut self,
        s: &Session,
        choice: Choice,
        index: usize,
        selected: bool,
        silent: bool,
    ) {
        let Button { top, span, y } = self.button(s.panel, index);
        let (label, end) = label::row(s, choice, silent);
        let featured = title(s.panel);
        let waiting = s.awaiting_checkpoint(choice);
        let unavailable = waiting || (silent && choice == Choice::Audio);
        #[cfg(feature = "dev-viewer")]
        let unavailable =
            unavailable || ((s.options.muted || silent) && choice == Choice::Audition);
        let primary = selected && !unavailable && index == 0 && s.panel.root();
        let accent = if choice == Choice::Confirm {
            WARN
        } else {
            GOLD
        };
        let ink = if unavailable {
            0x93a9ae
        } else if primary {
            DARK
        } else if selected {
            accent
        } else {
            WHITE
        };
        let tint = if selected { ink } else { SOFT };
        if primary {
            self.gold_button(top, span, false);
        } else if selected && choice == Choice::Confirm {
            self.framed(top, span, 0x3d2b2b, 1., WARN, 1.65);
        } else {
            self.ink_button(top, span, selected, false);
        }
        let mut left = INSET;
        if featured {
            self.menu_icon(choice, vec2(INSET + 12., y), tint);
            left += 40.;
        }
        let em = if featured {
            22.
        } else if s.panel == Panel::Keys {
            18.
        } else {
            19.
        };
        let limit = match &end {
            Tail::Adjust(_) => VALUE - ARROW - 17.,
            Tail::Note(text) => END_LABEL - self.width(text, 17., false) - 14.,
            Tail::Key(key) => END_LABEL - self.keycap_width(key, 15.) - 14.,
            _ => END_LABEL - 26.,
        };
        self.run_in(
            label,
            vec2(left, y + em * 0.33),
            limit - left,
            em,
            ink,
            false,
        );
        if waiting {
            return;
        }
        match end {
            Tail::Link => self.chevron(vec2(END_LABEL - 6., y), 1., tint),
            Tail::Key(key) => {
                let w = self.keycap_width(key, 15.);
                self.keycap(
                    key,
                    vec2(END_LABEL - w, y),
                    15.,
                    if primary { GOLD } else { tint },
                );
            }
            Tail::Note(note) => self.right(&note, END_LABEL, y + 5.5, 17., tint),
            Tail::Adjust(value) => {
                for sign in [-1., 1.] {
                    self.chevron(vec2(VALUE + sign * ARROW, y), sign, tint);
                }
                let size = 17.5_f32.min((ARROW * 2. - 36.) / self.width(&value, 1., false));
                let text = if value == "On" { JADE } else { tint };
                self.text(
                    &value,
                    vec2(
                        VALUE - self.width(&value, size, false) * 0.5,
                        y + size * 0.33,
                    ),
                    size,
                    text,
                    false,
                );
            }
            Tail::Plain if primary => self.chevron(vec2(END_LABEL - 6., y), 1., DARK),
            Tail::Plain => {}
        }
    }
}

#[cfg(test)]
mod tests;
