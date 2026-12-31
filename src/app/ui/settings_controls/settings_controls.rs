//! Shared settings-page widgets: switch, dropdown, the save chord and the dropdown-open guard.
//! The number and text row modules also hold the declared-field controls used by unit tests and
//! the parsed-document controls that the live settings page renders.

use crate::configure::input_facts::InputFacts;
use crate::theme;

#[path = "settings_number.rs"]
pub(super) mod settings_number;
#[path = "settings_text.rs"]
pub(super) mod settings_text;

/// Move a text edit's saved caret to the end after its buffer was replaced from outside egui.
fn caret_to_end(ctx: &egui::Context, input_id: egui::Id, text: &str) {
    let mut state = egui::TextEdit::load_state(ctx, input_id).unwrap_or_default();
    state.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(
        text.chars().count(),
    ))));
    egui::TextEdit::store_state(ctx, input_id, state);
}

#[derive(Clone, Default)]
pub(crate) struct DropdownMemory {
    open: Option<egui::Id>,
    active: usize,
}

impl DropdownMemory {
    /// Whether a floating list is open and owns Escape for this frame.
    pub(crate) fn is_open(&self) -> bool {
        self.open.is_some()
    }
}

/// The settings page's own control memory: which list is open, and the drafts of its text and
/// number rows. It lives with the page so transient input state is never shared through egui.
#[derive(Default)]
pub(crate) struct PageControls {
    pub(crate) dropdown: DropdownMemory,
    pub(crate) texts: settings_text::Drafts,
    pub(crate) numbers: settings_number::Drafts,
}

/// The one window chord a settings page takes before its controls see the frame.
pub(super) fn save_pressed(input: &InputFacts<'_>) -> bool {
    input.modifiers().command && input.pressed(egui::Key::S)
}

/// The Windows-style switch: a rounded track, a moving knob and a click on the whole control.
pub(super) fn switch(ui: &mut egui::Ui, on: &mut bool) -> egui::Response {
    let (rect, mut response) = ui.allocate_exact_size(egui::vec2(44.0, 22.0), egui::Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let palette = theme::active();
    let t = ui.ctx().animate_bool_responsive(response.id, *on);
    let track = if *on { palette.switch_on() } else { palette.text3 };
    ui.painter().rect_filled(rect, rect.height() / 2.0, track);
    let radius = rect.height() / 2.0 - 3.0;
    let left = rect.left() + 3.0 + radius;
    let right = rect.right() - 3.0 - radius;
    let knob = egui::pos2(egui::lerp(left..=right, t), rect.center().y);
    ui.painter().circle_filled(knob, radius, egui::Color32::WHITE);
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(2.0),
            rect.height() / 2.0 + 2.0,
            egui::Stroke::new(1.0, ui.visuals().selection.stroke.color),
            egui::StrokeKind::Outside,
        );
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A single-choice button with a floating list: above when there is no room below, keyboard
/// driven, and closed by Escape or a click outside. Returns the picked index, if any.
pub(super) fn dropdown(
    ui: &mut egui::Ui, memory: &mut DropdownMemory, owner: egui::Id, current: &str,
    labels: &[String], selected: Option<usize>, focus: bool,
) -> Option<usize> {
    let was_open = memory.open == Some(owner);
    let response = ui.add(
        egui::Button::new(format!("{current}  ▾"))
            .min_size(egui::vec2(0.0, 24.0))
            .selected(was_open),
    );
    if focus {
        response.request_focus();
    }
    let clicked_button = response.clicked();
    if clicked_button {
        response.request_focus();
        memory.open = (!was_open).then_some(owner);
        memory.active = selected.unwrap_or(0);
    }
    let mut picked = None;
    if memory.open == Some(owner) && !labels.is_empty() {
        let (up, down, home, end, enter, escape) = ui.ctx().input(|input| {
            (
                input.key_pressed(egui::Key::ArrowUp),
                input.key_pressed(egui::Key::ArrowDown),
                input.key_pressed(egui::Key::Home),
                input.key_pressed(egui::Key::End),
                input.key_pressed(egui::Key::Enter),
                input.key_pressed(egui::Key::Escape),
            )
        });
        memory.active = memory.active.min(labels.len() - 1);
        if down {
            memory.active = (memory.active + 1) % labels.len();
        } else if up {
            memory.active = (memory.active + labels.len() - 1) % labels.len();
        } else if home {
            memory.active = 0;
        } else if end {
            memory.active = labels.len() - 1;
        } else if enter {
            picked = Some(memory.active);
        }
        if escape || enter {
            memory.open = None;
        }
    }
    let drawn_open = memory.open == Some(owner);
    let mut popup_rect = egui::Rect::NOTHING;
    if drawn_open && !labels.is_empty() {
        let screen = ui.ctx().content_rect();
        // As wide as the longest option, not as wide as the page: a short word gets a short list.
        let font = ui
            .style()
            .text_styles
            .get(&egui::TextStyle::Button)
            .cloned()
            .unwrap_or_else(|| egui::FontId::proportional(14.0));
        let widest = labels
            .iter()
            .map(|label| {
                ui.painter()
                    .layout_no_wrap(format!("▸ {label}"), font.clone(), egui::Color32::PLACEHOLDER)
                    .size()
                    .x
            })
            .fold(0.0_f32, f32::max);
        let width = (widest + 10.0).max(response.rect.width() - 8.0);
        let row_h = 24.0;
        let list_h =
            (labels.len() as f32 * row_h + labels.len().saturating_sub(1) as f32 * 2.0 + 8.0)
                .min(260.0);
        let gap = 4.0;
        let below = response.rect.bottom() + gap;
        let y = if below + list_h <= screen.bottom() {
            below
        } else {
            (response.rect.top() - gap - list_h).max(screen.top() + 4.0)
        };
        let area = egui::Area::new(owner.with("settings-dropdown-list"))
            .order(egui::Order::Foreground)
            .fixed_pos(egui::pos2(response.rect.left(), y))
            .show(ui.ctx(), |ui| {
                egui::Frame::popup(ui.style()).inner_margin(egui::Margin::symmetric(4, 4)).show(
                    ui,
                    |ui| {
                        ui.spacing_mut().button_padding = egui::vec2(4.0, 2.0);
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.set_min_width(width);
                        egui::ScrollArea::vertical().max_height(252.0).show(ui, |ui| {
                            for (index, label) in labels.iter().enumerate() {
                                let check = if index == memory.active { "▸ " } else { "   " };
                                let text = format!("{check}{label}");
                                let row = ui.add(
                                    egui::Button::selectable(selected == Some(index), text)
                                        .min_size(egui::vec2(width - 4.0, row_h)),
                                );
                                if row.clicked() {
                                    picked = Some(index);
                                }
                            }
                        });
                    },
                );
            });
        popup_rect = area.response.rect;
    }
    if picked.is_some() {
        memory.open = None;
    }
    if memory.open == Some(owner)
        && !clicked_button
        && ui.ctx().input(|input| input.pointer.any_click())
        && !ui
            .ctx()
            .input(|input| input.pointer.interact_pos())
            .is_some_and(|pos| popup_rect.contains(pos))
    {
        memory.open = None;
    }
    picked
}

#[cfg(test)]
#[path = "settings_dropdown_tests.rs"]
mod dropdown_tests;
