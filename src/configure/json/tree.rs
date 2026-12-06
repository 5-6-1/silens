//! The tree the JSON page draws.
//!
//! A collapsible node per container, a row per leaf. The paths here are the ones
//! `json_scan` rebuilds from the bytes, so a node can say which line it is written on.

use egui::{FontId, RichText, Ui};

use super::{MAX_CHILDREN, header_job, leaf_text, more_label};
use crate::theme::Palette;

/// What the page learned about one node: its path and the row it was drawn as.
pub(crate) type Seen = Vec<(String, egui::Response)>;

/// The two things a node needs to look like itself: which level it is on, and at what scale.
pub(crate) struct Look<'a> {
    pub(crate) palette: &'a Palette,
    pub(crate) scale: f32,
}

/// Draw `value` under `path`, recording where each node lands in `seen`.
pub(crate) fn draw_value(
    ui: &mut Ui, look: &Look<'_>, name: Option<&str>, value: &serde_json::Value, path: &str,
    depth: usize, seen: &mut Seen,
) {
    let palette = look.palette;
    let scale = look.scale;
    let font = FontId::proportional(13.0 * scale);
    match value {
        serde_json::Value::Object(map) => {
            let summary = format!("{{{} 项}}", map.len());
            let drawn = egui::CollapsingHeader::new(header_job(name, &summary, &font, palette))
                .id_salt(path)
                .default_open(super::opens_by_default(depth, map.len()))
                .show_background(false)
                .show(ui, |ui| {
                    for (key, child) in map.iter().take(MAX_CHILDREN) {
                        draw_value(
                            ui,
                            look,
                            Some(key),
                            child,
                            &format!("{path}.{key}"),
                            depth + 1,
                            seen,
                        );
                    }
                    if map.len() > MAX_CHILDREN {
                        more_label(ui, map.len() - MAX_CHILDREN, scale, palette);
                    }
                });
            seen.push((path.to_owned(), drawn.header_response));
        }
        serde_json::Value::Array(items) => {
            let summary = format!("[{} 项]", items.len());
            let drawn = egui::CollapsingHeader::new(header_job(name, &summary, &font, palette))
                .id_salt(path)
                .default_open(super::opens_by_default(depth, items.len()))
                .show_background(false)
                .show(ui, |ui| {
                    for (index, child) in items.iter().take(MAX_CHILDREN).enumerate() {
                        draw_value(
                            ui,
                            look,
                            Some(&format!("[{index}]")),
                            child,
                            &format!("{path}[{index}]"),
                            depth + 1,
                            seen,
                        );
                    }
                    if items.len() > MAX_CHILDREN {
                        more_label(ui, items.len() - MAX_CHILDREN, scale, palette);
                    }
                });
            seen.push((path.to_owned(), drawn.header_response));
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
            seen.push((path.to_owned(), response.clone()));
            super::copy_menu(response, path, &leaf.to_string(), palette);
        }
    }
}
