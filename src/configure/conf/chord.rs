//! One written key chord: the grammar shared by the configuration text and the shortcut table.

/// One written chord: `ctrl+shift+s`, `f2`, `alt+left`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Chord {
    command: bool,
    shift: bool,
    alt: bool,
    key: egui::Key,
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
        self.matches(&input.modifiers(), self.key) && input.pressed(self.key)
    }

    pub(crate) fn matches(&self, modifiers: &egui::Modifiers, key: egui::Key) -> bool {
        modifiers.command == self.command
            && modifiers.shift == self.shift
            && modifiers.alt == self.alt
            && key == self.key
    }

    /// Whether the chord may fire while a text field holds keyboard focus: a modified chord or a
    /// function key does not type a character, so the editor keeps ordinary keys for text.
    pub(crate) fn allowed_while_typing(&self) -> bool {
        self.command || self.alt || is_function_key(self.key)
    }
}

/// The key part of a chord, by the name a reader would write.
fn key_of(name: &str) -> Option<egui::Key> {
    let lower = name.to_ascii_lowercase();
    if lower.chars().count() == 1 {
        let character = lower.chars().next()?;
        return Some(match character {
            'a'..='z' => egui::Key::from_name(&lower)?,
            '0'..='9' => egui::Key::from_name(&lower)?,
            '+' => egui::Key::Plus,
            '-' => egui::Key::Minus,
            '=' => egui::Key::Equals,
            '/' => egui::Key::Slash,
            '.' => egui::Key::Period,
            ',' => egui::Key::Comma,
            ';' => egui::Key::Semicolon,
            '\'' => egui::Key::Quote,
            '[' => egui::Key::OpenBracket,
            ']' => egui::Key::CloseBracket,
            '\\' => egui::Key::Backslash,
            '`' => egui::Key::Backtick,
            _ => return None,
        });
    }
    Some(match lower.as_str() {
        "enter" | "return" => egui::Key::Enter,
        "escape" | "esc" => egui::Key::Escape,
        "tab" => egui::Key::Tab,
        "space" => egui::Key::Space,
        "backspace" => egui::Key::Backspace,
        "delete" | "del" => egui::Key::Delete,
        "insert" | "ins" => egui::Key::Insert,
        "home" => egui::Key::Home,
        "end" => egui::Key::End,
        "pageup" | "pgup" => egui::Key::PageUp,
        "pagedown" | "pgdn" => egui::Key::PageDown,
        "left" => egui::Key::ArrowLeft,
        "right" => egui::Key::ArrowRight,
        "up" => egui::Key::ArrowUp,
        "down" => egui::Key::ArrowDown,
        "plus" => egui::Key::Plus,
        "minus" => egui::Key::Minus,
        "equals" => egui::Key::Equals,
        _ => {
            let digits = lower.strip_prefix('f')?;
            let number: u8 = digits.parse().ok()?;
            if !(1..=12).contains(&number) {
                return None;
            }
            // egui names the function keys in capitals: `from_name("f2")` is `None`.
            egui::Key::from_name(&format!("F{number}"))?
        }
    })
}

fn is_function_key(key: egui::Key) -> bool {
    let name = key.name();
    name.strip_prefix('F')
        .and_then(|digits| digits.parse::<u8>().ok())
        .is_some_and(|number| (1..=12).contains(&number))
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
