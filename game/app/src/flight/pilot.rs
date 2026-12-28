//! Scripted input for the play tests and the Dev tools. It presses the same
//! keys, buttons and axes a player does and never writes progress.
use super::{Result, input::Action, session::Session};
use cf_gameplay::flight::{DT, Input, wrap};
use gilrs::{Axis, Button};
use glam::{Quat, vec2, vec3};
use winit::keyboard::KeyCode as Key;

pub(super) fn right_click(s: &mut Session) {
    s.queue(Action::RightMouse(true), 0.);
    s.queue(Action::RightMouse(false), 0.);
}

pub(in crate::flight) fn feed(s: &mut Session, i: Input, answer: bool) {
    let turn = Quat::from_rotation_y(i.yaw - s.camera.yaw);
    let line = turn * vec3(i.movement.x, 0., -i.movement.y);
    let local = vec2(line.x, -line.z);
    // Apply the inverse dead zone, then use exactly the same buffered events
    // as the device. Key release edges and controller values land together.
    let raw = local.normalize_or_zero() * crate::flight::input::stick_deflection(local.length());
    s.queue(Action::Axis(Axis::LeftStickX, raw.x), 0.);
    s.queue(Action::Axis(Axis::LeftStickY, raw.y), 0.);
    // Release RT to launch, tapping it if we haven't wound up already.
    // LB calls the flock once, independently of the takeoff control.
    if i.launch {
        if !s.gesture.charging() {
            s.queue(Action::Analog(Button::RightTrigger2, 1.), 0.);
        }
        s.queue(Action::Analog(Button::RightTrigger2, 0.), 0.);
    } else if !i.held && s.gesture.flying() {
        s.queue(Action::Button(Button::LeftTrigger, true), 0.);
        s.queue(Action::Button(Button::LeftTrigger, false), 0.);
    }
    s.queue(Action::Button(Button::South, i.jump), 0.);
    s.queue(Action::Key(Key::KeyE, i.land), 0.);
    if answer {
        s.queue(Action::Strike, 0.);
    }
}

#[derive(Clone, Default)]
pub(in crate::flight) struct MouseLine {
    gate: usize,
    delay: u8,
    recalled: bool,
}

impl MouseLine {
    // Both the proof and the viewer sight the first hoop, draw the cloak,
    // and let one recall carry the landing across the line.
    pub(in crate::flight) fn drive(&mut self, s: &mut Session, tick: u16) -> Result<()> {
        match tick {
            0..48 => {
                self.aim(s)?;
            }
            48 => s.key(Key::ShiftLeft, true),
            49..108 => {}
            _ => {
                if tick == 108 {
                    s.key(Key::ShiftLeft, false);
                }
                if self.aim(s)? && !self.recalled {
                    right_click(s);
                    s.key(Key::KeyW, true);
                    self.recalled = true;
                }
            }
        }
        Ok(())
    }

    fn aim(&mut self, s: &mut Session) -> Result<bool> {
        let run = s.run.as_ref().ok_or("Route disappeared")?;
        let landing = run.landing();
        if self.gate != run.next {
            self.gate = run.next;
            self.delay = if landing { 0 } else { 24 };
        }
        let line = run.target() - s.game.pose.center();
        let horizontal = line.with_y(0.).length();
        if self.delay == 0 && horizontal > 1.4 {
            let yaw = wrap(s.camera.yaw - (-line.x).atan2(-line.z));
            // Aim at the actual ring even before the feet leave the paving.
            let pitch = (-line.y).atan2(horizontal);
            let tilt = pitch - s.camera.elevation;
            let limit = vec2(5., 3.75) * DT;
            s.mouse_look((vec2(yaw, tilt) * 0.14).clamp(-limit, limit), 0.);
        }
        self.delay = self.delay.saturating_sub(1);
        Ok(landing)
    }
}

impl Session {
    pub(super) fn check_frame(&mut self, frame: u64) {
        let s = self;
        match frame {
            0 => s.key(Key::KeyW, true),
            8 => s.key(Key::ShiftLeft, true),
            13 => {
                s.key(Key::ShiftLeft, false);
                s.mouse_look(glam::vec2(0., -0.68), 0.);
            }
            35 => {
                s.mouse_look(glam::vec2(0., 0.68), 0.);
                s.key(Key::ArrowRight, true);
            }
            42 => {
                s.key(Key::ArrowRight, false);
            }
            54 => s.mouse_look(glam::vec2(0., 0.74), 0.),
            62 => {
                s.mouse_look(glam::vec2(0., -0.74), 0.);
                s.queue(Action::RightMouse(true), 0.);
                s.queue(Action::RightMouse(false), 0.);
            }
            63 => s.key(Key::KeyE, true),
            79 | 82 => s.key(Key::KeyO, true),
            80 => s.key(Key::ArrowRight, true),
            81 => s.key(Key::Space, true),
            90 => s.key(Key::KeyI, true),
            91 | 92 => s.key(Key::KeyD, true),
            93 => s.key(Key::Escape, true),
            _ => {}
        }
    }
}
