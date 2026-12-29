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

    /// The formatting strip is the document's own commands, so the configuration draws it: the shell
    /// only reserves the slot and runs whatever command comes back.
    fn document_tools(
        &self, ui: &mut egui::Ui, host: &mut dyn crate::configure::Host,
    ) -> Option<crate::configure::Command> {
        let mut format = None;
        if toolbar::bar(ui, &mut format) {
            // The page is a projection and only asks for a new one when told: this is the telling.
            return Some(crate::configure::Command::Refresh);
        }
        // The link button asks for an address before it writes anything: a link without one is
        // not a link, and the address is the only part the source cannot supply.
        if format == Some(crate::configure::markdown::format::Format::Link) {
            host.ensure_instance();
            if let Some(render) = host
                .render_as_mut()
                .and_then(|any| any.downcast_mut::<MarkdownRender>())
            {
                render.set_link_ask(
                    ui.ctx(),
                    Some(side::LinkAsk { text: String::new(), url: String::new(), opened: 0.0 }),
                );
                // The dialog is drawn by the next frame's overlays; without a repaint there is no
                // next frame and the button would look dead.
                ui.ctx().request_repaint();
            }
            return None;
        }
        format.map(crate::configure::Command::Format)
    }

    /// The link and picture dialogs are this configuration's own layers: they draw here, and
    /// their answers come back as document commands the shell runs in the same frame.
    fn overlays(
        &self, ctx: &egui::Context, host: &mut dyn crate::configure::Host,
    ) -> crate::configure::Layers {
        host.ensure_instance();
        let (answer, picture, was_up, picture_up) = {
            let Some(render) = host
                .render_as_mut()
                .and_then(|any| any.downcast_mut::<MarkdownRender>())
            else {
                return crate::configure::Layers::default();
            };
            // Asked before the modal runs: inserting closes it in the same frame, and the body must
            // still stay out of the way while the keys that closed it are around.
            let was_up = render.link_ask.is_some();
            let answer = side::modal(ctx, &mut render.link_ask);
            // The picture dialog answers with a span, not a link: the page's own picture is one run
            // of `![alt](src)`, and changing either half is one replacement of that run.
            let picture_up = render.page.picture_ask.is_some();
            let picture = super::picture::modal(ctx, &mut render.page.picture_ask);
            (answer, picture, was_up, picture_up)
        };
        let mut layers = crate::configure::Layers {
            modal: was_up || picture_up,
            commands: Vec::new(),
        };
        if let Some((text, url)) = answer
            && let Some((span, selected)) = host.selection()
            && let Some((written, words)) =
                crate::configure::markdown::format::link_written(&selected, &text, &url, span.start)
        {
            layers.commands.push(crate::configure::Command::Edit {
                span,
                text: written,
                run: crate::configure::EditRun::Alone,
            });
            layers.commands.push(crate::configure::Command::Select { span: words });
            ctx.request_repaint();
        }
        if let Some((span, alt, url)) = picture {
            let written = format!("![{}]({})", alt.trim(), url.trim());
            layers.commands.push(crate::configure::Command::Edit {
                span,
                text: written,
                run: crate::configure::EditRun::Alone,
            });
            // Lay the page out again from the bytes the edit just wrote.
            layers.commands.push(crate::configure::Command::Refresh);
            ctx.request_repaint();
        }
        layers
    }
}
impl RenderConfigure for MarkdownConfigure {
    fn render(&self, _doc: &Document) -> Option<Box<dyn Render>> {
        Some(Box::new(MarkdownRender::new()))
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
