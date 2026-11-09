//! The text configurations: 「默认」(plain text, highlighted when a grammar exists) and
//! 「只读」(the same view, refusing input). Both draw in place through the shell's own viewer.

use super::*;

/// Suffixes that have a grammar in the bundled set.
///
/// A static list keeps the grammar set (and its memory) unloaded until highlighting is
/// actually used.
const HIGHLIGHT_SUFFIXES: &[&str] = &[
    "rs", "py", "pyi", "js", "jsx", "mjs", "ts", "tsx", "json", "toml", "yaml", "yml", "ini",
    "cfg", "c", "h", "cc", "cpp", "cxx", "hpp", "cs", "java", "kt", "kts", "go", "rb", "php", "pl",
    "lua", "sh", "bash", "zsh", "bat", "cmd", "ps1", "html", "htm", "xml", "svg", "css", "scss",
    "sass", "md", "markdown", "mdx", "sql", "diff", "patch", "cmake", "tex", "typ", "proto",
    "graphql", "swift", "scala", "ex", "exs", "erl", "hs", "ml", "r", "jl", "nim", "zig", "v",
];
/// What to colour a document with.
///
/// The reader's setting wins: a language name forces that grammar, `text` (or 无) means no
/// colour at all, and an empty value asks the suffix — which is why `.txt` is plain here
/// without a separate "plain text" configuration.
pub(crate) fn syntax_hint(chosen: &str, suffix: Option<&str>) -> Option<String> {
    let chosen = chosen.trim();
    if !chosen.is_empty() {
        return match chosen.to_ascii_lowercase().as_str() {
            "text" | "plain" | "none" | "无" | "纯文本" => None,
            _ => Some(chosen.to_owned()),
        };
    }
    suffix.filter(|suffix| has_grammar(suffix)).map(str::to_owned)
}

/// Whether the bundled grammars know this suffix.
///
/// A static list keeps the grammar set (and its memory) unloaded until a file that can use it
/// is open; the answer is also the "does this file get colour" question.
pub(crate) fn has_grammar(suffix: &str) -> bool {
    HIGHLIGHT_SUFFIXES.contains(&suffix)
}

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

impl RenderConfigure for DefaultConfigure {
    fn render(&self, _t: &Document) -> Option<Box<dyn Render>> {
        None
    }

    fn parameters(&self) -> Vec<Parameter> {
        // Size, family and wrapping: the panel looks parameters up by key, so a
        // missing one is a control that silently does nothing.
        super::typography_parameters()
    }
}

/// Read-only text, with highlighting: what a file too large to load opens with.
///
/// It admits no suffix — it is chosen by size (see `startup::resolve_config`) or by hand — and
/// it has no renderer: the text side is the view. Editing is refused by `read_only()`.
pub(crate) struct ReadOnlyConfigure;

impl Identity for ReadOnlyConfigure {
    fn name(&self) -> &'static str {
        "只读"
    }

    fn aspect(&self) -> Aspect {
        Aspect::Edit
    }

    fn read_only(&self) -> bool {
        true
    }

    fn suit(&self) -> &'static [&'static str] {
        &[]
    }

    fn admits(&self, _suffix: Option<&str>) -> bool {
        false
    }
}

impl RenderConfigure for ReadOnlyConfigure {
    fn render(&self, _doc: &Document) -> Option<Box<dyn Render>> {
        None
    }

    fn parameters(&self) -> Vec<Parameter> {
        super::typography_parameters()
    }
}

#[test]
fn the_text_side_has_one_configuration_named_default() {
    let names: Vec<&str> = crate::configure::CONFIGURES
        .iter()
        .filter(|configure| configure.aspect() == Aspect::Edit)
        .map(|configure| configure.name())
        .collect();
    assert_eq!(names, vec!["只读", "默认"], "read-only first, then the fallback");
}

#[test]
fn highlighting_follows_the_grammar_set() {
    assert!(has_grammar("rs"));
    assert!(has_grammar("py"));
    assert!(!has_grammar("txt"), "plain text has no grammar to colour with");
    assert!(!has_grammar("log"));
}

#[test]
fn the_reader_can_force_or_refuse_a_language() {
    // Empty asks the suffix; a name forces that grammar; text refuses colour entirely.
    assert_eq!(syntax_hint("", Some("txt")), None);
    assert_eq!(syntax_hint("", Some("rs")).as_deref(), Some("rs"));
    assert_eq!(syntax_hint("rust", Some("txt")).as_deref(), Some("rust"));
    assert_eq!(syntax_hint("text", Some("rs")), None);
    assert_eq!(syntax_hint("纯文本", Some("rs")), None);
    assert_eq!(syntax_hint("  ", None), None, "no suffix, no colour");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_text_configuration_offers_size_family_and_wrap() {
        // This is the bug that made the font picker do nothing on 纯文本: the panel finds a
        // parameter by key, so an undeclared one cannot be read or written.
        for configure in [&DefaultConfigure as &dyn RenderConfigure, &ReadOnlyConfigure] {
            let keys: Vec<&str> =
                configure.parameters().iter().map(|parameter| parameter.key).collect();
            for wanted in ["size", "font", "wrap"] {
                assert!(keys.contains(&wanted), "{} lacks {wanted}: {keys:?}", configure.name());
            }
        }
    }
}
