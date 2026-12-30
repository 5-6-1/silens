//! The Markdown renderer's toolbar commands and its own link and picture dialogs.

use super::*;
use crate::configure::Layers;

impl MarkdownRender {
    pub(super) fn render_overlays(
        &mut self, ctx: &egui::Context,
        selection: Option<(std::ops::Range<usize>, String)>,
    ) -> Layers {
        // Asked before the modal runs: inserting closes it in the same frame, and the body must
        // still stay out of the way while the keys that closed it are around.
        let was_up = self.link_ask.is_some();
        let answer = side::modal(ctx, &mut self.link_ask);
        // The picture dialog answers with a span, not a link: the page's own picture is one run
        // of `![alt](src)`, and changing either half is one replacement of that run.
        let picture_up = self.page.picture_ask.is_some();
        let picture = picture::modal(ctx, &mut self.page.picture_ask);
        let mut layers = Layers { modal: was_up || picture_up, commands: Vec::new() };
        if let Some((text, url)) = answer
            && let Some((span, selected)) = selection
            && let Some((written, words)) =
                format::link_written(&selected, &text, &url, span.start)
        {
            layers.commands.push(Command::Edit {
                span,
                text: written,
                run: crate::configure::EditRun::Alone,
            });
            layers.commands.push(Command::Select { span: words });
            ctx.request_repaint();
        }
        if let Some((span, alt, url)) = picture {
            let written = std::format!("![{}]({})", alt.trim(), url.trim());
            layers.commands.push(Command::Edit {
                span,
                text: written,
                run: crate::configure::EditRun::Alone,
            });
            // Lay the page out again from the bytes the edit just wrote.
            layers.commands.push(Command::Refresh);
            ctx.request_repaint();
        }
        layers
    }

    pub(super) fn render_document_tools(&mut self, ui: &mut Ui) -> Option<Command> {
        let mut format = None;
        if toolbar::bar(ui, &mut format) {
            // The page is a projection and only asks for a new one when told: this is the telling.
            return Some(Command::Refresh);
        }
        // The link button asks for an address before it writes anything: a link without one is
        // not a link, and the address is the only part the source cannot supply.
        if format == Some(self::format::Format::Link) {
            self.set_link_ask(
                ui.ctx(),
                Some(side::LinkAsk { text: String::new(), url: String::new(), opened: 0.0 }),
            );
            // The dialog is drawn by the next frame's overlays; without a repaint there is no
            // next frame and the button would look dead.
            ui.ctx().request_repaint();
            return None;
        }
        format.map(Command::Format)
    }
}
