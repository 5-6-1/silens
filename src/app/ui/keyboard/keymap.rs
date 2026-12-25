//! Keys the reader binds in `settings.conf`: `保存 = ctrl+shift+s`.
//!
//! A binding names an action that already exists in the menu. A written list is the action's
//! complete trigger set: it replaces the defaults instead of adding to them. `none` unbinds it.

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

pub(crate) fn same_chord(a: &str, b: &str) -> bool {
    Chord::parse(a).is_some_and(|a| Chord::parse(b) == Some(a))
}

/// Every key that fires an action: its written replacement, or the defaults when not written.
pub(crate) fn effective_chords(binding: &Binding, written: Option<&str>) -> Vec<String> {
    let Some(text) = written else {
        return binding.defaults.iter().map(|chord| (*chord).to_owned()).collect();
    };
    let mut chords: Vec<String> = Vec::new();
    for chord in text.split(',').map(str::trim).filter(|chord| !chord.is_empty()) {
        if Chord::parse(chord).is_some() && !chords.iter().any(|known| same_chord(known, chord)) {
            chords.push(chord.to_ascii_lowercase());
        }
    }
    chords
}

/// The replacement to remember, or `None` when the list is equivalent to the defaults.
pub(crate) fn override_chords(binding: &Binding, chords: &[String]) -> Option<String> {
    let mut clean: Vec<String> = Vec::new();
    for chord in chords {
        let chord = chord.trim();
        if Chord::parse(chord).is_none() || clean.iter().any(|known| same_chord(known, chord)) {
            continue;
        }
        clean.push(chord.to_ascii_lowercase());
    }
    let same = clean.len() == binding.defaults.len()
        && clean.iter().all(|chord| binding.defaults.iter().any(|known| same_chord(known, chord)));
    if same {
        None
    } else if clean.is_empty() {
        Some("none".to_owned())
    } else {
        Some(clean.join(", "))
    }
}

/// The literal written for an action's effective list. An empty list is `none`, not omission:
/// omitting a row would bring the defaults back.
pub(crate) fn chord_literal(chords: &[String]) -> String {
    if chords.is_empty() { "none".to_owned() } else { chords.join(", ") }
}

/// Turn a key event into the lower-case, `+`-spelled chord conf stores.
pub(crate) fn chord_text(key: egui::Key, modifiers: egui::Modifiers) -> Option<String> {
    let mut parts = Vec::new();
    if modifiers.command {
        parts.push("ctrl".to_owned());
    }
    if modifiers.alt {
        parts.push("alt".to_owned());
    }
    if modifiers.shift {
        parts.push("shift".to_owned());
    }
    parts.push(key.name().to_ascii_lowercase());
    let text = parts.join("+");
    Chord::parse(&text).map(|_| text)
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
        ctx.input(|input| self.matches(&input.modifiers, self.key) && input.key_pressed(self.key))
    }

    fn matches(&self, modifiers: &egui::Modifiers, key: egui::Key) -> bool {
        modifiers.command == self.command
            && modifiers.shift == self.shift
            && modifiers.alt == self.alt
            && key == self.key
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
        if self.settings.keys.is_empty() {
            return false;
        }
        let typing = ctx.egui_wants_keyboard_input();
        for binding in BINDABLE {
            let Some(written) = self.settings.keys.get(binding.name) else {
                continue;
            };
            if effective_chords(binding, Some(written)).iter().any(|text| {
                let Some(chord) = Chord::parse(text) else { return false };
                if typing && !(chord.command || chord.alt || is_function_key(chord.key)) {
                    return false;
                }
                chord.pressed(ctx)
            }) && let Some(action) = action_named(binding.name)
            {
                self.apply(action, ctx);
                return true;
            }
        }
        false
    }

    /// Drop the old default events of every action whose list was replaced. Otherwise egui's
    /// text widget would still copy on Ctrl+C or select all on Ctrl+A behind the new binding.
    pub(crate) fn suppress_overridden_defaults(&self, ctx: &egui::Context) {
        if self.settings.keys.is_empty() {
            return;
        }
        let claimed: Vec<Chord> = self
            .settings
            .keys
            .iter()
            .filter_map(|(name, written)| {
                binding(name).map(|binding| effective_chords(binding, Some(written)))
            })
            .flatten()
            .filter_map(|text| Chord::parse(&text))
            .collect();
        let mut stale = Vec::new();
        let mut copy = false;
        let mut cut = false;
        for binding in BINDABLE {
            let Some(written) = self.settings.keys.get(binding.name) else {
                continue;
            };
            if override_chords(binding, &effective_chords(binding, Some(written))).is_none() {
                continue;
            }
            copy |= binding.name == "copy";
            cut |= binding.name == "cut";
            stale.extend(
                binding
                    .defaults
                    .iter()
                    .filter_map(|text| Chord::parse(text))
                    .filter(|chord| !claimed.contains(chord)),
            );
        }
        ctx.input_mut(|input| {
            input.events.retain(|event| match event {
                egui::Event::Key { key, pressed: true, modifiers, .. } => {
                    !stale.iter().any(|chord| chord.matches(modifiers, *key))
                }
                egui::Event::Copy => !copy,
                egui::Event::Cut => !cut,
                _ => true,
            });
        });
    }
}

fn is_function_key(key: egui::Key) -> bool {
    let name = key.name();
    name.strip_prefix('F')
        .and_then(|digits| digits.parse::<u8>().ok())
        .is_some_and(|number| (1..=12).contains(&number))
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
#[path = "keymap_tests.rs"]
mod keymap_tests;
