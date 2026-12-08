//! The 排版 sheet writes the window, so 取消 is the only way back — and it must restore the
//! window's own values too, not only the suffix rules it may have shadowed.

use super::TypographyBackup;

/// The sheet writes as it is used, so 取消 is the only way back: it must restore the values the
/// sheet opened with, including the ones it never touched.
#[test]
fn cancel_puts_the_values_back_as_they_were() {
    let mut app = crate::App::new();
    let before = app.config_values.clone();
    app.settings.font_size = 13.0;
    app.typography_backup = Some(TypographyBackup::of(&app));
    app.set_value("size", 27.0);
    assert_eq!(app.settings.font_size, 27.0, "the sheet wrote while it was open");
    app.cancel_typography();
    assert_eq!(app.config_values, before);
    assert_eq!(app.settings.font_size, 13.0, "the window's own value came back");
    assert!(app.typography_changed, "the page is told to use the restored values");
}

/// 完成 keeps what was chosen and forgets the way back.
#[test]
fn finishing_keeps_the_choice() {
    let mut app = crate::App::new();
    app.typography_backup = Some(TypographyBackup::of(&app));
    app.set_value("size", 22.0);
    app.typography_backup = None;
    assert_eq!(app.settings.font_size, 22.0, "完成 keeps what was chosen");
    assert!(app.typography_backup.is_none());
}
