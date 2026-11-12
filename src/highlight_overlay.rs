//! Words a borrowed grammar does not know.
//!
//! Some languages have no grammar in the bundled set. Coming close is worth a lot — the borrowed
//! grammar reads strings, escapes, comments and nesting correctly — but it paints that language's
//! own keywords as plain identifiers. This module keeps a short word list per language, and the
//! highlighter repaints those words in the colour the theme uses for a keyword.
//!
//! Only sections the grammar left in the default text colour are touched, so a word inside a
//! string or a comment keeps the colour the grammar gave it. Nothing here parses: the grammar did
//! the parsing, and this is a dictionary lookup on the words it called ordinary.

use egui::Color32;
use egui::text::LayoutJob;

/// A language's words that the borrowed grammar does not know.
pub(crate) struct Overlay {
    /// Words that would be keywords in the language itself.
    keywords: &'static [&'static str],
    /// Builtin types and functions: the theme gives them the colour of a type name.
    kinds: &'static [&'static str],
}

/// The three colours an overlay may paint with; they come from the active syntax theme.
#[derive(Clone, Copy)]
pub(crate) struct Colours {
    pub(crate) plain: Color32,
    pub(crate) keyword: Color32,
    pub(crate) kind: Color32,
}

/// Mojo, as documented for 1.2: `def` (not the retired `fn`), `var`/`ref` bindings, `struct` and
/// `trait` declarations, compile-time `comptime`, and the conventions that read like modifiers.
const MOJO_KEYWORDS: &[&str] = &[
    "and",
    "as",
    "assert",
    "break",
    "case",
    "class",
    "comptime",
    "conforms_to",
    "continue",
    "def",
    "deinit",
    "del",
    "elif",
    "else",
    "except",
    "False",
    "finally",
    "fn",
    "for",
    "from",
    "global",
    "if",
    "imm",
    "import",
    "in",
    "is",
    "lambda",
    "match",
    "mut",
    "nonlocal",
    "None",
    "not",
    "or",
    "origin_of",
    "out",
    "owned",
    "pass",
    "raise",
    "raises",
    "ref",
    "return",
    "Self",
    "struct",
    "trait",
    "True",
    "try",
    "type_of",
    "var",
    "where",
    "while",
    "with",
    "yield",
    "borrowed",
];

const MOJO_KINDS: &[&str] = &[
    "AnyRegType",
    "AnyType",
    "Bool",
    "Coroutine",
    "Dict",
    "DType",
    "Error",
    "Float16",
    "Float32",
    "Float64",
    "Index",
    "Int",
    "Int8",
    "Int16",
    "Int32",
    "Int64",
    "Int128",
    "List",
    "NoneType",
    "Optional",
    "Pointer",
    "Scalar",
    "Set",
    "SIMD",
    "Span",
    "String",
    "StringRef",
    "StringSlice",
    "Tuple",
    "UInt",
    "UInt8",
    "UInt16",
    "UInt32",
    "UInt64",
    "UnsafePointer",
];

/// C0, CMU's teaching subset of C: the C grammar knows `int`, `char`, `void`, `typedef` and
/// `struct`; these four are C0's own and would otherwise paint as ordinary names.
const C0_KEYWORDS: &[&str] = &["alloc", "alloc_array", "free"];
const C0_KINDS: &[&str] = &["bool", "string"];

const MOJO: Overlay = Overlay { keywords: MOJO_KEYWORDS, kinds: MOJO_KINDS };
const C0: Overlay = Overlay { keywords: C0_KEYWORDS, kinds: C0_KINDS };

/// The overlay for a file, chosen by its suffix — not by its grammar, because `.mojo` borrows
/// Python and a Python file must not get `var` painted as a keyword just for sharing a grammar.
pub(crate) fn for_token(token: &str) -> Option<&'static Overlay> {
    if token.eq_ignore_ascii_case("mojo") || token == "🔥" {
        Some(&MOJO)
    } else if token.eq_ignore_ascii_case("c0") || token.eq_ignore_ascii_case("h0") {
        Some(&C0)
    } else {
        None
    }
}

/// A copy of `job` with the overlay's words painted.
pub(crate) fn paint(job: &LayoutJob, overlay: &Overlay, colours: Colours) -> LayoutJob {
    let mut out = LayoutJob {
        wrap: job.wrap.clone(),
        break_on_newline: job.break_on_newline,
        halign: job.halign,
        justify: job.justify,
        ..Default::default()
    };
    for section in &job.sections {
        let range = section.byte_range.start.0..section.byte_range.end.0;
        let Some(text) = job.text.get(range) else {
            continue;
        };
        if section.format.color != colours.plain {
            // A string, a comment, a number: the grammar had an opinion, keep it.
            out.append(text, section.leading_space, section.format.clone());
            continue;
        }
        let mut done = 0;
        for (from, to) in words(text) {
            if from > done {
                out.append(&text[done..from], gap(section, done), section.format.clone());
            }
            let word = &text[from..to];
            let mut format = section.format.clone();
            format.color = if overlay.keywords.contains(&word) {
                colours.keyword
            } else if overlay.kinds.contains(&word) {
                colours.kind
            } else {
                colours.plain
            };
            out.append(word, gap(section, from), format);
            done = to;
        }
        if done < text.len() {
            out.append(&text[done..], gap(section, done), section.format.clone());
        }
    }
    out
}

/// Every identifier in `text`, as byte ranges.
fn words(text: &str) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    let mut start = None;
    for (index, character) in text.char_indices() {
        let part_of_a_word = character.is_alphanumeric() || character == '_';
        match (start, part_of_a_word) {
            (None, true) if character.is_alphabetic() || character == '_' => start = Some(index),
            (Some(from), false) => {
                found.push((from, index));
                start = None;
            }
            _ => {}
        }
    }
    if let Some(from) = start {
        found.push((from, text.len()));
    }
    found
}

/// The spacing egui records for a section: only its first piece carries it.
fn gap(section: &egui::text::LayoutSection, at: usize) -> f32 {
    if at == 0 { section.leading_space } else { 0.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_suffix_picks_the_overlay_and_grammars_that_have_one_pick_nothing() {
        assert!(for_token("mojo").is_some());
        assert!(for_token("MOJO").is_some());
        assert!(for_token("🔥").is_some());
        assert!(for_token("c0").is_some());
        assert!(for_token("C0").is_some());
        assert!(for_token("h0").is_some());
        // Python and C have their own grammars; their suffix must not carry Mojo's word list.
        assert!(for_token("py").is_none());
        assert!(for_token("c").is_none());
        assert!(for_token("").is_none());
    }

    #[test]
    fn a_word_list_finds_every_identifier_once() {
        assert_eq!(words("var x = 1"), vec![(0, 3), (4, 5)]);
        assert_eq!(words("_private42"), vec![(0, 10)]);
        assert_eq!(words("1 + 2"), Vec::new());
        assert_eq!(words("éclair"), vec![(0, 7)]);
    }
}
