use super::{Folio, Hit, Layout, Page, Session, destination, done, quests};
use cf_gameplay::flight::journey::{Lead, Outfit, Place, Progress};
use gilrs::Button;
use glam::Vec2;
use winit::keyboard::KeyCode as Key;

enum Action {
    Read(Lead),
    Review(Page),
    Locate(Place),
    Track(Lead),
    Wear,
    Fit,
    Prepare,
    Pose,
    Close,
}

impl Folio {
    pub(in crate::flight) fn primary_label(&self, p: Progress, can_fit: bool) -> &'static str {
        self.primary(p, can_fit).0
    }
    // Render the very same command that a click or confirmation will run.
    fn primary(&self, p: Progress, can_fit: bool) -> (&'static str, Action) {
        use Action::*;
        let pin = p.outing.pin;
        let home = ("Show Aviary", Locate(Place::Aviary));
        let square = ("Show Festival Square", Locate(Place::Square));
        // Enter on another page should never throw away a preview. The
        // separate Close control and Escape still leave without applying it.
        let close = || {
            for (tab, label) in [
                (Page::Wardrobe, "Review wardrobe"),
                (Page::Colony, "Review colony"),
                (Page::Techniques, "Review bend"),
            ] {
                if tab != self.page && self.changed_on(tab, p) {
                    return (label, Review(tab));
                }
            }
            ("Close journal", Close)
        };
        match self.page {
            Page::Map => {
                let at = self.district();
                let tracked = super::tracked_quest(p);
                let here = || quests(p).filter(|&l| destination(p, l) == at);
                let lead = tracked
                    .filter(|&l| destination(p, l) == at)
                    .or_else(|| here().find(|&l| !done(p, l)))
                    .or_else(|| here().next());
                match (lead, tracked) {
                    (Some(l), _) => ("View quests here", Read(l)),
                    (None, Some(l)) => ("View tracked quest", Read(l)),
                    (None, None) => ("View quests", Read(Lead::Story)),
                }
            }
            Page::Quests => {
                let lead = self.lead(p);
                if done(p, lead) || (pin == lead && lead == Lead::Story) {
                    ("Show on map", Locate(destination(p, lead)))
                } else if pin == lead || lead == Lead::Story {
                    let label = if done(p, Lead::Story) {
                        "Clear tracking"
                    } else {
                        "Follow story"
                    };
                    (label, Track(Lead::Story))
                } else {
                    ("Track quest", Track(lead))
                }
            }
            Page::Wardrobe if self.changed(p) => ("Wear this look", Wear),
            Page::Wardrobe if self.flying => ("View standing", Pose),
            Page::Wardrobe => ("View in flight", Pose),
            Page::Colony if !p.trusted => ("Show gardens", Locate(Place::Garden)),
            Page::Colony if p.place != Place::Aviary => home,
            Page::Colony if can_fit && self.changed(p) => ("Set colony", Fit),
            Page::Colony => close(),
            Page::Techniques if self.preparing(p) && self.changed(p) => ("Prepare bend", Prepare),
            Page::Techniques => match self.row {
                4 if !p.outing.curve && p.opened() => ("Find the carp", Read(Lead::Carp)),
                4 if !p.outing.curve => ("Show Silk Canal", Locate(Place::Canal)),
                5 if !p.finished => ("View story", Read(Lead::Story)),
                2 | 3 | 5 if p.place != Place::Square => square,
                2 | 3 | 5 => close(),
                _ if p.place != Place::Aviary => home,
                _ => close(),
            },
        }
    }
}

fn shift(i: usize, dir: i32, count: usize) -> usize {
    (i as i32 + dir).rem_euclid(count as i32) as usize
}

impl Session {
    pub(in crate::flight) fn journal_key(&mut self, k: Key) {
        // A deliberate key adjustment takes over until the stick recentres.
        self.stop_fitting();
        match k {
            Key::Escape | Key::Backspace => self.close_journal(),
            Key::KeyM => self.toggle_sound(),
            Key::Digit1 => self.book_action(Hit::Tab(Page::Map)),
            Key::Digit2 => self.book_action(Hit::Tab(Page::Quests)),
            Key::Digit3 => self.book_action(Hit::Tab(Page::Wardrobe)),
            Key::Digit4 => self.book_action(Hit::Tab(Page::Colony)),
            Key::Digit5 => self.book_action(Hit::Tab(Page::Techniques)),
            Key::Tab | Key::KeyE | Key::PageDown => self.book_tab(1),
            Key::KeyQ | Key::PageUp => self.book_tab(-1),
            Key::ArrowUp | Key::KeyW => self.book_step(-1),
            Key::ArrowDown | Key::KeyS => self.book_step(1),
            Key::ArrowLeft | Key::KeyA => self.book_edit(-1),
            Key::ArrowRight | Key::KeyD => self.book_edit(1),
            Key::Enter | Key::Space => self.book_action(Hit::Apply),
            Key::KeyR => self.book_action(Hit::Undo),
            Key::KeyV => self.book_preview(),
            Key::Comma => self.book_action(Hit::Turn(-1)),
            Key::Period => self.book_action(Hit::Turn(1)),
            Key::Minus | Key::NumpadSubtract => self.book_zoom(-1.),
            Key::Equal | Key::NumpadAdd => self.book_zoom(1.),
            _ => (),
        }
    }
    pub(in crate::flight) fn journal_pad(&mut self, b: Button) {
        match b {
            Button::East | Button::Start => self.close_journal(),
            Button::South => self.book_action(Hit::Apply),
            Button::North => self.book_preview(),
            Button::West => self.book_action(Hit::Undo),
            Button::LeftTrigger => self.book_tab(-1),
            Button::RightTrigger => self.book_tab(1),
            Button::LeftTrigger2 => self.book_action(Hit::Turn(-1)),
            Button::RightTrigger2 => self.book_action(Hit::Turn(1)),
            Button::DPadUp => self.book_step(-1),
            Button::DPadDown => self.book_step(1),
            Button::DPadLeft => self.book_edit(-1),
            Button::DPadRight => self.book_edit(1),
            _ => (),
        }
    }
    pub(in crate::flight) fn journal_click(
        &mut self,
        pointer: Option<Vec2>,
        extent: Vec2,
        down: bool,
    ) {
        if !down {
            self.folio.drag = None;
            self.journal_hover(pointer, extent);
            return;
        }
        self.journal_hover(pointer, extent);
        if self.folio.over == Some(Hit::Preview) {
            self.folio.drag = pointer;
        } else if let Some(hit) = self.folio.over {
            self.book_action(hit);
            if self.journal_open() {
                self.journal_hover(pointer, extent);
            }
        }
    }
    pub(in crate::flight) fn journal_hover(&mut self, pointer: Option<Vec2>, extent: Vec2) {
        let Some(n) = &self.night else { return };
        let Some(at) = pointer.filter(|v| v.is_finite()) else {
            self.folio.release();
            return;
        };
        self.pad = false;
        if let Some(old) = self.folio.drag {
            self.folio.angle -= (at.x - old.x) * 8.;
            self.folio.drag = Some(at);
            return;
        }
        self.folio.over =
            Layout::new(extent).hit(&self.folio, n.progress, n.can_fit(&self.game), at * extent);
    }
    pub(in crate::flight) fn book_zoom(&mut self, amount: f32) {
        if self.folio.page == Page::Wardrobe && amount.is_finite() {
            self.folio.zoom = self.fitting_zoom(amount);
        }
    }
    fn book_preview(&mut self) {
        if self.folio.page == Page::Techniques {
            // Watch move plays in the Dev viewer. Regular has nothing to open.
            #[cfg(feature = "dev-viewer")]
            self.book_action(Hit::Watch);
            return;
        }
        self.book_action(Hit::Pose);
    }
    fn book_tab(&mut self, dir: i32) {
        let i = shift(self.folio.page as usize, dir, Page::ALL.len());
        self.book_action(Hit::Tab(Page::ALL[i]));
    }
    pub(in crate::flight) fn book_step(&mut self, dir: i32) {
        let Some(n) = &self.night else { return };
        let row = shift(self.folio.row, dir, self.folio.rows(n.progress));
        self.book_action(Hit::Row(row));
    }
    pub(in crate::flight) fn book_edit(&mut self, dir: i32) {
        if matches!(self.folio.page, Page::Map | Page::Quests) {
            self.book_tab(dir);
        } else {
            self.book_action(Hit::Change(self.folio.row, dir))
        }
    }
    fn book_action(&mut self, hit: Hit) {
        let Some(n) = &self.night else { return };
        let p = n.progress;
        let f = &mut self.folio;
        #[cfg(feature = "dev-viewer")]
        if hit == Hit::Watch {
            if let Some(subject) = f.watch(p) {
                f.release();
                self.watch_move(subject);
            }
            return;
        }
        f.note = None;
        f.release();
        match hit {
            Hit::Close => self.close_journal(),
            Hit::Tab(page) => f.tab(page, p),
            Hit::Node(place) => f.row = place as usize,
            Hit::Row(row) if row < f.rows(p) => f.row = row,
            Hit::Change(row, dir) if row < f.rows(p) => {
                f.row = row;
                if !f.editable(row, p, n.can_fit(&self.game)) {
                    return;
                }
                match f.page {
                    Page::Wardrobe => {
                        let mut choice = f.garment(row);
                        for _ in 0..3 {
                            choice = shift(choice as usize, dir, 3) as u8;
                            if Outfit::available(p, row, choice) {
                                break;
                            }
                        }
                        match row {
                            0 => f.outfit.mask = choice,
                            1 => f.outfit.mantle = choice,
                            2 => f.outfit.sash = choice,
                            _ => f.outfit.dye = choice,
                        }
                    }
                    Page::Colony => f.groups[row] = p.cycle(f.groups[row], dir),
                    Page::Techniques => f.tight ^= true,
                    _ => (),
                }
            }
            Hit::Apply => self.book_apply(),
            Hit::Undo => match f.page {
                Page::Wardrobe => {
                    f.outfit = p.outing.outfit;
                    f.inspection = Vec2::ZERO;
                    f.angle = 0.;
                    f.zoom = 0.;
                    f.flying = false;
                }
                Page::Colony => f.groups = p.groups,
                Page::Techniques => f.tight = p.outing.tight,
                _ => (),
            },
            Hit::Turn(dir) if f.page == Page::Wardrobe => f.angle += dir as f32 * 0.52,
            Hit::Pose if f.page == Page::Wardrobe => f.flying ^= true,
            _ => (),
        }
    }
    fn book_apply(&mut self) {
        let Some(n) = &mut self.night else { return };
        let p = n.progress;
        let f = &mut self.folio;
        match f.primary(p, n.can_fit(&self.game)).1 {
            Action::Review(page) => f.tab(page, p),
            Action::Read(lead) => {
                f.tab(Page::Quests, p);
                f.row = quests(p).position(|q| q == lead).unwrap_or_default();
            }
            Action::Locate(place) => {
                f.tab(Page::Map, p);
                f.row = place as usize;
            }
            Action::Track(pin) => {
                n.progress.outing.pin = pin;
                let on_hold = pin != Lead::Encore && n.hall.pause_song();
                f.note = Some(match pin {
                    Lead::Story if on_hold => "Duet paused. Free to roam.",
                    Lead::Story if done(p, pin) => "Free to roam.",
                    _ if on_hold => "Duet paused. Resume at the front row.",
                    Lead::Story => "Following the main story.",
                    _ => "Following this quest.",
                });
            }
            Action::Wear => {
                if !f.outfit.valid(p) {
                    return;
                }
                n.progress.outing.outfit = f.outfit;
                f.note = Some("Wearing this look.");
            }
            Action::Fit => {
                for (i, species) in f.groups.into_iter().enumerate() {
                    n.fit_group(&mut self.game, i, species);
                }
                f.note = Some("Ready for a practice pass.");
            }
            Action::Prepare => {
                n.progress.outing.tight = f.tight;
                f.note = Some("Bend prepared.");
            }
            Action::Pose => f.flying = !f.flying,
            Action::Close => return self.close_journal(),
        }
        if p != n.progress {
            self.checkpoint = Some(n.progress);
            self.saved = 1.7;
            f.revision = f.revision.wrapping_add(1);
        }
    }
}
