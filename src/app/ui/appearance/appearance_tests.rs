//! The appearance rows write the window, and a hand-written override goes with the value it
//! shadowed — otherwise the number in 视图 would be a lie about what draws.

use crate::app::typography::Family;

/// 字号 is the window's: the popup's answer is what the page is drawn with.
#[test]
fn a_size_chosen_in_the_view_menu_belongs_to_the_window() {
    let mut app = crate::App::new();
    app.set_body_size(16.0);
    assert_eq!(app.settings.font_size, 16.0);
    assert_eq!(app.body_size(), 16.0);
    assert!(app.typography_changed, "the page is told to use the new size");
}

/// A `typography.<配置> = size=…` line outranks the window, so choosing a size must drop it.
#[test]
fn a_hand_written_size_goes_when_the_window_picks_one() {
    let mut app = crate::App::new();
    let index = app.resolved_config();
    app.config_values[index].insert("size", 20.0);
    assert_eq!(app.body_size(), 20.0, "the override is what draws");
    app.set_body_size(14.0);
    assert!(
        !app.config_values[index].contains_key("size"),
        "the override went with the value it shadowed"
    );
    assert_eq!(app.body_size(), 14.0);
}

/// 字体 row: the family is a window value, and its name is what the grey column shows.
#[test]
fn a_family_chosen_lands_in_the_window_and_names_itself() {
    let mut app = crate::App::new();
    assert_eq!(app.family_label(), Family::Mono.label(), "the default is monospace");
    app.set_family(Family::Sans);
    assert_eq!(app.settings.font, 2);
    assert_eq!(app.family_label(), "无衬线");
    assert!(app.typography_changed);
}

/// 系统字体 is only a name when a face was chosen; before that it says so.
#[test]
fn the_custom_family_says_which_face_it_uses() {
    let mut app = crate::App::new();
    app.set_family(Family::Custom);
    assert_eq!(app.family_label(), Family::Custom.label(), "no face yet");
    app.settings.font_file = Some("C:\\Windows\\Fonts\\simhei.ttf".to_owned());
    assert!(
        app.family_label().contains("simhei") || app.family_label().contains("黑"),
        "the face names itself once chosen, got {:?}",
        app.family_label()
    );
}

/// The sheet is four rows and each is drawn in its own face — that is the whole point of it, and
/// two rows sharing a font would make the choice unreadable.
#[test]
fn the_sheet_draws_every_family_in_itself() {
    let mut seen = Vec::new();
    for family in Family::ALL {
        let id = family.font_id(15.0);
        assert!(!seen.contains(&id), "two rows share the font of {:?}", family);
        seen.push(id);
    }
    assert_eq!(Family::ALL.len(), 4, "等宽 / 衬线 / 无衬线 / 系统字体");
}

/// Both surfaces start closed, and picking 系统字体 in the sheet does not open the face list on
/// its own: the picker is a second step the reader takes by pressing 选择字体….
#[test]
fn the_face_list_waits_to_be_asked_for() {
    let mut app = crate::App::new();
    assert!(!app.show_font_sheet && !app.show_font_picker);
    app.set_family(Family::Custom);
    assert!(!app.show_font_picker, "系统字体 alone must not open the list");
}
