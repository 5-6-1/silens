//! The source column that any page configuration can show beside itself.
//!
//! It is one text surface per tab: the tab's live buffer drawn with the shared viewer, with its
//! own scroll and wrap index in the tab's [`crate::app::edit::pane::Pane`], so typing here is
//! typing in the file. Every configuration asks for it the same way, so the column looks and
//! behaves the same whether the page beside it is Markdown, a table, JSON or a drawing.

use egui::Ui;

/// The width of the divider the reader drags, in points.
pub(crate) const DIVIDER: f32 = 7.0;

/// Below this the column is too narrow for line numbers: the digits would take the room the
/// code needs, so the code keeps it.
pub(crate) const SHOWN_GUTTER: f32 = 300.0;

/// The widget id of the source surface: one per tab, so its focus and drag land in one place.
pub(crate) const SURFACE: usize = 1;

/// Where the divider between the source and the page was laid this frame.
fn divider_id() -> egui::Id {
    egui::Id::unique("just-open/compare-divider")
}

/// How much of the body the source column takes, or `0.0` when the reader has not asked for it.
pub(crate) fn width(ctx: &egui::Context, stored: Option<f32>, total: f32) -> f32 {
    match crate::app::view::companion::wanted(ctx) {
        false => 0.0,
        true => crate::app::view::companion::width_from(total, stored),
    }
}

/// The source on the left.
///
/// The column takes its space first: a child `Ui` draws but does not advance the row, and a page
/// that started on top of the source would overlap every line of it.
///
/// `_marks` is the line a page hands over for itself. It is not painted: a band behind that line
/// read as text somebody had selected, which is exactly the complaint that the first row of every
/// source column looked chosen. The page beside the column already shows where it is.
pub(crate) fn column(
    ui: &mut Ui, view: &mut crate::configure::View<'_>, width: f32, _marks: &[(usize, usize)],
    editable: bool,
) -> Option<f32> {
    let (strip, _) = ui.allocate_exact_size(
        egui::vec2(width, ui.available_height().max(400.0)),
        egui::Sense::hover(),
    );
    let mut side_ui = ui.new_child(
        egui::UiBuilder::new().max_rect(strip).layout(egui::Layout::top_down(egui::Align::Min)),
    );
    side_ui.set_clip_rect(strip);
    let palette = *view.palette;
    let (Some(editor), Some(side)) = (view.editor.as_deref_mut(), view.side.as_deref_mut()) else {
        // No buffer (a routed or read-only document): the column still exists, and says so.
        side_ui.label(
            egui::RichText::new("（这份文档没有可编辑的文本）").size(11.5).color(palette.text3),
        );
        divider_space(ui);
        return None;
    };
    let font = egui::FontId::monospace(12.0);
    // Whether this column is the surface the reader is typing into. There is one caret per file,
    // so the two surfaces cannot disagree about where it is; what they can disagree about is which
    // of them shows it. Drawing it in both put a band across the first line of every source column
    // — that read as a selection nobody made — and drawing it in neither left the reader typing
    // into a column with no cursor in it at all. It is the surface that holds the keyboard that
    // shows where the next character lands.
    let typing_here = side_ui
        .ctx()
        .memory(|memory| memory.has_focus(side_ui.make_persistent_id(("view-click", SURFACE))));
    let mut settings = crate::app::viewer_settings::ViewSettings {
        font_size: 12.0,
        font,
        palette: &palette,
        offset: side.offset,
        x_offset: side.x_offset,
        // Editable when the tab is. A page that only projects its file hands over the shell's
        // answer, which is "no": the column beside JSON or a drawing has a borrowed copy of the
        // text, so a keystroke typed here would land in a copy nobody saves. Only a tab with a
        // buffer of its own may take typing from this side.
        editable,
        caret: typing_here,
        gutter: width >= SHOWN_GUTTER,
        // The same grammar the body would wear: a source column that dropped the colours read like
        // a different file from the one the reader knows.
        highlight: view.grammar.clone(),
        // No match bands. The page hands over the line it is showing, but a band behind that line
        // reads as text somebody selected, which is what "the top line is always selected" was.
        // The line gets a mark of its own below instead.
        matches: &[],
        current_match: 0,
        rows: &mut side.rows,
        block_enter: false,
        indent: None,
        // A long line takes whatever the reader chose for this file: the column is a text surface
        // like the body, so the wrap switch that reflows the body has to reach it too. Off, it
        // scrolls sideways and its rows keep the same line numbers as the bytes.
        wrap_enabled: view.params.get("wrap").is_some_and(|value| *value >= 0.5),
        wrap_cache: &mut side.wrap_cache,
        wrap_width: &mut side.wrap_width,
        wrap_pin: Some(&mut side.wrap_pin),
        wrap_measured_elsewhere: false,
        folds: Some(&mut side.folds),
        syntax: Some(&mut side.syntax),
        followed: &mut side.followed,
        woken: None,
        row_width: Some(&mut side.row_width),
        brackets: Some(side.brackets.get_or_insert_default()),
        complete: None,
        symbols: &[],
        keywords: "",
    };
    let outcome = crate::app::view::viewer::view(&mut side_ui, editor, SURFACE, &mut settings);
    // Where the column went on its own: the page above put it at a row, and anything else — the
    // wheel, or a caret walked with the keys — is the reader asking the other side to follow.
    let asked = (outcome.offset - side.offset).abs() > 0.5;
    side.offset = outcome.offset;
    side.x_offset = outcome.x_offset;
    if outcome.changed {
        // The page reads its caret and text from the same buffer, so one flag is enough for the
        // shell to know the tab is modified.
        view.edited = true;
    }
    divider_space(ui);
    asked.then_some(outcome.offset)
}

/// The facts column: label/value rows beside a page that has no text to mirror.
///
/// A picture is bytes from beginning to end — mirroring them would paint a header — so the
/// column beside it says what the file is instead: its size on disk, its pixels, its path.
pub(crate) fn info(
    ui: &mut Ui, width: f32, rows: &[(&str, String)], palette: &crate::theme::Palette,
) {
    let (strip, _) = ui.allocate_exact_size(
        egui::vec2(width, ui.available_height().max(400.0)),
        egui::Sense::hover(),
    );
    let mut side_ui = ui.new_child(
        egui::UiBuilder::new().max_rect(strip).layout(egui::Layout::top_down(egui::Align::Min)),
    );
    side_ui.set_clip_rect(strip);
    egui::ScrollArea::vertical().id_salt("compare-info").auto_shrink([false, false]).show(
        &mut side_ui,
        |ui| {
            ui.add_space(6.0);
            for (label, value) in rows {
                ui.add_space(4.0);
                ui.add(
                    egui::Label::new(egui::RichText::new(*label).size(10.5).color(palette.text3))
                        .wrap(),
                );
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(value).size(12.0).monospace().color(palette.text),
                    )
                    .wrap(),
                );
            }
            ui.add_space(8.0);
        },
    );
    divider_space(ui);
}

/// The cell the divider sits in: its space is taken here, but it is made draggable after the
/// page is drawn, because widgets register in order and an earlier one loses every press.
pub(crate) fn divider_space(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(DIVIDER, ui.available_height().max(400.0)),
        egui::Sense::hover(),
    );
    ui.ctx().data_mut(|data| data.insert_temp(divider_id(), rect));
}

/// Make the divider draggable once everything else is drawn, and paint its line.
///
/// It lives in its own area above the page: a handle registered in the row is behind every
/// widget the page drew, so each press on it landed in the text instead.
pub(crate) fn draw_divider(
    ui: &mut Ui, width: f32, total: f32, palette: &crate::theme::Palette, stored: &mut Option<f32>,
) {
    let Some(rect) = ui.ctx().data(|data| data.get_temp::<egui::Rect>(divider_id())) else {
        return;
    };
    let mut moved = None;
    egui::Area::new(egui::Id::unique("just-open/compare-handle"))
        .order(egui::Order::Foreground)
        .fixed_pos(rect.left_top())
        .show(ui.ctx(), |ui| {
            let (handle, response) =
                ui.allocate_exact_size(rect.size(), egui::Sense::click_and_drag());
            let hot = response.hovered() || response.dragged();
            let mid = handle.center().x;
            ui.painter().rect_filled(
                egui::Rect::from_min_size(
                    egui::pos2(mid - 0.5, handle.top()),
                    egui::vec2(1.0, handle.height()),
                ),
                0.0,
                if hot { palette.accent } else { palette.border },
            );
            if hot {
                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
            }
            if response.dragged() {
                moved =
                    Some((width + response.drag_delta().x).clamp(200.0, (total * 0.7).max(200.0)));
            }
        });
    if let Some(width) = moved {
        *stored = Some(width);
    }
}
