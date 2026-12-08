//! The bytes the table is built from, and the height of one row of it.

use super::View;
use just_open::types::document::Data;

/// The bytes the table is built from, with the endings the buffer itself would have written.
///
/// The buffer is the truth when there is one: cells are written back into it, and a table drawn
/// from the file on disk would hide the reader's own edit. `None` says this document has no text
/// to show at all.
pub(super) fn text_of(view: &View<'_>) -> Option<String> {
    let text = match view.source {
        Some(source) => source.to_owned(),
        None => match view.doc.data() {
            Data::Text(text) => text.text.clone(),
            _ => return None,
        },
    };
    // A cell's bytes are written back through a span, and the buffer they land in rewrote `\r\n`
    // as `\n` on the way in. Scanning the raw bytes would put every span after the first line two
    // bytes too far, so the text is rewritten the same way the buffer was.
    Some(crate::encoding::normalise_endings(text))
}

/// One table row's height, in points.
pub(crate) const ROW_HEIGHT: f32 = 22.0;
