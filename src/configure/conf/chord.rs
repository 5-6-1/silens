//! One written key chord: the grammar shared by the configuration text and the shortcut table.

use crate::configure::input::{Key, Modifiers};

/// One written chord: `ctrl+shift+s`, `f2`, `alt+left`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Chord {
    command: bool,
    shift: bool,
    alt: bool,
    key: Key,
}

impl Chord {
    /// Read a chord. Anything after the last `+` is the key; the rest are modifiers.
    ///
    /// `cmd`, `command` and `ctrl` are the same modifier: on Windows `command` *is* Ctrl, and
    /// naming it twice would make a chord that never fires.
    pub(crate) fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        if text.is_empty() {
            return None;
        }
        let mut parts: Vec<&str> = text.split('+').map(str::trim).collect();
        let key = parts.pop()?;
        let mut chord = Chord { command: false, shift: false, alt: false, key: key_of(key)? };
        for part in parts {
            match part.to_ascii_lowercase().as_str() {
                "ctrl" | "control" | "cmd" | "command" | "mod" => chord.command = true,
                "shift" => chord.shift = true,
                "alt" | "option" => chord.alt = true,
                _ => return None,
            }
        }
        Some(chord)
    }

    pub(crate) fn pressed(&self, input: &crate::configure::input_facts::InputFacts<'_>) -> bool {
        self.matches(input.modifiers(), self.key) && input.pressed(self.key)
    }

    pub(crate) fn matches(&self, modifiers: impl Into<Modifiers>, key: impl Into<Key>) -> bool {
        let modifiers = modifiers.into();
        modifiers.command == self.command
            && modifiers.shift == self.shift
            && modifiers.alt == self.alt
            && key.into() == self.key
    }

    /// Whether the chord may fire while a text field holds keyboard focus: a modified chord or a
    /// function key does not type a character, so the editor keeps ordinary keys for text.
    pub(crate) fn allowed_while_typing(&self) -> bool {
        self.command || self.alt || self.key.is_function()
    }
}

/// The key part of a chord, by the name a reader would write.
fn key_of(name: &str) -> Option<Key> {
    let lower = name.to_ascii_lowercase();
    if lower.chars().count() == 1 {
        let character = lower.chars().next()?;
        return Some(match character {
            'a'..='z' => Key::from_name(&lower)?,
            '0'..='9' => Key::from_name(&lower)?,
            '+' => Key::Plus,
            '-' => Key::Minus,
            '=' => Key::Equals,
            '/' => Key::Slash,
            '.' => Key::Period,
            ',' => Key::Comma,
            ';' => Key::Semicolon,
            '\'' => Key::Quote,
            '[' => Key::OpenBracket,
            ']' => Key::CloseBracket,
            '\\' => Key::Backslash,
            '`' => Key::Backtick,
            _ => return None,
        });
    }
    Some(match lower.as_str() {
        "enter" | "return" => Key::Enter,
        "escape" | "esc" => Key::Escape,
        "tab" => Key::Tab,
        "space" => Key::Space,
        "backspace" => Key::Backspace,
        "delete" | "del" => Key::Delete,
        "insert" | "ins" => Key::Insert,
        "home" => Key::Home,
        "end" => Key::End,
        "pageup" | "pgup" => Key::PageUp,
        "pagedown" | "pgdn" => Key::PageDown,
        "left" => Key::ArrowLeft,
        "right" => Key::ArrowRight,
        "up" => Key::ArrowUp,
        "down" => Key::ArrowDown,
        "plus" => Key::Plus,
        "minus" => Key::Minus,
        "equals" => Key::Equals,
        _ => {
            let digits = lower.strip_prefix('f')?;
            let number: u8 = digits.parse().ok()?;
            if !(1..=12).contains(&number) {
                return None;
            }
            Key::from_name(&format!("F{number}"))?
        }
    })
}

#[cfg(test)]
mod tests {
    use super::Chord;

    #[test]
    fn a_modified_or_function_chord_may_fire_while_typing() {
        assert!(Chord::parse("ctrl+k").expect("chord").allowed_while_typing());
        assert!(Chord::parse("f2").expect("chord").allowed_while_typing());
        assert!(!Chord::parse("k").expect("chord").allowed_while_typing());
        assert!(!Chord::parse("shift+k").expect("chord").allowed_while_typing());
    }
}
