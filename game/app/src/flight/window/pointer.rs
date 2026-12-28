//! Route each press through the surface that received it. A release can
//! arrive on a different page or after the cursor has been recaptured.
#[cfg(any(feature = "dev-viewer", test))]
use super::Key;
use super::{Action, Hud, Instant, MouseButton, Session, Vec2, primary_click};
use crate::flight::{
    folio::{Hit, Layout, Page},
    panel::Panel,
};
use std::time::Duration;

#[derive(Clone, Copy, Eq, PartialEq)]
enum Surface {
    Menu(Panel, Option<usize>),
    Fracture,
    Journal(Page),
    Viewer,
    Play,
}

impl Surface {
    fn of(s: &Session) -> Self {
        if s.recovering() {
            Self::Fracture
        } else if s.journal_open() {
            Self::Journal(s.folio.page)
        } else if s.menu.is_some() {
            Self::Menu(s.panel, s.binding)
        } else if s.viewing() {
            Self::Viewer
        } else {
            Self::Play
        }
    }
}

// The primary command may change in place after committing a draft or
// pinning a quest. A pose toggle changes its own action without a save.
// Compare only these buttons so row adjustments remain repeatable.
fn journal_button(s: &Session, at: Option<Vec2>, size: Vec2) -> Option<(Hit, u32, bool)> {
    if !s.journal_open() {
        return None;
    }
    let night = s.night.as_ref()?;
    let hit = Layout::new(size).hit(&s.folio, night.progress, night.can_fit(&s.game), at?)?;
    matches!(hit, Hit::Apply | Hit::Undo | Hit::Pose).then_some((
        hit,
        s.folio.revision,
        s.folio.flying,
    ))
}

struct Change {
    destination: Surface,
    at: Option<Vec2>,
    button: MouseButton,
    time: Instant,
    travel: f32,
}

const SLOP: f32 = 7.;

impl Change {
    fn repeats(
        &self,
        surface: Surface,
        button: MouseButton,
        point: Option<Vec2>,
        now: Instant,
    ) -> bool {
        // A player can resume in a timed opening. A brief guard against
        // the second tap ends as soon as the player actively aims.
        let ms = if surface == Surface::Play { 300 } else { 480 };
        self.destination == surface
            && self.button == button
            && now.saturating_duration_since(self.time) < Duration::from_millis(ms)
            && self
                .at
                .zip(point)
                .is_none_or(|(a, b)| a.distance_squared(b) <= SLOP * SLOP)
    }
}

#[derive(Default)]
pub(super) struct Pointer {
    pub position: Option<Vec2>,
    change: Option<Change>,
}

impl Pointer {
    pub(super) fn interrupt(&mut self) {
        self.change = None;
    }

    pub(super) fn aim(&mut self, delta: Vec2) {
        if let Some(change) = &mut self.change {
            change.travel += delta.length();
            if change.travel > SLOP {
                self.interrupt();
            }
        }
    }

    pub(super) fn press(
        &mut self,
        s: &mut Session,
        hud: &Hud,
        button: MouseButton,
        captured: bool,
        now: Instant,
        last: &mut Instant,
    ) {
        let before = Surface::of(s);
        let at = self.position.map(|uv| uv * hud.extent());
        if self
            .change
            .as_ref()
            .is_some_and(|change| change.repeats(before, button, at, now))
        {
            return;
        }
        let command = journal_button(s, at, hud.extent());
        let since = now.saturating_duration_since(*last).as_secs_f64();
        s.pad = false;
        if s.journal_open() {
            s.stop_fitting();
            match button {
                MouseButton::Left => s.journal_click(self.position, hud.extent(), true),
                MouseButton::Right => s.close_journal(),
                _ => {}
            }
            *last = now;
        } else if s.menu.is_some() {
            if button == MouseButton::Right && (!s.panel.root() || s.binding.is_some()) {
                s.back();
                *last = now;
            } else if s.binding.is_none()
                && button == MouseButton::Left
                && let Some(position) = self.position
                && let Some((row, dir)) = hud.menu_at(s.panel, position)
            {
                *last = now;
                s.menu = Some(row);
                s.choose(dir, true);
            }
        } else if s.viewing() {
            #[cfg(feature = "dev-viewer")]
            if button == MouseButton::Left {
                s.gallery_click(self.position, hud.extent(), true);
            } else if button == MouseButton::Middle {
                s.gallery_key(Key::KeyG);
            }
        } else {
            match button {
                MouseButton::Left => primary_click(s, captured, since),
                MouseButton::Right => {
                    s.want_mouse = true;
                    s.queue(Action::RightMouse(true), since);
                }
                MouseButton::Middle => s.queue(Action::Recenter, since),
                _ => {}
            }
        }
        let destination = Surface::of(s);
        let changed = before != destination || command != journal_button(s, at, hud.extent());
        self.change = changed.then_some(Change {
            destination,
            at,
            button,
            time: now,
            travel: 0.,
        });
    }

    pub(super) fn release(
        &self,
        s: &mut Session,
        hud: &Hud,
        button: MouseButton,
        now: Instant,
        last: &mut Instant,
    ) {
        if button == MouseButton::Left {
            if s.journal_open() {
                s.journal_click(self.position, hud.extent(), false);
                *last = now;
            } else if s.menu.is_none() && s.viewing() {
                #[cfg(feature = "dev-viewer")]
                s.gallery_click(self.position, hud.extent(), false);
            }
        } else if button == MouseButton::Right {
            s.queue(
                Action::RightMouse(false),
                now.saturating_duration_since(*last).as_secs_f64(),
            );
        }
    }
}

#[cfg(test)]
mod tests;
