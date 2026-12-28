//! Store indices into a stable list, never platform enum discriminants.
//! Menus, Escape and the study shortcuts remain reachable after a rebind.
use gilrs::Button;
use winit::keyboard::KeyCode as Key;

pub(super) const COMMANDS: [&str; 10] = [
    "Forward",
    "Left",
    "Back",
    "Right",
    "Launch",
    "Jump / climb",
    "Dive",
    "Land early",
    "Answer / invite",
    "Group / feint",
];
pub(super) const PAD_COMMANDS: [&str; 4] = [
    "Jump / climb",
    "Land early",
    "Answer / invite",
    "Group / feint",
];
const KEYS: &[(Key, &str)] = &[
    (Key::KeyW, "W"),
    (Key::KeyA, "A"),
    (Key::KeyS, "S"),
    (Key::KeyD, "D"),
    (Key::ShiftLeft, "Shift"),
    (Key::Space, "Space"),
    (Key::KeyC, "C"),
    (Key::KeyE, "E"),
    (Key::KeyJ, "J"),
    (Key::KeyQ, "Q"),
    (Key::KeyB, "B"),
    (Key::KeyG, "G"),
    (Key::KeyK, "K"),
    (Key::KeyL, "L"),
    (Key::KeyN, "N"),
    (Key::KeyP, "P"),
    (Key::KeyT, "T"),
    (Key::KeyU, "U"),
    (Key::KeyV, "V"),
    (Key::KeyX, "X"),
    (Key::KeyY, "Y"),
    (Key::KeyZ, "Z"),
    (Key::Digit0, "0"),
    (Key::Digit4, "4"),
    (Key::Digit5, "5"),
    (Key::Digit6, "6"),
    (Key::Digit7, "7"),
    (Key::Digit8, "8"),
    (Key::Digit9, "9"),
    (Key::BracketLeft, "["),
    (Key::BracketRight, "]"),
    (Key::Slash, "/"),
    (Key::Comma, ","),
    (Key::Period, "."),
    (Key::Backquote, "`"),
    (Key::AltLeft, "Option"),
    (Key::ControlLeft, "Ctrl"),
];
const BUTTONS: &[(Button, &str)] = &[
    (Button::South, "A"),
    (Button::East, "B"),
    (Button::West, "X"),
    (Button::RightTrigger, "RB"),
    (Button::LeftTrigger, "LB"),
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Bindings {
    keys: [u8; 10],
    buttons: [u8; 4],
}
impl Default for Bindings {
    fn default() -> Self {
        Self {
            keys: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
            buttons: [0, 1, 2, 3],
        }
    }
}
fn unique(indices: &[u8], len: usize) -> bool {
    indices
        .iter()
        .enumerate()
        .all(|(i, x)| usize::from(*x) < len && !indices[..i].contains(x))
}
fn set(indices: &mut [u8], i: usize, value: u8) {
    if let Some(other) = indices.iter().position(|n| *n == value) {
        indices.swap(i, other);
    } else {
        indices[i] = value;
    }
}
fn left(k: Key) -> Key {
    match k {
        Key::ShiftRight => Key::ShiftLeft,
        Key::ControlRight => Key::ControlLeft,
        Key::AltRight => Key::AltLeft,
        _ => k,
    }
}
impl Bindings {
    pub fn read(data: &[u8]) -> Option<Self> {
        let keys: [u8; 10] = data.get(..10)?.try_into().ok()?;
        let buttons: [u8; 4] = data.get(10..)?.try_into().ok()?;
        (unique(&keys, KEYS.len()) && unique(&buttons, BUTTONS.len()))
            .then_some(Self { keys, buttons })
    }
    pub fn write(self, bytes: &mut Vec<u8>) {
        bytes.extend(self.keys);
        bytes.extend(self.buttons);
    }
    pub fn movement_label(self) -> String {
        [
            self.key_name(0),
            self.key_name(1),
            self.key_name(2),
            self.key_name(3),
        ]
        .join(" ")
    }
    // Option is available in the original controls file and may already
    // be bound. Preserve that binding and advertise the first spare key.
    pub fn pace_key(self) -> (Key, &'static str) {
        let free = |key| !self.keys.iter().any(|n| KEYS[usize::from(*n)].0 == key);
        let option = (Key::AltLeft, "Option");
        if free(option.0) {
            return option;
        }
        KEYS[COMMANDS.len()..]
            .iter()
            .copied()
            .find(|&(k, _)| free(k))
            .unwrap_or(option)
    }
    // Preserve existing bindings and both save formats. The ten editable
    // keys and the walk modifier always leave a free keyboard alternative.
    pub fn recall_key(self) -> (Key, &'static str) {
        let walk = self.pace_key().0;
        let free = |key| key != walk && self.keys.iter().all(|n| KEYS[usize::from(*n)].0 != key);
        if free(Key::KeyK) {
            return (Key::KeyK, "K");
        }
        KEYS[COMMANDS.len()..]
            .iter()
            .copied()
            .find(|&(key, _)| free(key))
            .unwrap_or((Key::KeyK, "K"))
    }
    fn recall_pad(self) -> (Button, &'static str) {
        BUTTONS
            .iter()
            .copied()
            .find(|&(b, _)| self.buttons.iter().all(|&i| BUTTONS[usize::from(i)].0 != b))
            .unwrap_or((Button::LeftTrigger, "LB"))
    }
    pub fn recall_pad_name(self) -> &'static str {
        self.recall_pad().1
    }
    pub fn key_name(self, index: usize) -> &'static str {
        KEYS[usize::from(self.keys[index])].1
    }
    pub fn pad_name(self, index: usize) -> &'static str {
        BUTTONS[usize::from(self.buttons[index])].1
    }
    pub fn reset(&mut self, pad: bool) {
        if pad {
            self.buttons = Self::default().buttons;
        } else {
            self.keys = Self::default().keys;
        }
    }
    pub fn bind_key(&mut self, index: usize, k: Key) -> bool {
        let Some(n) = KEYS.iter().position(|(key, _)| *key == left(k)) else {
            return false;
        };
        set(&mut self.keys, index, n as u8);
        true
    }
    pub fn bind_pad(&mut self, index: usize, b: Button) -> bool {
        let Some(n) = BUTTONS.iter().position(|(button, _)| *button == b) else {
            return false;
        };
        set(&mut self.buttons, index, n as u8);
        true
    }
    pub fn key(self, k: Key) -> Option<Key> {
        if let Some(i) = self
            .keys
            .iter()
            .position(|n| KEYS[usize::from(*n)].0 == left(k))
        {
            // A draw accepts both modifiers. Only the last release launches.
            if KEYS[i].0 == Key::ShiftLeft && k != left(k) {
                return Some(Key::ShiftRight);
            }
            return Some(KEYS[i].0);
        }
        if left(k) == self.pace_key().0 {
            return Some(if k == Key::AltRight {
                Key::AltRight
            } else {
                Key::AltLeft
            });
        }
        if left(k) == self.recall_key().0 {
            return Some(Key::KeyK);
        }
        if left(k) == Key::ControlLeft {
            return Some(k);
        }
        (!KEYS[..10].iter().any(|&(x, _)| x == left(k))).then_some(k)
    }
    pub fn button(self, b: Button) -> Button {
        if let Some(i) = self
            .buttons
            .iter()
            .position(|n| BUTTONS[usize::from(*n)].0 == b)
        {
            return BUTTONS[i].0;
        }
        if b == self.recall_pad().0 {
            return Button::LeftTrigger;
        }
        b
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn walking_yields_to_an_existing_option_binding() {
        let mut b = Bindings::default();
        assert_eq!(b.pace_key(), (Key::AltLeft, "Option"));
        assert_eq!(b.key(Key::AltRight), Some(Key::AltRight));
        assert!(b.bind_key(4, Key::AltLeft));
        assert_eq!(b.key(Key::AltRight), Some(Key::ShiftRight));
        assert_ne!(b.pace_key().0, Key::AltLeft);
        assert_eq!(b.key(b.pace_key().0), Some(Key::AltLeft));
    }
    #[test]
    fn recall_fits_existing_profiles_even_when_both_defaults_are_taken() {
        let mut b = Bindings::default();
        assert_eq!(b.recall_key(), (Key::KeyK, "K"));
        assert_eq!(b.recall_pad(), (Button::LeftTrigger, "LB"));
        assert!(b.bind_key(4, Key::KeyK));
        assert!(b.bind_key(3, Key::AltLeft));
        assert!(b.bind_pad(3, Button::LeftTrigger));
        let mut data = vec![];
        b.write(&mut data);
        assert_eq!(data.len(), 14);
        assert_eq!(Bindings::read(&data), Some(b));
        assert_eq!(b.key(Key::KeyK), Some(Key::ShiftLeft));
        assert_eq!(b.key(Key::AltLeft), Some(Key::KeyD));
        assert_ne!(b.recall_key(), b.pace_key());
        assert_eq!(b.key(b.recall_key().0), Some(Key::KeyK));
        assert_eq!(b.key(b.pace_key().0), Some(Key::AltLeft));
        assert_eq!(b.recall_pad_name(), "RB");
        assert_eq!(b.button(Button::RightTrigger), Button::LeftTrigger);
        assert_eq!(b.button(Button::LeftTrigger), Button::RightTrigger);
    }

    #[test]
    fn conflicting_bindings_swap_and_leave_escape_and_title_available() {
        let mut b = Bindings::default();
        assert!(b.bind_key(4, Key::KeyW));
        assert_eq!(b.key(Key::ShiftRight), Some(Key::KeyW));
        assert_eq!(b.key(Key::KeyW), Some(Key::ShiftLeft));
        assert!(!b.bind_key(5, Key::Escape));
        assert!(!b.bind_key(0, Key::Digit3));
        assert!(b.bind_key(0, Key::KeyU));
        assert_eq!(b.key(Key::ShiftLeft), None);
        assert!(b.bind_pad(0, Button::West));
        assert_eq!(b.button(Button::South), Button::West);
        let mut v = Vec::new();
        b.write(&mut v);
        assert_eq!(Bindings::read(&v), Some(b));
        v[1] = v[0];
        assert_eq!(Bindings::read(&v), None);
        assert_eq!(Bindings::read(&[255; 14]), None);
    }
}
