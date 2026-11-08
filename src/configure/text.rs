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
        // Size, family and wrapping: the panel looks parameters up by key, so a
        // missing one is a control that silently does nothing.
        super::typography_parameters()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_text_configuration_offers_size_family_and_wrap() {
        // This is the bug that made the font picker do nothing on 纯文本: the panel finds a
        // parameter by key, so an undeclared one cannot be read or written.
        for configure in [&DefaultConfigure as &dyn RenderConfigure, &HighlightConfigure] {
            let keys: Vec<&str> =
                configure.parameters().iter().map(|parameter| parameter.key).collect();
            for wanted in ["size", "font", "wrap"] {
                assert!(keys.contains(&wanted), "{} lacks {wanted}: {keys:?}", configure.name());
            }
        }
    }
}
