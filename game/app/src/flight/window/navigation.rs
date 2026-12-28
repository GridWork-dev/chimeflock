//! Feedback follows real menu changes across keyboard, mouse and controller.
//! No simulation ticks or audio devices are needed to navigate a paused page.
use super::{Panel, Session, Vec2};
use crate::flight::input::{Action, STICK_ZONE};
use crate::flight::{bindings::Bindings, levels::Levels, panel::Options, sound::Cue};
use cf_gameplay::flight::Species;
use gilrs::{Axis, Button, EventType};

#[derive(Clone, Copy, Default, PartialEq)]
enum Owner {
    #[default]
    Play,
    Menu,
    Viewer,
}

impl Owner {
    fn blocks(self, s: &Session) -> bool {
        self == Self::Menu || (self == Self::Viewer && !s.viewing())
    }
}

#[derive(Default)]
struct Stick {
    raw: Vec2,
    owner: Owner,
}

impl Stick {
    fn active(&self) -> bool {
        self.raw.length_squared() > STICK_ZONE * STICK_ZONE
    }

    // Ignore the tail of a gesture outside the view that began it. A
    // sub-threshold packet on the other axis must not survive this handoff.
    fn motion(&mut self, s: &mut Session, axis: Axis, value: f32) -> Owner {
        let held = self.active();
        self.update(axis, value);
        if !held && self.active() {
            self.owner = if s.menu.is_some() {
                s.controls.clear_stick(axis);
                Owner::Menu
            } else if s.viewing() {
                Owner::Viewer
            } else {
                Owner::Play
            };
        }
        let owner = self.owner;
        if !self.active() {
            self.owner = Owner::Play;
        }
        owner
    }

    fn update(&mut self, axis: Axis, value: f32) {
        match axis {
            Axis::LeftStickX | Axis::RightStickX => self.raw.x = value,
            Axis::LeftStickY | Axis::RightStickY => self.raw.y = value,
            _ => {}
        }
    }
}

#[derive(Default)]
struct Trigger {
    held: bool,
    claimed: bool,
}

#[derive(Default)]
pub(super) struct Navigation {
    activity: u32,
    last: Option<Page>,
    scroll: f32,
    stick: Stick,
    deflected: bool,
    look: Stick,
    triggers: [Trigger; 2],
}

#[derive(PartialEq)]
struct Page {
    panel: Panel,
    row: usize,
    binding: Option<usize>,
    keys: Bindings,
    options: Options,
    levels: Levels,
    zoom: f32,
    free_look: bool,
    journal: Option<JournalSelection>,
}

#[derive(PartialEq)]
struct JournalSelection {
    page: crate::flight::folio::Page,
    outfit: cf_gameplay::flight::journey::Outfit,
    groups: [Species; 3],
    tight: bool,
    flying: bool,
    revision: u32,
}

impl Navigation {
    /// These surfaces clear live controls even if no new packet arrives from
    /// a held pad. Wait for neutral before that physical grip can drive play
    /// again. Ordinary pause and the journal retain their held inputs.
    pub(super) fn handoff(&mut self, s: &Session, active: bool) {
        let viewer = active && s.viewing() && s.menu.is_none();
        let fresh = std::mem::replace(&mut self.activity, s.activity) != s.activity;
        if !fresh && active && !viewer && !s.listening() && s.binding.is_none() {
            return;
        }
        // Retry deliberately carries the previous movement direction.
        // The camera and both triggers still need a fresh gesture, even
        // when their last packet arrived just before the reset.
        let moving = fresh && s.controls.move_stick != Vec2::ZERO;
        for (stick, retained) in [(&mut self.stick, moving), (&mut self.look, false)] {
            if retained || !stick.active() {
                stick.owner = Owner::Play;
            } else if fresh || !viewer || stick.owner != Owner::Viewer {
                stick.owner = Owner::Menu;
            }
        }
        self.deflected = self.stick.active();
        for trigger in &mut self.triggers {
            trigger.claimed = trigger.held;
        }
    }

    /// Starting a screen, regaining focus or returning to the listening desk
    /// must not produce a phantom selection. Only a changed row turns paper.
    pub(super) fn observe(&mut self, s: &Session, active: bool) -> Option<Cue> {
        self.handoff(s, active);
        if !active {
            // A held pad can still be reporting a release when focus returns.
            self.last = None;
            self.scroll = 0.;
            return None;
        }
        let next = s.menu.filter(|_| !s.recovering()).map(|row| Page {
            panel: s.panel,
            row: if s.journal_open() { s.folio.row } else { row },
            binding: s.binding,
            keys: s.keys,
            options: s.options,
            levels: s.levels,
            zoom: s.camera.distance,
            free_look: s.records.free_look,
            journal: s.journal_open().then_some(JournalSelection {
                page: s.folio.page,
                outfit: s.folio.outfit,
                groups: s.folio.groups,
                tight: s.folio.tight,
                flying: s.folio.flying,
                revision: s.folio.revision,
            }),
        });
        let before = std::mem::replace(&mut self.last, next);
        let page = |p: &Page| (p.panel, p.journal.as_ref().map(|j| j.page));
        if before.as_ref().map(page) != self.last.as_ref().map(page) {
            self.scroll = 0.;
        }
        if s.options.muted || s.quit || s.listening() || s.recovering() {
            return None;
        }
        let mut old = before?;
        #[cfg(feature = "dev-viewer")]
        if old.panel == Panel::Listen {
            return None;
        }
        let Some(page) = &self.last else {
            return Some(Cue::Confirm);
        };
        // A click can move focus *and* change a value on the same event.
        let moved = old.row != page.row;
        old.row = page.row;
        if old != *page {
            Some(Cue::Confirm)
        } else {
            moved.then_some(Cue::Focus)
        }
    }

    /// Honor high-resolution trackpad packets. A long inertial scroll can
    /// never wrap from the end into a different action on the first row.
    pub(super) fn wheel(&mut self, s: &mut Session, steps: f32) -> bool {
        let Some(row) = s.menu else { return false };
        if s.panel == Panel::Replace || s.binding.is_some() || s.recovering() || !steps.is_finite()
        {
            return false;
        }
        if s.fitting().is_some() {
            self.scroll = 0.;
            s.stop_fitting();
            s.pad = false;
            s.book_zoom(steps.clamp(-3., 3.));
            return true;
        }
        if steps * self.scroll < 0. {
            self.scroll = 0.;
        }
        self.scroll += steps.clamp(-3., 3.);
        let count = self.scroll.trunc() as i32;
        self.scroll -= count as f32;
        if s.journal_open() {
            let Some(n) = &s.night else { return false };
            let was_pad = std::mem::take(&mut s.pad);
            let here = s.folio.row as i32;
            let last = s.folio.rows(n.progress) as i32 - 1;
            let next = (here - count).clamp(0, last);
            if here == next {
                return was_pad;
            }
            s.book_step(next - here);
            return true;
        }
        let next = (row as i32 - count).clamp(0, s.panel.rows().len() as i32 - 1) as usize;
        if next == row {
            return false;
        }
        s.pad = false;
        s.menu = Some(next);
        true
    }

    // Drain background packets only to learn which physical controls have
    // returned to neutral. Never dispatch commands into the suspended game.
    pub(super) fn inactive(&mut self, event: EventType) {
        match event {
            EventType::Disconnected => *self = Self::default(),
            EventType::ButtonChanged(button, value, _) => {
                self.track_trigger(button, value, true);
            }
            EventType::AxisChanged(axis, value, _) if value.is_finite() => match axis {
                Axis::LeftStickX | Axis::LeftStickY => self.stick.update(axis, value),
                Axis::RightStickX | Axis::RightStickY => self.look.update(axis, value),
                _ => {}
            },
            _ => {}
        }
    }

    // Return whether a pad packet changes anything visible. Tiny packets
    // still update both axes, so a diagonal can cross the radial dead zone.
    pub(super) fn stick_input(
        &mut self,
        s: &mut Session,
        axis: Axis,
        value: f32,
        since: f64,
    ) -> bool {
        let looking = match axis {
            Axis::LeftStickX | Axis::LeftStickY => false,
            Axis::RightStickX | Axis::RightStickY => true,
            _ => return false,
        };
        if !value.is_finite() {
            return false;
        }
        if s.menu.is_some() {
            s.queue(Action::Axis(axis, value), since);
            return self.axis(s, axis, value);
        }
        if self.axis(s, axis, value) {
            return false;
        }
        let was_pad = s.pad;
        let stick = if looking { &self.look } else { &self.stick };
        if stick.active() {
            s.pad = true;
            s.want_mouse = false;
        }
        if s.viewing() {
            let before = s.controls.orbit();
            s.controls.axis(axis, value);
            before != s.controls.orbit() || was_pad != s.pad
        } else {
            s.queue(Action::Axis(axis, value), since);
            true
        }
    }

    fn track_trigger(&mut self, button: Button, value: f32, paused: bool) -> bool {
        let (index, release) = match button {
            Button::LeftTrigger2 => (0, 0.07),
            Button::RightTrigger2 => (1, 0.19),
            _ => return false,
        };
        if !value.is_finite() {
            return true;
        }
        let trigger = &mut self.triggers[index];
        let claimed = trigger.claimed || paused;
        trigger.held = value > release;
        trigger.claimed = claimed && trigger.held;
        // In play the return to neutral must enter the timed queue. A
        // legitimate pre-pause Carry grip may still be driving the flock.
        paused || trigger.claimed
    }

    // Allow a pre-pause grip to relax. A squeeze in a menu, inspection or
    // the background never starts a dive or launch as it returns to rest.
    pub(super) fn trigger(&mut self, s: &mut Session, button: Button, value: f32) -> bool {
        let paused = s.menu.is_some() || s.viewing();
        let suppress = paused && !s.controls.holds_trigger(button);
        if self.track_trigger(button, value, suppress) || paused {
            if paused {
                s.controls.release(Action::Analog(button, value));
            }
            return true;
        }
        false
    }

    // A deflection belongs to the view where it began. The next page
    // and the live camera wait for neutral before taking a new gesture.
    fn right_stick(&mut self, s: &mut Session, axis: Axis, value: f32) -> bool {
        let held = self.look.active();
        let owner = self.look.motion(s, axis, value);
        if s.fitting().is_some() && owner == Owner::Menu && (!held || s.fitting_motion()) {
            let t = ((self.look.raw.length() - STICK_ZONE) / (1. - STICK_ZONE)).clamp(0., 1.);
            let rate = self.look.raw.normalize_or_zero() * t * (0.5 + 0.5 * t);
            s.inspect_fitting(rate);
            return true;
        }
        s.menu.is_none() && owner.blocks(s)
    }

    /// Track held directions even in flight. Opening pause mid-bank does
    /// not select another row until the stick comes back through neutral.
    pub(super) fn axis(&mut self, s: &mut Session, axis: Axis, value: f32) -> bool {
        if !value.is_finite() {
            return false;
        }
        let owner = match axis {
            Axis::LeftStickX | Axis::LeftStickY => self.stick.motion(s, axis, value),
            Axis::RightStickX | Axis::RightStickY => return self.right_stick(s, axis, value),
            _ => return false,
        };
        let length_sq = self.stick.raw.length_squared();
        if length_sq < 0.26_f32.powi(2) {
            self.deflected = false;
        }
        // The menu rearms sooner than movement stops. Even a deflection
        // too small to navigate must return to the radial gameplay dead zone.
        if s.menu.is_none() && owner.blocks(s) {
            return true;
        }
        if self.deflected || self.stick.raw.abs().max_element() < 0.62 {
            return false;
        }
        self.deflected = true;
        if s.menu.is_none() || s.recovering() || s.binding.is_some() {
            return false;
        }
        self.stick.owner = Owner::Menu;
        s.controls.move_stick = Vec2::ZERO;
        s.pad = true;
        if self.stick.raw.y.abs() >= self.stick.raw.x.abs() {
            s.move_selection(-self.stick.raw.y.signum() as i32);
        } else {
            s.choose(self.stick.raw.x.signum() as i32, false);
        }
        true
    }
}

#[cfg(test)]
mod handover;

#[cfg(test)]
mod tests {
    use super::*;
    use gilrs::Button;
    use winit::keyboard::KeyCode as Key;

    #[test]
    fn a_click_that_changes_both_row_and_value_stamps_a_choice() {
        let mut s = Session::default();
        let mut nav = Navigation::default();
        s.panel = Panel::Picture;
        s.menu = Some(0);
        nav.observe(&s, true);
        s.menu = Some(1);
        s.options.effects.bloom ^= true;
        assert_eq!(nav.observe(&s, true), Some(Cue::Confirm));
    }

    #[test]
    fn focus_loss_clears_inertial_scroll_and_requires_a_new_stick_gesture() {
        let mut s = Session::default();
        let mut nav = Navigation::default();
        s.pause(true);
        nav.observe(&s, true);
        assert!(!nav.wheel(&mut s, -0.73));
        assert!(nav.axis(&mut s, Axis::LeftStickX, -1.));
        nav.observe(&s, false);
        nav.observe(&s, true);
        assert!(!nav.wheel(&mut s, -0.4));
        assert!(!nav.axis(&mut s, Axis::LeftStickY, -0.8));
        assert_eq!(s.menu, Some(0));
        assert!(!nav.axis(&mut s, Axis::LeftStickX, 0.));
        assert!(!nav.axis(&mut s, Axis::LeftStickY, 0.));
        assert!(nav.axis(&mut s, Axis::LeftStickY, -0.8));
        assert_eq!(s.menu, Some(1));
    }

    #[cfg(feature = "dev-viewer")]
    #[test]
    fn quiet_or_unsupported_axes_do_not_wake_a_frozen_scene_or_claim_the_pointer() {
        let mut s = Session::default();
        let mut nav = Navigation::default();
        s.key(Key::KeyI, true);
        s.want_mouse = true;
        let (x, y) = (Axis::RightStickX, Axis::RightStickY);
        for (axis, value) in [(Axis::DPadX, 1.), (x, f32::NAN), (x, 0.04), (x, 0.14)] {
            assert!(
                !nav.stick_input(&mut s, axis, value, 0.),
                "{axis:?} at {value}"
            );
            assert!(!s.pad && s.want_mouse);
        }
        assert!(nav.stick_input(&mut s, y, 0.14, 0.));
        assert!(s.pad && !s.want_mouse);
        assert_ne!(s.controls.orbit(), Vec2::ZERO);
        assert!(nav.stick_input(&mut s, x, 0., 0.));
        assert_eq!(s.controls.orbit(), Vec2::ZERO);
        assert!(!nav.stick_input(&mut s, y, 0., 0.));
    }

    #[test]
    fn changing_rows_pages_and_values_makes_one_sound_per_choice() {
        let mut s = Session::welcome(Default::default(), None);
        let mut nav = Navigation::default();
        assert_eq!(nav.observe(&s, true), None);
        s.key(Key::ArrowDown, true);
        assert_eq!(nav.observe(&s, true), Some(Cue::Focus));
        assert_eq!(nav.observe(&s, true), None);
        s.menu_button(Button::South);
        assert_eq!(s.panel, Panel::Practice);
        assert_eq!(nav.observe(&s, true), Some(Cue::Confirm));
        s.menu_button(Button::East);
        assert_eq!(nav.observe(&s, true), Some(Cue::Confirm));
        assert_eq!(s.menu, Some(1));
        s.panel = Panel::Controls;
        s.menu = Some(0);
        nav.observe(&s, true);
        s.choose(1, false);
        assert_eq!(nav.observe(&s, true), Some(Cue::Confirm));
        // A sound level answers too, and stays quiet at the end of its range.
        s.panel = Panel::Sound;
        s.menu = Some(1);
        nav.observe(&s, true);
        s.choose(-1, false);
        assert_eq!(nav.observe(&s, true), Some(Cue::Confirm));
        for expected in [Some(Cue::Confirm), None] {
            s.choose(1, false);
            assert_eq!(nav.observe(&s, true), expected);
        }
        #[cfg(feature = "dev-viewer")]
        {
            s.options.muted = true;
            assert_eq!(nav.observe(&s, true), None);
            s.key(Key::KeyO, true);
            s.options.muted = false;
            assert_eq!(nav.observe(&s, true), None);
            s.choose(1, false);
            assert_eq!(nav.observe(&s, true), None);
            s.back();
            assert_eq!(nav.observe(&s, true), None);
        }
        s.move_selection(1);
        assert_eq!(nav.observe(&s, false), None);
        assert_eq!(nav.observe(&s, true), None);
    }

    #[test]
    fn navigation_cannot_accept_a_choice_or_carry_a_held_stick_across_pause() {
        let mut s = Session::default();
        let mut nav = Navigation::default();
        let y = Axis::LeftStickY;
        assert!(!nav.axis(&mut s, y, -0.95));
        s.pause(true);
        assert!(!nav.axis(&mut s, y, -0.94));
        assert_eq!(s.menu, Some(0));
        assert!(!nav.axis(&mut s, y, 0.14));
        assert!(nav.axis(&mut s, y, -0.74));
        assert!(!nav.axis(&mut s, y, -0.66));
        assert!(!nav.axis(&mut s, Axis::LeftStickX, 0.81));
        assert_eq!(s.menu, Some(1));
        assert!(!nav.wheel(&mut s, -0.35));
        assert!(nav.wheel(&mut s, -0.7));
        assert_eq!(s.menu, Some(2));
        assert!(!nav.wheel(&mut s, f32::NAN));
        s.panel = Panel::Replace;
        s.menu = Some(0);
        assert!(!nav.wheel(&mut s, -7.));
        assert_eq!(s.menu, Some(0));
        s.back();
        s.binding = Some(0);
        assert!(!nav.wheel(&mut s, -1.));
        assert_eq!(s.binding, Some(0));
    }
}
