//! The language row of a fence: a one-line field that names the fence, and the copy button.
//!
//! The row is a real text field, not painted text: a reader names the language where they see it,
//! presses Enter, and the fence's info string is replaced. Until then nothing is written, so the
//! code keeps the highlighting it had and Escape costs nothing.

use std::collections::HashMap;

use super::map;
use crate::configure::Command;

fn field_id(start: usize) -> egui::Id {
    egui::Id::unique(("markdown-lang-field", start))
}

/// Where a fence's info string lives, and what it says now.
///
/// An indented code block has no fence and therefore no info string: it answers `None`, and the
/// row keeps only its copy button.
pub(super) fn info(source: &str, block: &map::Block) -> Option<(std::ops::Range<usize>, String)> {
    let start = block.source.start;
    let line_end = source[start..].find('\n').map_or(source.len(), |at| start + at);
    let line = source.get(start..line_end)?;
    let lead = line.len() - line.trim_start().len();
    let rest = line.get(lead..)?;
    let ticks = rest.len() - rest.trim_start_matches(['`', '~']).len();
    if ticks == 0 {
        return None;
    }
    let info_start = start + lead + ticks;
    let info = source.get(info_start..line_end)?.trim_end();
    Some((info_start..info_start + info.len(), info.to_owned()))
}

/// One fence's language field: the text being typed and the info string it last saw.
struct Field {
    buffer: String,
    seen: Option<String>,
}

/// The language fields of one page: what each is typing, where they were drawn this frame, and
/// the commands they committed.
///
/// The state lives on the Markdown session and not in egui's temporary storage: switching the
/// configuration away and back must start the fields from the document, not from an old buffer.
#[derive(Default)]
pub(crate) struct CodeRows {
    fields: HashMap<usize, Field>,
    /// Where the fields were drawn this frame. The page answers presses after the rows are drawn,
    /// and a press on a field must not also move the page's caret.
    rects: (u64, Vec<egui::Rect>),
    /// The frame on which a language field held the keyboard, or was handing it back.
    ///
    /// The page reads the key stream itself, and a field that has just given the focus up (Enter
    /// commits and then surrenders) leaves `memory.focused()` empty: without this the same Enter
    /// would also be taken as an edit of the document.
    busy: Option<u64>,
    /// Commands the rows committed, waiting for the page to collect them.
    queue: Vec<Command>,
    /// The fence whose copy button is still showing its check mark under the pointer.
    copied: Option<usize>,
}

impl CodeRows {
    /// Whether a language field held the keyboard this frame.
    pub(super) fn busy(&self, ctx: &egui::Context) -> bool {
        self.busy == Some(ctx.cumulative_frame_nr())
    }

    /// Whether `point` is on a language field drawn this frame.
    pub(super) fn hit(&self, ctx: &egui::Context, point: egui::Pos2) -> bool {
        let frame = ctx.cumulative_frame_nr();
        let answer = self.rects.0 == frame && self.rects.1.iter().any(|rect| rect.contains(point));
        if super::page_keys::verbose() {
            super::page_keys::note(&format!(
                "lang hit {point:?} frame {frame} => {answer}"
            ));
        }
        answer
    }

    fn remember(&mut self, ctx: &egui::Context, rect: egui::Rect) {
        let frame = ctx.cumulative_frame_nr();
        if self.rects.0 != frame {
            self.rects = (frame, Vec::new());
        }
        self.rects.1.push(rect);
    }

    fn push(&mut self, command: Command) {
        self.queue.push(command);
    }

    /// Take everything the language rows committed since the last frame.
    pub(super) fn take(&mut self) -> Vec<Command> {
        std::mem::take(&mut self.queue)
    }

    /// Forget fields whose fence is no longer in the document.
    pub(super) fn prune(&mut self, blocks: &[map::Block]) {
        self.fields.retain(|start, _| {
            blocks.iter().any(|block| block.kind == map::Kind::Code && block.source.start == *start)
        });
    }

/// Draw the row: the field where the language goes, and the button that copies the code.
///
/// This runs on every frame, not only the ones that lay the page out: a widget that exists only
/// while the page is being measured cannot be clicked on any other frame.
    pub(super) fn row(
        &mut self, ui: &mut egui::Ui, block: &map::Block, anchor: egui::Rect, source: &str,
        palette: &crate::theme::Palette,
    ) {
        let start = block.source.start;
        let copied = self.copied == Some(start);
        let button = super::flow_code::copy_button(ui, anchor, copied);
        if copied && !button.hovered() {
            self.copied = None;
        }
        if button.clicked() {
            self.copied = Some(start);
            ui.ctx().copy_text(block.text());
        }
        let Some((span, current)) = info(source, block) else {
            return;
        };
        // One step under the body, the same step the row's height was measured with.
        let label = super::flow_code::label_size(ui.style());
        let id = field_id(start);
    let field = self.fields.entry(start).or_insert_with(|| Field { buffer: current.clone(), seen: None });
    // Undo, a second window, or anything else that writes the fence changes the file under a
    // focused field. Comparing against what it saw last frame is how the field notices: the
    // document wins, and the buffer goes back to what the fence actually says instead of typing
    // the old name over it.
    let changed = field.seen.as_deref() != Some(current.as_str());
    field.seen = Some(current.clone());
    if changed {
        field.buffer.clone_from(&current);
    }
    let mut text = field.buffer.clone();
    let field = egui::TextEdit::singleline(&mut text)
        .align(egui::Align2::LEFT_TOP)
        .id(id)
        .frame(egui::Frame::NONE)
        .desired_width(f32::INFINITY)
        .margin(egui::Margin::symmetric(10, 0))
        .font(egui::FontId::new(label, egui::FontFamily::Monospace))
        .text_color(palette.text3)
        .hint_text(crate::i18n::t("md-code-language"));
    let room =
        egui::Rect::from_min_max(anchor.min, egui::pos2(anchor.right() - 30.0, anchor.bottom()));
    self.remember(ui.ctx(), room);
    let response = ui.put(room, field);
    let focused = response.has_focus();
    if focused || response.lost_focus() {
        let frame = ui.ctx().cumulative_frame_nr();
        self.busy = Some(frame);
    }
    let escape = focused
        && crate::configure::input_facts::InputFacts::capture(ui.ctx()).pressed(egui::Key::Escape);
    let left = response.lost_focus();
    if escape {
        text = current.clone();
        ui.memory_mut(|memory| memory.surrender_focus(id));
    } else if left {
        // Leaving the row keeps what was typed: a reader who clicks back into the page meant to
        // keep the language they wrote, and losing it on the way out is the field forgetting.
        let wanted = text.trim().to_owned();
        if wanted != current {
            self.push(
                Command::Edit {
                    span: span.clone(),
                    text: wanted.clone(),
                    run: crate::configure::EditRun::Alone,
                },
            );
            text = wanted;
        }
    } else if !focused {
        // Out of the row, the field follows the document instead of the other way round: an undo
        // that takes the language back would otherwise be typed over again by a stale buffer.
        text = current.clone();
    }
    if let Some(field) = self.fields.get_mut(&start) {
        field.buffer = text;
    }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_state_is_dropped_when_its_fence_is_gone() {
        let source = "```rust\nfn a() {}\n```\n";
        let blocks = map::blocks(source);
        let start = blocks[0].source.start;
        let mut rows = CodeRows::default();
        rows.fields.insert(start, Field { buffer: "py".into(), seen: Some("rust".into()) });
        rows.prune(&blocks);
        assert!(rows.fields.contains_key(&start));
        rows.prune(&map::blocks("plain text only\n"));
        assert!(rows.fields.is_empty());
    }

    #[test]
    fn committed_commands_are_taken_once() {
        let mut rows = CodeRows::default();
        rows.push(Command::Task { at: 1 });
        assert_eq!(rows.take().len(), 1);
        assert!(rows.take().is_empty());
    }
}
