//! Conversion between the neutral input vocabulary and egui's.
//!
//! This adapter disappears together with egui once the CPUI frontend is the only one left.

use super::{InputEvent, Key, Modifiers, MouseWheelUnit, Point, PointerButton, Vector};

impl From<egui::Pos2> for Point {
    fn from(point: egui::Pos2) -> Self {
        Self { x: point.x, y: point.y }
    }
}

impl From<Point> for egui::Pos2 {
    fn from(point: Point) -> Self {
        Self { x: point.x, y: point.y }
    }
}

impl From<egui::Vec2> for Vector {
    fn from(vector: egui::Vec2) -> Self {
        Self { x: vector.x, y: vector.y }
    }
}

impl From<Vector> for egui::Vec2 {
    fn from(vector: Vector) -> Self {
        Self { x: vector.x, y: vector.y }
    }
}

impl InputEvent {
    /// Reduce an egui event to the neutral input vocabulary, when the editing layers care about it.
    pub(crate) fn from_egui(event: &egui::Event) -> Option<Self> {
        Some(match event {
            egui::Event::Key { key, pressed, modifiers, .. } => Self::Key {
                key: Key::from(key),
                pressed: *pressed,
                modifiers: Modifiers::from(modifiers),
            },
            egui::Event::Text(text) => Self::Text(text.clone()),
            egui::Event::Paste(text) => Self::Paste(text.clone()),
            egui::Event::Copy => Self::Copy,
            egui::Event::Cut => Self::Cut,
            egui::Event::Ime(egui::ImeEvent::Preedit { text, .. }) => {
                Self::ImePreedit(text.clone())
            }
            egui::Event::Ime(egui::ImeEvent::Commit(text)) => Self::ImeCommit(text.clone()),
            egui::Event::PointerButton { button, pressed, modifiers, .. } => Self::PointerButton {
                button: PointerButton::from(button),
                pressed: *pressed,
                modifiers: Modifiers::from(modifiers),
            },
            egui::Event::MouseWheel { unit, delta, .. } => Self::MouseWheel {
                unit: match unit {
                    egui::MouseWheelUnit::Line => MouseWheelUnit::Line,
                    egui::MouseWheelUnit::Point => MouseWheelUnit::Point,
                    egui::MouseWheelUnit::Page => MouseWheelUnit::Page,
                },
                delta_x: delta.x,
                delta_y: delta.y,
            },
            _ => return None,
        })
    }
}

impl From<&egui::PointerButton> for PointerButton {
    fn from(button: &egui::PointerButton) -> Self {
        match button {
            egui::PointerButton::Primary => Self::Primary,
            egui::PointerButton::Secondary => Self::Secondary,
            egui::PointerButton::Middle => Self::Middle,
            egui::PointerButton::Extra1 => Self::Extra1,
            egui::PointerButton::Extra2 => Self::Extra2,
        }
    }
}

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
