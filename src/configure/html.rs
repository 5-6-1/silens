//! HTML rendering: `html2text` flattens the document to **plain text** at a fixed
//! column width, and `egui_commonmark` lays that out.
//!
//! Be clear about what that means: entity decoding, `script`/`style` removal and
//! paragraph breaks survive, but headings, emphasis, lists, tables and links are lost —
//! the output is not Markdown, so the Markdown viewer has no structure to draw. Proper
//! HTML rendering (real CSS layout, or an HTML→Markdown path that keeps the tags) is
//! deliberately out of scope for now; `本项目.md` says so.
//!
//! The conversion is cached in the shared byte-budgeted cache keyed by the text
//! hash, so scrolling does not re-parse the document.

use egui::Ui;
use egui_commonmark::{CommonMarkCache, CommonMarkViewer};

use super::{Artifact, Identity, Parameter, Render, RenderConfigure, View};
use just_open::types::document::{Data, Document};

pub struct HtmlRender {
    cache: CommonMarkCache,
}

impl Render for HtmlRender {
    fn draw(&mut self, ui: &mut Ui, view: &mut View<'_>) {
        let offset = view.scroll_offset;
        let pending = view.scroll_pending;
        let scale = view.params.get("size").copied().unwrap_or(14.0) / 14.0;
        // Same size as the editor, so switching modes does not resize the page.
        {
            let size = view.params.get("size").copied().unwrap_or(14.0);
            let style = ui.style_mut();
            let family = view.font.family.clone();
            style.text_styles.insert(egui::TextStyle::Body, egui::FontId::new(size, family));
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
        let source = text.text.clone();

        // html2text is cheap but not free; one conversion per document version.
        let key = format!("html-text:{:x}", crate::text_hash(&source));
        let cached = view.cache.entry(&key).and_then(|artifact| artifact.text.clone());
        let markdown = match cached {
            Some(markdown) => markdown,
            None => {
                let converted = html2text::from_read(source.as_bytes(), 100)
                    .unwrap_or_else(|_| "无法解析该 HTML 文档".to_owned());
                let bytes = converted.len();
                view.cache
                    .put(key, Artifact { texture: None, text: Some(converted.clone()), bytes });
                converted
            }
        };

        let mut area = egui::ScrollArea::vertical().id_salt("html-view");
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

/// Claims the HTML suffixes.
#[derive(Clone, Copy, Debug, Default)]
pub struct HtmlConfigure;

impl Identity for HtmlConfigure {
    fn name(&self) -> &'static str {
        "HTML"
    }

    fn suit(&self) -> &'static [&'static str] {
        &["html", "htm", "xhtml", "shtml"]
    }
}

impl RenderConfigure for HtmlConfigure {
    fn render(&self, _doc: &Document) -> Option<Box<dyn Render>> {
        Some(Box::new(HtmlRender { cache: CommonMarkCache::default() }))
    }

    fn opens_rendered(&self) -> bool {
        true
    }

    fn parameters(&self) -> Vec<Parameter> {
        super::typography_parameters()
    }
}
