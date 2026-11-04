//! The one text view: gutter, rows, caret, selection, and input.
//!
//! It draws only the visible rows, so a file that fits in memory and one that does not go
//! through the same code. The editing side and the render side differ in one flag — whether
//! input is accepted — which is what keeps their pixels identical.

use egui::{Align2, FontId, Rect, pos2, vec2};

use just_open::types::document::{Data, Source};

use super::doc::Doc;
use super::text_util::{gutter_width, row_height, visible_rows};
use crate::theme;

/// What the view needs to know that is not in the document.
pub(crate) struct ViewSettings<'a> {
    pub(crate) font_size: f32,
    pub(crate) palette: &'a theme::Palette,
    /// Where the view is scrolled, in pixels, as stored for this tab.
    pub(crate) offset: f32,
    pub(crate) editable: bool,
    /// Whether to colour the rows by syntax, and which syntax.
    pub(crate) highlight: Option<String>,
    /// Search hits as byte ranges, and which one is current.
    pub(crate) matches: &'a [(usize, usize)],
    pub(crate) current_match: usize,
    /// Shaped rows, so a keystroke re-shapes only the row that changed.
    pub(crate) rows: &'a mut super::viewer_cache::RowCache,
}

/// What one frame did, so the caller can persist the result.
pub(crate) struct ViewOutcome {
    pub(crate) changed: bool,
    pub(crate) offset: f32,
}

/// Draw the document and handle its input.
///
/// The offset is ours, not the scroll area's: one owner for "where the view is" is what
/// keeps the caret, the wheel, and paging from disagreeing.
pub(crate) fn view(
    ui: &mut egui::Ui, doc: &mut Doc, id: usize, settings: &mut ViewSettings<'_>,
) -> ViewOutcome {
    let row_h = row_height(settings.font_size);
    let font = FontId::monospace(settings.font_size);
    let gutter = gutter_width(settings.font_size, doc.line_count());
    let lines = doc.line_count().max(1);
    // Six pixels of air above the first row; the rows used to start flush against
    // the menu bar, which read as cramped.
    const TOP_PAD: f32 = 6.0;
    ui.add_space(TOP_PAD);
    let full = ui.clip_rect();
    // The bar owns the right edge; text and metrics stay clear of it.
    let clip = egui::Rect::from_min_max(
        full.min,
        pos2(full.right() - super::viewer_scroll::TRACK - 2.0, full.bottom()),
    );
    let viewport_h = clip.height();
    let max_offset = (lines as f32 * row_h - viewport_h).max(0.0);
    let mut offset = settings.offset.clamp(0.0, max_offset);

    // The wheel moves the view; the keys move the caret and let the view follow.
    let wheel = ui.input(|input| input.smooth_scroll_delta.y);
    if wheel != 0.0 {
        offset = (offset - wheel).clamp(0.0, max_offset);
    }

    let mut changed = false;
    // A text field elsewhere (the find box, a rename field) owns the keyboard while it
    // has focus. `wants_keyboard_input` is exactly that: buttons do not count, which
    // an id comparison got wrong.
    let elsewhere = ui.ctx().egui_wants_keyboard_input();
    // A composition belongs to the document only while the document has the keyboard:
    // an IME that is dismissed without a commit would otherwise leave its text drawn
    // on screen forever (the "8888" row that never went away).
    if elsewhere || ui.input(|input| input.key_pressed(egui::Key::Escape)) {
        doc.set_preedit(String::new());
    }
    if settings.editable && !elsewhere {
        changed |= super::viewer_input::keyboard(ui, doc, row_h, egui::Rect::NOTHING);
    }

    // Keep the caret on screen, in this same frame: no "apply it next time".
    if settings.editable || changed {
        let (caret_line, _) = doc.line_col(doc.caret());
        let top = caret_line as f32 * row_h;
        if top < offset {
            offset = top;
        } else if top + row_h > offset + viewport_h {
            offset = (top + row_h - viewport_h).clamp(0.0, max_offset);
        }
    }

    let painter = ui.painter().clone();
    let (first, last) = visible_rows(offset, viewport_h, row_h, lines);
    // A row shows what fits; a 1 MB line must not be copied and shaped whole.
    let wide_chars =
        (((clip.width() - gutter) / (settings.font_size * 0.6)).ceil() as usize + 8).max(64);
    let top_of = |line: usize| clip.top() + TOP_PAD + line as f32 * row_h - offset;

    if settings.editable && !elsewhere {
        let canvas = super::viewer_input::Canvas {
            clip,
            gutter,
            row_h,
            font_size: settings.font_size,
            offset,
            screen_top: clip.top(),
            lines,
        };
        super::viewer_input::pointer(ui, doc, &canvas, id);
        let (caret_line, caret_column) = doc.line_col(doc.caret());
        let before = &doc.line_text(caret_line);
        let before: String = before.chars().take(caret_column).collect();
        let caret_x = gutter + super::viewer_metrics::width(ui, &before, &font);
        let caret_rect = Rect::from_min_size(pos2(caret_x, top_of(caret_line)), vec2(1.5, row_h));
        changed |= super::viewer_input::ime(ui, doc, caret_rect);
        changed |= super::viewer_input::clipboard(ui, doc);
    }

    let canvas = super::viewer_input::Canvas {
        clip,
        gutter,
        row_h,
        font_size: settings.font_size,
        offset,
        screen_top: clip.top(),
        lines,
    };

    // Cues behind the text: the caret's row band.
    if settings.editable {
        let (caret_line, _) = doc.line_col(doc.caret());
        if caret_line >= first && caret_line < last {
            super::viewer_cues::line_band(&painter, &canvas, caret_line);
        }
    }

    // Selection band next, so the text draws over it.
    if let Some((from, to)) = doc.selection() {
        let (start, _) = doc.line_col(from);
        let (end, _) = doc.line_col(to);
        for line in start..=end {
            if line < first || line >= last {
                continue;
            }
            let y = top_of(line);
            painter.rect_filled(
                Rect::from_min_max(pos2(gutter, y), pos2(clip.right() - 4.0, y + row_h)),
                0.0,
                settings.palette.selection,
            );
        }
    }

    draw_matches(ui, &painter, doc, &canvas, settings, first, last);

    for line in first..last {
        let y = top_of(line);
        painter.text(
            pos2(gutter - 6.0, y + row_h * 0.5),
            Align2::RIGHT_CENTER,
            (line + 1).to_string(),
            font.clone(),
            settings.palette.gutter,
        );
        let text = doc.line_prefix(line, wide_chars);
        if text.is_empty() {
            continue;
        }
        // A cached row is shaped once; only a changed row costs anything.
        let galley = match settings.highlight.as_deref() {
            Some(suffix) => {
                let mut job =
                    crate::highlight::highlighter().job(&text, Some(suffix), font.clone());
                for section in &mut job.sections {
                    section.format.line_height = Some(row_h);
                }
                ui.ctx().fonts_mut(|fonts| fonts.layout_job(job))
            }
            None => settings.rows.galley(ui, line, &text, &font, settings.palette.text, row_h),
        };
        painter.galley(pos2(gutter, y), galley, settings.palette.text);
    }

    if settings.editable {
        super::viewer_cues::indent_guides(&painter, doc, &canvas, first, last);
        super::viewer_cues::bracket_box(&painter, doc, &canvas, first, last);
    }

    // IME composition, shown at the caret until it is committed.
    if settings.editable && !doc.preedit().is_empty() {
        let (line, column) = doc.line_col(doc.caret());
        let x = gutter + column as f32 * settings.font_size * 0.6;
        let y = top_of(line);
        let mut job = egui::text::LayoutJob::default();
        job.append(
            doc.preedit(),
            0.0,
            egui::TextFormat {
                font_id: font.clone(),
                color: settings.palette.text2,
                line_height: Some(row_h),
                underline: egui::Stroke::new(1.0, settings.palette.accent),
                ..Default::default()
            },
        );
        let galley = painter.layout_job(job);
        painter.galley(pos2(x, y), galley, settings.palette.text2);
    }

    if settings.editable {
        let (line, column) = doc.line_col(doc.caret());
        let prefix: String = doc.line_text(line).chars().take(column).collect();
        let x = gutter + super::viewer_metrics::width(ui, &prefix, &font);
        painter.rect_filled(
            Rect::from_min_size(pos2(x, top_of(line)), vec2(1.5, row_h)),
            0.0,
            settings.palette.text,
        );
    }

    let visible = last.saturating_sub(first);
    // The bar lives outside the text clip, so it needs a painter that reaches it.
    let bar_painter = ui.painter().with_clip_rect(full);
    if let super::viewer_scroll::Drag::Offset(wanted) =
        super::viewer_scroll::show(ui, &bar_painter, full, offset, max_offset, visible, lines)
    {
        offset = wanted.clamp(0.0, max_offset);
    }

    ViewOutcome { changed, offset }
}
impl crate::App {
    /// Draw the active tab through the unified viewer.
    pub(crate) fn viewer_body(&mut self, ui: &mut egui::Ui, editable: bool) {
        let index = self.active;
        let font_size = self.body_size();
        // One search per query change; the frame only reads the cache.
        let matches = self.current_matches().to_vec();
        let current_match = self.find.current;
        let highlight = self.active_highlight_suffix();
        let Some(doc) = self.tabs.get_mut(index) else {
            return;
        };
        let path = match doc.source() {
            Source::Direct(path) => Some(path.clone()),
            _ => None,
        };
        let Data::Text(text) = doc.data_mut() else {
            return;
        };
        let Some(state) = self.state.get_mut(index) else {
            return;
        };
        // The document is built once per tab; a reload clears it (see `reload_tab`).
        // When the loaded window is not the whole file, the model reads the file so
        // the reader can browse and edit all of it, not just 64 KB.
        let whole_loaded = text.eof;
        // The backend follows the *size*, not how much happens to be loaded: a 7 MB
        // `Whole` buffer scanned its way to every caret offset (`char_indices().nth`),
        // which cost ~100 ms per keystroke.
        let big = text.text.len() > super::text_source::ROPE_THRESHOLD;
        let doc_state = state.editor.get_or_insert_with(|| {
            if big
                && let Some(path) = path.as_deref()
                && let Ok(loaded) = Doc::load(path)
            {
                return loaded;
            }
            Doc::new(text.text.clone())
        });
        state.edit_pending = false;
        // A different appearance means different colours baked into every galley.
        if state.cached_dark != crate::theme::snapshot_is_dark() {
            state.cached_dark = crate::theme::snapshot_is_dark();
            state.rows.clear();
        }
        let settings = &mut ViewSettings {
            font_size,
            palette: theme::active(),
            offset: state.edit_offset,
            editable,
            highlight,
            matches: &matches,
            current_match,
            rows: &mut state.rows,
        };
        let outcome = view(ui, doc_state, index, settings);
        // A model-backed document (over the rope threshold) is authoritative: syncing it
        // back into the window would clone the text and rebuild a full line index on
        // every keystroke. Only a small document keeps the window in step.
        let synced = whole_loaded && text.text.len() <= super::text_source::ROPE_THRESHOLD;
        if outcome.changed {
            // Comparing needs the whole text, which a roped document can only give by copying
            // every byte — that was a hidden copy of the file on each keystroke. Only a
            // window-sized document is compared; a roped edit is dirty by nature.
            let differs = synced && text.text != *doc_state.text();
            if synced {
                // A small file: keep the document's window in step so the status bar,
                // the save path, and the session behave as before.
                text.text = doc_state.text().into_owned();
                text.rebuild_lines();
            }
            if differs || !synced {
                state.dirty = true;
            }
            state.baseline_len = text.text.len();
        }
        if std::env::var_os("JUST_OPEN_TIMING").is_some() {
            eprintln!("[viewer] offset={:.1}", outcome.offset);
        }
        state.edit_offset = outcome.offset;
    }
}

/// A band behind every visible search hit; the current one is drawn warmer.
fn draw_matches(
    ui: &egui::Ui, painter: &egui::Painter, doc: &Doc, canvas: &super::viewer_input::Canvas,
    settings: &ViewSettings<'_>, first: usize, last: usize,
) {
    if settings.matches.is_empty() {
        return;
    }
    // Only the byte window covered by the visible rows, so an 80 MB file with 20 000
    // hits costs nothing per frame.
    let from = doc.byte_of_char(doc.index_of(first, 0));
    let to = doc.byte_of_char(doc.index_of(last.saturating_sub(1), 0));
    let font_id = egui::FontId::monospace(settings.font_size);
    let advance = settings.font_size * 0.6;
    for (index, (start, end)) in settings.matches.iter().enumerate() {
        if *end < from || *start > to {
            continue;
        }
        let (line, column) = doc.line_col(doc.char_of_byte(*start));
        if line < first || line >= last {
            continue;
        }
        let hit: String = doc.slice(doc.char_of_byte(*start), doc.char_of_byte(*end));
        let width = super::viewer_metrics::width(ui, &hit, &font_id);
        let prefix: String = doc.line_text(line).chars().take(column).collect();
        let x = canvas.gutter + super::viewer_metrics::width(ui, &prefix, &font_id);
        let y = canvas.screen_top + line as f32 * canvas.row_h - canvas.offset;
        let colour =
            if index == settings.current_match { theme::accent_soft() } else { theme::hover() };
        painter.rect_filled(
            Rect::from_min_size(pos2(x, y), vec2(width.max(advance), canvas.row_h)),
            2.0,
            colour,
        );
    }
}
