//! What counts as a block in this file: which lines open one, and which line closes it.
//!
//! Readers fold with the language in their head — braces in Rust, indentation in Python,
//! `end` in Ruby — so the scan cannot count `{` everywhere. The rule is chosen by suffix once,
//! per tab, and the same rule answers the arrow in the gutter and the click that follows it.
//!
//! None of this is a parser. A rule is a small, local convention that is right for ordinary
//! code and wrong for one-line tricks (`x if y`, `while x do`); the scan stays cheap, and a
//! wrong fold is undone with a click, never written to the file.

/// A block-closing convention.
#[derive(Clone, Copy)]
pub(crate) enum Rule {
    /// `{` … `}`: Rust, most C-like languages, JSON, CSS.
    Braces,
    /// A line ending in `:` whose body is indented further: Python, YAML.
    Indent,
    /// A header word such as `def` or `function`, closed by `end`: Ruby, Lua, Elixir.
    Keyword(&'static Keywords),
    /// `<div>` … `</div>`: HTML, XML and everything built on them.
    Tags,
    /// A heading and the section under it: Markdown.
    Headings,
}

impl PartialEq for Rule {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Rule::Braces, Rule::Braces)
            | (Rule::Indent, Rule::Indent)
            | (Rule::Tags, Rule::Tags)
            | (Rule::Headings, Rule::Headings) => true,
            // One table per language, so the identity of the words is the identity of the rule.
            (Rule::Keyword(a), Rule::Keyword(b)) => std::ptr::eq(*a, *b),
            _ => false,
        }
    }
}

impl Eq for Rule {}

/// The words one language uses to open and close a block.
pub(crate) struct Keywords {
    /// First word of a line that opens a block.
    pub(crate) openers: &'static [&'static str],
    /// First word of a line that closes the innermost block.
    pub(crate) closers: &'static [&'static str],
    /// A word that opens a block when it ends the line: `items.each do |x|`.
    pub(crate) block_words: &'static [&'static str],
}

const RUBY: Keywords = Keywords {
    openers: &["def", "class", "module", "case", "begin", "for", "while", "until", "if", "unless"],
    closers: &["end"],
    block_words: &["do"],
};

const LUA: Keywords = Keywords {
    openers: &["function", "if", "for", "while", "do", "repeat"],
    closers: &["end", "until"],
    block_words: &[],
};

const ELIXIR: Keywords = Keywords {
    openers: &[
        "def",
        "defp",
        "defmodule",
        "defmacro",
        "case",
        "if",
        "unless",
        "cond",
        "for",
        "try",
    ],
    closers: &["end"],
    block_words: &["do"],
};

const SQL: Keywords = Keywords {
    openers: &["begin", "case", "if", "loop", "while", "for"],
    closers: &["end"],
    block_words: &[],
};

const SHELL: Keywords = Keywords {
    openers: &["if", "case", "for", "while", "until", "select"],
    closers: &["fi", "esac", "done"],
    block_words: &["do"],
};

const PASCAL: Keywords = Keywords {
    openers: &["begin", "case", "record", "try", "repeat", "class", "interface", "object"],
    closers: &["end", "until"],
    block_words: &[],
};

const VIM: Keywords = Keywords {
    openers: &["function", "if", "for", "while", "try"],
    closers: &["endfunction", "endif", "endfor", "endwhile", "endtry"],
    block_words: &[],
};

const CMAKE: Keywords = Keywords {
    openers: &["function", "macro", "if", "foreach", "while"],
    closers: &["endfunction", "endmacro", "endif", "endforeach", "endwhile"],
    block_words: &[],
};

const JULIA: Keywords = Keywords {
    openers: &[
        "function", "if", "for", "while", "let", "struct", "module", "begin", "do", "try", "quote",
    ],
    closers: &["end"],
    block_words: &["do"],
};

impl Rule {
    /// The rule a suffix is read with.
    pub(crate) fn of(suffix: Option<&str>) -> Self {
        let suffix = suffix.unwrap_or_default().to_ascii_lowercase();
        match suffix.as_str() {
            // Indentation *is* the block structure in these.
            "py" | "pyw" | "pyi" | "yaml" | "yml" | "hs" | "lhs" | "elm" | "nim" | "nims" => {
                Rule::Indent
            }
            "rb" | "rake" | "gemspec" | "ru" | "cr" => Rule::Keyword(&RUBY),
            "lua" => Rule::Keyword(&LUA),
            "ex" | "exs" => Rule::Keyword(&ELIXIR),
            "sql" | "plsql" => Rule::Keyword(&SQL),
            "sh" | "bash" | "zsh" | "fish" | "ksh" | "ps1" => Rule::Keyword(&SHELL),
            "pas" | "pp" | "dpr" | "lpr" => Rule::Keyword(&PASCAL),
            "vim" | "vba" | "vb" => Rule::Keyword(&VIM),
            "cmake" => Rule::Keyword(&CMAKE),
            "jl" => Rule::Keyword(&JULIA),
            // Markup: the name on an element is the block structure.
            "html" | "htm" | "xhtml" | "xht" | "xml" | "svg" | "vue" | "svelte" | "xaml"
            | "axaml" | "csproj" | "props" | "targets" | "plist" | "resx" | "xsl" | "xslt"
            | "rss" | "atom" => Rule::Tags,
            // A heading is the block in prose.
            "md" | "markdown" | "mdx" | "rmd" => Rule::Headings,
            // Everything else: braces, which is also what a file with no suffix gets.
            _ => Rule::Braces,
        }
    }
}

/// How much one line changes the keyword depth.
pub(crate) fn keyword_delta(words: &Keywords, text: &str) -> i64 {
    let code = before_comment(text);
    let tokens: Vec<&str> = code.split_whitespace().collect();
    let Some(first) = tokens.first() else {
        return 0;
    };
    if words.closers.contains(first) {
        return -1;
    }
    if words.openers.contains(first) {
        return 1;
    }
    // `items.each do |x|` opens a block, and the block word is not the last token there.
    if tokens.iter().any(|token| words.block_words.contains(token)) { 1 } else { 0 }
}

/// The line up to a comment marker that is not inside a string.
fn before_comment(text: &str) -> &str {
    let bytes = text.as_bytes();
    let mut quote: Option<u8> = None;
    for (i, &byte) in bytes.iter().enumerate() {
        if let Some(closing) = quote {
            if byte == closing {
                quote = None;
            }
            continue;
        }
        match byte {
            b'"' | b'\'' => quote = Some(byte),
            b'#' => return &text[..i],
            _ => {}
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_suffix_picks_the_rule_its_language_uses() {
        assert!(matches!(Rule::of(Some("rs")), Rule::Braces));
        assert!(matches!(Rule::of(Some("py")), Rule::Indent));
        assert!(matches!(Rule::of(Some("html")), Rule::Tags), "markup folds by tag name");
        assert!(matches!(Rule::of(Some("XML")), Rule::Tags), "the suffix is read without case");
        assert!(matches!(Rule::of(None), Rule::Braces), "no suffix means braces");
        assert!(
            matches!(Rule::of(Some("rb")), Rule::Keyword(words) if words.openers.contains(&"def"))
        );
    }

    #[test]
    fn a_ruby_word_opens_and_end_closes() {
        let words = &RUBY;
        assert_eq!(keyword_delta(words, "def run"), 1);
        assert_eq!(keyword_delta(words, "  items.each do |x|"), 1);
        assert_eq!(keyword_delta(words, "end"), -1);
        assert_eq!(keyword_delta(words, "puts x if y"), 0, "a modifier does not open anything");
        assert_eq!(keyword_delta(words, "# if only a comment"), 0);
        assert_eq!(keyword_delta(words, "puts \"# not a comment\""), 0);
    }

    #[test]
    fn every_keyword_table_closes_what_it_opens() {
        for (words, opener, closer) in [
            (&SQL, "begin", "end"),
            (&SHELL, "if", "fi"),
            (&PASCAL, "begin", "end"),
            (&VIM, "function", "endfunction"),
            (&CMAKE, "function", "endfunction"),
            (&JULIA, "function", "end"),
        ] {
            assert_eq!(keyword_delta(words, opener), 1, "{opener} should open a block");
            assert_eq!(keyword_delta(words, closer), -1, "{closer} should close one");
        }
        assert_eq!(keyword_delta(&SHELL, "while true; do"), 1, "a shell loop opens with while");
        assert_eq!(keyword_delta(&SHELL, "done"), -1);
        assert_eq!(keyword_delta(&CMAKE, "endif ()"), -1, "arguments after the word are fine");
    }
}
