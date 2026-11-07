//! Markdown rendering through `egui_commonmark`, which renders CommonMark with
//! `pulldown-cmark` for parsing and egui for layout.
//!
//! This replaces a hand-written block parser and painter: task lists, tables
//! with alignment, nested lists, code fences with syntax highlighting, footnotes
//! and inline emphasis all come from the library.
//!
//! What the configuration adds on top is what makes a preview readable rather than merely
//! correct: a reading measure (text that spans a 1900-point window is not a page), a toolbar
//! with an outline, document-relative images, in-page search that matches the drawn text, and
//! code fences themed to the appearance.

use egui::Ui;
use egui_commonmark::{CommonMarkCache, CommonMarkViewer};

use super::markdown_outline::{Heading, resolve_relative_targets, with_outline};
use super::{Command, Identity, Parameter, Render, RenderConfigure, View, Zoom};
use just_open::types::document::{Data, Document, Source};

/// The widest the text column gets, in points. A measure of roughly 70–90 characters is what
/// every reader, and every quick-look preview, settles on.
const MEASURE: f32 = 780.0;

pub struct MarkdownRender {
    cache: CommonMarkCache,
    /// A heading the reader picked from the outline, applied on the next frame.
    pending_jump: Option<String>,
    /// A zoom step picked from the toolbar, handed to the shell after the row is drawn.
    pending_zoom: Option<Zoom>,
}

impl Render for MarkdownRender {
    fn draw(&mut self, ui: &mut Ui, view: &mut View<'_>) {
        let offset = view.scroll_offset;
        let pending = view.scroll_pending;
        let size = view.params.get("size").copied().unwrap_or(14.0);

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
            style
                .text_styles
                .insert(egui::TextStyle::Monospace, egui::FontId::monospace(size * 0.92));
            // 1.5 line height, as measured off Zed and Quick Look (48 px pitch on a 32 px
            // glyph). Block spacing is what makes the page read as a page: a paragraph
            // breathes 0.75 em from the next, and a heading is separated from the block
            // above it by the space its rule already provides.
            // 0.55 em between blocks: 0.75 read as too airy once the headings grew.
            style.spacing.item_spacing = egui::vec2(size * 0.35, size * 0.55);
            // Grid rows (tables) take their minimum height from interact_size.
            style.spacing.interact_size.y = size * 0.82;
        }

        let (markdown, directory) = {
            let Data::Text(text) = view.doc.data() else {
                ui.label("not a text document");
                return;
            };
            let directory = match view.doc.source() {
                Source::Direct(path) => path.parent().map(|parent| parent.to_path_buf()),
                _ => None,
            };
            (text.text.clone(), directory)
        };
        // A document's own folder is the base for its relative images: without this, every
        // `![](images/a.png)` looked in the process's working directory and came up blank.
        let markdown = match &directory {
            Some(directory) => resolve_relative_targets(&markdown, directory),
            None => markdown,
        };
        // The outline needs ids, and the viewer needs those same ids to scroll to them.
        let (markdown, outline) = with_outline(&markdown);

        let palette = *view.palette;
        let query = view.query.to_owned();
        let page = ui.make_persistent_id(("markdown", view.doc.size()));
        if !query.is_empty() {
            // The library matches the *rendered* text, so a query never hits a URL or a tag.
            self.cache.update_search_matches(&page, &query);
        }
        if let Some(id) = self.pending_jump.take() {
            self.cache.scroll_to_heading(&page, Some(id));
        }

        let column = MEASURE.min((ui.available_width() - 32.0).max(280.0));
        let pad = ((ui.available_width() - column) / 2.0).max(0.0);

        ui.horizontal(|ui| {
            ui.add_space(pad);
            ui.set_max_width(column);
            self.toolbar(ui, &palette, &outline);
        });
        if let Some(zoom) = self.pending_zoom.take() {
            view.commands.push(Command::Zoom(zoom));
        }

        let mut viewer = CommonMarkViewer::new()
            // `default_width` is what paragraphs wrap at; the ui's own width is not enough,
            // which is why a 780-point column still produced full-width paragraphs.
            .default_width(Some(column as usize))
            .max_image_width(Some(column as usize))
            .show_alt_text_on_hover(true)
            .enable_scroll_to_heading(true)
            .search_match_color(palette.find_hit())
            .search_active_match_color(palette.find_current());
        // A dark window must not get a light code fence, so the theme follows the palette.
        viewer = if crate::theme::is_dark() {
            viewer.syntax_theme_dark("base16-ocean.dark")
        } else {
            viewer.syntax_theme_light("InspiredGitHub")
        };

        let mut area = egui::ScrollArea::vertical().id_salt("markdown-view");
        if pending {
            area = area.vertical_scroll_offset(offset);
        }
        let scroll = area.auto_shrink([false, false]).show(ui, |ui| {
            // The measure is expressed as the child's `max_rect`: that rectangle, not the
            // allocated size, is what a label wraps against.
            let column_rect = egui::Rect::from_min_size(
                ui.cursor().min + egui::vec2(pad, 0.0),
                egui::vec2(column, ui.available_height().max(1600.0)),
            );
            ui.scope_builder(egui::UiBuilder::new().max_rect(column_rect), |ui| {
                viewer.show_with_id(page, ui, &mut self.cache, &markdown);
            });
        });
        view.scroll_offset = scroll.state.clamped_offset().y;
        view.reached_end = true;
    }

    fn switch_mode(&mut self, _doc: &Document) -> bool {
        false
    }
}

impl MarkdownRender {
    /// A row above the page: the outline, and the text scale.
    ///
    /// A preview needs the two things a text editor's menu does not offer: a way to see the shape
    /// of the document, and a way to make it comfortable to read.
    fn toolbar(&mut self, ui: &mut Ui, palette: &crate::theme::Palette, outline: &[Heading]) {
        ui.horizontal(|ui| {
            let title = format!("目录 {} ▾", outline.len());
            ui.menu_button(egui::RichText::new(title).size(12.5), |ui| {
                ui.set_min_width(260.0);
                if outline.is_empty() {
                    ui.label(
                        egui::RichText::new("这份文档没有标题").size(12.0).color(palette.text2),
                    );
                    return;
                }
                for heading in outline {
                    // Indent by level so the menu reads as the document's shape.
                    let indent = "　".repeat(heading.level.saturating_sub(1));
                    let label = format!("{indent}{}", heading.text);
                    if ui.selectable_label(false, label).clicked() {
                        self.pending_jump = Some(heading.id.clone());
                        ui.close();
                    }
                }
            });
            ui.menu_button(egui::RichText::new("缩放 ▾").size(12.5), |ui| {
                for (label, zoom) in
                    [("放大", Zoom::In), ("缩小", Zoom::Out), ("100%", Zoom::Reset)]
                {
                    if ui.button(label).clicked() {
                        self.pending_zoom = Some(zoom);
                        ui.close();
                    }
                }
            });
        });
    }
}

/// Claims the Markdown suffixes.
#[derive(Clone, Copy, Debug, Default)]
pub struct MarkdownConfigure;

impl Identity for MarkdownConfigure {
    fn name(&self) -> &'static str {
        "Markdown"
    }

    fn suit(&self) -> &'static [&'static str] {
        &["md", "markdown", "mdx"]
    }
}

impl RenderConfigure for MarkdownConfigure {
    fn render(&self, _doc: &Document) -> Option<Box<dyn Render>> {
        Some(Box::new(MarkdownRender {
            cache: CommonMarkCache::default(),
            pending_jump: None,
            pending_zoom: None,
        }))
    }

    fn parameters(&self) -> Vec<Parameter> {
        super::typography_parameters()
    }
}
