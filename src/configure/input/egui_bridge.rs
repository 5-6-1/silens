//! Conversion between the neutral input vocabulary and egui's.
//!
//! This adapter disappears together with egui once the CPUI frontend is the only one left.

use super::{Key, Modifiers};

impl From<&egui::Key> for Key {
    fn from(key: &egui::Key) -> Self {
        Key::from_name(key.name()).expect("every egui key name has a neutral key")
    }
}

impl From<egui::Key> for Key {
    fn from(key: egui::Key) -> Self {
        (&key).into()
    }
}

impl From<&Key> for egui::Key {
    fn from(key: &Key) -> Self {
        egui::Key::from_name(key.name()).expect("egui accepts every neutral key name")
    }
}

impl From<Key> for egui::Key {
    fn from(key: Key) -> Self {
        (&key).into()
    }
}

impl From<&egui::Modifiers> for Modifiers {
    fn from(modifiers: &egui::Modifiers) -> Self {
        Self {
            alt: modifiers.alt,
            ctrl: modifiers.ctrl,
            shift: modifiers.shift,
            mac_cmd: modifiers.mac_cmd,
            command: modifiers.command,
        }
    }
}

impl From<egui::Modifiers> for Modifiers {
    fn from(modifiers: egui::Modifiers) -> Self {
        (&modifiers).into()
    }
}

impl From<&Modifiers> for egui::Modifiers {
    fn from(modifiers: &Modifiers) -> Self {
        Self {
            alt: modifiers.alt,
            ctrl: modifiers.ctrl,
            shift: modifiers.shift,
            mac_cmd: modifiers.mac_cmd,
            command: modifiers.command,
        }
    }
}

impl From<Modifiers> for egui::Modifiers {
    fn from(modifiers: Modifiers) -> Self {
        (&modifiers).into()
    }
}

#[cfg(test)]
mod tests {
    use super::Key;

    #[test]
    fn egui_keys_round_trip_through_the_neutral_names() {
        for &key in egui::Key::ALL {
            let neutral = Key::from(&key);
            assert_eq!(neutral.name(), key.name(), "{key:?}");
            let back = egui::Key::from_name(neutral.name()).expect("egui accepts its own name");
            assert_eq!(back, key, "{key:?}");
        }
    }
}
