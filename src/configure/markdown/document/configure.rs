//! The trait implementation: what the Markdown configuration asks the shell for.

use super::*;

/// Claims the Markdown suffixes.
#[derive(Clone, Copy, Debug, Default)]
pub struct MarkdownConfigure;

impl Identity for MarkdownConfigure {
    fn name(&self) -> &'static str {
        "Markdown"
    }

    /// A Markdown file is edited: its body is a page, a rendering of the same bytes.
    fn aspect(&self) -> crate::configure::Aspect {
        crate::configure::Aspect::Edit
    }

    fn suit(&self) -> &'static [&'static str] {
        &["md", "markdown", "mdx"]
    }
}

// One trait implementation per configuration: everything else is the default.
impl crate::configure::Configure for MarkdownConfigure {
    /// A Markdown file is edited, not merely shown: both sides are one document.
    fn editable(&self) -> bool {
        true
    }

    /// A Markdown file opens as the page it describes. The source is one turn of the side
    /// switch away, which is what makes writing prose here feel like writing prose.
    fn opens_editing(&self) -> bool {
        false
    }

}
impl RenderConfigure for MarkdownConfigure {
    fn render(&self, _doc: &Document) -> Option<Box<dyn Render>> {
        Some(Box::new(MarkdownRender::new()))
    }

    fn render_with_session(
        &self, _doc: &Document,
    ) -> Option<(Box<dyn Render>, crate::configure::plain::session::SharedSession)> {
        let render = MarkdownRender::new();
        let session = render.plain.clone();
        Some((Box::new(render), session))
    }

    /// The page is laid out from `View::source`, so the shell has to hand it over.
    fn reads_source(&self) -> bool {
        true
    }

    fn parameters(&self) -> Vec<Parameter> {
        // Prose in the interface's proportional face, the way OchrePad's preview does it
        // (`egui_commonmark` shown with the app's own style), and code in the monospace
        // face the reader picked. A body set in that monospace face is what made the
        // preview look like a terminal; a serif default read as a document from 2003.
        let mut parameters = crate::configure::typography_parameters();
        if let Some(font) = parameters.iter_mut().find(|parameter| parameter.key == "font") {
            font.default = crate::app::typography::Family::Sans.code();
        }
        // The headings column belongs to the Markdown preview, not to the window sidebar.
        // A range of one makes the existing configuration popup draw it as a tick row.
        parameters.push(Parameter {
            key: "outline",
            label: "config-outline",
            min: 0.0,
            max: 1.0,
            default: 1.0,
        });
        parameters
    }
}
