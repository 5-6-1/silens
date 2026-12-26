//! The language row of a fence: a one-line field that names the fence, and the copy button.
//!
//! The row is a real text field, not painted text: a reader names the language where they see it,
//! presses Enter, and the fence's info string is replaced. Until then nothing is written, so the
//! code keeps the highlighting it had and Escape costs nothing.

use super::map;
use crate::configure::Command;

fn field_id(start: usize) -> egui::Id {
    egui::Id::unique(("markdown-lang-field", start))
}

fn buffer_id(start: usize) -> egui::Id {
    egui::Id::unique(("markdown-lang-buffer", start))
}

/// The info string the field was showing the last time it looked at the document.
///
/// Undo, a second window, or anything else that writes the fence changes the file under a focused
/// field. Comparing against what it saw last frame is how the field notices: the document wins, and
/// the buffer goes back to what the fence actually says instead of typing the old name over it.
fn seen_id(start: usize) -> egui::Id {
    egui::Id::unique(("markdown-lang-seen", start))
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

/// Commands the row has committed this frame, waiting for the page to collect them.
///
/// The row is drawn inside the scrolling area, but commands leave the page from `Page::frame`,
/// which runs after it. This is the short hop between the two.
fn queue_id() -> egui::Id {
    egui::Id::unique("markdown-lang-queue")
}

/// Where the fields were drawn this frame.
///
/// The page answers presses after the rows are drawn, and a press on a field must not also move the
/// page's caret: that would hand the keyboard back to the hidden typing field and the reader's
/// letters would land in the document instead of the language.
fn rects_id() -> egui::Id {
    egui::Id::unique("markdown-lang-rects")
}

/// The frame on which a language field had the keyboard, or was handing it back.
///
/// The page reads the key stream itself, and a field that has just given the focus up (Enter
/// commits and then surrenders) leaves `memory.focused()` empty: without this the same Enter would
/// also be taken as an edit of the document.
fn busy_id() -> egui::Id {
    egui::Id::unique("markdown-lang-busy")
}

/// Whether a language field held the keyboard this frame.
pub(super) fn busy(ctx: &egui::Context) -> bool {
    ctx.data(|data| data.get_temp::<u64>(busy_id())) == Some(ctx.cumulative_frame_nr())
}

/// Whether `point` is on a language field drawn this frame.
pub(super) fn hit(ctx: &egui::Context, point: egui::Pos2) -> bool {
    let frame = ctx.cumulative_frame_nr();
    let seen = ctx.data(|data| data.get_temp::<(u64, Vec<egui::Rect>)>(rects_id()));
    let answer = seen
        .as_ref()
        .is_some_and(|(drawn, rects)| *drawn == frame && rects.iter().any(|r| r.contains(point)));
    if super::page_keys::verbose() {
        super::page_keys::note(&format!(
            "lang hit {point:?} frame {frame} seen {seen:?} => {answer}"
        ));
    }
    answer
}

fn remember(ctx: &egui::Context, rect: egui::Rect) {
    let frame = ctx.cumulative_frame_nr();
    ctx.data_mut(|data| {
        let seen = data.get_temp_mut_or_insert_with(rects_id(), || (frame, Vec::new()));
        if seen.0 != frame {
            *seen = (frame, Vec::new());
        }
        seen.1.push(rect);
    });
}

fn push(ctx: &egui::Context, command: Command) {
    ctx.data_mut(|data| {
        data.get_temp_mut_or_insert_with(queue_id(), Vec::new).push(command);
    });
}

/// Take everything the language rows committed since the last frame.
pub(super) fn take(ctx: &egui::Context) -> Vec<Command> {
    ctx.data_mut(|data| data.remove_temp::<Vec<Command>>(queue_id())).unwrap_or_default()
}

/// Draw the row: the field where the language goes, and the button that copies the code.
///
/// This runs on every frame, not only the ones that lay the page out: a widget that exists only
/// while the page is being measured cannot be clicked on any other frame.
pub(super) fn row(
    ui: &mut egui::Ui, block: &map::Block, anchor: egui::Rect, source: &str,
    palette: &crate::theme::Palette,
) {
    super::flow_code::copy_button(ui, block, anchor);
    let Some((span, current)) = info(source, block) else {
        return;
    };
    // One step under the body, the same step the row's height was measured with.
    let label = super::flow_code::label_size(ui.style());
    let start = block.source.start;
    let id = field_id(start);
    let changed = ui.memory_mut(|memory| {
        let seen = memory.data.get_temp::<String>(seen_id(start));
        memory.data.insert_temp(seen_id(start), current.clone());
        seen.as_deref() != Some(current.as_str())
    });
    let mut text = ui.memory_mut(|memory| {
        memory.data.get_temp_mut_or_insert_with(buffer_id(start), || current.clone()).clone()
    });
    if changed {
        text = current.clone();
    }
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
    remember(ui.ctx(), room);
    let response = ui.put(room, field);
    let focused = response.has_focus();
    if focused || response.lost_focus() {
        let frame = ui.ctx().cumulative_frame_nr();
        ui.ctx().data_mut(|data| data.insert_temp(busy_id(), frame));
    }
    let escape = focused && ui.input(|input| input.key_pressed(egui::Key::Escape));
    let left = response.lost_focus();
    if escape {
        text = current.clone();
        ui.memory_mut(|memory| memory.surrender_focus(id));
    } else if left {
        // Leaving the row keeps what was typed: a reader who clicks back into the page meant to
        // keep the language they wrote, and losing it on the way out is the field forgetting.
        let wanted = text.trim().to_owned();
        if wanted != current {
            push(
                ui.ctx(),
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
    ui.memory_mut(|memory| {
        memory.data.insert_temp(buffer_id(start), text.clone());
    });
}
