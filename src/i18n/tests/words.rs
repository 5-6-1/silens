//! Every shipped language has its own words, not a word-for-word copy of English.
//!
//! Kept apart from `tests.rs` because the words themselves take room: one row per language, and
//! the row is the review — a translator reading it sees the vocabulary at a glance.

use super::*;

type Words = &'static [(&'static str, &'static str)];

/// One language: its own word for the menus and the status bar, and its own second plural form.
type Row = (Locale, Words, &'static str, &'static str);

const ROWS: [Row; 4] = [
    (
        Locale::Fr,
        &[
            ("menu-file", "Fichier"),
            ("menu-edit-undo", "Annuler"),
            ("menu-file-save_as", "Enregistrer sous…"),
            ("view-wrap", "Renvoi à la ligne"),
            ("status-read-only", "Lecture seule"),
        ],
        "Journal des messages · 1 message",
        "Journal des messages · 3 messages",
    ),
    (
        Locale::Es,
        &[
            ("menu-file", "Archivo"),
            ("menu-edit-undo", "Deshacer"),
            ("menu-file-save_as", "Guardar como…"),
            ("view-wrap", "Ajuste de línea"),
            ("status-read-only", "Solo lectura"),
        ],
        "Registro de mensajes · 1 mensaje",
        "Registro de mensajes · 3 mensajes",
    ),
    (
        Locale::PtBr,
        &[
            ("menu-file", "Arquivo"),
            ("menu-view", "Exibir"),
            ("menu-edit-find", "Localizar / Substituir"),
            ("view-wrap", "Quebra automática de linha"),
            ("status-read-only", "Somente leitura"),
        ],
        "Registro de mensagens · 1 mensagem",
        "Registro de mensagens · 3 mensagens",
    ),
    (
        Locale::It,
        &[
            ("menu-file", "File"),
            ("menu-edit", "Modifica"),
            ("view-wrap", "A capo automatico"),
            ("status-read-only", "Sola lettura"),
            ("view-font", "Carattere"),
        ],
        "Registro messaggi · 1 messaggio",
        "Registro messaggi · 3 messaggi",
    ),
];

#[test]
fn each_language_uses_its_own_words_and_its_own_plurals() {
    // A language is not a word-for-word copy of English: Windows has its own word for "wrap" (not
    // a literal translation), its own word for a tab, and its own second plural form.
    for (locale, words, one, many) in ROWS {
        for (key, want) in words {
            let got = render(locale, key, None);
            assert_eq!(got.as_deref(), Some(*want), "{key} in {}", locale.code());
        }
        assert_eq!(plural(locale, 1.0), one);
        assert_eq!(plural(locale, 3.0), many);
    }
}
