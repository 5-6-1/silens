//! The key sheet shown by the F1 shortcuts modal.
//!
//! One table, so the sheet cannot quietly drift from the keyboard: every line below is a chord
//! the key layer actually answers (`App::handle_keys` in `keyboard/keyboard.rs`, the tab keys, and
//! the find card). A shortcut removed from the code has to be removed from here too, or the sheet
//! would promise a key that does nothing. The Helix section is only shown in Helix mode.

/// One line of the sheet: the chord as it is written on a key cap, and what it does.
pub(crate) struct Line {
    pub(crate) keys: &'static str,
    pub(crate) what: &'static str,
}

/// A titled run of lines.
pub(crate) struct Section {
    pub(crate) title: &'static str,
    pub(crate) lines: &'static [Line],
}

const FILE: Section = Section {
    title: "shortcut-sec-file",
    lines: &[
        Line { keys: "Ctrl+O", what: "shortcut-open-file" },
        Line { keys: "Ctrl+P", what: "shortcut-open-by-name" },
        Line { keys: "Ctrl+N", what: "shortcut-new-untitled" },
        Line { keys: "Ctrl+S", what: "shortcut-save" },
        Line { keys: "Ctrl+W", what: "shortcut-close-tab" },
        Line { keys: "Ctrl+Tab", what: "shortcut-next-tab" },
        Line { keys: "Ctrl+R", what: "shortcut-rename-tab" },
    ],
};

const EDIT: Section = Section {
    title: "shortcut-sec-edit",
    lines: &[
        Line { keys: "Ctrl+Z", what: "shortcut-undo" },
        Line { keys: "Ctrl+Y / Ctrl+Shift+Z", what: "shortcut-redo" },
        Line { keys: "Ctrl+A", what: "shortcut-select-all" },
        Line { keys: "Tab / Shift+Tab", what: "shortcut-indent" },
        Line { keys: "Ctrl+F", what: "shortcut-find" },
        Line { keys: "Ctrl+H", what: "shortcut-find-replace" },
        Line { keys: "Ctrl+G / F4", what: "shortcut-goto" },
    ],
};

const VIEW: Section = Section {
    title: "shortcut-sec-view",
    lines: &[
        Line { keys: "Ctrl+E", what: "shortcut-toggle-mode" },
        Line { keys: "Ctrl+B", what: "shortcut-sidebar" },
        Line { keys: "Ctrl+= / Ctrl+-", what: "shortcut-zoom" },
        Line { keys: "Ctrl+0", what: "shortcut-zoom-reset" },
        Line { keys: "F1", what: "shortcut-this-sheet" },
    ],
};

/// Normal mode of the vim-like key map: the keys the translator adds on top of the three
/// sections above. Ctrl+S, Ctrl+F and the rest still work there, but they are already listed.
const HELIX: Section = Section {
    title: "shortcut-sec-helix",
    lines: &[
        // Helix is selection first: a normal-mode cursor is one character, every motion extends
        // that selection, and d/c/y act on it. There is no `d` waiting for a motion.
        Line { keys: "h j k l", what: "shortcut-hjkl" },
        Line { keys: "w / b / e", what: "shortcut-word-motion" },
        Line { keys: "gh / gl / gs", what: "shortcut-line-ends" },
        Line { keys: "gg / G / 12G", what: "shortcut-file-ends" },
        Line { keys: "f c / t c；;  ,", what: "shortcut-find-char" },
        Line { keys: "x", what: "shortcut-select-line" },
        Line { keys: "d / c / y", what: "shortcut-delete-yank" },
        Line { keys: "v", what: "shortcut-visual-mode" },
        Line { keys: "p / P", what: "shortcut-paste" },
        Line { keys: "i / a / I / A", what: "shortcut-insert" },
        Line { keys: "o / O", what: "shortcut-open-line" },
        Line { keys: "u / U", what: "shortcut-undo-redo" },
        Line { keys: "%", what: "shortcut-select-all-keys" },
        Line { keys: "Esc", what: "shortcut-escape" },
        Line { keys: "3l / 12G", what: "shortcut-counts" },
    ],
};

/// The sheet, with the mode section only when that mode is the one in use.
pub(crate) fn sections(helix: bool) -> Vec<&'static Section> {
    let mut sections = vec![&FILE, &EDIT, &VIEW];
    if helix {
        sections.push(&HELIX);
    }
    sections
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The sheet names chords; a chord has to be readable by the binding parser, or a reader
    /// would copy it into `settings.conf` and get nothing.
    #[test]
    fn every_chord_reads_as_a_binding() {
        for section in sections(true) {
            for line in section.lines {
                // A line may offer two chords separated by " / "; the second may be empty.
                for chord in line.keys.split(" / ") {
                    let chord = chord.trim();
                    // Descriptions of sequences (gg, dd) and modifier-less keys are not bindings
                    // on their own; only the ones with a `+` are checked.
                    if chord.contains('+') && !chord.contains(' ') {
                        assert!(
                            crate::app::keymap::Chord::parse(chord).is_some(),
                            "{}: {chord} does not read as a binding",
                            section.title
                        );
                    }
                }
            }
        }
    }

    /// Every line's text is a catalogue key, and it has to resolve in both shipped languages:
    /// a key renamed in the table and not in the catalogue would print as `shortcut-…` on screen.
    #[test]
    fn every_line_renders_in_both_languages() {
        for section in sections(true) {
            for (locale, what) in [
                (crate::i18n::Locale::En, section.title),
                (crate::i18n::Locale::ZhHans, section.title),
            ] {
                let text = crate::i18n::render_in(locale, what, &[]);
                assert!(text.is_some_and(|text| text != what), "{what} has no {locale:?} text");
            }
            for line in section.lines {
                for locale in [crate::i18n::Locale::En, crate::i18n::Locale::ZhHans] {
                    let text = crate::i18n::render_in(locale, line.what, &[]);
                    assert!(
                        text.is_some_and(|text| text != line.what),
                        "{}: {} has no {locale:?} text",
                        line.keys,
                        line.what
                    );
                }
            }
        }
    }

    #[test]
    fn the_mode_section_appears_only_in_that_mode() {
        assert!(!sections(false).iter().any(|s| s.title == "shortcut-sec-helix"));
        assert!(sections(true).iter().any(|s| s.title == "shortcut-sec-helix"));
    }
}
