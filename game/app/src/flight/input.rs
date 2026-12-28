//! Sample held controls at fixed steps. The engine timeline keeps press edges
//! until a step consumes them.
//! The controller's right stick is a rate. A mouse delta is already an angle.
use cf_gameplay::flight::Input;
use gilrs::{Axis, Button};
use glam::{Vec2, vec2};
use std::collections::HashSet;
use winit::keyboard::KeyCode as Key;

/// A mouse turn is a delta. Everything else is a held control or a press
/// edge. Keep the ordering of edges within their tick, including quick taps.
#[derive(Clone, Copy)]
pub(super) enum Action {
    Key(Key, bool),
    RightMouse(bool),
    Strike,
    Recall,
    Button(Button, bool),
    Analog(Button, f32),
    Axis(Axis, f32),
    Recenter,
}

pub(super) use cf_runtime::input::MAX_FRAME;
pub(super) const TRIGGER_PRESS: f32 = 0.42;
pub(super) const STICK_ZONE: f32 = 0.18;
const STEPS: u32 = cf_gameplay::flight::HZ as u32;
pub(super) type Timeline = cf_runtime::input::Timeline<Action, STEPS>;

impl cf_runtime::input::Controls<Action> for Controls {
    fn apply(&mut self, action: Action) -> bool {
        match action {
            Action::Key(key, down) => self.key(key, down),
            Action::RightMouse(down) => self.mouse_slip(down),
            Action::Strike => self.strike(),
            Action::Recall => self.recall = true,
            Action::Button(button, down) => self.button(button, down),
            Action::Analog(button, value) => self.analog(button, value),
            Action::Axis(axis, value) => self.axis(axis, value),
            Action::Recenter => return true,
        }
        false
    }
    // The menu can interrupt a fractional tick. Keep the current brake and
    // honor releases, but never play a queued jump, strike or launch.
    fn pause(&mut self, action: Action) {
        match action {
            Action::Key(k @ (Key::AltLeft | Key::AltRight), true) => self.key(k, true),
            Action::Button(Button::LeftThumb, true) => self.button(Button::LeftThumb, true),
            _ => self.release(action),
        }
    }
}

#[derive(Clone, Copy)]
enum Grip {
    Left,
    Right,
    Mouse,
    Trigger,
}

#[derive(Clone, Default)]
struct Slip {
    down: [bool; 4],
    launch: bool,
    released: bool,
    next_launch: bool,
}

impl Slip {
    fn set(&mut self, source: Grip, down: bool) {
        let held = self.down.contains(&true);
        self.down[source as usize] = down;
        if held == self.down.contains(&true) {
            return;
        }
        if !down {
            self.released = true;
        } else if self.released {
            self.next_launch = true;
        } else {
            self.launch = true;
        }
    }

    fn sample(&mut self) -> (bool, bool) {
        // A tap can launch and let go together. A release followed by
        // another press needs two samples so the return happens first.
        let launch = std::mem::replace(&mut self.launch, std::mem::take(&mut self.next_launch));
        let held = !std::mem::take(&mut self.released) && self.down.contains(&true);
        (launch, held)
    }
}

#[derive(Clone, Default)]
pub(super) struct Controls {
    keys: HashSet<Key>,
    pub move_stick: Vec2,
    look_stick: Vec2,
    slip: Slip,
    strike: bool,
    group: bool,
    recall: bool,
    pad_jump: bool,
    pad_group: bool,
    pad_hover: bool,
    pad_dive: f32,
    jump: bool,
    land: bool,
}

#[cfg(any(feature = "dev-viewer", test))]
/// Rehearsals start from a requested speed and pass through the same
/// controller path as live input.
pub(super) fn stick_deflection(strength: f32) -> f32 {
    STICK_ZONE + strength * (1. - STICK_ZONE)
}

fn stick(raw: Vec2) -> Vec2 {
    let strength = ((raw.length() - STICK_ZONE) / (1. - STICK_ZONE)).clamp(0., 1.);
    raw.normalize_or_zero() * strength
}

fn dive(value: f32) -> f32 {
    ((value - 0.07) / 0.93).clamp(0., 1.)
}

impl Controls {
    /// A viewer or listening visit drops steering, grips and queued actions.
    /// Retain the actual brake sources so each can still release independently.
    pub fn brake_only(mut self) -> Self {
        self.keys
            .retain(|key| matches!(key, Key::AltLeft | Key::AltRight));
        Self {
            keys: self.keys,
            pad_hover: self.pad_hover,
            ..Self::default()
        }
    }
    /// A retry keeps a held direction and the physical trigger threshold.
    /// One-shot actions belong to the old attempt. A trigger already down
    /// must be released before its next input packet can wind a new cloak.
    pub fn retry(self) -> Self {
        Self {
            keys: self
                .keys
                .into_iter()
                .filter(|key| {
                    matches!(
                        key,
                        Key::KeyW
                            | Key::KeyA
                            | Key::KeyS
                            | Key::KeyD
                            | Key::AltLeft
                            | Key::AltRight
                    )
                })
                .collect(),
            move_stick: self.move_stick,
            pad_hover: self.pad_hover,
            slip: Slip {
                down: self.slip.down,
                ..Slip::default()
            },
            ..Self::default()
        }
    }
    /// During a pause, held controls may relax but menu navigation can't
    /// introduce movement, relaunch a slip or fire a one-shot action.
    pub fn release(&mut self, action: Action) {
        match action {
            Action::Key(key, false) => self.key(key, false),
            Action::RightMouse(false) => self.mouse_slip(false),
            Action::Button(button, false) => self.button(button, false),
            Action::Analog(Button::RightTrigger2, value)
                if self.slip.down[Grip::Trigger as usize] =>
            {
                self.analog(Button::RightTrigger2, value);
            }
            Action::Analog(Button::LeftTrigger2, value) if value.is_finite() => {
                self.pad_dive = self.pad_dive.min(dive(value));
            }
            Action::Axis(axis, value) => {
                if let Some((held, value)) = self.axis_input(axis, value) {
                    *held = value.clamp(held.min(0.), held.max(0.));
                }
            }
            _ => {}
        }
    }
    pub fn key(&mut self, key: Key, pressed: bool) {
        match key {
            Key::ShiftLeft => return self.slip.set(Grip::Left, pressed),
            Key::ShiftRight => return self.slip.set(Grip::Right, pressed),
            _ => {}
        }
        if !pressed {
            self.keys.remove(&key);
            return;
        }
        if !self.keys.insert(key) {
            return;
        }
        match key {
            Key::Space => self.jump = true,
            Key::KeyE => self.land = true,
            Key::KeyJ => self.strike = true,
            Key::KeyQ => self.group = true,
            Key::KeyK => self.recall = true,
            _ => {}
        }
    }
    pub fn slow(&self) -> bool {
        self.pad_hover || self.pressed(Key::AltLeft) || self.pressed(Key::AltRight)
    }
    pub fn mouse_slip(&mut self, down: bool) {
        self.slip.set(Grip::Mouse, down);
    }
    pub fn strike(&mut self) {
        self.strike = true;
    }
    pub fn take_recall(&mut self) -> bool {
        std::mem::take(&mut self.recall)
    }
    pub fn take_group(&mut self) -> bool {
        std::mem::take(&mut self.group)
    }
    pub fn take_strike(&mut self) -> bool {
        std::mem::take(&mut self.strike)
    }
    pub fn button(&mut self, button: Button, down: bool) {
        // gilrs sends a ButtonChanged packet for both analog and digital
        // triggers. Its synthetic button edges use a different threshold.
        // Only analog() handles RT and LT, including their 0/1 packets.
        match button {
            Button::LeftThumb => self.pad_hover = down,
            Button::South => {
                self.jump |= down && !self.pad_jump;
                self.pad_jump = down;
            }
            Button::East => self.land |= down,
            Button::West => self.strike |= down,
            Button::RightTrigger => {
                self.group |= down && !self.pad_group;
                self.pad_group = down;
            }
            Button::LeftTrigger => self.recall |= down,
            _ => {}
        }
    }
    pub(super) fn holds_trigger(&self, button: Button) -> bool {
        match button {
            Button::LeftTrigger2 => self.pad_dive > 0.,
            Button::RightTrigger2 => self.slip.down[Grip::Trigger as usize],
            _ => false,
        }
    }
    pub fn analog(&mut self, button: Button, value: f32) {
        if !value.is_finite() {
            return;
        }
        match button {
            Button::LeftTrigger2 => self.pad_dive = dive(value),
            Button::RightTrigger2 => {
                let active = if self.slip.down[Grip::Trigger as usize] {
                    value > 0.19
                } else {
                    value > TRIGGER_PRESS
                };
                self.slip.set(Grip::Trigger, active);
            }
            _ => {}
        }
    }
    pub(super) fn clear_stick(&mut self, axis: Axis) {
        match axis {
            Axis::LeftStickX | Axis::LeftStickY => self.move_stick = Vec2::ZERO,
            Axis::RightStickX | Axis::RightStickY => self.look_stick = Vec2::ZERO,
            _ => {}
        }
    }
    pub fn axis(&mut self, axis: Axis, value: f32) {
        if let Some((held, value)) = self.axis_input(axis, value) {
            *held = value;
        }
    }
    fn axis_input(&mut self, axis: Axis, value: f32) -> Option<(&mut f32, f32)> {
        if !value.is_finite() {
            return None;
        }
        match axis {
            Axis::LeftStickX => Some((&mut self.move_stick.x, value)),
            Axis::LeftStickY => Some((&mut self.move_stick.y, value)),
            Axis::RightStickX => Some((&mut self.look_stick.x, value)),
            Axis::RightStickY => Some((&mut self.look_stick.y, -value)),
            _ => None,
        }
    }
    fn pressed(&self, k: Key) -> bool {
        self.keys.contains(&k)
    }
    fn direction(&self, a: Key, b: Key) -> f32 {
        f32::from(self.pressed(a)) - f32::from(self.pressed(b))
    }
    pub fn orbit(&self) -> Vec2 {
        let keys = vec2(
            self.direction(Key::ArrowRight, Key::ArrowLeft),
            self.direction(Key::ArrowDown, Key::ArrowUp),
        );
        let a = stick(self.look_stick);
        let rate = a * (0.43 + 0.57 * a.length());
        // The last canal bank has to fit a full-speed approach on arrows.
        keys * vec2(3., 1.75) + rate * vec2(3.36, 2.24)
    }
    pub fn sample(&mut self, yaw: f32) -> Input {
        let keys = vec2(
            self.direction(Key::KeyD, Key::KeyA),
            self.direction(Key::KeyW, Key::KeyS),
        );
        let movement = (keys + stick(self.move_stick)).clamp_length_max(1.);
        let rise = self.pressed(Key::Space) || self.pad_jump;
        let dive = self.pressed(Key::KeyC)
            || self.pressed(Key::ControlLeft)
            || self.pressed(Key::ControlRight);
        let (launch, held) = self.slip.sample();
        Input {
            movement,
            yaw,
            held,
            lift: f32::from(rise) - self.pad_dive.max(f32::from(dive)),
            launch,
            jump: std::mem::take(&mut self.jump),
            land: std::mem::take(&mut self.land),
            hover: false,
            coast: false,
            cancel_launch: false,
            feint: false,
            feint_held: self.pressed(Key::KeyQ) || self.pad_group,
            impulse: Default::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::bindings::Bindings;
    use super::*;

    #[test]
    fn the_last_grip_to_let_go_ends_the_physical_hold() {
        let mut c = Controls::default();
        let bindings = Bindings::default();
        let key = |c: &mut Controls, code, down| {
            if let Some(control) = bindings.key(code) {
                c.key(control, down);
            }
        };
        key(&mut c, Key::ShiftLeft, true);
        assert!(c.sample(0.).launch);
        key(&mut c, Key::ShiftRight, true);
        key(&mut c, Key::ShiftLeft, false);
        assert!(c.sample(0.).held);
        c.mouse_slip(true);
        c.analog(Button::RightTrigger2, 1.);
        key(&mut c, Key::ShiftRight, false);
        c.mouse_slip(false);
        let input = c.sample(0.);
        assert!(input.held && !input.launch);
        c.analog(Button::RightTrigger2, 0.);
        assert!(!c.sample(0.).held);
    }

    #[test]
    fn one_tick_with_a_release_and_a_second_press_preserves_both() {
        for initially_held in [true, false] {
            let mut c = Controls::default();
            c.mouse_slip(true);
            if initially_held {
                assert!(c.sample(0.).held);
            }
            c.mouse_slip(false);
            c.mouse_slip(true);
            let release = c.sample(0.);
            assert!(!release.held && release.launch != initially_held);
            let press = c.sample(0.);
            assert!(press.held && press.launch);
            let held = c.sample(0.);
            assert!(held.held && !held.launch);
        }
    }

    #[test]
    fn paired_controller_packets_do_not_override_the_analog_release_threshold() {
        let mut c = Controls::default();
        let mut timeline = Timeline::default();
        let mut sample = |digital: Option<bool>, value| {
            let rt = Button::RightTrigger2;
            if let Some(down) = digital {
                timeline.push(0, Action::Button(Bindings::default().button(rt), down));
            }
            timeline.push(0, Action::Analog(rt, value));
            timeline.apply(&mut c);
            c.sample(0.)
        };
        for value in [0.28, 0.47] {
            assert!(sample(Some(true), 0.8).launch);
            let relaxed = sample(Some(false), value);
            assert!(
                relaxed.held && !relaxed.launch,
                "premature release at {value}"
            );
            assert!(!sample(None, 0.18).held);
        }
    }

    #[test]
    fn sub_frame_tap_survives_until_the_first_step_once() {
        let mut c = Controls::default();
        c.key(Key::ShiftLeft, true);
        c.key(Key::ShiftLeft, false);
        let input = c.sample(0.);
        assert!(input.launch && !input.held);
        assert!(!c.sample(0.).launch);
        c.key(Key::Space, true);
        assert!(c.sample(0.).jump);
        c.key(Key::Space, true);
        let input = c.sample(0.);
        assert!(!input.jump && input.lift == 1.);
    }
    #[test]
    fn analog_controls_preserve_slow_walk_and_do_not_chatter() {
        let mut c = Controls::default();
        c.axis(Axis::LeftStickX, 0.09);
        assert_eq!(c.sample(0.).movement, Vec2::ZERO);
        c.axis(Axis::LeftStickX, 0.55);
        assert!((0.3..0.6).contains(&c.sample(0.).movement.x));
        c.analog(Button::RightTrigger2, 0.8);
        assert!(c.sample(0.).launch);
        c.analog(Button::RightTrigger2, 0.28);
        let input = c.sample(0.);
        assert!(!input.launch && input.held);
        c.analog(Button::RightTrigger2, 0.08);
        assert!(!c.sample(0.).held);
        c.axis(Axis::RightStickY, f32::NAN);
        assert_eq!(c.orbit(), Vec2::ZERO);
    }
}
