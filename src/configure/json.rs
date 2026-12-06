//! JSON renderer: a collapsible tree with typed leaves.
//!
//! The parser is hand written (~150 lines) so no crate is added; the tree is
//! rendered with `CollapsingHeader`s whose ids come from the value path, so
//! expanding state survives frames without extra bookkeeping.

use egui::{FontId, RichText, Ui};

use super::{Identity, Parameter, Render, RenderConfigure, View};
use just_open::types::document::{Data, Document};

/// How many children of one node are drawn before the rest are announced.
///
/// A 100k-element array would otherwise build 100k widgets in one frame.
const MAX_CHILDREN: usize = 500;

pub struct JsonRender {
    /// The tree, with the fingerprint of the text it came from: parsing a large file on
    /// every frame is the one thing that makes the JSON side feel slow.
    parsed: Option<(u64, Result<serde_json::Value, String>)>,
    /// A width the reader dragged the source column to, in points.
    compare_width: Option<f32>,
}

impl Render for JsonRender {
    fn draw(&mut self, ui: &mut Ui, view: &mut View<'_>) {
        let offset = view.scroll_offset;
        let pending = view.scroll_pending;
        let scale = view.params.get("size").copied().unwrap_or(13.0) / 13.0;
        let palette = *view.palette;
        let Data::Text(text) = view.doc.data() else {
            ui.label("not a text document");
            return;
        };

        let version = fingerprint(&text.text);
        if self.parsed.as_ref().is_none_or(|(seen, _)| *seen != version) {
            self.parsed = Some((version, parse(&text.text)));
        }

        // The source column sits to the left of the tree, the same way it does beside a page.
        let total = ui.available_width();
        let source = crate::configure::compare_column::width(ui.ctx(), self.compare_width, total);
        let total = (total - source).max(1.0);
        let mut scrolled = 0.0;
        ui.horizontal_top(|ui| {
            if source > 0.0 {
                let editable = view.editable;
                let _ = crate::configure::compare_column::column(ui, view, source, &[], editable);
            }
            let parsed = self.parsed.as_ref().map(|(_, value)| value);
            let mut area = egui::ScrollArea::vertical().id_salt("json-view");
            if pending {
                area = area.vertical_scroll_offset(offset);
            }
            let scroll = area.auto_shrink([false, false]).show(ui, |ui| match parsed {
                Some(Ok(value)) => draw_value(ui, &palette, None, value, "$", 0, scale),
                Some(Err(error)) => {
                    ui.add_space(12.0);
                    ui.label(
                        RichText::new(format!("JSON 解析失败：{error}"))
                            .size(13.0)
                            .color(palette.error),
                    );
                }
                None => {}
            });
            scrolled = scroll.state.clamped_offset().y;
        });
        if source > 0.0 {
            crate::configure::compare_column::draw_divider(
                ui,
                source,
                total,
                &palette,
                &mut self.compare_width,
            );
        }

        view.scroll_offset = scrolled;
        view.reached_end = true;
    }

    fn switch_mode(&mut self, _doc: &Document) -> bool {
        false
    }
}

// ---------------------------------------------------------------------------
// Parsing (serde_json does the work; this file only draws)

fn parse(input: &str) -> Result<serde_json::Value, String> {
    serde_json::from_str(input).map_err(|error| {
        // serde repeats the position in English at the end; the Chinese prefix says it.
        let reason = error.to_string();
        let reason = reason.split(" at line").next().unwrap_or(&reason);
        format!("第 {} 行第 {} 列：{reason}", error.line(), error.column())
    })
}

// ---------------------------------------------------------------------------
// Drawing

/// A container starts expanded when it is near the top and small enough to be read: an
/// automatic expansion of a huge array is what makes a JSON viewer freeze.
pub(crate) fn opens_by_default(depth: usize, children: usize) -> bool {
    depth < 2 && children <= MAX_CHILDREN
}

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
                .default_open(opens_by_default(depth, map.len()))
                .show_background(false)
                .show(ui, |ui| {
                    for (key, child) in map.iter().take(MAX_CHILDREN) {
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
                    if map.len() > MAX_CHILDREN {
                        more_label(ui, map.len() - MAX_CHILDREN, scale, palette);
                    }
                });
        }
        serde_json::Value::Array(items) => {
            let summary = format!("[{} 项]", items.len());
            egui::CollapsingHeader::new(header_job(name, &summary, &font, palette))
                .id_salt(path)
                .default_open(opens_by_default(depth, items.len()))
                .show_background(false)
                .show(ui, |ui| {
                    for (index, child) in items.iter().take(MAX_CHILDREN).enumerate() {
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
                    if items.len() > MAX_CHILDREN {
                        more_label(ui, items.len() - MAX_CHILDREN, scale, palette);
                    }
                });
        }
        leaf => {
            let response = ui
                .horizontal(|ui| {
                    if let Some(name) = name {
                        ui.label(
                            RichText::new(format!("{name}:"))
                                .font(font.clone())
                                .color(palette.accent),
                        );
                    }
                    ui.label(leaf_text(leaf, &font, palette));
                })
                .response;
            copy_menu(response, path, &leaf.to_string(), palette);
        }
    }
}

/// A node with too many children says how many it did not draw.
fn more_label(ui: &mut Ui, hidden: usize, scale: f32, palette: &crate::theme::Palette) {
    ui.label(
        RichText::new(format!("… 其余 {hidden} 项未展开")).size(12.0 * scale).color(palette.text2),
    );
}

/// Right-click menu: copy the JSON path or the value.
fn copy_menu(response: egui::Response, path: &str, value: &str, palette: &crate::theme::Palette) {
    response.context_menu(|ui| {
        ui.label(RichText::new(path).size(12.0).color(palette.text2));
        if ui.button("复制路径").clicked() {
            ui.ctx().copy_text(path.to_owned());
            ui.close();
        }
        if ui.button("复制值").clicked() {
            ui.ctx().copy_text(value.to_owned());
            ui.close();
        }
    });
}

/// A cheap version stamp, so the parse runs once per edit rather than once per frame.
fn fingerprint(text: &str) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in text.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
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

// One trait implementation per configuration: everything else is the default, so this
// configuration renders and does not edit.
impl crate::configure::Configure for JsonConfigure {
    /// The tree is a reading of the text; the text is what a reader edits.
    fn companion(&self) -> crate::app::view::companion::Companion {
        crate::app::view::companion::Companion::Source
    }
}
impl RenderConfigure for JsonConfigure {
    fn render(&self, _doc: &Document) -> Option<Box<dyn Render>> {
        Some(Box::new(JsonRender { parsed: None, compare_width: None }))
    }

    fn parameters(&self) -> Vec<Parameter> {
        super::typography_parameters()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_small_top_level_containers_start_expanded() {
        assert!(opens_by_default(0, 3));
        assert!(opens_by_default(1, MAX_CHILDREN));
        assert!(!opens_by_default(2, 3), "third level stays collapsed");
        assert!(!opens_by_default(0, MAX_CHILDREN + 1), "a huge array stays collapsed");
    }

    #[test]
    fn a_parse_error_names_the_line_and_the_column() {
        // A line alone leaves the reader hunting for the character.
        let error = parse("{\n  \"a\": 1,\n  \"b\" 2\n}").expect_err("invalid JSON");
        assert!(error.starts_with("第 3 行第 7 列"), "{error}");
        assert!(!error.contains(" at line"), "the position must not appear twice: {error}");
        assert!(error.contains("列"), "{error}");
    }

    #[test]
    fn valid_json_parses() {
        assert!(parse("{\"a\": [1, 2, 3]}").is_ok());
    }

    #[test]
    fn the_fingerprint_moves_when_the_text_does() {
        assert_eq!(fingerprint("{\"a\":1}"), fingerprint("{\"a\":1}"));
        assert_ne!(fingerprint("{\"a\":1}"), fingerprint("{\"a\":2}"));
    }
}
