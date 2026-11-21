//! One folder-tree row, drawn by hand so the whole tree stays cheap.

use std::path::PathBuf;

use crate::{Sidebar, theme};

/// Recursive folder-tree rows for the sidebar.
pub(crate) fn draw_tree_row(
    ui: &mut egui::Ui, sidebar: &Sidebar, dir: &std::path::Path, depth: usize,
    active: Option<&std::path::Path>, clicks: &mut Vec<(bool, PathBuf)>,
) {
    let Some(entries) = sidebar.listings.get(dir) else {
        return;
    };
    for entry in entries {
        let (rect, response) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), 24.0), egui::Sense::click());
        if response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let row = rect.shrink2(egui::vec2(3.0, 1.0));
        let selected = active == Some(entry.path.as_path());
        if selected {
            ui.painter().rect_filled(row, theme::radius_sm(), theme::accent_soft());
            ui.painter().rect_filled(
                egui::Rect::from_min_max(
                    row.left_top(),
                    egui::pos2(row.left() + 2.5, row.bottom()),
                ),
                theme::radius_sm(),
                theme::accent(),
            );
        } else if response.hovered() {
            ui.painter().rect_filled(row, theme::radius_sm(), theme::hover());
        }

        let expanded = sidebar.expanded.contains(&entry.path);
        let mut x = row.left() + 8.0 + depth as f32 * 14.0;

        if entry.is_dir {
            let glyph = if expanded { "▾" } else { "▸" };
            ui.painter().text(
                egui::pos2(x, rect.center().y),
                egui::Align2::LEFT_CENTER,
                glyph,
                egui::FontId::proportional(10.5),
                theme::text3(),
            );
            x += 13.0;
        }
        let color = if selected {
            theme::accent()
        } else if entry.is_dir {
            theme::text2()
        } else {
            theme::text()
        };
        let mut name = entry.name.clone();
        if name.chars().count() > 26 {
            name = name.chars().take(25).collect::<String>() + "…";
        }
        ui.painter().text(
            egui::pos2(x, rect.center().y),
            egui::Align2::LEFT_CENTER,
            &name,
            egui::FontId::proportional(12.0),
            color,
        );

        if response.clicked() && clicks.is_empty() {
            // Only the first click of a frame counts: two rows reporting a click
            // used to open the last one instead of the one under the pointer.
            clicks.push((entry.is_dir, entry.path.clone()));
        }
        if entry.is_dir && expanded {
            draw_tree_row(ui, sidebar, &entry.path, depth + 1, active, clicks);
        }
    }
}
