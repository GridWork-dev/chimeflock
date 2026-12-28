//! All devices share the same commands. An intentional detour retains a
//! continuously held hover. A real loss of focus releases every input.
use super::{
    input::{Action, Controls},
    panel::{Choice, Panel},
    practice::Practice,
    session::Session,
};
use gilrs::Button;
#[cfg(test)]
use glam::Vec2;
use winit::keyboard::KeyCode as Key;

#[cfg(test)]
mod tests;

impl Session {
    /// The chapter writes the crossing or win when the transition finishes.
    /// Keep the old checkpoint until then and do not let retry restore it.
    pub(super) fn transition_committed(&self) -> bool {
        self.comparison.is_none()
            && self
                .night
                .as_ref()
                .is_some_and(|n| n.in_bow() || n.in_passage())
    }
    pub(super) fn awaiting_checkpoint(&self, choice: Choice) -> bool {
        matches!(
            choice,
            Choice::Reset
                | Choice::Home
                | Choice::Title
                | Choice::Practice
                | Choice::Compare
                | Choice::Runs
                | Choice::Journal
        ) && self.transition_committed()
    }
    fn retry_menu(&self) -> bool {
        !self.viewing()
            && self.menu.is_some()
            && matches!(
                self.panel,
                Panel::Square
                    | Panel::Journey
                    | Panel::Trial
                    | Panel::Pass
                    | Panel::Finish
                    | Panel::Broken
            )
    }
    pub(super) fn release_inputs(&mut self, keep_brake: bool) {
        if keep_brake {
            self.pause_controls();
            self.controls = std::mem::take(&mut self.controls).brake_only();
        } else {
            self.timeline.clear();
            self.controls = Controls::default();
        }
        self.gesture.cancel_preparation();
        self.stop_audition();
        #[cfg(feature = "dev-viewer")]
        if let Some(i) = &mut self.inspect {
            i.held = false;
            self.gallery.release();
        }
    }
    fn stop_audition(&mut self) {
        #[cfg(feature = "dev-viewer")]
        {
            self.audio.play = false;
        }
    }
    /// Focus loss, occlusion and disconnect can swallow a physical release.
    pub fn suspend(&mut self) {
        self.release_inputs(false);
        self.binding = None;
        self.reserved = false;
        if self.journal_open() {
            self.stop_fitting();
            self.folio.release();
            return;
        }
        #[cfg(feature = "dev-viewer")]
        if let Some(study) = &mut self.inspect {
            // In inspection the only running clock belongs to this take.
            // Never expose the host menu or its retry after losing focus.
            if study.playing {
                study.play();
            }
            return;
        }
        if self.menu.is_none() {
            self.pause(true);
        }
    }
    pub fn pause(&mut self, paused: bool) {
        // The viewer can open its own sound desk even when it was entered
        // from the host's desk. Keep that outer return address intact.
        #[cfg(feature = "dev-viewer")]
        if self.inspect.is_none() {
            self.listen_from = None;
        }
        self.binding = None;
        self.panel = self.root_panel();
        if self.title || matches!(self.panel, Panel::Broken | Panel::Finish) {
            self.release_inputs(false);
        } else if self.viewing() {
            self.release_inputs(true);
        } else if paused {
            self.pause_controls();
            self.gesture.cancel_preparation();
        }
        self.stop_audition();
        self.menu = (paused
            || (self.title && !self.viewing())
            || matches!(self.panel, Panel::Broken | Panel::Finish))
        .then_some(0);
        if self.menu.is_none() {
            // Resume on the device that closed the menu. A controller must
            // drop an old grab, while mouse flight needs both clicks for combat.
            self.want_mouse = !self.pad
                && (self.want_mouse || self.comparison.is_some() || self.gesture.flying());
        }
        self.idle = 0.;
    }
    pub(super) fn open(&mut self, page: Panel) {
        #[cfg(feature = "dev-viewer")]
        let source = self.menu.map(|row| (self.panel, row));
        self.pause(true);
        #[cfg(feature = "dev-viewer")]
        if page == Panel::Listen && self.inspect.is_none() {
            self.listen_from = source;
            self.release_inputs(true);
        }
        self.panel = page;
    }
    pub fn back(&mut self) {
        if self.journal_open() {
            return self.close_journal();
        }
        if self.binding.take().is_some() {
            return;
        }
        #[cfg(feature = "dev-viewer")]
        if self.leave_sound_desk() {
            return;
        }
        #[cfg(feature = "dev-viewer")]
        if self.menu.is_none() && self.inspect.is_some() {
            return self.inspection(None);
        }
        if self.menu.is_some() && !self.panel.root() {
            let parent = self.panel.parent(self.root_panel());
            self.menu = Some(parent.home_row(self.panel));
            self.panel = parent;
            self.stop_audition();
        } else if self.menu.is_some() {
            if !matches!(
                self.panel,
                Panel::First | Panel::Title | Panel::Broken | Panel::Finish
            ) {
                self.pause(false);
            }
        } else {
            self.pause(true);
        }
    }
    /// Whether the two bows of the robe's trial have the controls.
    pub(super) fn rival_holds(&self) -> bool {
        #[cfg(feature = "dev-viewer")]
        return self
            .rival
            .as_ref()
            .is_some_and(|bout| bout.rival.holds(&self.game));
        #[cfg(not(feature = "dev-viewer"))]
        false
    }
    pub(super) fn exercise(&mut self, bell: bool) {
        self.title = false;
        self.night = None;
        self.run = None;
        self.comparison = None;
        self.new_best = false;
        self.binding = None;
        self.practice = bell.then(Practice::default);
        #[cfg(feature = "dev-viewer")]
        {
            self.rival = None;
            self.game.rehearse_bats([false; 3]);
        }
        self.restart();
        self.hidden = false;
        self.stop_audition();
    }
    pub(super) fn toggle_sound(&mut self) {
        if !self.audio_available {
            if self.menu.is_none() {
                self.tell("Sound unavailable");
            }
            return;
        }
        self.options.muted ^= true;
        #[cfg(feature = "dev-viewer")]
        {
            self.audio.play = self.listening() && !self.options.muted;
        }
        if self.menu.is_none() {
            self.tell(if self.options.muted {
                "Sound off"
            } else {
                "Sound on"
            });
        }
    }
    pub fn scroll(&mut self, amount: f32) {
        #[cfg(feature = "dev-viewer")]
        if let Some(i) = &mut self.inspect {
            return i.zoom(amount);
        }
        self.zoom_by(amount);
    }
    pub fn recovering(&self) -> bool {
        self.panel == Panel::Broken
            && self.menu.is_some()
            && !self.options.steady
            && self.fracture_age < 0.9
    }
    pub fn move_selection(&mut self, delta: i32) {
        if self.journal_open() {
            return self.book_step(delta);
        }
        if self.recovering() {
            return;
        }
        if self.binding.is_none()
            && let Some(current) = self.menu
        {
            self.menu =
                Some((current as i32 + delta).rem_euclid(self.panel.rows().len() as i32) as usize);
        }
    }
    pub fn menu_button(&mut self, button: Button) {
        if self.journal_open() {
            return self.journal_pad(button);
        }
        match button {
            Button::Select if self.retry_menu() => self.reset(),
            Button::South => self.choose(1, true),
            Button::East => self.back(),
            Button::DPadUp => self.move_selection(-1),
            Button::DPadDown => self.move_selection(1),
            Button::DPadLeft => self.choose(-1, false),
            Button::DPadRight => self.choose(1, false),
            _ => {}
        }
    }
    pub fn choose(&mut self, dir: i32, confirm: bool) {
        if self.pad && confirm {
            self.want_mouse = false;
        }
        if self.journal_open() {
            return if confirm {
                self.journal_key(Key::Enter)
            } else {
                self.book_edit(dir)
            };
        }
        if self.recovering() {
            // A confirm can skip the fracture. Never choose an invisible row.
            if confirm {
                self.fracture_age = 2.;
                self.menu = Some(0);
            }
            return;
        }
        if self.binding.is_some() {
            return;
        }
        let Some(selected) = self.menu else {
            return;
        };
        let Some(&item) = self.panel.rows().get(selected) else {
            return;
        };
        if self.awaiting_checkpoint(item) {
            return;
        }
        match item {
            Choice::New if confirm && self.checkpoint.is_some() => self.open(Panel::Replace),
            Choice::New | Choice::Confirm if confirm => self.resume_journey(Default::default()),
            Choice::Recover if confirm && self.comparison.is_some() => self.reset(),
            Choice::Home if confirm && self.comparison.is_some() => self.open(Panel::Styles),
            Choice::Continue | Choice::Night | Choice::Recover if confirm => {
                self.resume_journey(self.checkpoint.unwrap_or_default())
            }
            Choice::Home if confirm => {
                let mut progress = self.checkpoint.unwrap_or_default();
                progress.place = cf_gameplay::flight::journey::Place::Aviary;
                progress.upstream = false;
                self.resume_journey(progress);
            }
            Choice::Title if confirm => self.front(),
            Choice::Journal if confirm => self.open_journal(),
            Choice::Keys if confirm => self.open(Panel::Keys),
            Choice::Pad if confirm => self.open(Panel::Pad),
            Choice::Bind(index) if confirm => {
                self.release_inputs(true);
                self.binding = Some(index);
                self.reserved = false;
            }
            Choice::Defaults if confirm => {
                self.release_inputs(true);
                // Unlike a single binding, Defaults never enters a listening
                // state. Claim axes that were held before the reset.
                self.activity = self.activity.wrapping_add(1);
                let brake = self.keys.pace_key().0;
                self.keys.reset(self.panel == Panel::Pad);
                self.bindings_changed(brake);
            }
            Choice::Play if confirm => self.pause(false),
            Choice::Practice if confirm => self.open(Panel::Practice),
            Choice::Settings if confirm => self.open(Panel::Settings),
            Choice::Compare if confirm => {
                self.open(Panel::Styles);
                self.menu = Some(self.comparison.as_ref().map_or(0, |t| t.style as usize));
            }
            Choice::Fly(style) if confirm => self.compare(style),
            Choice::Flight if confirm => self.exercise(false),
            Choice::DoubleTurn if confirm => self.double_turn(),
            Choice::Bell if confirm => self.exercise(true),
            #[cfg(feature = "dev-viewer")]
            Choice::Rival if confirm => self.face_rival(),
            #[cfg(feature = "dev-viewer")]
            Choice::Bats if confirm => self.bat_trial(false, true),
            Choice::Runs if confirm => self.open(Panel::Runs),
            Choice::Rooftops if confirm => {
                self.start_run(cf_gameplay::flight::journey::Place::Street)
            }
            Choice::River if confirm => self.start_run(cf_gameplay::flight::journey::Place::Canal),
            #[cfg(feature = "dev-viewer")]
            Choice::Inspect if confirm => self.inspection(None),
            Choice::Controls if confirm => self.open(Panel::Controls),
            Choice::Picture if confirm => self.open(Panel::Picture),
            Choice::Sound if confirm => self.open(Panel::Sound),
            #[cfg(feature = "dev-viewer")]
            Choice::Listen if confirm => self.open(Panel::Listen),
            Choice::Reset if confirm => self.reset(),
            Choice::Quit if confirm => self.quit = true,
            Choice::Back if confirm => self.back(),
            Choice::Look => {
                self.options.sensitivity =
                    (self.options.sensitivity + dir as f32 * 0.1).clamp(0.2, 2.5)
            }
            Choice::Zoom => self.zoom_by(-dir as f32),
            Choice::Pitch => self.options.invert ^= true,
            Choice::Pilot => {
                self.records.free_look ^= true;
                self.coach.rebound();
            }
            Choice::Motion => self.options.steady ^= true,
            Choice::Audio => self.toggle_sound(),
            Choice::Volume(part) => self.levels.step(part, dir, confirm),
            Choice::Guidance => self.options.guidance = self.options.guidance.step(dir),
            Choice::Bloom => self.options.effects.bloom ^= true,
            Choice::Rim => self.options.effects.rim ^= true,
            Choice::Reflection => self.options.effects.reflections ^= true,
            Choice::Particles => self.options.effects.particles ^= true,
            #[cfg(feature = "dev-viewer")]
            Choice::Sample | Choice::Collection | Choice::Audition | Choice::Mix | Choice::Pan => {
                self.sound_desk(item, dir, confirm)
            }
            _ => {}
        }
    }
    fn bindings_changed(&mut self, brake: Key) {
        // A reassigned modifier will deliver its key-up to a different command.
        if self.keys.pace_key().0 != brake {
            self.controls.key(Key::AltLeft, false);
            self.controls.key(Key::AltRight, false);
        }
        self.coach.rebound();
    }
    #[cfg(any(feature = "dev-viewer", test))]
    pub fn key(&mut self, k: Key, down: bool) {
        self.key_at(k, down, 0.);
    }
    pub fn key_at(&mut self, k: Key, down: bool, since_redraw: f64) {
        if !down {
            if let Some(k) = self.keys.key(k) {
                self.queue(Action::Key(k, false), since_redraw);
            }
            return;
        }
        if let Some(index) = self.binding {
            let brake = self.keys.pace_key().0;
            let rebound =
                self.panel == Panel::Keys && k != Key::Escape && self.keys.bind_key(index, k);
            if rebound {
                self.bindings_changed(brake);
            }
            if k == Key::Escape || rebound {
                self.binding = None;
                self.reserved = false;
            } else if self.panel == Panel::Keys {
                self.reserved = true;
            }
            return;
        }
        self.pad = false;
        if self.journal_open() {
            return self.journal_key(k);
        }
        if k == Key::Enter
            && self.menu.is_none()
            && !self.viewing()
            && self.root_panel() == Panel::Journey
        {
            return self.open_journal();
        }
        #[cfg(feature = "dev-viewer")]
        if self.gallery_key(k) {
            return;
        }
        // A style shortcut keeps its meaning in every trial submenu,
        // including inspection and the sound desk.
        if (self.panel == Panel::Styles || self.comparison.as_ref().is_some_and(|c| !c.double_turn))
            && let Some(index) = [Key::Digit1, Key::Digit2, Key::Digit3]
                .iter()
                .position(|&key| key == k)
        {
            self.compare(super::comparison::Style::ALL[index]);
            return;
        }
        // The number row changes activities only in the training square
        // or on an explicit chooser. A stray tap above W must not abandon
        // a live ceremony, a run, an inspection or a pending dialog.
        // A freshly entered district still has the default panel until
        // its first pause. Check the live activity as well as the page.
        let square = self.night.is_none() && self.panel == Panel::Square;
        let exercises = !self.viewing()
            && (square || matches!(self.panel, Panel::First | Panel::Title | Panel::Practice));
        match k {
            Key::Escape => return self.back(),
            Key::KeyM => return self.toggle_sound(),
            Key::KeyR if self.retry_menu() => return self.reset(),
            Key::Digit1 if exercises => return self.exercise(false),
            Key::Digit2 if exercises => return self.exercise(true),
            #[cfg(feature = "dev-viewer")]
            Key::Digit4 | Key::Digit5
                if square
                    && !self.viewing()
                    && self.menu.is_none()
                    && (self.practice.is_some() || self.rival.is_some()) =>
            {
                let robe = k == Key::Digit5;
                let bats = robe != self.rival.is_some() || !self.game.bats()[2];
                return self.bat_trial(robe, bats);
            }
            Key::Digit3
                if !self.viewing()
                    && (square
                        || self.panel == Panel::Title && self.checkpoint.is_some()
                        || self.panel == Panel::Trial && self.menu.is_some()) =>
            {
                return self.resume_journey(self.checkpoint.unwrap_or_default());
            }
            #[cfg(feature = "dev-viewer")]
            Key::KeyI
                if self.panel != Panel::Replace
                    && !matches!(self.root_panel(), Panel::Broken | Panel::Finish) =>
            {
                return self.inspection(None);
            }
            #[cfg(feature = "dev-viewer")]
            Key::KeyO if !matches!(self.panel, Panel::Replace | Panel::Broken | Panel::Finish) => {
                return self.toggle_sound_desk();
            }
            _ => {}
        }
        if self.panel == Panel::Picture {
            match k {
                Key::KeyB => {
                    self.options.effects.bloom ^= true;
                    return;
                }
                Key::KeyV => {
                    self.options.effects.reflections ^= true;
                    return;
                }
                Key::KeyL => {
                    self.options.effects.rim ^= true;
                    return;
                }
                Key::KeyP => {
                    self.options.effects.particles ^= true;
                    return;
                }
                _ => {}
            }
        }
        if self.menu.is_some() {
            match k {
                Key::ArrowUp | Key::KeyW => self.move_selection(-1),
                Key::ArrowDown | Key::KeyS => self.move_selection(1),
                Key::ArrowLeft | Key::KeyA => self.choose(-1, false),
                Key::ArrowRight | Key::KeyD => self.choose(1, false),
                #[cfg(feature = "dev-viewer")]
                Key::Space if self.listening() => self.audio.play = true,
                Key::Enter | Key::NumpadEnter | Key::Space => self.choose(1, true),
                _ => {}
            }
            return;
        }
        if k == Key::KeyH {
            self.hidden ^= true;
            self.idle = 5.;
            return;
        }
        #[cfg(feature = "dev-viewer")]
        if self.viewer_key(k) {
            return;
        }
        match k {
            Key::KeyR => self.reset(),
            Key::Tab => self.queue(Action::Recenter, since_redraw),
            Key::Equal | Key::NumpadAdd => self.zoom_by(1.),
            Key::Minus | Key::NumpadSubtract => self.zoom_by(-1.),
            _ => {
                if let Some(k) = self.keys.key(k) {
                    // A keyboard launch must start delivering look deltas even
                    // when the player entered the chapter without clicking.
                    if matches!(k, Key::ShiftLeft | Key::ShiftRight) && self.mouse_aim() {
                        self.want_mouse = true;
                    }
                    self.queue(Action::Key(k, true), since_redraw);
                }
            }
        }
    }
}

#[cfg(all(test, not(feature = "dev-viewer")))]
#[test]
fn regular_build_keeps_practice_and_has_no_developer_tools() {
    for page in [
        Panel::First,
        Panel::Title,
        Panel::Practice,
        Panel::Settings,
        Panel::Replace,
        Panel::Journey,
        Panel::Journal,
        Panel::Trial,
        Panel::Pass,
        Panel::Styles,
        Panel::Finish,
        Panel::Runs,
        Panel::Broken,
        Panel::Keys,
        Panel::Pad,
        Panel::Square,
        Panel::Picture,
        Panel::Controls,
        Panel::Sound,
    ] {
        // Regular has no viewer, Sound check or robe trial to offer at all.
        let rows = format!("{:?}", page.rows());
        assert!(
            !rows.contains("Inspect")
                && !rows.contains("Listen")
                && !rows.contains("Rival")
                && !rows.contains("Bats"),
            "{page:?}"
        );
    }
    assert!(Panel::Title.rows().contains(&Choice::Practice));
    let mut s = Session::default();
    for key in [Key::KeyI, Key::KeyO] {
        s.key(key, true);
        assert!(s.menu.is_none() && !s.viewing() && !s.listening());
    }
}
