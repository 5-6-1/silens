//! JSON renderer: a collapsible tree with typed leaves.
//!
//! The parser is hand written (~150 lines) so no crate is added; the tree is
//! rendered with `CollapsingHeader`s whose ids come from the value path, so
//! expanding state survives frames without extra bookkeeping.

use egui::{FontId, RichText, Ui};

use super::{Identity, Parameter, Render, RenderConfigure, View};
use just_open::types::document::{Data, Document};

pub struct JsonRender;

impl Render for JsonRender {
    fn draw(&mut self, ui: &mut Ui, view: &mut View<'_>) {
        let offset = view.scroll_offset;
        let pending = view.scroll_pending;
        let scale = view.params.get("size").copied().unwrap_or(13.0) / 13.0;
        let Data::Text(text) = view.doc.data() else {
            ui.label("not a text document");
            return;
        };

        let mut area = egui::ScrollArea::vertical().id_salt("json-view");
        if pending {
            area = area.vertical_scroll_offset(offset);
        }
        let scroll = area.auto_shrink([false, false]).show(ui, |ui| match parse(&text.text) {
            Ok(value) => {
                draw_value(ui, view.palette, None, &value, "$", 0, scale);
            }
            Err(error) => {
                ui.add_space(12.0);
                ui.label(
                    RichText::new(format!("JSON 解析失败：{error}"))
                        .size(13.0)
                        .color(view.palette.error),
                );
            }
        });

        view.scroll_offset = scroll.state.clamped_offset().y;
        view.reached_end = true;
    }

    fn switch_mode(&mut self, _doc: &Document) -> bool {
        false
    }
}

// ---------------------------------------------------------------------------
// Parsing (serde_json does the work; this file only draws)

fn parse(input: &str) -> Result<serde_json::Value, String> {
    serde_json::from_str(input).map_err(|error| format!("第 {} 行：{error}", error.line()))
}

// ---------------------------------------------------------------------------
// Drawing

fn draw_value(
    ui: &mut Ui, palette: &crate::theme::Palette, name: Option<&str>, value: &serde_json::Value,
    path: &str, depth: usize, scale: f32,
) {
    let font = FontId::proportional(13.0 * scale);
    match value {
        serde_json::Value::Object(map) => {
            let summary = format!("{{{} 项}}", map.len());
            egui::CollapsingHeader::new(header_job(name, &summary, &font, palette))
                .id_salt(path)
                .default_open(depth < 2)
                .show_background(false)
                .show(ui, |ui| {
                    for (key, child) in map {
                        draw_value(
                            ui,
                            palette,
                            Some(key),
                            child,
                            &format!("{path}.{key}"),
                            depth + 1,
                            scale,
                        );
                    }
                });
        }
        serde_json::Value::Array(items) => {
            let summary = format!("[{} 项]", items.len());
            egui::CollapsingHeader::new(header_job(name, &summary, &font, palette))
                .id_salt(path)
                .default_open(depth < 2)
                .show_background(false)
                .show(ui, |ui| {
                    for (index, child) in items.iter().enumerate() {
                        draw_value(
                            ui,
                            palette,
                            Some(&format!("[{index}]")),
                            child,
                            &format!("{path}[{index}]"),
                            depth + 1,
                            scale,
                        );
                    }
                });
        }
        leaf => {
            ui.horizontal(|ui| {
                if let Some(name) = name {
                    ui.label(
                        RichText::new(format!("{name}:")).font(font.clone()).color(palette.accent),
                    );
                }
                ui.label(leaf_text(leaf, &font, palette));
            });
        }
    }
}

/// Header row of a collapsible node: `name:` in the key colour, summary dimmed.
fn header_job(
    name: Option<&str>, summary: &str, font: &FontId, palette: &crate::theme::Palette,
) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    if let Some(name) = name {
        let format =
            egui::TextFormat { font_id: font.clone(), color: palette.accent, ..Default::default() };
        job.append(name, 0.0, format.clone());
        job.append(": ", 0.0, format);
    }
    job.append(
        summary,
        0.0,
        egui::TextFormat { font_id: font.clone(), color: palette.text2, ..Default::default() },
    );
    job
}

fn leaf_text(
    value: &serde_json::Value, font: &FontId, palette: &crate::theme::Palette,
) -> RichText {
    match value {
        serde_json::Value::Null => RichText::new("null").font(font.clone()).color(palette.text2),
        serde_json::Value::Bool(flag) => {
            RichText::new(flag.to_string()).font(font.clone()).color(palette.accent)
        }
        serde_json::Value::Number(number) => {
            RichText::new(number.to_string()).font(font.clone()).color(palette.text)
        }
        serde_json::Value::String(text) => {
            RichText::new(format!("\"{text}\"")).font(font.clone()).color(palette.text2)
        }
        other => RichText::new(other.to_string()).font(font.clone()).color(palette.text),
    }
}

/// Claims the JSON suffixes. Editing stays available (it is text), so the tree
/// is what you switch to with Ctrl+E.
#[derive(Clone, Copy, Debug, Default)]
pub struct JsonConfigure;

impl Identity for JsonConfigure {
    fn name(&self) -> &'static str {
        "JSON"
    }

    fn suit(&self) -> &'static [&'static str] {
        &["json", "jsonc", "json5"]
    }
}

impl RenderConfigure for JsonConfigure {
    fn editable(&self) -> bool {
        false
    }

    fn render(&self, _doc: &Document) -> Option<Box<dyn Render>> {
        Some(Box::new(JsonRender))
    }

    fn parameters(&self) -> Vec<Parameter> {
        vec![Parameter { key: "size", label: "树字号", min: 10.0, max: 20.0, default: 13.0 }]
    }
}
