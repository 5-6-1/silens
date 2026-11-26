//! Editing a block where it is rendered: the page keeps its look, and one block turns into text.
//!
//! The page is drawn by `egui_commonmark`, which lays text out but hands nothing back. The block
//! boundaries it *does* record (one per top-level paragraph, heading or fence, in the cache it
//! fills for search and viewport culling) are enough to know which block a click landed in, so
//! that the block's own source text can be put in its place — same rectangle, same font, an
//! editor instead of a picture.
//!
//! What this module owns is the geometry and the editing state. The bytes go back through
//! `View::commands` as a `Command::Edit`, so the painter still never writes the document.

use std::ops::Range;

use egui::{Pos2, Rect};

/// One top-level block of the page, in screen points.
///
/// `span` is the block's byte range in the document — the text that is replaced when the reader
/// commits, and therefore also the text the editor starts with.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct BlockBox {
    pub(crate) span: Range<usize>,
    pub(crate) rect: Rect,
    /// Set for a code block, which is edited in the monospace face it is drawn in.
    pub(crate) code: bool,
    /// `Some(checked)` for a task item: its marker is a box a click flips instead of editing.
    pub(crate) task: Option<bool>,
}

/// Build the blocks of one frame from what the viewer recorded.
///
/// `points` are the viewer's own block boundaries: a virtual start and end position relative to
/// the page origin, in document order. A block whose end is above its start (`vend.y` before
/// `vstart.y` after a re-layout) falls back to the next block's top, so a bad boundary shortens a
/// block instead of swallowing the page.
pub(crate) fn blocks(origin: Pos2, points: &[(Range<usize>, Pos2, Pos2)]) -> Vec<BlockBox> {
    let mut blocks = Vec::with_capacity(points.len());
    for (index, (span, start, end)) in points.iter().enumerate() {
        let top = origin.y + start.y;
        let mut bottom = origin.y + end.y;
        if bottom <= top + 1.0 {
            // The recorded end is unreliable; the next block's top is not.
            bottom = match points.get(index + 1) {
                Some((_, next, _)) => origin.y + next.y,
                None => top + 1.0,
            };
        }
        let left = origin.x + start.x.min(end.x);
        let right = origin.x + start.x.max(end.x);
        blocks.push(BlockBox {
            span: span.clone(),
            rect: Rect::from_min_max(
                egui::pos2(left, top),
                egui::pos2(right.max(left + 1.0), bottom),
            ),
            code: false,
            task: None,
        });
    }
    blocks
}

/// The block a click landed in, or `None` when it landed between blocks.
///
/// Overlapping blocks are possible (a list item's paragraph inside its item), so the smallest
/// rectangle wins: the one the reader can actually see the characters of.
pub(crate) fn hit(blocks: &[BlockBox], point: Pos2) -> Option<usize> {
    blocks
        .iter()
        .enumerate()
        .filter(|(_, block)| block.rect.contains(point))
        .min_by(|(_, left), (_, right)| {
            let left = left.rect.width() * left.rect.height();
            let right = right.rect.width() * right.rect.height();
            left.total_cmp(&right)
        })
        .map(|(index, _)| index)
}

/// A block being edited: the range it will replace and the text in the editor.
#[derive(Clone, Debug)]
pub(crate) struct Editing {
    pub(crate) span: Range<usize>,
    pub(crate) text: String,
    /// Where the block sits, so the editor can be drawn over it while the page scrolls.
    pub(crate) rect: Rect,
    /// A code block keeps the monospace face it is drawn in while it is edited.
    pub(crate) code: bool,
    /// The character the reader pointed at, counted in characters of `text`, not bytes.
    pub(crate) caret: usize,
    /// The caret still has to be placed, which needs the field to hold the focus first.
    pub(crate) place: bool,
    /// Set once the field has been given focus, so the first click does not fight the focus.
    pub(crate) focused: bool,
}

/// What the editor decided this frame.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Outcome {
    /// Still editing.
    Nothing,
    /// The reader finished: the span is replaced by the text.
    Commit,
    /// The reader pressed Escape: the document does not change.
    Cancel,
}

impl Editing {
    /// Start editing `block`, with the block's own source text (trailing breaks removed: the
    /// break belongs to the block after it, and replacing it would join two blocks).
    pub(crate) fn start(source: &str, block: &BlockBox) -> Self {
        let span = trim_break(source, block.span.clone());
        let text = source[span.clone()].to_owned();
        Self {
            span,
            text,
            rect: block.rect,
            code: block.code,
            caret: 0,
            place: true,
            focused: false,
        }
    }
}

/// What the viewer recorded about one frame: the page's origin and its block boundaries.
pub(crate) type Recorded = Option<(Pos2, Vec<(Range<usize>, Pos2, Pos2)>)>;

/// Fill `blocks` for this frame, or empty it when the two parsers disagree.
///
/// The boundaries come from the drawn text and the source ranges from the parser, so they are
/// paired by index and only when both lists have the same length: a guess here would edit the
/// wrong bytes, and painting without block editing is the safe side of that trade.
pub(crate) fn track(blocks: &mut Vec<BlockBox>, source: &str, recorded: &Recorded) {
    blocks.clear();
    let Some((origin, points)) = recorded.as_ref() else {
        return;
    };
    let top = super::map::top_blocks(source);
    if top.len() != points.len() {
        return;
    }
    *blocks = self::blocks(*origin, points);
    for (block, source_block) in blocks.iter_mut().zip(top) {
        block.span = source_block.source;
        block.code = matches!(source_block.kind, super::map::Kind::Code);
        block.task = source_block.task;
    }
    #[cfg(test)]
    LAST.with(|last| *last.borrow_mut() = blocks.clone());
}

#[cfg(test)]
thread_local! {
    /// The blocks of the last tracked frame, so a frame test has a point to click.
    ///
    /// Test-only: the page itself reads the blocks from the renderer that tracks them.
    static LAST: std::cell::RefCell<Vec<BlockBox>> = const { std::cell::RefCell::new(Vec::new()) };
}

#[cfg(test)]
pub(crate) fn last_blocks() -> Vec<BlockBox> {
    LAST.with(|last| last.borrow().clone())
}

/// What a click on the page asked for.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Click {
    Nothing,
    /// Open this block's own text over it.
    Edit,
    /// Flip the task box of the item that starts at this source byte.
    Task(usize),
}

/// The command a click asks the shell to run, when it asks for one at all.
pub(crate) fn command(clicked: &Click) -> Option<crate::configure::Command> {
    match clicked {
        Click::Task(at) => Some(crate::configure::Command::Task { at: *at }),
        Click::Nothing | Click::Edit => None,
    }
}

/// The marker of a task item, measured from the item's left edge.
const TASK_MARKER: f32 = 20.0;

/// A click inside a block puts that block's own text in place of the drawn one.
///
/// The page draws when the side is not editable for typing, so the view's `editable` cannot gate
/// this: what a block session needs is a buffer to write into, which is what `source` is.
pub(crate) fn click(
    blocks: &[BlockBox], editing: &mut Option<Editing>, ui: &egui::Ui, source: Option<&str>,
    font: egui::FontId, mono: egui::FontId,
) -> Click {
    if editing.is_some() || blocks.is_empty() {
        return Click::Nothing;
    }
    let clicked = ui.input(|input| {
        input.pointer.primary_clicked().then(|| input.pointer.interact_pos()).flatten()
    });
    let Some(point) = clicked else {
        return Click::Nothing;
    };
    // A click belongs to this page only when it landed on it: the toolbar sits above the page and
    // the configuration button beside it, and a press that switched the page on must not also
    // open a block in the same frame.
    if !ui.max_rect().contains(point) {
        return Click::Nothing;
    }
    let Some(index) = hit(blocks, point) else {
        return Click::Nothing;
    };
    let Some(source) = source else {
        return Click::Nothing;
    };
    let block = &blocks[index];
    // The box is the item's marker, left of its text: flipping it must not open an editor, which
    // would make ticking a box a two-step operation.
    if block.task.is_some() && point.x <= block.rect.left() + TASK_MARKER {
        return Click::Task(block.span.start);
    }
    let mut started = Editing::start(source, &blocks[index]);
    let face = if started.code { mono } else { font };
    started.caret = caret_at(ui, &started, point, face);
    *editing = Some(started);
    Click::Edit
}

/// The character the reader pointed at, in the block's own laid-out text.
///
/// Laid out at the block's width, so a wrapped block maps like an unwrapped one, and the row
/// nearest the click is aimed at first: `cursor_from_pos` reads a point above the first row as
/// the very start, and a block's rectangle includes the spacing around its text.
fn caret_at(ui: &egui::Ui, editing: &Editing, point: Pos2, font: egui::FontId) -> usize {
    let job = egui::text::LayoutJob::simple(
        editing.text.clone(),
        font,
        ui.visuals().text_color(),
        editing.rect.width().max(40.0),
    );
    let galley = ui.ctx().fonts_mut(|fonts| fonts.layout_job(job));
    let local = egui::vec2(point.x - editing.rect.left(), point.y - editing.rect.top());
    let row = galley
        .rows
        .iter()
        .min_by(|left, right| {
            let left = (left.min_y() + left.max_y()) / 2.0 - local.y;
            let right = (right.min_y() + right.max_y()) / 2.0 - local.y;
            left.abs().total_cmp(&right.abs())
        })
        .map_or(0.0, |row| (row.min_y() + row.max_y()) / 2.0);
    galley.cursor_from_pos(egui::vec2(local.x, row)).index.0.min(editing.text.chars().count())
}

/// The range without the line break that ends it.
fn trim_break(source: &str, mut span: Range<usize>) -> Range<usize> {
    let bytes = source.as_bytes();
    while span.end > span.start && matches!(bytes.get(span.end - 1), Some(b'\n' | b'\r')) {
        span.end -= 1;
    }
    span
}

/// Draw the editor over the block it replaces and report what the reader did.
///
/// The surface is the page's own colour and the block's own font, so what is under the editor
/// disappears and the text does not move: the block looks edited, not replaced by a form.
pub(crate) fn show(
    ui: &mut egui::Ui, editing: &mut Editing, palette: &crate::theme::Palette, font: egui::FontId,
    mono: egui::FontId,
) -> Outcome {
    let face = if editing.code { mono } else { font };
    let mut outcome = Outcome::Nothing;
    let width = editing.rect.width().max(120.0);
    let area = egui::Area::new(egui::Id::unique("just-open/markdown-block"))
        .order(egui::Order::Foreground)
        .fixed_pos(editing.rect.min)
        .show(ui.ctx(), |ui| {
            // The page's own colour, no border and no padding: the field hides the drawn block
            // underneath it with the background the block was already standing on, so the text
            // turns into the editable one instead of being covered by a form.
            let frame = egui::Frame::new().fill(palette.card);
            frame.show(ui, |ui| {
                ui.set_max_width(width);
                let field_id = egui::Id::unique("just-open/markdown-block-field");
                let mut text = std::mem::take(&mut editing.text);
                let field = egui::TextEdit::multiline(&mut text)
                    .id(field_id)
                    .font(face)
                    .frame(egui::Frame::NONE)
                    .margin(egui::vec2(0.0, 0.0))
                    .desired_width(width)
                    .text_color(palette.text);
                let mut output = field.show(ui);
                let response = output.response.clone();
                if !editing.focused {
                    response.request_focus();
                    editing.focused = true;
                }
                // Put the caret where the reader pointed. A newly focused field hands itself the
                // range it decided on, so the range is written after the widget ran and then
                // stored, which is the order a text edit is meant to be steered in.
                if editing.place && editing.focused {
                    let caret = egui::text::CCursor::new(editing.caret);
                    output.state.cursor.set_char_range(Some(egui::text::CCursorRange::one(caret)));
                    output.state.store(ui.ctx(), field_id);
                    editing.place = false;
                }
                editing.text = text;
                if response.lost_focus() && !ui.input(|input| input.key_pressed(egui::Key::Escape))
                {
                    outcome = Outcome::Commit;
                }
                if ui.input(|input| input.key_pressed(egui::Key::Escape)) {
                    outcome = Outcome::Cancel;
                }
                let commit = ui
                    .input(|input| input.key_pressed(egui::Key::Enter) && input.modifiers.command);
                if commit {
                    outcome = Outcome::Commit;
                }
            });
        });
    let _ = area;
    outcome
}

#[cfg(test)]
#[path = "session_tests.rs"]
mod tests;
