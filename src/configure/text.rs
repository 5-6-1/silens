//! The two text configurations: plain text, and text with syntax highlighting.
//! Both draw in place, through the shell's own text view.

use super::*;

/// The fallback configuration: plain text. It admits every document; when no
/// other configuration applies, this is what the tab opens with.
pub(crate) struct DefaultConfigure;

impl Identity for DefaultConfigure {
    fn name(&self) -> &'static str {
        "纯文本"
    }

    fn suit(&self) -> &'static [&'static str] {
        &[]
    }

    fn admits(&self, _suffix: Option<&str>) -> bool {
        true
    }
}

impl RenderConfigure for DefaultConfigure {
    fn render_is_text(&self) -> bool {
        true
    }

    /// The text views do offer an editor.
    fn editable(&self) -> bool {
        true
    }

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
    fn render_is_text(&self) -> bool {
        true
    }

    /// The text views do offer an editor.
    fn editable(&self) -> bool {
        true
    }

    fn render(&self, _t: &Document) -> Option<Box<dyn Render>> {
        None
    }

    fn parameters(&self) -> Vec<Parameter> {
        vec![Parameter { key: "size", label: "正文字号", min: 9.0, max: 28.0, default: 13.0 }]
    }
}
