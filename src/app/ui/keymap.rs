//! Keys the reader binds in `settings.conf`: `保存 = ctrl+shift+s`.
//!
//! A binding names an action that already exists in the menu, so a custom key can never
//! introduce a capability the menu does not have — it only moves the trigger. The built-in
//! shortcuts stay in `handle_keys`; written entries add keys to the action's defaults, and every
//! key that actually fires is listed in `settings.conf`.

use crate::{Action, App, i18n};

/// One action the settings file can name, with its menu label and the keys the app already
/// handles without any entry in `settings.conf`.
pub(crate) struct Binding {
    pub(crate) name: &'static str,
    pub(crate) label: &'static str,
    pub(crate) defaults: &'static [&'static str],
}

pub(crate) const BINDABLE: &[Binding] = &[
    Binding { name: "save", label: "menu-file-save", defaults: &["ctrl+s"] },
    Binding { name: "save_as", label: "menu-file-save_as", defaults: &[] },
    Binding { name: "open_file", label: "menu-file-open", defaults: &["ctrl+o"] },
    Binding { name: "open_folder", label: "menu-file-open_folder", defaults: &[] },
    Binding { name: "close", label: "menu-file-close_tab", defaults: &["ctrl+w"] },
    Binding { name: "quit", label: "menu-file-quit", defaults: &[] },
    Binding { name: "undo", label: "menu-edit-undo", defaults: &["ctrl+z"] },
    Binding { name: "redo", label: "menu-edit-redo", defaults: &["ctrl+shift+z", "ctrl+y"] },
    Binding { name: "copy", label: "menu-copy", defaults: &["ctrl+c"] },
    Binding { name: "cut", label: "menu-cut", defaults: &["ctrl+x"] },
    Binding { name: "select_all", label: "menu-edit-select_all", defaults: &["ctrl+a"] },
    Binding { name: "wrap", label: "view-wrap", defaults: &[] },
    Binding { name: "find", label: "menu-edit-find", defaults: &["ctrl+f"] },
    Binding { name: "goto", label: "menu-edit-goto", defaults: &["ctrl+g", "ctrl+l", "f4"] },
    Binding { name: "fold", label: "menu-fold-block", defaults: &[] },
    Binding { name: "unfold_all", label: "menu-unfold-all", defaults: &[] },
];

/// Whether a binding may name this action.
pub(crate) fn is_action(name: &str) -> bool {
    binding(name).is_some()
}

pub(crate) fn binding(name: &str) -> Option<&'static Binding> {
    BINDABLE.iter().find(|binding| binding.name == name)
}

/// The action a key in `settings.conf` names, whether it is the stable English id, a legacy
/// `key.*` entry, or the label shown in the interface in any language.
pub(crate) fn named_by(key: &str) -> Option<&'static Binding> {
    if let Some(name) = key.strip_prefix("key.") {
        return binding(name);
    }
    BINDABLE.iter().find(|binding| {
        binding.name == key
            || std::iter::once(i18n::Locale::En)
                .chain(i18n::ALL.iter().copied())
                .any(|locale| i18n::with_locale(locale, || i18n::t(binding.label)) == key)
    })
}

fn same_chord(a: &str, b: &str) -> bool {
    Chord::parse(a).is_some_and(|a| Chord::parse(b) == Some(a))
}

/// Every key that fires an action: the built-in ones, then any extras the file adds.
pub(crate) fn effective_chords(binding: &Binding, extra: Option<&str>) -> Vec<String> {
    let mut chords: Vec<String> =
        binding.defaults.iter().map(|chord| (*chord).to_owned()).collect();
    for chord in
        extra.unwrap_or_default().split(',').map(str::trim).filter(|chord| !chord.is_empty())
    {
        if !chords.iter().any(|known| same_chord(known, chord)) {
            chords.push(chord.to_owned());
        }
    }
    chords
}

/// The part of a written key list that is not already a built-in default.
pub(crate) fn extra_chords(binding: &Binding, chords: &[String]) -> Option<String> {
    let mut extra: Vec<String> = Vec::new();
    for chord in chords {
        let chord = chord.trim();
        if binding.defaults.iter().any(|known| same_chord(known, chord))
            || extra.iter().any(|known| same_chord(known, chord))
        {
            continue;
        }
        if Chord::parse(chord).is_some() {
            extra.push(chord.to_owned());
        }
    }
    (!extra.is_empty()).then(|| extra.join(", "))
}

fn action_named(name: &str) -> Option<Action> {
    Some(match name {
        "save" => Action::Save,
        "save_as" => Action::SaveAs,
        "open_file" => Action::OpenFile,
        "open_folder" => Action::OpenFolder,
        "close" => Action::CloseTab,
        "quit" => Action::Quit,
        "undo" => Action::Undo,
        "redo" => Action::Redo,
        "copy" => Action::Copy,
        "cut" => Action::Cut,
        "select_all" => Action::SelectAll,
        "wrap" => Action::Wrap,
        "find" => Action::Find,
        "goto" => Action::Goto,
        "fold" => Action::FoldBlock,
        "unfold_all" => Action::UnfoldAll,
        _ => return None,
    })
}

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

    fn pressed(&self, ctx: &egui::Context) -> bool {
        ctx.input(|input| {
            let modifiers = input.modifiers;
            modifiers.command == self.command
                && modifiers.shift == self.shift
                && modifiers.alt == self.alt
                && input.key_pressed(self.key)
        })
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

impl App {
    /// Run the first binding the keyboard matches. Returns whether one fired.
    ///
    /// Called before the built-in shortcuts, so a binding always wins the key it names.
    pub(crate) fn apply_custom_keys(&mut self, ctx: &egui::Context) -> bool {
        if self.settings.keys.is_empty() || ctx.egui_wants_keyboard_input() {
            return false;
        }
        for (name, written) in self.settings.keys.clone() {
            let Some(action) = action_named(&name) else {
                continue;
            };
            if written
                .split(',')
                .map(str::trim)
                .any(|chord| Chord::parse(chord).is_some_and(|chord| chord.pressed(ctx)))
            {
                self.apply(action, ctx);
                return true;
            }
        }
        false
    }
}

/// Whether a written comma-separated key list names only real chords.
pub(crate) fn valid_chords(text: &str) -> bool {
    let mut found = false;
    for chord in text.split(',').map(str::trim) {
        if chord.is_empty() || Chord::parse(chord).is_none() {
            return false;
        }
        found = true;
    }
    found
}

#[cfg(test)]
mod keymap_tests {
    use super::*;

    #[test]
    fn a_chord_reads_the_way_it_is_written() {
        let chord = Chord::parse("ctrl+shift+s").expect("parses");
        assert!(chord.command && chord.shift && !chord.alt, "{chord:?}");
        assert_eq!(chord.key, egui::Key::S);
        let plain = Chord::parse("f2").expect("parses");
        assert!(!plain.command && !plain.shift, "{plain:?}");
        assert_eq!(plain.key, egui::Key::F2);
        // `ctrl` and `cmd` are one modifier, or half the bindings would never fire.
        assert_eq!(Chord::parse("ctrl+k"), Chord::parse("cmd+k"));
    }

    #[test]
    fn a_chord_that_names_nothing_is_refused() {
        assert!(Chord::parse("").is_none());
        assert!(Chord::parse("ctrl+").is_none());
        assert!(Chord::parse("ctrl+nope").is_none());
        assert!(Chord::parse("hyper+s").is_none());
        assert!(Chord::parse("f13").is_none());
    }

    #[test]
    fn every_bindable_action_has_a_menu_action() {
        for binding in BINDABLE {
            let name = binding.name;
            assert!(action_named(name).is_some(), "{name} has no action");
            assert!(is_action(name));
        }
        assert!(!is_action("nonsense"));
        assert!(action_named("nonsense").is_none());
    }
}
