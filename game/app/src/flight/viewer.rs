//! How the shared session drives the viewer and the Sound check desk. Only
//! Dev compiles this; the session's own code asks `viewing` and `listening`.
use super::{
    camera::View,
    input::MAX_FRAME,
    inspect::{Inspection, Subject},
    panel::{Choice, Panel},
    scene::{Stage, World},
    session::Session,
    sound::{Cue, Theme},
};
use cf_gameplay::flight::Pose;
use glam::Vec2;
use winit::keyboard::KeyCode as Key;

impl Stage {
    pub(in crate::flight) fn of(subject: Option<Subject>) -> Self {
        use Subject::*;
        Self {
            no_chimes: !matches!(subject, None | Some(Moment | Chime | Square)),
            no_loose_type: !matches!(subject, None | Some(Moment | Motion | Flock)),
            no_rain: !matches!(subject, None | Some(Moment | Square)),
            no_accent: !matches!(subject, None | Some(Moment)),
        }
    }
}

impl Session {
    pub(in crate::flight) fn viewing(&self) -> bool {
        self.inspect.is_some()
    }
    pub fn listening(&self) -> bool {
        self.menu.is_some() && self.panel == Panel::Listen
    }
    /// Borrow the existing viewer without closing the journal or applying drafts.
    pub(in crate::flight) fn watch_move(&mut self, subject: Subject) {
        if self.journal_open() {
            self.inspection(Some(subject));
        }
    }
    pub(in crate::flight) fn inspection(&mut self, watch: Option<Subject>) {
        // Only the live shortcut should restart a running clock on exit.
        // Keep the menu owner through seeks, loss of focus and Sound check.
        if self.inspect.is_none() {
            self.inspect_from = Some((self.panel, self.menu, self.hidden));
        }
        self.release_inputs(true);
        self.menu = None;
        self.panel = self.root_panel();
        self.hidden = false;
        if self.inspect.take().is_none() {
            let mut pose = self.game.interpolated(self.debt as f32);
            if self.title {
                pose.time = self.title_age;
            }
            let scenery = self.night.as_ref().map_or(&self.game.court, |n| &n.scenery);
            let first = self.presented.unwrap_or_else(|| {
                self.camera
                    .clone()
                    .update(pose, scenery, 1.6, 0., self.options.steady)
            });
            let mut study = Inspection::new(pose, first, scenery, self.options.steady);
            if let Some(subject) = watch.or(self.title.then_some(Subject::FirstNight)) {
                study.select(subject);
            }
            self.gallery.begin(study.subject);
            self.gallery.open = watch.is_none();
            self.gallery.effects = self.options.effects;
            self.inspect = Some(study);
        } else if let Some((page, menu, hidden)) = self.inspect_from.take() {
            self.hidden = hidden;
            if menu.is_some() {
                self.panel = page;
                self.menu = menu;
            } else if (self.comparison.is_some() || self.gesture.flying()) && !self.pad {
                self.want_mouse = true;
            }
        }
    }
    /// Back from Sound check returns to whichever desk or viewer opened it.
    pub(in crate::flight) fn leave_sound_desk(&mut self) -> bool {
        if self.listening() && self.inspect.is_some() {
            self.pause(false);
        } else if self.listening()
            && let Some((page, row)) = self.listen_from.take()
        {
            self.panel = page;
            self.menu = Some(row);
            self.audio.play = false;
        } else {
            return false;
        }
        true
    }
    pub(in crate::flight) fn toggle_sound_desk(&mut self) {
        if !self.listening() {
            self.open(Panel::Listen);
        } else if self.listen_from.is_some() {
            self.back();
        } else {
            self.pause(false);
        }
    }
    pub(in crate::flight) fn sound_desk(&mut self, item: Choice, dir: i32, confirm: bool) {
        match item {
            Choice::Sample => self.audio.select(dir),
            Choice::Collection => self.audio.jump(dir),
            Choice::Audition if confirm => self.audio.play = true,
            Choice::Mix => {
                self.audio.solo ^= true;
                self.audio.play = true;
            }
            Choice::Pan => {
                self.audio.pan = (self.audio.pan + dir + 1).rem_euclid(3) - 1;
                self.audio.play = true;
            }
            _ => {}
        }
    }
    pub fn mouse_drag(&mut self, motion: Vec2) {
        let scale = self.look_scale();
        if self.menu.is_none()
            && let Some(i) = &mut self.inspect
            && i.held
        {
            i.turn(motion * scale);
        }
    }
    pub(in crate::flight) fn viewer_button(&mut self, button: gilrs::Button) {
        self.gallery_pad(button);
    }
    /// Typed text goes to an open search. Its key then acts on the viewer.
    pub(in crate::flight) fn viewer_text(&mut self, text: Option<&str>) -> bool {
        let typing = self.searching();
        if typing && let Some(text) = text {
            self.search_text(text);
        }
        typing
    }
    pub(in crate::flight) fn viewer_wheel(
        &mut self,
        position: Option<Vec2>,
        size: Vec2,
        step: f32,
    ) -> bool {
        self.gallery_wheel(position, size, step)
    }
    /// Keys the open viewer keeps to itself.
    pub(in crate::flight) fn viewer_key(&mut self, k: Key) -> bool {
        let Some(i) = &mut self.inspect else {
            return false;
        };
        match k {
            Key::Equal | Key::NumpadAdd => i.zoom(1.),
            Key::Minus | Key::NumpadSubtract => i.zoom(-1.),
            Key::ArrowUp | Key::ArrowDown | Key::ArrowLeft | Key::ArrowRight => {
                self.controls.key(k, true);
            }
            _ => {}
        }
        true
    }
    /// Advance the take in place of the live game while the viewer is open.
    pub(in crate::flight) fn advance_viewer(
        &mut self,
        seconds: f64,
        aspect: f32,
        play: &mut impl FnMut(Cue, f32, f32),
    ) -> Option<(Pose, View)> {
        let scale = self.look_scale();
        let study = self.inspect.as_mut()?;
        let seconds = if self.menu.is_none() {
            seconds.clamp(0., MAX_FRAME)
        } else {
            0.
        };
        study.turn(self.controls.orbit() * scale * seconds as f32);
        study.advance(seconds);
        study.drain_cues(play);
        let frame = study.frame(aspect, &self.gallery, self.hidden);
        self.age_notice(seconds as f32);
        Some(frame)
    }
    pub(in crate::flight) fn viewer_theme(&self) -> Option<Theme> {
        if !self.listening()
            && let Some(study) = &self.inspect
            && let Some(replay) = study.replay()
        {
            return Some(replay.theme());
        }
        (self.listening() || self.inspect.is_some()).then_some(Theme::Study)
    }
    /// The live frame with the viewer's print settings, and its take when open.
    pub fn world(&self) -> World<'_> {
        let live = self.live_world();
        let mut art = self.gallery.study;
        art.grid &= self.inspect.is_some() && !self.gallery.open;
        let effects = if self.inspect.is_some() {
            self.gallery.effects
        } else {
            self.options.effects
        };
        if let Some(replay) = self.inspect.as_ref().and_then(Inspection::replay) {
            let scene = replay.world();
            return World {
                study: art,
                steady: self.options.steady,
                guidance: self.options.guidance,
                route_help: if self.options.guidance.marks() {
                    scene.route_help
                } else {
                    0.
                },
                effects: super::gpu::Effects {
                    inspection: true,
                    ..effects
                },
                ..scene
            };
        }
        let world = World {
            study: art,
            effects: super::gpu::Effects {
                inspection: self.fitting().is_some()
                    || self.inspect.as_ref().is_some_and(Inspection::detail),
                ..effects
            },
            stage: Stage::of(self.inspect.as_ref().map(|s| s.subject)),
            ..live
        };
        let Some(study) = self
            .inspect
            .as_ref()
            .filter(|s| s.subject != Subject::Moment)
        else {
            return world;
        };
        World {
            title: false,
            route_help: f32::from(self.options.guidance.marks()),
            wind: 0.,
            run: None,
            night: study.night.as_ref(),
            game: &study.sample,
            wake: &study.wake,
            practice: None,
            rival: None,
            ..world
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_study_leaves_out_only_its_own_air() {
        use Subject::*;
        for subject in Subject::ALL.into_iter().map(Some).chain([None]) {
            let stage = Stage::of(subject);
            let live = matches!(subject, None | Some(Moment));
            assert_eq!(stage.no_accent, !live, "{subject:?}");
            assert_eq!(stage.no_rain, !(live || subject == Some(Square)));
            assert_eq!(
                stage.no_loose_type,
                !(live || matches!(subject, Some(Motion | Flock)))
            );
            assert_eq!(
                stage.no_chimes,
                !(live || matches!(subject, Some(Chime | Square)))
            );
        }
    }
}
