//! The recorded take. The rules' own rehearsal decides, and this turns the
//! decision into the same stick, trigger and key events a player sends.
use super::super::{
    camera::View,
    capture::{aim, feed},
    session::Session,
    sound::Cue,
};
use cf_gameplay::flight::{HZ, Pose, rival::rehearsal::Pilot, wrap};
use winit::keyboard::KeyCode as Key;

/// Whole seconds, with the bow and a moment after it.
pub(in crate::flight) const TICKS: u16 = 40 * HZ as u16;
pub(super) const ASPECT: f32 = 16. / 9.;

#[derive(Clone)]
pub(in crate::flight) struct Take(pub(super) Pilot);

impl Default for Take {
    fn default() -> Self {
        Self(Pilot::film())
    }
}

impl Take {
    pub(in crate::flight) fn step(
        &mut self,
        s: &mut Session,
        play: impl FnMut(Cue, f32, f32),
    ) -> (Pose, View) {
        self.press(s);
        s.advance(1. / f64::from(HZ), ASPECT, play)
    }

    pub(super) fn press(&mut self, s: &mut Session) {
        if let Some(bout) = &s.rival {
            let mut input = self.0.input(&bout.rival, &s.game);
            // Look down the lane before leaving the ground.
            input.launch &= wrap(s.camera.yaw - input.yaw).abs() < 0.12;
            aim(s, input.yaw, 0.1, input);
            // The scout leaves along the lens, so sight the line first.
            if input.feint && wrap(s.camera.yaw - input.yaw).abs() < 0.06 {
                s.key(Key::KeyQ, true);
                s.key(Key::KeyQ, false);
            }
            s.key(Key::AltLeft, input.hover);
            feed(s, input, false);
        }
    }
}
