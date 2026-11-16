use egui::{self, NumExt, RichText, Sense, TextBuffer, TextStyle, Ui, Vec2, epaint};
use egui::{Color32, Pos2, Rect, WidgetText, text::CCursor};
use std::ops::Range;

#[inline]
pub fn rule(ui: &mut Ui, end_line: bool) {
    ui.add(egui::Separator::default().horizontal());
    // This does not add a new line, but instead ends the separator
    if end_line {
        newline(ui);
    }
}

#[inline]
pub fn soft_break(ui: &mut Ui) {
    ui.label(" ");
}

#[inline]
/// A vertical gap between blocks, in a flow that is otherwise a single wrapping row.
///
/// PATCH(just-open): `ui.add_space` advances horizontally in this flow, so a block gap has to
/// be a widget too wide to fit on the current row — it wraps onto its own row and leaves
/// exactly `gap` points of vertical space. That makes a block's height an explicit number
/// instead of whatever the ambient font's line box happened to be.
pub fn block_gap(ui: &mut Ui, gap: f32) {
    if gap <= 0.0 {
        return;
    }
    let width = ui.available_width().max(1.0);
    ui.allocate_exact_size(egui::vec2(width, gap), egui::Sense::hover());
}

pub fn newline(ui: &mut Ui) {
    // PATCH(just-open): a break is a layout device, not a line of text. At the body size the
    // galley is two rows of the font's natural row height (43 pt after an h1), which made a
    // block's height a property of the font. At a tiny size the same break still ends the line
    // but costs about a point, leaving the rhythm to `block_gap`.
    ui.add(egui::Label::new(egui::RichText::new("\n").size(1.0)));
}

pub fn bullet_point(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(
            (TextStyle::Body.resolve(ui.style()).size - ui.spacing().item_spacing.x).max(2.0),
            height_body(ui),
        ),
        Sense::hover(),
    );
    // PATCH(just-open): the dot used to sit in the middle of the marker box while a number
    // was right-aligned in it, so an unordered list and an ordered list at the same level
    // started their text at different x. Both markers now end at the same edge.
    let radius = rect.height() / 6.0;
    ui.painter().circle_filled(
        rect.center(),
        radius,
        ui.visuals().strong_text_color(),
    );
}

pub fn bullet_point_hollow(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(
            (TextStyle::Body.resolve(ui.style()).size - ui.spacing().item_spacing.x).max(2.0),
            height_body(ui),
        ),
        Sense::hover(),
    );
    // PATCH(just-open): see `bullet_point`; a nested item lines up with its parent text.
    let radius = rect.height() / 6.0;
    ui.painter().circle(
        rect.center(),
        radius,
        egui::Color32::TRANSPARENT,
        egui::Stroke::new(0.6, ui.visuals().strong_text_color()),
    );
}

pub fn number_point(ui: &mut Ui, number: &str) {
    // PATCH(just-open): the number used to be painted centred in its own box, which put a
    // digit (shorter than a CJK glyph) above the item text and made it read small and raised.
    // It is laid out as part of the row now, so it shares the row's centre line.
    // One em for the whole column: the glyph, the space the flow inserts after it, and the
    // pad in front. Without subtracting the spacing the column ends up ~1.4 em wide, which
    // reads as two characters next to the text.
    let em = TextStyle::Body.resolve(ui.style()).size;
    let gap = ui.spacing().item_spacing.x;
    let text = format!("{number}.");
    let marker_width = marker_advance(ui, &text);
    // PATCH(just-open): the number used to sit flush against the item text, because the flow's
    // horizontal gap is zero inside a list. The gap is taken out of the leading space, so the
    // *text* column still lands where a bullet's does — a list marker column stays one em wide.
    let space_after = gap.max(3.0);
    ui.add_space((em - marker_width - gap - space_after).max(0.0));
    // The marker is part of the line: it shares the row's baseline *and* the selection, so
    // copying a list item brings "1." with it.
    ui.label(RichText::new(text).strong().color(ui.visuals().strong_text_color()));
    ui.add_space(space_after);
}

#[inline]
pub fn footnote_start(ui: &mut Ui, note: &str) {
    ui.label(RichText::new(note).raised().strong().small());
}

pub fn footnote(ui: &mut Ui, text: &str) {
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(
            (TextStyle::Body.resolve(ui.style()).size - ui.spacing().item_spacing.x).max(2.0),
            height_body(ui),
        ),
        Sense::hover(),
    );
    ui.painter().text(
        rect.right_top(),
        egui::Align2::RIGHT_TOP,
        format!("{text}."),
        TextStyle::Small.resolve(ui.style()),
        ui.visuals().strong_text_color(),
    );
}

fn height_body(ui: &Ui) -> f32 {
    ui.text_style_height(&TextStyle::Body)
}

#[allow(dead_code, reason = "the marker column is one em now; kept for upstream diffs")]
fn width_body_space(ui: &Ui) -> f32 {
    let id = TextStyle::Body.resolve(ui.style());
    ui.fonts_mut(|f| f.glyph_width(&id, ' '))
}

/// Render a run of text as a single label, optionally painting search-match
/// backgrounds behind some of its characters.
///
/// This always creates exactly one widget, regardless of how many (if any)
/// `intervals` are supplied, so that toggling or changing search matches
/// never shifts egui's auto-generated widget IDs for subsequent widgets.
///
/// Returns the widget's response, the on-screen rect of the active match
/// (if `intervals` contains one), and a `Vec` with one `Option<Rect>` per
/// interval (in the same order as `intervals`): `Some(rect)` for each
/// match whose byte range is non-empty, `None` otherwise. All rects are
/// computed unconditionally even when the label is outside the clip rect,
/// so callers can use them to track match positions during scrolling.
pub fn label_with_search_highlight(
    ui: &mut Ui,
    text: RichText,
    intervals: &[(Range<usize>, bool)],
    match_bg: Color32,
    active_bg: Color32,
) -> (egui::Response, Option<Rect>, Vec<Option<Rect>>) {
    let widget_text: WidgetText = if intervals.is_empty() {
        text.into()
    } else {
        let valign = ui.text_valign();
        let job_arc: std::sync::Arc<egui::text::LayoutJob> = WidgetText::from(text)
            .into_layout_job(ui.style(), egui::FontSelection::Default, valign);
        let mut job = std::sync::Arc::unwrap_or_clone(job_arc);
        crate::search::apply_search_highlights(&mut job, intervals, match_bg, active_bg);
        job.into()
    };

    let (pos, galley, response) = egui::Label::new(widget_text).layout_in_ui(ui);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Label, ui.is_enabled(), galley.text())
    });

    // Compute rects for all intervals unconditionally: `pos` and `galley` hold
    // valid screen-coordinate data even when the label is outside the clip
    // rect. The active-match rect is used to scroll it into view; the full
    // set is returned so callers can track every match's position during
    // scrolling. Only the *painting* step below stays inside `is_rect_visible`.
    let all_rects: Vec<Option<Rect>> = intervals
        .iter()
        .map(|(range, _)| highlight_rect_for_byte_range(&galley, pos, range.clone()))
        .collect();
    let active_rect = intervals
        .iter()
        .enumerate()
        .find(|(_, (_, active))| *active)
        .and_then(|(i, _)| all_rects[i]);

    if ui.is_rect_visible(response.rect) {
        let response_color = ui.style().visuals.text_color();
        let selectable = ui.style().interaction.selectable_labels;
        if selectable {
            egui::text_selection::LabelSelectionState::label_text_selection(
                ui,
                &response,
                pos,
                galley,
                response_color,
                egui::Stroke::NONE,
            );
        } else {
            ui.painter()
                .add(epaint::TextShape::new(pos, galley, response_color));
        }
    }

    (response, active_rect, all_rects)
}

/// The rect (in screen coordinates) spanned by the given byte range within
/// `galley`'s text, or `None` if the range is empty. Used to scroll the
/// active search match into view and to record per-match virtual-Y positions.
pub fn highlight_rect_for_byte_range(
    galley: &std::sync::Arc<egui::Galley>,
    pos: Pos2,
    local_byte_range: Range<usize>,
) -> Option<Rect> {
    let text = &galley.job.text;
    if local_byte_range.start >= local_byte_range.end {
        return None;
    }

    let char_count_up_to = |byte_idx: usize| -> usize {
        text.get(..byte_idx.min(text.len()))
            .map_or_else(|| text.chars().count(), |s| s.chars().count())
    };

    let start_char = char_count_up_to(local_byte_range.start);
    let end_char = char_count_up_to(local_byte_range.end);

    let start_rect = galley.pos_from_cursor(CCursor::new(start_char));
    let end_rect = galley.pos_from_cursor(CCursor::new(end_char));

    Some(Rect::from_two_pos(start_rect.min, end_rect.max).translate(pos.to_vec2()))
}

/// Enhanced/specialized version of egui's code blocks. This one features copy button and borders.
/// Returns `(galley_pos, galley)` so the caller can compute per-match virtual-Y positions via
/// [`highlight_rect_for_byte_range`] without a second layout pass.
pub fn code_block<'t>(
    ui: &mut Ui,
    max_width: f32,
    text: &str,
    lang: Option<&str>,
    layouter: &'t mut dyn FnMut(&Ui, &dyn TextBuffer, f32) -> std::sync::Arc<egui::Galley>,
    scroll_to_active_match: Option<Range<usize>>,
) -> (egui::Pos2, std::sync::Arc<egui::Galley>) {
    // PATCH(just-open): the fence's surface is published by the renderer that owns the palette.
    // The ambient style turned out not to survive the trip into this ui (a theme pack's
    // `extreme_bg_color` arrived instead), and a fence that reads as the page is no fence.
    let surface = ui
        .ctx()
        .data(|data| data.get_temp::<egui::Color32>(egui::Id::unique("just-open/code-surface")))
        .unwrap_or_else(|| ui.visuals().extreme_bg_color);
    let mut text = text.strip_suffix('\n').unwrap_or(text);

    // To manually add background color to the code block, we imitate what
    // TextEdit does internally
    let where_to_put_background = ui.painter().add(egui::Shape::Noop);

    // PATCH(just-open): the fence is named on its own row *inside* the box. The background
    // is painted from this point, so the label sits in the frame instead of above it.
    let block_top = ui.cursor().min.y;
    // The header row is allocated by hand: a label would take a full text line plus spacing,
    // which left a visibly wide gap between the language and the first line of code. Here the
    // row is exactly the small font's height, the language is centred in it, and a hairline
    // separates it from the code below.
    let mut header_centre = block_top;
    if let Some(lang) = lang.filter(|lang| !lang.is_empty()) {
        let small = egui::TextStyle::Small.resolve(ui.style());
        let row = small.size + 4.0;
        let (rect, _) = ui.allocate_exact_size(egui::vec2(max_width, row), Sense::hover());
        header_centre = rect.center().y;
        let inset = 10.0;
        ui.painter().text(
            egui::pos2(rect.left() + inset, rect.center().y),
            egui::Align2::LEFT_CENTER,
            lang,
            egui::FontId::new(small.size, egui::TextStyle::Monospace.resolve(ui.style()).family),
            ui.visuals().weak_text_color(),
        );
        ui.painter().rect_filled(
            egui::Rect::from_min_size(
                egui::pos2(rect.left(), rect.bottom()),
                egui::vec2(rect.width(), 1.0),
            ),
            0.0,
            ui.visuals().widgets.noninteractive.bg_stroke.color,
        );
    }

    // We use a `TextEdit` to make the text selectable.
    // Note that we take a `&mut` to a non-`mut` `&str`, which is
    // the how to tell `egui` that the text is not editable.
    let output = egui::TextEdit::multiline(&mut text)
        // PATCH(just-open): a fence breathes; the editor's default margin put the code almost
        // against the frame's edge.
        .margin(egui::Margin::symmetric(10, 8))
        // The editor paints its own fill over the frame; it has to be the same surface.
        .background_color(surface)
        .layouter(layouter)
        .desired_width(max_width)
        // prevent trailing lines
        .desired_rows(1)
        .show(ui);

    if let Some(range) = scroll_to_active_match
        && let Some(rect) = highlight_rect_for_byte_range(&output.galley, output.galley_pos, range)
    {
        ui.scroll_to_rect(rect, Some(egui::Align::Center));
    }

    // Background color + frame (This is lost when TextEdit it not editable)
    let frame_rect = output.response.rect;
    if std::env::var_os("JUST_OPEN_MD_PROBE").is_some() {
        let c = ui.visuals().extreme_bg_color;
        eprintln!("[fence] bg={},{},{}", c.r(), c.g(), c.b());
    }
    ui.painter().set(
        where_to_put_background,
        epaint::RectShape::new(
            egui::Rect::from_min_max(
                egui::pos2(frame_rect.left(), block_top),
                frame_rect.max,
            ),
            // PATCH(just-open): a fixed radius, as Zed and Quick Look use, instead of the
            // widget's (very round) default.
            egui::CornerRadius::same(6),
            surface,
            ui.visuals().widgets.noninteractive.bg_stroke,
            egui::StrokeKind::Outside,
        ),
    );

    // Copy icon
    let spacing = &ui.style().spacing;
    // PATCH(just-open): the box starts at the language row, so the button is aligned with that
    // row rather than with the first line of code.
    let position = egui::pos2(
        frame_rect.right_top().x - spacing.icon_width * 0.5 - spacing.button_padding.x,
        header_centre,
    );

    // Check if we should show ✔ instead of 🗐 if the text was copied and the mouse is hovered
    let persistent_id = ui.make_persistent_id(output.response.id);
    let copied_icon = ui.memory_mut(|m| *m.data.get_temp_mut_or_default::<bool>(persistent_id));

    let copy_button = ui
        .put(
            egui::Rect {
                min: position,
                max: position,
            },
            egui::Button::new(if copied_icon { "✔" } else { "🗐" })
                .small()
                .frame(false)
                .fill(egui::Color32::TRANSPARENT),
        )
        // workaround for a regression after egui 0.27 where the edit cursor was shown even when
        // hovering over the button. We try interact_cursor first to allow the cursor to be
        // overridden
        .on_hover_cursor(
            ui.visuals()
                .interact_cursor
                .unwrap_or(egui::CursorIcon::Default),
        );

    // Update icon state in persistent memory
    if copied_icon && !copy_button.hovered() {
        ui.memory_mut(|m| *m.data.get_temp_mut_or_default(persistent_id) = false);
    }
    if !copied_icon && copy_button.clicked() {
        ui.memory_mut(|m| *m.data.get_temp_mut_or_default(persistent_id) = true);
    }

    if copy_button.clicked() {
        use egui::TextBuffer as _;
        let copy_text = if let Some(cursor) = output.cursor_range {
            let selected_chars = cursor.as_sorted_char_range();
            let selected_text = text.char_range(selected_chars);
            if selected_text.is_empty() {
                text.to_owned()
            } else {
                selected_text.to_owned()
            }
        } else {
            text.to_owned()
        };
        ui.copy_text(copy_text);
    }

    (output.galley_pos, output.galley)
}

// Stripped down version of egui's Checkbox. The only difference is that this
// creates a noninteractive checkbox. ui.add_enabled could have been used instead,
// but it makes the checkbox too grey.
pub struct ImmutableCheckbox<'a> {
    checked: &'a mut bool,
}

impl<'a> ImmutableCheckbox<'a> {
    pub fn without_text(checked: &'a mut bool) -> Self {
        ImmutableCheckbox { checked }
    }
}

impl egui::Widget for ImmutableCheckbox<'_> {
    fn ui(self, ui: &mut Ui) -> egui::Response {
        let ImmutableCheckbox { checked } = self;

        let spacing = &ui.spacing();
        let icon_width = spacing.icon_width;

        let mut desired_size = egui::vec2(icon_width, 0.0);
        desired_size = desired_size.at_least(Vec2::splat(spacing.interact_size.y));
        desired_size.y = desired_size.y.max(icon_width);
        let (rect, response) = ui.allocate_exact_size(desired_size, Sense::click());

        if ui.is_rect_visible(rect) {
            let visuals = ui.style().visuals.noninteractive();
            let (small_icon_rect, big_icon_rect) = ui.spacing().icon_rectangles(rect);
            // PATCH(just-open): a theme pack can leave `noninteractive.bg_stroke` equal to the
            // page, which made an unchecked task box invisible — the box *is* the task marker.
            let outline = egui::Stroke::new(1.2, ui.visuals().weak_text_color());
            ui.painter().add(epaint::RectShape::new(
                big_icon_rect.expand(visuals.expansion),
                visuals.corner_radius,
                egui::Color32::TRANSPARENT,
                outline,
                egui::StrokeKind::Inside,
            ));

            if *checked {
                // Check mark:
                ui.painter().add(egui::Shape::line(
                    vec![
                        egui::pos2(small_icon_rect.left(), small_icon_rect.center().y),
                        egui::pos2(small_icon_rect.center().x, small_icon_rect.bottom()),
                        egui::pos2(small_icon_rect.right(), small_icon_rect.top()),
                    ],
                    visuals.fg_stroke,
                ));
            }
        }

        response
    }
}

pub fn blockquote(ui: &mut Ui, accent: egui::Color32, add_contents: impl FnOnce(&mut Ui)) {
    // PATCH(just-open): a quote is a bar plus a faint tint, the way Zed and Quick Look draw it.
    // The bar used to be stroked on the frame's own left edge — half of it fell outside the
    // clip rect and the rest sat on the page colour, so a quote read as plain indented text.
    let tint = egui::Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 22);
    let response = egui::Frame::new()
        .fill(tint)
        .inner_margin(egui::Margin {
            left: 14,
            right: 8,
            top: 5,
            bottom: 5,
        })
        .show(ui, add_contents)
        .response;

    let rect = response.rect;
    let bar = egui::Rect::from_min_size(
        egui::pos2(rect.left() + 2.0, rect.top() + 2.0),
        egui::vec2(3.0, (rect.height() - 4.0).max(3.0)),
    );
    ui.painter().rect_filled(bar, 1.5, accent);
}

/// The advance width of a marker glyph, measured with the face the label is drawn in.
fn marker_advance(ui: &Ui, text: &str) -> f32 {
    let font = TextStyle::Body.resolve(ui.style());
    let mut job = egui::text::LayoutJob::single_section(
        text.to_owned(),
        egui::TextFormat { font_id: font, color: egui::Color32::PLACEHOLDER, ..Default::default() },
    );
    job.wrap.max_width = f32::INFINITY;
    ui.fonts_mut(|fonts| fonts.layout_job(job)).size().x
}
