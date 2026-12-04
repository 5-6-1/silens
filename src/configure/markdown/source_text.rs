//! The bytes the page is laid out from: the tab's live text, not the file on disk.

use super::super::View;
use egui::Ui;
use just_open::types::document::{Data, Source};
use std::path::PathBuf;

/// The text the page draws, and the folder relative images resolve against.
///
/// The buffer is the truth: `view.source` carries the tab's live text, so the page shows what was
/// typed rather than what was last read from disk. Only a document with no buffer falls back to
/// the file's own text.
pub(super) fn page_text(view: &View<'_>, ui: &mut Ui) -> Option<(String, Option<PathBuf>)> {
    let live = view.source.map(str::to_owned);
    let text = match (live, view.doc.data()) {
        (Some(text), _) => text,
        (None, Data::Text(text)) => text.text.clone(),
        (None, _) => {
            ui.label("not a text document");
            return None;
        }
    };
    let directory = match view.doc.source() {
        Source::Direct(path) => path.parent().map(|parent| parent.to_path_buf()),
        _ => None,
    };
    Some((text, directory))
}
