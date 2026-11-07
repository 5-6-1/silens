//! The two text configurations: plain text, and text with syntax highlighting.
//! Both draw in place, through the shell's own text view.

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
/// The fallback configuration: plain text. It admits every document; when no
/// other configuration applies, this is what the tab opens with.
pub(crate) struct DefaultConfigure;

impl Identity for DefaultConfigure {
    fn name(&self) -> &'static str {
        "纯文本"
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
        vec![Parameter { key: "size", label: "正文字号", min: 9.0, max: 28.0, default: 13.0 }]
    }
}

/// Syntax highlighting. It admits every suffix in the bundled grammar set, and
/// asks that list rather than loading the grammars.
/// asked rather than listed.
pub(crate) struct HighlightConfigure;

impl Identity for HighlightConfigure {
    fn name(&self) -> &'static str {
        "高亮"
    }

    fn aspect(&self) -> Aspect {
        Aspect::Edit
    }

    fn suit(&self) -> &'static [&'static str] {
        &[]
    }

    fn admits(&self, suffix: Option<&str>) -> bool {
        match suffix {
            Some(suffix) => HIGHLIGHT_SUFFIXES.contains(&suffix),
            None => false,
        }
    }
}

impl RenderConfigure for HighlightConfigure {
    fn render(&self, _t: &Document) -> Option<Box<dyn Render>> {
        None
    }

    fn parameters(&self) -> Vec<Parameter> {
        vec![Parameter { key: "size", label: "正文字号", min: 9.0, max: 28.0, default: 13.0 }]
    }
}
