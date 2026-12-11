//! One accessibility node for the text area itself.
//!
//! The rows are painted pixels, not widgets, so a screen reader walking into the text area
//! otherwise finds nothing at all. This names the file and the line the caret is on.
//! Sense is hover only: the viewer does its own hit-testing, and a click-sensing box over the
//! whole area would take the right-click that opens the context menu.

use crate::app::edit::doc::Doc;

pub(crate) fn show(ui: &egui::Ui, doc: &Doc, path: Option<&std::path::Path>) {
    let (line, _) = doc.line_col(doc.caret());
    let start = doc.index_of(line, 0);
    let end = if line + 1 < doc.line_count() { doc.index_of(line + 1, 0) } else { doc.len() };
    let head: String = doc.slice(start, end).chars().take(80).collect();
    let name =
        path.and_then(|path| path.file_name()).map(|name| name.to_string_lossy().into_owned());
    let said = match &name {
        Some(name) => format!("{name} · 第 {} 行：{head}", line + 1),
        None => format!("第 {} 行：{head}", line + 1),
    };
    ui.interact(ui.clip_rect(), ui.scope_id().with("plain-document"), egui::Sense::hover())
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Document, true, &said));
}
