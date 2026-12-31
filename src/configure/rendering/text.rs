//! The text configuration: 「默认」(plain text, highlighted when a grammar exists). It draws in
//! place through the shell's own viewer and owns the per-file `readonly` parameter.

use super::*;

/// What to colour a document with.
///
/// The reader's setting wins: a language name forces that grammar, `text` (or 无) means no
/// colour at all, and an empty value asks the suffix — which is why `.txt` is plain here
/// without a separate "plain text" configuration.
pub(crate) fn syntax_hint(
    chosen: &str, suffix: Option<&str>, name: Option<&str>,
) -> Option<String> {
    let chosen = chosen.trim();
    if !chosen.is_empty() {
        return match chosen.to_ascii_lowercase().as_str() {
            "text" | "plain" | "none" | "无" | "纯文本" => None,
            _ => Some(chosen.to_owned()),
        };
    }
    // The suffix first, then the file's own name: `Dockerfile` and `.gitignore` have no suffix
    // at all, and `Cargo.lock` has one nothing knows.
    suffix.and_then(hint_for).or_else(|| hint_for(&name?.to_ascii_lowercase()))
}

/// The grammar to paint one suffix (or file name) with, if any can.
fn hint_for(token: &str) -> Option<String> {
    // A grammar pack the reader dropped in a folder answers before anything here: it is their
    // choice, and it is the only thing that knows the extension at all.
    if crate::syntax_packs::covers(token) {
        return Some(token.to_owned());
    }
    if has_grammar(token) {
        return Some(better_grammar(token).to_owned());
    }
    APPROXIMATE.iter().find_map(|(from, to)| (*from == token).then(|| (*to).to_owned()))
}

/// The grammar to use for a suffix whose own one is wrong.
fn better_grammar(hint: &str) -> &str {
    BETTER.iter().find_map(|(from, to)| (*from == hint).then_some(*to)).unwrap_or(hint)
}

/// Whether the bundled grammars know this suffix (or name).
///
/// The answer is also the "does this file get colour" question. `.txt` is left out on purpose:
/// it is the set's plain-text grammar, so colouring it would load the whole set to paint
/// nothing.
pub(crate) fn has_grammar(suffix: &str) -> bool {
    suffix != "txt" && SUFFIXES.split('|').any(|known| !known.is_empty() && known == suffix)
}
use super::grammars::{APPROXIMATE, BETTER, SUFFIXES};

/// The fallback configuration. It admits every document, and it highlights whatever the
/// grammar set knows how to colour: a suffix with no grammar simply draws as plain text.
///
/// This used to be two configurations (纯文本 and 高亮) and the choice was the reader's, which
/// was a question with an obvious answer — nobody wants uncoloured Rust — and two names for
/// the same viewer.
pub(crate) struct DefaultConfigure;

impl Identity for DefaultConfigure {
    fn name(&self) -> &'static str {
        "默认"
    }

    fn aspect(&self) -> Aspect {
        Aspect::Edit
    }

    fn suit(&self) -> &'static [&'static str] {
        &[]
    }

    fn admits(&self, _suffix: Option<&str>) -> bool {
        true
    }
}

// One trait implementation per configuration: everything else is the default, so this
// configuration renders and does not edit.
impl crate::configure::Configure for DefaultConfigure {
    /// The plain text side is the one place the reader types into a file byte for byte.
    fn editable(&self) -> bool {
        true
    }

    /// The body here is rows of characters, so naming a language is a thing that can be done.
    fn syntax_field(&self) -> bool {
        true
    }

    /// The plain text body is the one surface the mode's keys were written for: here `d` erases the
    /// character under the cursor, `x` takes the line, and a modal prompt makes sense, because what
    /// is on screen is a row of bytes. Every other configuration declines this.
    fn key_mode(&self) -> Option<crate::settings::KeyMode> {
        None
    }
}
impl RenderConfigure for DefaultConfigure {
    /// The plain body is the configuration's own renderer now: it is the one configuration that
    /// shows the bytes themselves, and the shell no longer guesses that from a name. A binary file
    /// has no bytes to draw as text, so it gets nothing and the shell explains the file instead.
    fn render(&self, t: &Document) -> Option<Box<dyn Render>> {
        matches!(t.data(), Data::Text(_))
            .then(|| Box::new(crate::configure::plain::PlainRender::default()) as Box<dyn Render>)
    }

    fn render_with_session(
        &self, t: &Document,
    ) -> Option<(Box<dyn Render>, crate::configure::plain::session::SharedSession)> {
        if !matches!(t.data(), Data::Text(_)) {
            return None;
        }
        let plain = crate::configure::plain::PlainRender::default();
        let session = plain.session.clone();
        Some((Box::new(plain), session))
    }

    fn parameters(&self) -> Vec<Parameter> {
        // Size, family and wrapping: the panel looks parameters up by key, so a
        // missing one is a control that silently does nothing.
        let mut parameters = super::typography_parameters();
        parameters.push(super::READONLY_PARAMETER);
        parameters.push(super::HELIX_PARAMETER);
        parameters
    }
}

#[test]
fn the_two_properties_cover_the_registry() {
    // Two properties and no third. A configuration that can be changed is an editing one; one that
    // only paints a type (csv, json, svg, image) is read-only. Refusing input on an editable
    // configuration is a parameter of the file, not a separate configuration.
    let names: Vec<&str> =
        crate::configure::CONFIGURES.iter().map(|configure| configure.name()).collect();
    assert_eq!(names.iter().filter(|name| **name == "默认").count(), 1, "one fallback");
    assert!(!names.contains(&"只读"), "read-only is no longer a configuration: {names:?}");
    for configure in crate::configure::CONFIGURES.iter() {
        if configure.editable() {
            assert!(
                configure.aspect().edits(),
                "{} is editable so it is an editing one",
                configure.name()
            );
        }
        if !configure.aspect().edits() {
            assert!(
                !configure.editable(),
                "{} paints only, so nothing may change it",
                configure.name()
            );
        }
    }
    let plain = &crate::configure::CONFIGURES[PLAIN_CONFIG];
    assert!(plain.editable() && plain.aspect().edits());
}

#[test]
fn the_default_configuration_owns_the_helix_switch() {
    let plain = &crate::configure::CONFIGURES[PLAIN_CONFIG];
    let helix = plain
        .parameters()
        .into_iter()
        .find(|parameter| parameter.key == crate::configure::HELIX_PARAMETER.key)
        .expect("the default configuration declares Helix");
    assert_eq!((helix.min, helix.max, helix.number_default()), (0.0, 1.0, Some(0.0)));
    for (index, configure) in crate::configure::CONFIGURES.iter().enumerate() {
        if index != PLAIN_CONFIG {
            assert!(
                configure.parameters().iter().all(|p| p.key != helix.key),
                "{} must not declare Helix",
                configure.name()
            );
        }
    }
}

#[test]
fn highlighting_follows_the_grammar_set() {
    assert!(has_grammar("rs"));
    assert!(has_grammar("py"));
    assert!(!has_grammar("txt"), "plain text has no grammar to colour with");
    assert!(has_grammar("log"), "log files get their timestamps coloured");
}

#[test]
fn every_extension_the_set_knows_is_listed() {
    // The table above is the set's own extension list, so an upgrade that adds a language must
    // not leave it behind. Sorted, lower-cased and deduplicated, exactly as the table is.
    let set = two_face::syntax::extra_newlines();
    let mut known: Vec<String> = set
        .syntaxes()
        .iter()
        .flat_map(|syntax| syntax.file_extensions.iter())
        .map(|extension| extension.to_ascii_lowercase())
        .filter(|extension| extension != "txt")
        .collect();
    known.sort();
    known.dedup();
    let ours: Vec<&str> = SUFFIXES.split('|').filter(|entry| !entry.is_empty()).collect();
    assert_eq!(ours.len(), known.len(), "the table and the set disagree on how many");
    let missing: Vec<&String> =
        known.iter().filter(|suffix| !ours.contains(&suffix.as_str())).collect();
    let extra: Vec<&&str> =
        ours.iter().filter(|suffix| !known.iter().any(|k| k == *suffix)).collect();
    assert!(missing.is_empty() && extra.is_empty(), "missing {missing:?}, extra {extra:?}");
    assert!(ours.windows(2).all(|pair| pair[0] < pair[1]), "the table is no longer sorted");
}

#[test]
fn the_reader_can_force_or_refuse_a_language() {
    // Empty asks the suffix; a name forces that grammar; text refuses colour entirely.
    assert_eq!(syntax_hint("", Some("txt"), None), None);
    assert_eq!(syntax_hint("", Some("rs"), None).as_deref(), Some("rs"));
    assert_eq!(syntax_hint("rust", Some("txt"), None).as_deref(), Some("rust"));
    assert_eq!(syntax_hint("text", Some("rs"), None), None);
    assert_eq!(syntax_hint("纯文本", Some("rs"), None), None);
    assert_eq!(syntax_hint("  ", None, None), None, "no suffix, no colour");
}

#[test]
fn a_file_with_no_suffix_is_coloured_by_its_name() {
    assert_eq!(syntax_hint("", None, Some("Dockerfile")).as_deref(), Some("dockerfile"));
    assert_eq!(syntax_hint("", None, Some(".gitignore")).as_deref(), Some(".gitignore"));
    assert_eq!(syntax_hint("", None, Some("Makefile")).as_deref(), Some("makefile"));
    assert_eq!(syntax_hint("", None, Some("Cargo.lock")).as_deref(), Some("cargo.lock"));
    assert_eq!(syntax_hint("", None, Some("notes")), None, "nothing knows this name");
}

#[test]
fn a_suffix_whose_grammar_is_wrong_is_redirected() {
    assert_eq!(syntax_hint("", Some("conf"), None).as_deref(), Some("ini"));
    assert_eq!(syntax_hint("", Some("fs"), None).as_deref(), Some("fsx"));
    assert_eq!(syntax_hint("", Some("build"), None).as_deref(), Some("bzl"));
}

#[test]
fn a_language_the_set_lacks_is_painted_with_its_nearest_relative() {
    assert_eq!(syntax_hint("", Some("gleam"), None).as_deref(), Some("rs"));
    assert_eq!(syntax_hint("", Some("nu"), None).as_deref(), Some("sh"));
    assert_eq!(syntax_hint("", Some("res"), None).as_deref(), Some("ml"));
    assert_eq!(syntax_hint("", Some("service"), None).as_deref(), Some("ini"));
    assert_eq!(syntax_hint("", None, Some(".dockerignore")).as_deref(), Some(".gitignore"));
}

#[test]
fn every_redirect_names_a_grammar_the_set_really_has() {
    // A redirect to a suffix nothing answers to would paint plain text while looking configured.
    let set = two_face::syntax::extra_newlines();
    for (from, to) in BETTER.iter().chain(APPROXIMATE) {
        let resolves = set
            .syntaxes()
            .iter()
            .any(|syntax| syntax.file_extensions.iter().any(|ext| ext.eq_ignore_ascii_case(to)));
        assert!(resolves, "{from} is redirected to {to}, which the set does not know");
        assert!(has_grammar(to), "{from} is redirected to {to}, which the table does not list");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_text_configuration_offers_size_and_family() {
        // This is the bug that made the font picker do nothing on 纯文本: the panel finds a
        // parameter by key, so an undeclared one cannot be read or written. Wrapping is not
        // among them: it is one property of the window, not a knob per file type.
        for configure in [&DefaultConfigure as &dyn RenderConfigure] {
            let keys: Vec<&str> =
                configure.parameters().iter().map(|parameter| parameter.key).collect();
            for wanted in ["size", "font", "readonly"] {
                assert!(keys.contains(&wanted), "{} lacks {wanted}: {keys:?}", configure.name());
            }
            assert!(
                !keys.contains(&"wrap"),
                "{} still declares wrapping: {keys:?}",
                configure.name()
            );
        }
    }
}
