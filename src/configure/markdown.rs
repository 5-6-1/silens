//! The Markdown configuration: one page, drawn from the document's own bytes.
//!
//! The page is a projection — `markdown_map` turns the source into blocks and runs, and
//! `markdown_page` paints them — so there is no second copy of the text anywhere: an edit to the
//! buffer is what the next frame draws. What the configuration adds on top is what makes the page
//! readable: a reading measure, an outline column, document-relative images, and code fences
//! themed by the appearance.

use egui::Ui;

use super::markdown_outline::{resolve_relative_targets, with_outline};
use super::{Command, Identity, Parameter, Render, RenderConfigure, View};
use just_open::types::document::{Data, Document, Source};

/// The widest the text column gets, in points. A measure of roughly 70–90 characters is what
/// every reader, and every quick-look preview, settles on.
const MEASURE: f32 = 780.0;
pub(crate) const PAGE_MEASURE: f32 = MEASURE;

pub struct MarkdownRender {
    /// A heading the reader picked from the outline. The page does not register anchor positions
    /// yet, so the block session's jump lands here when it grows one.
    #[allow(dead_code)]
    pub(super) pending_jump: Option<String>,
    /// A width the reader dragged the outline to, in points.
    outline_width: Option<f32>,
}

impl Render for MarkdownRender {
    fn draw(&mut self, ui: &mut Ui, view: &mut View<'_>) {
        let offset = view.scroll_offset;
        let pending = view.scroll_pending;
        let size = view.params.get("size").copied().unwrap_or(14.0);
        let palette = *view.palette;

        // The library follows the ambient text styles, so scaling them is all the "body size"
        // parameter has to do. Same size as the editor, so switching sides does not resize.
        {
            // The family comes from the configuration (the 排版 sheet), the size from the
            // parameter: pinning `proportional` here is why the font picker did nothing on the
            // render side.
            let family = view.font.family.clone();
            let style = ui.style_mut();
            style
                .text_styles
                .insert(egui::TextStyle::Body, egui::FontId::new(size, family.clone()));
            style
                .text_styles
                .insert(egui::TextStyle::Small, egui::FontId::new(size * 0.85, family.clone()));
            // Code uses the same family as the body: with a monospace body that is a
            // monospace fence, with a serif body it is a serif one. The reader chose a
            // face for this configuration; the code block is part of the page.
            style.text_styles.insert(egui::TextStyle::Monospace, egui::FontId::new(size, family));
            // Links need to look like something you can touch, in both appearances.
            style.visuals.hyperlink_color = palette.accent;
            // The fence is the one block that has to look like a surface of its own; egui's
            // `extreme_bg_color` is a darker card, which on a dark palette is the page again.
            style.visuals.extreme_bg_color = palette.code_surface();
            // A fence is drawn by a `TextEdit`, and that one reads `text_edit_bg_color` — which
            // defaults to `extreme_bg_color` but only if nobody has set it. Say it outright so the
            // surface survives a theme pack that sets the other one.
            style.visuals.text_edit_bg_color = Some(palette.code_surface());
            // 1.5 line height, as measured off Zed and Quick Look (48 px pitch on a 32 px
            // glyph). Block spacing is what makes the page read as a page: a paragraph
            // breathes 0.75 em from the next, and a heading is separated from the block
            // above it by the space its rule already provides.
            // Blocks carry their own margins now (paragraph, heading, list, code block), so the
            // flow adds no vertical gap of its own.
            style.spacing.item_spacing = egui::vec2(size * 0.35, 0.0);
            // Grid rows (tables) take their minimum height from interact_size.
            style.spacing.interact_size.y = size * 0.82;
        }

        // The fence's painter reads the surface from the context rather than from the style:
        // the ambient style a block is drawn with is not the one the scope above edited.
        ui.ctx().data_mut(|data| {
            data.insert_temp(egui::Id::unique("just-open/code-surface"), palette.code_surface());
        });

        let (markdown, directory) = {
            let directory = match view.doc.source() {
                Source::Direct(path) => path.parent().map(|parent| parent.to_path_buf()),
                _ => None,
            };
            // The buffer wins over the file: the page and its source are one document, and the
            // bytes on disk are what the reader last saved, not what they are looking at.
            let text = view.source.map(str::to_owned).or_else(|| match view.doc.data() {
                Data::Text(text) => Some(text.text.clone()),
                _ => None,
            });
            let Some(text) = text else {
                ui.label("not a text document");
                return;
            };
            (text, directory)
        };
        // A document's own folder is the base for its relative images: without this, every
        // `![](images/a.png)` looked in the process's working directory and came up blank.
        let markdown = match &directory {
            Some(directory) => resolve_relative_targets(&markdown, directory),
            None => markdown,
        };
        // The outline needs ids, and the viewer needs those same ids to scroll to them.
        let (markdown, outline) = with_outline(&markdown);

        // The outline takes the left margin, the way a preview does it: the space is no
        // longer wasted, and the text keeps its reading measure.
        // The page does not register anchor positions yet, so which heading is current is not
        // known here; the outline still lists them and still takes the margin.
        let current: Option<String> = None;
        let total = ui.available_width();
        let default_width =
            if outline.len() > 1 { (total * 0.24).clamp(150.0, 260.0) } else { 0.0 };
        let mut outline_width = self.outline_width.unwrap_or(default_width);
        if outline.is_empty() || outline.len() < 2 {
            outline_width = 0.0;
        }
        let column = MEASURE.min((total - outline_width - 40.0).max(280.0));
        let pad = ((total - outline_width - column) / 2.0).max(0.0);

        let mut area = egui::ScrollArea::vertical().id_salt("markdown-view");
        if pending {
            area = area.vertical_scroll_offset(offset);
        }
        let mut scrolled = 0.0;
        ui.horizontal_top(|ui| {
            if outline_width > 0.0 {
                self.outline_panel(ui, outline_width, &palette, &outline, current.as_deref());
                // A divider that can be dragged: the panel is a column of the page, not a
                // modal, so its width belongs to the reader.
                let (rect, response) = ui.allocate_exact_size(
                    egui::vec2(7.0, ui.available_height().max(400.0)),
                    egui::Sense::drag(),
                );
                let mid = rect.center().x;
                ui.painter().rect_filled(
                    egui::Rect::from_min_size(
                        egui::pos2(mid - 0.5, rect.top()),
                        egui::vec2(1.0, rect.height()),
                    ),
                    0.0,
                    if response.hovered() || response.dragged() {
                        palette.accent
                    } else {
                        palette.border
                    },
                );
                if response.hovered() || response.dragged() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                }
                if response.dragged() {
                    let width = (outline_width + response.drag_delta().x).clamp(120.0, total * 0.5);
                    self.outline_width = Some(width);
                }
            }
            ui.add_space(pad);
            let scroll = area.auto_shrink([false, false]).show(ui, |ui| {
                // The measure is the child's `max_rect`: that rectangle, not the allocated
                // size, is what a label wraps against.
                let column_rect = egui::Rect::from_min_size(
                    ui.cursor().min,
                    egui::vec2(column, ui.available_height().max(1600.0)),
                );
                ui.scope_builder(egui::UiBuilder::new().max_rect(column_rect), |ui| {
                    // The fence reads the style of the ui it is drawn into, and the viewer
                    // builds its own children; setting the surface here is what reaches them.
                    ui.style_mut().visuals.extreme_bg_color = palette.code_surface();
                    ui.style_mut().visuals.text_edit_bg_color = Some(palette.code_surface());
                    // The page draws from the same run list the byte map was built from, which is
                    // what lets a click on a word name the source byte behind it. A click on a task
                    // box is a write, so it leaves as a command instead of happening in the draw.
                    let tap = super::markdown_page::page(
                        ui,
                        &markdown,
                        size,
                        &palette,
                        directory.as_deref(),
                    );
                    match tap {
                        Some(super::markdown_page::Tap::Task(at)) => {
                            view.commands.push(Command::ToggleTask(at));
                        }
                        // A click on a word is the block session's business; until that exists it
                        // moves nothing.
                        Some(super::markdown_page::Tap::Text(_)) | None => {}
                    }
                });
            });
            scrolled = scroll.state.clamped_offset().y;
        });
        view.scroll_offset = scrolled;
        view.reached_end = true;
    }

    fn switch_mode(&mut self, _doc: &Document) -> bool {
        false
    }
}

/// The last heading at or above the viewport top; an unknown position is `f32::MAX` and cannot
/// be current. Before the first heading the document's own title answers, hence index 0.
/// Which heading is current for a scroll offset: the last one at or above it.
///
/// Kept for the outline column, which will ask it once the page registers anchor positions; until
/// then only its own case uses it.
#[cfg(test)]
pub(crate) fn chapter_index(heading_ys: &[f32], scroll: f32) -> Option<usize> {
    if heading_ys.is_empty() {
        return None;
    }
    let mut index = 0;
    for (position, y) in heading_ys.iter().enumerate() {
        if *y <= scroll {
            index = position;
        }
    }
    Some(index)
}

/// Claims the Markdown suffixes.
#[derive(Clone, Copy, Debug, Default)]
pub struct MarkdownConfigure;

impl Identity for MarkdownConfigure {
    fn name(&self) -> &'static str {
        "Markdown"
    }

    /// Markdown reads as a page and edits as its own source: one configuration, two sides, so
    /// the bar, the chords and the page's bytes all belong to the same name.
    fn aspect(&self) -> crate::configure::Aspect {
        crate::configure::Aspect::Both
    }

    fn suit(&self) -> &'static [&'static str] {
        &["md", "markdown", "mdx"]
    }
}

impl RenderConfigure for MarkdownConfigure {
    fn render(&self, _doc: &Document) -> Option<Box<dyn Render>> {
        Some(Box::new(MarkdownRender { pending_jump: None, outline_width: None }))
    }

    fn parameters(&self) -> Vec<Parameter> {
        // Prose in the interface's proportional face, the way OchrePad's preview does it
        // (`egui_commonmark` shown with the app's own style), and code in the monospace
        // face the reader picked. A body set in that monospace face is what made the
        // preview look like a terminal; a serif default read as a document from 2003.
        let mut parameters = super::typography_parameters();
        if let Some(font) = parameters.iter_mut().find(|parameter| parameter.key == "font") {
            font.default = crate::app::typography::Family::Sans.code();
        }
        parameters
    }
}
