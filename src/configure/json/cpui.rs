//! CPUI drawing of the JSON tree.
//!
//! The egui renderer paints a `CollapsingHeader` per container; CPUI has no tree widget yet, so
//! this renderer keeps the set of expanded paths itself and flattens the visible rows into a
//! virtualized [`cpui::List`]. Only the visible slice of a large document becomes widgets.

use std::collections::HashSet;

use cpui::{Color, Ui};
use silens::types::document::{Data, Document};

use super::{MAX_CHILDREN, fingerprint, opens_by_default, parse};
use crate::configure::CpuiRender;
use crate::configure::cpui::CpuiView;
use crate::i18n::{self, Val};
use crate::theme::Palette;

/// Height of one flat row at 13 pt; the list scales it with the body size.
const ROW_BASE: f32 = 22.0;
/// Horizontal indent per nesting level at 13 pt.
const INDENT: f32 = 16.0;
/// Base body size the tree is drawn at; both numbers are the shared typography default.
const SIZE_BASE: f32 = 13.0;

/// One visible row of the flattened tree.
struct Row {
    name: Option<String>,
    path: String,
    depth: usize,
    kind: RowKind,
}

enum RowKind {
    Container { open: bool, summary: String },
    Leaf { text: String, color: Color },
    More { hidden: usize },
}

/// The CPUI JSON renderer, holding the parse result and the expanded paths.
pub(crate) struct JsonCpuiRender {
    parsed: Option<(u64, Result<serde_json::Value, String>)>,
    open: HashSet<String>,
}

impl JsonCpuiRender {
    pub(crate) fn new() -> Self {
        Self { parsed: None, open: HashSet::new() }
    }

    fn refresh(&mut self, text: &str) {
        let version = fingerprint(text);
        if self.parsed.as_ref().is_some_and(|(seen, _)| *seen == version) {
            return;
        }
        let parsed = parse(text);
        self.open.clear();
        if let Ok(value) = &parsed {
            seed_open(value, "$", 0, &mut self.open);
        }
        self.parsed = Some((version, parsed));
    }
}

impl CpuiRender for JsonCpuiRender {
    fn draw(&mut self, ui: &mut Ui<'_>, view: &mut CpuiView<'_>) {
        let size = view.params.number("size").unwrap_or(crate::configure::typography::SIZE_DEFAULT);
        let scale = size / SIZE_BASE;
        let palette = *view.palette;
        let text = match view.source {
            Some(source) => source.to_owned(),
            None => match view.doc.data() {
                Data::Text(text) => text.text.clone(),
                _ => {
                    ui.text("not a text document").text_size(13.0 * scale);
                    return;
                }
            },
        };
        let text = crate::encoding::normalise_endings(text);
        self.refresh(&text);

        let rows = match self.parsed.as_ref().map(|(_, value)| value) {
            Some(Ok(value)) => {
                let mut rows = Vec::new();
                collect(value, "$", None, 0, &self.open, &palette, &mut rows);
                rows
            }
            Some(Err(error)) => {
                let message =
                    i18n::tf("json-parse-failed", &[("error", Val::Str(error.to_string()))]);
                ui.column().p(12.0).children(|ui| {
                    ui.text(message).text_size(13.0).text_color(rgba(palette.error));
                });
                view.reached_end = true;
                return;
            }
            None => return,
        };

        let row_height = ROW_BASE * scale;
        let mut toggle: Option<String> = None;
        let response = ui.list(rows.len()).row_height(row_height).fill().show(|ui, index| {
            let row = &rows[index];
            let hover = rgba(palette.hover);
            let response = ui
                .row()
                .fill()
                .h(row_height)
                .pl(12.0 + row.depth as f32 * INDENT)
                .pr(12.0)
                .gap(4.0)
                .hover(move |style| style.bg(hover))
                .children_with_response(|ui| {
                    let small = 12.0 * scale;
                    match &row.kind {
                        RowKind::Container { open, summary } => {
                            ui.text(if *open { "▾" } else { "▸" })
                                .text_size(small)
                                .text_color(rgba(palette.text2))
                                .w(small);
                            if let Some(name) = &row.name {
                                ui.text(format!("{name}: "))
                                    .text_size(13.0 * scale)
                                    .text_color(rgba(palette.accent));
                            }
                            ui.text(summary.as_str())
                                .text_size(13.0 * scale)
                                .text_color(rgba(palette.text2));
                        }
                        RowKind::Leaf { text, color } => {
                            ui.text(" ").text_size(small).w(small);
                            if let Some(name) = &row.name {
                                ui.text(format!("{name}: "))
                                    .text_size(13.0 * scale)
                                    .text_color(rgba(palette.accent));
                            }
                            ui.text(text.as_str()).text_size(13.0 * scale).text_color(*color);
                        }
                        RowKind::More { hidden } => {
                            ui.text(" ").text_size(small).w(small);
                            ui.text(i18n::tf(
                                "json-more-hidden",
                                &[("hidden", Val::Num(*hidden as f64))],
                            ))
                            .text_size(small)
                            .text_color(rgba(palette.text2));
                        }
                    }
                })
                .1;
            if matches!(row.kind, RowKind::Container { .. }) && response.clicked() {
                toggle = Some(row.path.clone());
            }
            if let RowKind::Leaf { text, .. } = &row.kind {
                let path = row.path.as_str();
                let value = text.as_str();
                ui.context_menu(&response).children(|ui| {
                    ui.text(path).text_size(12.0 * scale).text_color(rgba(palette.text2));
                    if ui.menu_item(i18n::t("json-copy-path")).clicked() {
                        ui.copy_text(path);
                    }
                    if ui.menu_item(i18n::t("json-copy-value")).clicked() {
                        ui.copy_text(value);
                    }
                });
            }
        });

        if let Some(path) = toggle
            && !self.open.remove(&path)
        {
            self.open.insert(path);
        }

        // Keep the scroll position in the same pixel units the egui view reports: the list
        // speaks in (row, offset within row), the shell and the scroll rail in pixels.
        if view.scroll_pending {
            let content = rows.len() as f32 * row_height;
            let max_offset = (content - response.rect().h).max(0.0);
            let target = view.scroll_offset.clamp(0.0, max_offset);
            let first = ((target / row_height).floor() as usize).min(rows.len().saturating_sub(1));
            let within = target - first as f32 * row_height;
            ui.set_top_row(&response, first, within);
            view.scroll_offset = target;
        } else {
            let (first, within) = ui.top_row(&response);
            view.scroll_offset = first as f32 * row_height + within;
        }
        view.reached_end = true;
    }

    fn switch_mode(&mut self, _doc: &Document) -> bool {
        false
    }
}

/// Seed the expanded set the way the egui tree opens by default: shallow, not enormous.
fn seed_open(value: &serde_json::Value, path: &str, depth: usize, open: &mut HashSet<String>) {
    let children = match value {
        serde_json::Value::Object(map) => map.len(),
        serde_json::Value::Array(items) => items.len(),
        _ => return,
    };
    if !opens_by_default(depth, children) {
        return;
    }
    open.insert(path.to_owned());
    if depth >= 1 {
        return;
    }
    match value {
        serde_json::Value::Object(map) => {
            for (key, child) in map {
                seed_open(child, &format!("{path}.{key}"), depth + 1, open);
            }
        }
        serde_json::Value::Array(items) => {
            for (index, child) in items.iter().take(MAX_CHILDREN).enumerate() {
                seed_open(child, &format!("{path}[{index}]"), depth + 1, open);
            }
        }
        _ => {}
    }
}

/// Flatten the visible part of `value` into rows, honouring `open` and the child limit.
fn collect(
    value: &serde_json::Value, path: &str, name: Option<String>, depth: usize,
    open: &HashSet<String>, palette: &Palette, rows: &mut Vec<Row>,
) {
    let (summary, children) = match value {
        serde_json::Value::Object(map) => (format!("{{{} 项}}", map.len()), map.len()),
        serde_json::Value::Array(items) => (format!("[{} 项]", items.len()), items.len()),
        _ => {
            let (text, color) = leaf_display(value, palette);
            rows.push(Row {
                name,
                path: path.to_owned(),
                depth,
                kind: RowKind::Leaf { text, color },
            });
            return;
        }
    };
    let is_open = open.contains(path);
    rows.push(Row {
        name,
        path: path.to_owned(),
        depth,
        kind: RowKind::Container { open: is_open, summary },
    });
    if !is_open {
        return;
    }
    match value {
        serde_json::Value::Object(map) => {
            for (index, (key, child)) in map.iter().enumerate() {
                if index >= MAX_CHILDREN {
                    rows.push(Row {
                        name: None,
                        path: path.to_owned(),
                        depth: depth + 1,
                        kind: RowKind::More { hidden: children - index },
                    });
                    break;
                }
                let child_path = format!("{path}.{key}");
                collect(child, &child_path, Some(key.clone()), depth + 1, open, palette, rows);
            }
        }
        serde_json::Value::Array(items) => {
            for (index, child) in items.iter().enumerate() {
                if index >= MAX_CHILDREN {
                    rows.push(Row {
                        name: None,
                        path: path.to_owned(),
                        depth: depth + 1,
                        kind: RowKind::More { hidden: children - index },
                    });
                    break;
                }
                let child_path = format!("{path}[{index}]");
                collect(
                    child,
                    &child_path,
                    Some(format!("[{index}]")),
                    depth + 1,
                    open,
                    palette,
                    rows,
                );
            }
        }
        _ => {}
    }
}

/// Text and colour of a leaf, matching the egui renderer's `leaf_text`.
fn leaf_display(value: &serde_json::Value, palette: &Palette) -> (String, Color) {
    match value {
        serde_json::Value::Null => ("null".to_owned(), rgba(palette.text2)),
        serde_json::Value::Bool(flag) => (flag.to_string(), rgba(palette.accent)),
        serde_json::Value::Number(number) => (number.to_string(), rgba(palette.text)),
        serde_json::Value::String(text) => (format!("\"{text}\""), rgba(palette.text2)),
        other => (other.to_string(), rgba(palette.text)),
    }
}

fn rgba(color: egui::Color32) -> Color {
    Color {
        r: f32::from(color.r()) / 255.0,
        g: f32::from(color.g()) / 255.0,
        b: f32::from(color.b()) / 255.0,
        a: f32::from(color.a()) / 255.0,
    }
}

#[cfg(test)]
#[path = "cpui_tests.rs"]
mod tests;
