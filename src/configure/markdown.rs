//! Markdown rendering through `egui_commonmark`, which renders CommonMark with
//! `pulldown-cmark` for parsing and egui for layout.
//!
//! This replaces a hand-written block parser and painter: task lists, tables
//! with alignment, nested lists, code fences with syntax highlighting, footnotes
//! and inline emphasis all come from the library. The configuration only decides
//! the text scale and the suffix set.

use egui::Ui;
use egui_commonmark::{CommonMarkCache, CommonMarkViewer};

use super::{Identity, Parameter, Render, RenderConfigure, View};
use just_open::types::document::{Data, Document};

pub struct MarkdownRender {
    cache: CommonMarkCache,
}

impl Render for MarkdownRender {
    fn draw(&mut self, ui: &mut Ui, view: &mut View<'_>) {
        let offset = view.scroll_offset;
        let pending = view.scroll_pending;
        let scale = view.params.get("size").copied().unwrap_or(14.0) / 14.0;

        // The library follows the ambient text styles, so scaling them is all the
        // "body size" parameter has to do.
        // Same size as the editor, so switching modes does not resize the page.
        {
            let size = view.params.get("size").copied().unwrap_or(14.0);
            let style = ui.style_mut();
            style.text_styles.insert(egui::TextStyle::Body, egui::FontId::proportional(size));
            style
                .text_styles
                .insert(egui::TextStyle::Small, egui::FontId::proportional(size * 0.85));
            style
                .text_styles
                .insert(egui::TextStyle::Monospace, egui::FontId::monospace(size * 0.92));
            style.spacing.item_spacing = egui::vec2(size * 0.35, size * 0.16);
            // Grid rows (tables) take their minimum height from interact_size.
            style.spacing.interact_size.y = size * 0.82;
            let _ = scale;
        }

        let Data::Text(text) = view.doc.data() else {
            ui.label("not a text document");
            return;
        };
        let markdown = text.text.clone();

        let mut area = egui::ScrollArea::vertical().id_salt("markdown-view");
        if pending {
            area = area.vertical_scroll_offset(offset);
        }
        let scroll = area.auto_shrink([false, false]).show(ui, |ui| {
            CommonMarkViewer::new().show(ui, &mut self.cache, &markdown);
        });

        view.scroll_offset = scroll.state.clamped_offset().y;
        view.reached_end = true;
    }

    fn switch_mode(&mut self, _doc: &Document) -> bool {
        false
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
        Some(Box::new(MarkdownRender { cache: CommonMarkCache::default() }))
    }

    fn parameters(&self) -> Vec<Parameter> {
        vec![Parameter { key: "size", label: "正文字号", min: 11.0, max: 24.0, default: 14.0 }]
    }
}
