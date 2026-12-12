//! The 文件 → 最近打开 submenu.
//!
//! The list itself lives in `App::recent_menu`, filled once per frame from `places.txt`; a pick
//! is reported as `Action::OpenRecent(index)`, which keeps the action a plain value.

use crate::i18n;
use crate::*;

/// Draw the submenu; `Some` is the entry the reader picked.
pub(crate) fn recent(ui: &mut egui::Ui, files: &[String]) -> Option<Action> {
    let mut picked = None;
    ui.set_min_width(App::MENU_W);
    if files.is_empty() {
        ui.add_enabled(false, egui::Label::new(i18n::t("recent-empty")));
    }
    for (index, path) in files.iter().enumerate() {
        let name = name_of(path);
        // `menu_row` gives every row the same height and right-aligned shortcut column.
        if App::menu_row(ui, &name, "") {
            picked = Some(Action::OpenRecent(index));
            ui.close();
        }
    }
    picked
}

/// The last part of a path: what the row can say without eating the whole menu width.
pub(crate) fn name_of(path: &str) -> String {
    std::path::Path::new(path)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_owned())
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_row_is_named_by_the_last_part_of_its_path() {
        assert_eq!(super::name_of(r"D:\notes\a.md"), "a.md");
        assert_eq!(super::name_of("a.md"), "a.md");
        // A path with no file name keeps what it has rather than showing nothing.
        assert_eq!(super::name_of(r"D:\"), r"D:\");
    }
}
