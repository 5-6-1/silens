//! The **only** way input reaches a document.
//!
//! Everything that can change text — the IME, the keyboard, the pointer, the clipboard — is
//! applied here, in one call, in one order, at most once per frame. Painting calls into this
//! module and never touches the document otherwise.
//!
//! That is the whole point: before this file existed, the IME was applied from two places (once
//! in the viewer, once inside the keyboard handler), so one composition was committed twice and
//! "测试" became "测试测试". A rule like "apply input once" cannot be enforced by discipline
//! spread over three files; it needs one door.

use egui::Rect;

use crate::app::doc::Doc;

/// What the input handlers need to know about the frame they are arriving in.
pub(crate) struct Frame<'a> {
    pub(crate) clip: Rect,
    pub(crate) gutter: f32,
    pub(crate) row_h: f32,
    pub(crate) font_size: f32,
    /// The body font of the active configuration.
    pub(crate) font: egui::FontId,
    pub(crate) offset: f32,
    /// Horizontal scroll of the text, in points.
    pub(crate) x_offset: f32,
    pub(crate) lines: usize,
    /// Whether this side is allowed to change the document at all.
    pub(crate) editable: bool,
    /// The first visible row and the padding above it, so a row's y is relative.
    pub(crate) first: crate::app::view::coords::Visual,
    pub(crate) top_pad: f32,
    /// Enter and Tab belong to the find bar while it is open.
    pub(crate) block_enter: bool,
    /// The indentation one Enter step carries, when this tab is code.
    pub(crate) indent: Option<&'a str>,
    /// The row drawn from part-way in, and where: `(row, start char, start byte, x)`.
    /// A click is measured from the same place the text is drawn.
    pub(crate) long: Option<(usize, usize, usize, f32)>,
}

/// What a frame's input did.
#[derive(Default)]
pub(crate) struct Applied {
    /// The document changed.
    pub(crate) changed: bool,
    /// Points to scroll, because a drag left the view.
    pub(crate) scroll: f32,
    /// An item picked from the right-click menu, to be applied like a menu bar action.
    pub(crate) menu: Option<crate::Action>,
}

/// Apply this frame's input to `doc`. Call once per frame, on the first pass only.
impl Frame<'_> {
    /// Where rows sit on this page, so a y here is the same y the painter used.
    fn place(&self) -> crate::app::view::text_util::Place {
        crate::app::view::text_util::Place {
            clip_top: self.clip.top(),
            pad: self.top_pad,
            first: self.first,
            row_h: self.row_h,
            offset: self.offset,
        }
    }
}

pub(crate) fn apply(
    ui: &egui::Ui, doc: &mut Doc, frame: &Frame, map: crate::app::find::mapping::Mapping<'_>,
    id: usize,
) -> Applied {
    let mut applied = Applied::default();
    // Read-only is a restriction, not a different viewer: the pointer still places the
    // caret and drags a selection, and the clipboard still copies. Only the operations
    // that would change the text are refused (inside the handlers, by `editable`).
    // A text field elsewhere (the find box, a rename field, the hidden field a page keeps for its
    // input method) owns the keyboard while it has focus. This surface owning it is not
    // "elsewhere": it takes the keyboard when it is pressed, and from then on it is the one that
    // types. Asking only "does anything have focus" made the surface answer no to itself.
    let surface = ui.make_persistent_id(("view-click", id));
    let elsewhere =
        ui.ctx().memory(|memory| memory.focused().is_some_and(|focused| focused != surface));

    // The IME comes first: a commit carries the characters *and* marks the frame as IME-owned,
    // so the keyboard handler below knows the platform's duplicate text event is not new input.
    if frame.editable {
        {}
        applied.changed |= super::input::ime(ui, doc, caret_rect(ui, doc, frame, map));
    }
    // A composition belongs to the document only while the document has the keyboard: an IME
    // dismissed without a commit would otherwise leave its text in the buffer.
    if elsewhere || ui.input(|input| input.key_pressed(egui::Key::Escape)) {
        doc.ime_cancel();
    }

    if !elsewhere {
        {}
        super::input::keyboard(
            ui,
            doc,
            frame.row_h,
            frame.block_enter,
            frame.editable,
            frame.indent,
        );
    }
    // The keyboard belongs to whoever holds it; the pointer does not. A press is how a surface
    // takes the keyboard back, so it is answered even while a text field elsewhere has it — the
    // page beside this column keeps a hidden field for its input method, and while that field
    // holds the keyboard the column never saw a press, could not take focus, and could not get
    // the keyboard back at all: reading it was all it could do.
    {
        let canvas = super::input::Canvas {
            clip: frame.clip,
            gutter: frame.gutter,
            row_h: frame.row_h,
            font_size: frame.font_size,
            font: frame.font.clone(),
            offset: frame.offset,
            x_offset: frame.x_offset,
            screen_top: frame.clip.top(),
            first: frame.first,
            top_pad: frame.top_pad,
            lines: frame.lines,
            long: frame.long,
        };
        {}
        let (rows, menu) = super::pointer::pointer(ui, doc, &canvas, map, id);
        applied.menu = menu;
        if let Some(rows) = rows {
            applied.scroll = rows as f32 * frame.row_h;
            // Take the selection to the edge the drag reached, so it keeps growing.
            // The edge row comes from the same geometry as painting: after the scroll the rows
            // have moved up, so ask where the clip's edge lands with the new offset.
            let after = frame.offset + applied.scroll;
            let y = if rows > 0 {
                frame.clip.bottom() - frame.row_h * 0.5
            } else {
                frame.clip.top() + frame.row_h * 0.5
            };
            let edge = crate::app::view::geometry::row_at(
                frame.clip.top(),
                frame.top_pad,
                frame.first,
                y,
                frame.row_h,
                after,
            )
            .get();
            let column = doc.line_col(doc.caret()).1;
            let visual =
                crate::app::view::coords::Visual::of(edge.min(frame.lines.saturating_sub(1)));
            let index = doc.index_of(map.row(visual).get(), column);
            doc.move_caret(index, true);
        }
        // `keyboard` already ran the clipboard this frame. Running it again here applied a paste
        // twice, which is the doubled text a reader saw after pasting.
    }

    {}
    // The provenance flag is per frame: every handler above has read it by now.
    doc.end_input_frame();
    applied
}

/// Where the IME should put its candidate window: at the caret, measured with the real font.
fn caret_rect(
    ui: &egui::Ui, doc: &Doc, frame: &Frame, map: crate::app::find::mapping::Mapping<'_>,
) -> Rect {
    let (line, column) = doc.line_col(doc.caret());
    // A prefix, not the row: a 500 MB line would otherwise be copied for one character. And from
    // where the row is drawn, not from its start: the caret sits a million columns in, and
    // measuring from column 0 copied a gigabyte a frame.
    let (base, base_byte, base_px) = match frame.long {
        Some((long_row, chars, bytes, px)) if long_row == line => (chars, bytes, px),
        _ => (0, 0, 0.0),
    };
    let font = frame.font.clone();
    let column_in = column.saturating_sub(base);
    let x = if column_in > 4_096 {
        // Far past what is drawn: monospace advance is the answer, and asking for a hundred
        // million characters would copy the row on every frame.
        frame.gutter + base_px - frame.x_offset
            + column_in as f32 * font.size * crate::app::view::text_util::ADVANCE_EM
    } else {
        let prefix = if base == 0 || column < base {
            doc.line_prefix(line, column_in.saturating_add(1))
        } else {
            doc.row_chunk(line, base_byte, column_in.saturating_add(1)).0
        };
        frame.gutter + base_px - frame.x_offset
            + crate::app::view::viewer_metrics::width(ui, &prefix, &font)
    };
    // Through the same geometry the rows are drawn with: at row 4 million an absolute product
    // would be off by whole rows.
    let visual = map.visual_of_doc(
        doc,
        crate::app::view::coords::Row::of(line),
        crate::app::view::coords::Column::of(column),
    );
    let y = frame.place().y(visual);
    Rect::from_min_size(egui::pos2(x, y), egui::vec2(1.5, frame.row_h))
}
