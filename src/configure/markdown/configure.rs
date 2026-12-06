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

    /// The page renders the marks away, so the bytes beside it are the only way to check one.
    fn companion(&self) -> crate::app::view::companion::Companion {
        crate::app::view::companion::Companion::Source
    }

    /// A Markdown file opens as the page it describes. The source is one turn of the side
    /// switch away, which is what makes writing prose here feel like writing prose.
    fn opens_editing(&self) -> bool {
        false
    }

    /// The formatting strip is the document's own commands, so the configuration draws it: the shell
    /// only reserves the slot and runs whatever command comes back.
    fn document_tools(&self, ui: &mut egui::Ui) -> Option<crate::configure::Command> {
        let mut format = None;
        if toolbar::bar(ui, &mut format) {
            // The page is a projection and only asks for a new one when told: this is the telling.
            return Some(crate::configure::Command::Refresh);
        }
        // The link button asks for an address before it writes anything: a link without one is
        // not a link, and the address is the only part the source cannot supply.
        if format == Some(crate::configure::markdown::format::Format::Link) {
            side::set_ask(
                ui.ctx(),
                Some(side::LinkAsk { text: String::new(), url: String::new(), opened: 0.0 }),
            );
            // The dialog is drawn by the next frame's overlays; without a repaint there is no
            // next frame and the button would look dead.
            ui.ctx().request_repaint();
            return None;
        }
        format.map(crate::configure::Command::Format)
    }

    /// A rendered page edits the way every editor does: the mode's normal-state keys are for plain
    /// text, so this configuration asks the shell for the ordinary key table whatever the setting
    /// says.
    fn key_mode(&self) -> Option<crate::settings::KeyMode> {
        Some(crate::settings::KeyMode::Normal)
    }

    /// The link dialog is this configuration's own layer: it draws it here, and the host writes the
    /// answer, because a layer can reach the document no other way.
    fn overlays(&self, ctx: &egui::Context, host: &mut dyn crate::configure::Host) -> bool {
        // Asked before the modal runs: inserting closes it in the same frame, and the body must
        // still stay out of the way while the keys that closed it are around.
        let was_up = side::ask(ctx).is_some();
        if let Some((text, url)) = side::modal(ctx) {
            host.format_link(&text, &url);
        }
        // The picture dialog answers with a span, not a link: the page's own picture is one run of
        // `![alt](src)`, and changing either half is one replacement of that run.
        let picture_up = super::picture::ask(ctx).is_some();
        if let Some((span, alt, url)) = super::picture::modal(ctx) {
            host.format_picture(span, &alt, &url);
            super::picture::set_refresh(ctx);
            ctx.request_repaint();
        }
        was_up || picture_up
    }
}
impl RenderConfigure for MarkdownConfigure {
    fn render(&self, _doc: &Document) -> Option<Box<dyn Render>> {
        Some(Box::new(MarkdownRender {
            pending_jump: None,
            last_find_nonce: 0,
            nav: super::navigation::Navigation::default(),
            outline_width: None,
            compare_width: None,
            compare_follow_row: None,
            compare_follow_offset: None,
            compare_pull: None,
            page: page::Page::new(),
        }))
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
        parameters
    }
}
