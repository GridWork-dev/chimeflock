//! Mouse, keyboard and controller all act on the same preview, never its host.
use super::{Button, Layout, ROWS};
use crate::flight::{inspect::Inspection, session::Session};
use Button::*;
use gilrs::Button as Pad;
use glam::Vec2;
use winit::keyboard::KeyCode as Key;

impl Session {
    pub fn searching(&self) -> bool {
        self.menu.is_none() && self.inspect.is_some() && self.gallery.typing
    }

    pub fn search_text(&mut self, text: &str) {
        if !self.searching() {
            return;
        }
        let g = &mut self.gallery;
        // The catalogue is ASCII. Bound both the displayed string and search
        // time, even for multi-character text events.
        let previous = g.query.len();
        for ch in text.chars().take(28) {
            if g.query.len() == 28 {
                break;
            }
            if ch.is_ascii_alphanumeric() || ch == ' ' && !g.query.ends_with(' ') {
                g.query.push(ch.to_ascii_lowercase());
            }
        }
        if g.query.len() != previous {
            g.refresh();
        }
    }
    fn choose_scene(&mut self) {
        if !self.gallery.results().is_empty() {
            self.gallery_action(Item(self.gallery.cursor));
            self.gallery.open = false;
            self.gallery.release();
        }
    }
    pub fn gallery_key(&mut self, key: Key) -> bool {
        if self.menu.is_some() || self.inspect.is_none() {
            return false;
        }
        let g = &mut self.gallery;
        if g.typing {
            match key {
                Key::Escape => {
                    if g.query.is_empty() {
                        g.typing = false;
                    } else {
                        g.query.clear();
                        g.refresh();
                    }
                    return true;
                }
                Key::Backspace => {
                    g.query.pop();
                    g.refresh();
                    return true;
                }
                Key::ArrowDown
                | Key::ArrowUp
                | Key::Enter
                | Key::NumpadEnter
                | Key::PageDown
                | Key::PageUp
                | Key::Tab => {}
                // Text is delivered separately by the window. Consume ALL
                // game shortcuts, including I, M, digits and Space.
                _ => return true,
            }
        }
        if !g.typing {
            if key == Key::KeyU {
                self.gallery_action(Tune);
                return true;
            }
            if g.tuning {
                let action = match key {
                    Key::ArrowUp | Key::ArrowDown => {
                        g.selected = (g.selected + if key == Key::ArrowUp { 4 } else { 1 }) % 5;
                        return true;
                    }
                    Key::ArrowLeft => Some(Adjust(g.selected, -1)),
                    Key::ArrowRight => Some(Adjust(g.selected, 1)),
                    Key::KeyK => Some(Tailor),
                    Key::KeyB if g.tailoring => Some(Cloak(false)),
                    Key::KeyL if g.tailoring => Some(Cloak(true)),
                    Key::KeyV if g.tailoring => Some(Colony),
                    Key::KeyJ => Some(Bank(1 - g.study.tuning.active)),
                    Key::KeyR => Some(Defaults),
                    Key::KeyS => Some(Preset(true)),
                    Key::KeyO => Some(Preset(false)),
                    Key::Escape => Some(Tune),
                    _ => None,
                };
                if let Some(button) = action {
                    self.gallery_action(button);
                    return true;
                }
            }
            if key == Key::KeyC {
                self.gallery_action(Compare);
                return true;
            }
            // Compare flight owns 1-3 until the print grid is explicitly opened.
            if self.comparison.is_some()
                && !g.study.grid
                && g.study.pick == 0
                && matches!(key, Key::Digit1 | Key::Digit2 | Key::Digit3)
            {
                return false;
            }
            if let Some(index) = [
                Key::Digit0,
                Key::Digit1,
                Key::Digit2,
                Key::Digit3,
                Key::Digit4,
                Key::Digit5,
                Key::Digit6,
            ]
            .iter()
            .position(|k| *k == key)
            {
                self.gallery_action(Look(index));
                return true;
            }
        }
        let browsing = g.open && !self.hidden;
        match key {
            Key::KeyB => self.gallery_action(Effect(0)),
            Key::KeyV => self.gallery_action(Effect(1)),
            Key::KeyL => self.gallery_action(Effect(2)),
            Key::KeyP => self.gallery_action(Effect(3)),
            Key::Tab => self.gallery_action(Browse),
            Key::Slash => self.gallery_action(Search),
            Key::Backspace if browsing && !g.query.is_empty() => self.gallery_action(Clear),
            Key::Enter | Key::NumpadEnter if browsing => self.choose_scene(),
            Key::ArrowUp if browsing => g.focus(g.cursor.saturating_sub(1)),
            Key::ArrowDown if browsing => g.focus(g.cursor + 1),
            Key::Home if browsing => g.focus(0),
            Key::End if browsing => g.focus(usize::MAX),
            Key::ArrowLeft if browsing => g.rotate_filter(-1),
            Key::ArrowRight if browsing => g.rotate_filter(1),
            Key::PageUp if browsing => g.page(-(ROWS as i32)),
            Key::PageDown if browsing => g.page(ROWS as i32),
            Key::KeyT => self.gallery_action(Speed),
            Key::KeyG => self.gallery_action(Follow),
            Key::KeyR => self.gallery_action(Reset),
            Key::Space => self.gallery_action(Play),
            Key::Comma => self.gallery_action(Nudge(-1)),
            Key::Period => self.gallery_action(Nudge(1)),
            Key::BracketLeft | Key::KeyA => self.adjacent_scene(-1),
            Key::BracketRight | Key::KeyD => self.adjacent_scene(1),
            _ => return false,
        }
        true
    }
    fn adjacent_scene(&mut self, dir: i32) {
        if let Some(study) = &mut self.inspect {
            study.cycle(dir);
            self.gallery.locate(study.subject);
        }
    }
    pub fn gallery_pad(&mut self, button: Pad) {
        self.gallery.typing = false;
        let browsing = self.gallery.open && !self.hidden;
        match button {
            Pad::DPadLeft if browsing => self.gallery.rotate_filter(-1),
            Pad::DPadRight if browsing => self.gallery.rotate_filter(1),
            Pad::DPadUp if browsing => self.gallery.focus(self.gallery.cursor.saturating_sub(1)),
            Pad::DPadDown if browsing => self.gallery.focus(self.gallery.cursor + 1),
            Pad::DPadLeft => self.adjacent_scene(-1),
            Pad::DPadRight => self.adjacent_scene(1),
            Pad::DPadUp => self.gallery_action(Nudge(1)),
            Pad::DPadDown => self.gallery_action(Nudge(-1)),
            Pad::LeftTrigger => self.scroll(-1.),
            Pad::RightTrigger => self.scroll(1.),
            Pad::South if browsing && !self.gallery.results().is_empty() => self.choose_scene(),
            Pad::South if browsing => {
                // A controller can take over a search typed on the keyboard.
                // Keep the current scene and leave the unfiltered list open.
                self.gallery.query.clear();
                self.gallery.refresh();
            }
            Pad::Start => self.gallery_action(Play),
            Pad::South if !browsing => self.gallery_action(Play),
            Pad::West => self.gallery_action(Browse),
            Pad::North => self.hidden ^= true,
            Pad::Select => self.gallery_action(Reset),
            Pad::RightThumb => self.gallery_action(Follow),
            Pad::LeftThumb => self.gallery_action(Speed),
            Pad::East => self.back(),
            _ => {}
        }
    }
    fn gallery_action(&mut self, button: Button) {
        let Some(study) = self.inspect.as_mut() else {
            return;
        };
        let g = &mut self.gallery;
        g.typing = false;
        if matches!(button, Compare | Look(_) | Browse | Search) {
            g.tuning = false;
        }
        let t = &mut g.study.tuning;
        match button {
            Tune => {
                g.tuning ^= true;
                g.open = false;
                g.study.grid = false;
                g.study.pick = 0;
                self.hidden = false;
                g.release();
            }
            Tailor => {
                g.tailoring ^= true;
                g.selected = 0;
                g.notice = "";
            }
            Cloak(_) | Colony => {
                if button == Colony {
                    study.colony = (study.colony + 1) % 4;
                }
                study.cloak(button == Cloak(true), button == Colony);
                g.locate(study.subject);
                g.release();
            }
            Bank(n) => {
                t.active = n;
                g.notice = "";
            }
            Adjust(i, delta) => {
                g.selected = i;
                t.adjust(i + if g.tailoring { 5 } else { 0 }, delta);
                g.notice = "";
            }
            Defaults => {
                t.banks[t.active].fill(10);
                g.notice = "Restored defaults";
            }
            Preset(save) => g.preset = Some((save, *t)),
            Compare | Look(_) => {
                if let Look(index) = button {
                    g.study.pick = index;
                    g.study.grid = false;
                } else {
                    g.study.grid = g.open || !g.study.grid;
                }
                g.open = false;
                self.hidden = false;
                g.release();
            }
            Sample(j) => {
                let subject = crate::flight::study::SAMPLES[j].0;
                study.select(subject);
                g.locate(subject);
                g.release();
            }
            Browse => {
                g.open = self.hidden || !g.open;
                self.hidden = false;
                g.release();
            }
            Search => {
                self.hidden = false;
                g.typing = true;
                g.open = true;
            }
            Clear => {
                self.hidden = false;
                g.query.clear();
                g.refresh();
                g.typing = true;
            }
            Tab(tab) => {
                g.filter = tab;
                g.refresh();
            }
            Item(row) | RowPlay(row) => {
                if let Some(&subject) = g.results().get(row) {
                    if subject != study.subject {
                        study.select(subject);
                    } else if matches!(button, RowPlay(_)) {
                        study.play();
                    }
                    g.focus(row);
                }
            }
            Page(dir) => g.page(dir * ROWS as i32),
            Effect(index) => {
                let e = &mut g.effects;
                match index {
                    0 => e.bloom ^= true,
                    1 => e.reflections ^= true,
                    2 => e.rim ^= true,
                    3 => e.particles ^= true,
                    _ => {}
                }
            }
            Sound => self.toggle_sound(),
            Follow => study.recenter(),
            Exit => self.back(),
            Play | Reset | Nudge(_) => {
                let subject = study.subject;
                match button {
                    Play => study.play(),
                    Reset => study.reset(),
                    Nudge(dir) => study.nudge(dir),
                    _ => {}
                }
                if subject != study.subject {
                    g.locate(study.subject);
                }
            }
            Speed => study.set_rate(match study.rate() {
                0.25 => 0.5,
                0.5 => 1.,
                1. => 2.,
                _ => 0.25,
            }),
            Seek | Panel => {}
        }
    }
    pub fn gallery_move(&mut self, position: Option<Vec2>, size: Vec2) {
        let Some(study) = &mut self.inspect else {
            return;
        };
        let g = &mut self.gallery;
        let Some(p) = position.filter(|p| p.is_finite()).map(|uv| uv * size) else {
            g.over = None;
            return;
        };
        if self.hidden || self.menu.is_some() {
            g.over = None;
            return;
        }
        let layout = Layout::new(size);
        g.over = layout.hit(g, study.subject.last_tick().is_some(), p);
        if g.dragging {
            scrub(study, &layout, p.x);
        }
    }
    pub fn gallery_click(&mut self, position: Option<Vec2>, size: Vec2, down: bool) {
        let Some(study) = &mut self.inspect else {
            return;
        };
        study.held = false;
        self.gallery.dragging = false;
        if !down {
            return;
        }
        self.gallery.typing = false;
        if let Some(p) = position.filter(|p| p.is_finite()).map(|uv| uv * size)
            && !self.hidden
        {
            let layout = Layout::new(size);
            if let Some(button) = layout.hit(&self.gallery, study.subject.last_tick().is_some(), p)
            {
                if button == Seek {
                    self.gallery.dragging = true;
                    scrub(study, &layout, p.x);
                } else {
                    self.gallery_action(button);
                    // A click can change pages or collapse the whole list.
                    // Refresh hover even when the pointer hasn't moved.
                    self.gallery_move(position, size);
                }
                return;
            }
        }
        study.held = true;
    }
    pub fn gallery_wheel(&mut self, uv: Option<Vec2>, size: Vec2, delta: f32) -> bool {
        if self.inspect.is_none() || self.hidden || !delta.is_finite() {
            return false;
        }
        let g = &mut self.gallery;
        if g.open && uv.is_some_and(|p| Layout::new(size).list.contains(p * size)) {
            g.wheel -= delta.clamp(-3., 3.);
            let step = g.wheel.trunc() as i32;
            if step != 0 {
                g.wheel -= step as f32;
                g.page(step);
            }
            return true;
        }
        false
    }
    /// A new clip, seek, stop or resume cuts off the previous effect tail.
    /// Scrubbing is silent, even while dragging through a contact frame.
    pub fn reel_audio(&self) -> Option<(u64, bool)> {
        let study = self.inspect.as_ref()?;
        Some((study.generation, study.playing && study.replay().is_some()))
    }
}

fn scrub(study: &mut Inspection, layout: &Layout, x: f32) {
    if let Some(end) = study.subject.last_tick() {
        let fraction = ((x - layout.rail.at.x) / layout.rail.size.x).clamp(0., 1.);
        study.seek((fraction * f32::from(end)).round() as u16);
    }
}
