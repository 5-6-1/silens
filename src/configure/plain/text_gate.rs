//! One decision for plain-text events that the platform already delivered by another route.
//!
//! Commands, IME composition and paste each carry their own characters. The plain body asks this
//! gate once per frame instead of scattering the precedence through the text loop.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum TextGate {
    Insert,
    Command,
    Ime,
    Paste,
}

impl TextGate {
    pub(crate) const fn skips(self) -> bool {
        !matches!(self, Self::Insert)
    }
}

/// Command wins over IME composition, which wins over a paste; only an ordinary text frame inserts.
pub(crate) const fn text_gate(command: bool, ime_owns_text: bool, pasted: bool) -> TextGate {
    if command {
        TextGate::Command
    } else if ime_owns_text {
        TextGate::Ime
    } else if pasted {
        TextGate::Paste
    } else {
        TextGate::Insert
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordinary_text_is_inserted() {
        assert_eq!(text_gate(false, false, false), TextGate::Insert);
        assert!(!TextGate::Insert.skips());
    }

    #[test]
    fn duplicate_sources_each_skip_the_platform_text() {
        assert_eq!(text_gate(false, true, false), TextGate::Ime);
        assert_eq!(text_gate(false, false, true), TextGate::Paste);
        assert!(TextGate::Ime.skips());
        assert!(TextGate::Paste.skips());
    }

    #[test]
    fn a_command_frame_skips_text_even_while_ime_or_paste_is_active() {
        assert_eq!(text_gate(true, false, false), TextGate::Command);
        assert_eq!(text_gate(true, true, true), TextGate::Command);
        assert!(TextGate::Command.skips());
    }
}
