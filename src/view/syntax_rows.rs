//! Colour that follows a construct across rows.
//!
//! Rows are painted one at a time, but text is not: a block comment or a string that opens on
//! one row continues on the next. Painting each row from a fresh parser painted the rest of that
//! construct as plain text. This keeps the parser's state at the start of each painted row, so a
//! row can be coloured from the row above it instead of from nothing.

use egui::FontId;
use egui::text::LayoutJob;

use crate::doc_model::doc::Doc;
use crate::highlight::Cursor;

/// How many rows of state to remember: a screen above the viewport, so scrolling up or
/// repainting the same frame does not re-parse anything.
const MAX: usize = 96;
/// How far above the viewport a saved state is still worth walking from. A construct longer
/// than this is rare, and walking thousands of rows to colour forty would cost more than the
/// colour is worth.
const REACH: usize = 2_048;

/// The parser state of one tab, keyed by the row it stands at.
#[derive(Default)]
pub(crate) struct SyntaxRows {
    grammar: Option<String>,
    anchors: Vec<Anchor>,
    /// Words the borrowed grammar does not know, chosen by the file the tab holds.
    overlay: Option<&'static crate::highlight_overlay::Overlay>,
    /// Rust colours checked against the text the server actually saw.
    semantic: Option<(crate::lsp::SemanticOverlay, crate::theme::Palette)>,
}

struct Anchor {
    row: usize,
    cursor: Cursor,
}

/// The face a row is coloured in: the font, and the row height its lines must be laid out at.
///
/// One argument rather than two, because the colouring call already carries six and a wider
/// signature stops being readable — and because these two always travel together: a job laid
/// out at a height other than the row's would sit off-centre in it.
#[derive(Clone, Debug)]
pub(crate) struct Face {
    pub(crate) font: FontId,
    pub(crate) line_height: f32,
    /// Byte offset of this row's text in the document.
    pub(crate) offset: usize,
}

impl SyntaxRows {
    /// Forget the saved states: the text under them changed.
    pub(crate) fn clear(&mut self) {
        self.anchors.clear();
    }

    /// Set the Rust colour layer for this tab; the palette is captured when it is set.
    pub(crate) fn set_semantic(
        &mut self, overlay: Option<crate::lsp::SemanticOverlay>, palette: crate::theme::Palette,
    ) {
        self.semantic = overlay.map(|overlay| (overlay, palette));
    }

    /// Say which word list this tab uses. A different list means the old states painted the wrong
    /// words, so they go too.
    pub(crate) fn set_overlay(
        &mut self, overlay: Option<&'static crate::highlight_overlay::Overlay>,
    ) {
        let was = self.overlay.map(|overlay| overlay as *const _);
        let now = overlay.map(|overlay| overlay as *const _);
        if was != now {
            self.overlay = overlay;
            self.anchors.clear();
        }
    }

    /// Colour `row`, walking forward from the nearest saved state.
    ///
    /// `text` is the row as the painter will draw it; the rows walked over on the way are read
    /// from `doc`, so a jumped-to row still starts from a state that saw the rows above it.
    pub(crate) fn job(
        &mut self, grammar: &str, doc: &Doc, wide_chars: usize, row: usize, text: &str, face: Face,
    ) -> LayoutJob {
        let Face { font, line_height, offset } = face;
        if self.grammar.as_deref() != Some(grammar) {
            // A different grammar reads the same text differently; old states mean nothing.
            self.anchors.clear();
            self.grammar = Some(grammar.to_owned());
        }
        let highlighter = crate::highlight::highlighter();
        let next = self.anchors.partition_point(|anchor| anchor.row <= row);
        let (start, mut cursor) = match next.checked_sub(1).map(|index| &self.anchors[index]) {
            Some(anchor) if row - anchor.row <= REACH => (anchor.row, anchor.cursor.clone()),
            _ => (row, highlighter.cursor_with(Some(grammar), self.overlay)),
        };
        self.anchors.retain(|anchor| anchor.row <= start);
        for current in start..row {
            let line = doc.line_prefix(current, wide_chars);
            let _ = highlighter.row_job(&mut cursor, &line, font.clone(), line_height);
        }
        let mut job = highlighter.row_job(&mut cursor, text, font, line_height);
        if let Some((overlay, palette)) = &self.semantic {
            crate::lsp::apply_semantic(&mut job, offset, text, overlay, *palette);
        }

        self.anchors.push(Anchor { row: row + 1, cursor });
        if self.anchors.len() > MAX {
            self.anchors.drain(..self.anchors.len() - MAX);
        }
        job
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(text: &str) -> Doc {
        Doc::new(text.to_owned())
    }

    /// The colour `needle` gets on `row`, as egui will paint it.
    fn colour(rows: &mut SyntaxRows, doc: &Doc, row: usize, needle: &str) -> egui::Color32 {
        let text = doc.line_prefix(row, usize::MAX);
        let job = rows.job(
            "rs",
            doc,
            usize::MAX,
            row,
            &text,
            Face { font: FontId::monospace(13.0), line_height: 19.5, offset: doc.index_of(row, 0) },
        );
        painted(&job, needle)
    }

    /// The colour of the section that holds `needle`.
    ///
    /// Not the first section: a row that opens with indentation opens with the default colour,
    /// and the interesting one is where the word is.
    fn painted(job: &egui::text::LayoutJob, needle: &str) -> egui::Color32 {
        let at = job.text.find(needle).expect("the needle is on the row");
        job.sections
            .iter()
            .find(|section| section.byte_range.start.0 <= at && at < section.byte_range.end.0)
            .map(|section| section.format.color)
            .expect("the offset falls inside a section")
    }

    #[test]
    fn a_comment_keeps_its_colour_on_the_rows_below() {
        let doc = doc("fn main() {\n    /* one\n       two\n       three */\n}\n");
        let mut rows = SyntaxRows::default();
        let opening = colour(&mut rows, &doc, 1, "one");
        let body = colour(&mut rows, &doc, 2, "two");
        assert_eq!(body, opening, "the comment goes on, so its colour does too");
    }

    #[test]
    fn a_line_comment_stops_at_the_end_of_its_row() {
        // A row is handed to the highlighter without its line break, so parsing it as if the
        // file went on leaves the comment open and colours every row below it.
        let doc = doc("// a note\nlet x = 1;\n");
        let mut rows = SyntaxRows::default();
        let note = colour(&mut rows, &doc, 0, "note");
        let keyword = colour(&mut rows, &doc, 1, "let");
        assert_ne!(keyword, note, "the comment ran past the end of its row");
    }

    #[test]
    fn a_row_reached_by_a_long_jump_starts_from_nothing() {
        // This is the old behaviour, kept as the documented limit: a row reached by a jump
        // longer than REACH starts a fresh parse, so a construct that began far above is not
        // known. It is the price of not walking a huge file to colour a screenful.
        //
        // Stated as "not the comment's colour" rather than "equal to a fresh parse": the two
        // highlighters are chosen by the palette, and comparing a colour across two lookups
        // makes the test depend on which theme happened to be current at each call.
        let mut text = String::from("/* one\n");
        for _ in 0..(super::REACH + 8) {
            text.push_str("   filler\n");
        }
        text.push_str("   two */\n");
        let doc = doc(&text);
        let mut rows = SyntaxRows::default();
        let opening = colour(&mut rows, &doc, 0, "one");
        // The last row of the text, not the empty row a trailing newline leaves behind.
        let far = doc.line_count() - 2;
        assert_ne!(
            colour(&mut rows, &doc, far, "two"),
            opening,
            "a row past REACH does not know about the comment above it"
        );
    }

    #[test]
    fn clearing_makes_the_next_row_start_over() {
        let doc = doc("fn main() {\n    /* one\n       two\n       three */\n}\n");
        let mut rows = SyntaxRows::default();
        let opening = colour(&mut rows, &doc, 1, "one");
        rows.clear();
        assert_ne!(colour(&mut rows, &doc, 2, "two"), opening);
    }

    #[test]
    fn a_state_is_not_shared_between_grammars() {
        let doc = doc("x = 1\n");
        let mut rows = SyntaxRows::default();
        colour(&mut rows, &doc, 0, "x");
        rows.grammar = Some("py".to_owned());
        // A different grammar clears the states rather than interpreting them with new rules.
        colour(&mut rows, &doc, 0, "x");
        assert_eq!(rows.anchors.len(), 1);
    }

    #[test]
    fn semantic_colours_use_the_document_offset_of_the_row() {
        let text = "let first = 1;\nlet second = 2;\n";
        let doc = doc(text);
        let start = text.find("second").unwrap();
        let palette = *crate::theme::active();
        let overlay = crate::lsp::test_overlay(&[(
            start,
            start + "second".len(),
            crate::lsp::SemanticRole::String,
        )]);
        let mut rows = SyntaxRows::default();
        rows.set_semantic(Some(overlay), palette);
        assert_eq!(
            colour(&mut rows, &doc, 1, "second"),
            palette.semantic_color(crate::lsp::SemanticRole::String),
        );
    }
}
