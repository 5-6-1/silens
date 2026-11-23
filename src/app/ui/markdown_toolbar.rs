//! The Markdown formatting strip: what a source side shows in the menu bar.
//!
//! Every button here produces one [`Format`] and nothing else — the command itself lives in
//! `configure::markdown::format`, the same code the chords and (later) the toolbar of the rendered
//! side call. Keeping the buttons free of editing logic is what makes "one command, one undo step"
//! true for every entry point at once.

use egui::RichText;

use crate::configure::markdown::format::Format;

/// Draw the strip. Returns nothing: it writes the chosen command into `action`.
pub(crate) fn bar(ui: &mut egui::Ui, action: &mut Option<Format>) {
    ui.add_space(10.0);
    heading_menu(ui, action);
    list_menu(ui, action);
    for (label, format) in
        [("B", Format::Bold), ("I", Format::Italic), ("S", Format::Strike), ("`", Format::Code)]
    {
        let rich = match format {
            Format::Bold => RichText::new(label).strong(),
            Format::Italic => RichText::new(label).italics(),
            _ => RichText::new(label),
        };
        if chip(ui, rich).clicked() {
            *action = Some(format);
        }
    }
    if chip(ui, RichText::new("链接")).on_hover_text("把选区变成链接（Ctrl+K）").clicked()
    {
        *action = Some(Format::Link);
    }
    table_menu(ui, action);
}

/// `H1` — the block a line belongs to, with 正文 to take the marker off again.
fn heading_menu(ui: &mut egui::Ui, action: &mut Option<Format>) {
    ui.menu_button(RichText::new("H1"), |ui| {
        for level in 0..=6u8 {
            let label = if level == 0 { "正文".to_owned() } else { format!("标题 {level}") };
            // Level 0 removes the marker; `heading` treats it as "no hashes".
            if ui.button(label).clicked() {
                *action = Some(Format::Heading(level));
                ui.close();
            }
        }
    });
}

/// The list dropdown: bullet, ordered, and the two indent rows Notepad greys out (we leave them
/// out rather than showing buttons that would lie).
fn list_menu(ui: &mut egui::Ui, action: &mut Option<Format>) {
    ui.menu_button(RichText::new("≡"), |ui| {
        if ui.button("项目符号列表").clicked() {
            *action = Some(Format::Bullet);
            ui.close();
        }
        if ui.button("编号列表").clicked() {
            *action = Some(Format::Ordered);
            ui.close();
        }
        if ui.button("切换待办勾选").clicked() {
            *action = Some(Format::TaskToggle);
            ui.close();
        }
    });
}

/// A table sized by the reader instead of a grid picker: a grid would need its own hover state for
/// one command, and the sizes people actually want are three.
fn table_menu(ui: &mut egui::Ui, action: &mut Option<Format>) {
    ui.menu_button(RichText::new("▦"), |ui| {
        for (rows, cols) in [(2usize, 2usize), (2, 3), (3, 3), (4, 3)] {
            let label = format!("{rows} 行 × {cols} 列");
            if ui.button(label).clicked() {
                *action = Some(Format::Table { rows, cols });
                ui.close();
            }
        }
        ui.separator();
        // Rows and columns act on the table the caret is in, so the labels say "current".
        for (label, format) in [
            ("在下方加一行", Format::TableRow { add: true }),
            ("删掉这一行", Format::TableRow { add: false }),
            ("在左侧加一列", Format::TableColumn { add: true }),
            ("删掉这一列", Format::TableColumn { add: false }),
        ] {
            if ui.button(label).clicked() {
                *action = Some(format);
                ui.close();
            }
        }
    });
}

/// One word-shaped button, in the strip's own rhythm.
fn chip(ui: &mut egui::Ui, text: RichText) -> egui::Response {
    let button = egui::Button::new(text.size(12.0)).frame(false).min_size(egui::vec2(22.0, 22.0));
    ui.add(button)
}
