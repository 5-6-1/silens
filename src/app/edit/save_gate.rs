//! Why a save would mean nothing: the refusals that come before any byte is written.
//!
//! Each of these was once a bug that wrote an empty string over a real file — a 12-byte PNG
//! became 0 bytes while the window said the file was saved. They live here, apart from the save
//! itself, because they are all the same question ("is there a file here to save?") and because
//! the answer has to be one place: the menu, `--cmd save` and the keyboard all reach `save`.

use crate::*;

/// The reason this tab cannot be saved, or `None` when it can.
pub(crate) fn refusal(app: &App) -> Option<String> {
    let active = app.active;
    // A binary page holds no text: its bytes were never decoded, so the window is empty and
    // writing it would erase the file.
    if app.state.get(active).is_some_and(|state| state.file.binary == Some(true)) {
        return Some(i18n::t("save-not-text"));
    }
    // A tab whose text was never read in — a restored session still waiting for its
    // `pending_load`, or a page the reader has not scrolled to yet — holds an empty model.
    // An editor model counts as read in: it holds the whole text the reader is working on.
    let has_model = app.state.get(active).is_some_and(|state| state.edit.editor.is_some());
    let unread = !has_model
        && app.tabs.get(active).is_some_and(|doc| {
            doc.size() > 0
                && matches!(doc.data(), Data::Text(text) if text.text.is_empty() && !text.eof)
        });
    if unread {
        return Some(i18n::t("save-not-loaded"));
    }
    // A member of an archive is read through its parent: writing it would mean rewriting the
    // whole archive, which nothing here can do.
    if app.tabs.get(active).is_some_and(|doc| matches!(doc.source(), Source::Indirect(..))) {
        return Some(i18n::t("save-archive-member"));
    }
    None
}
