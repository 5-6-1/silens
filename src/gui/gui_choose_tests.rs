//! Picking a configuration from the banner, the menu or `--cmd config`.
//!
//! The failure this guards: 十六进制 is a page no one can type into, so it has no editing side.
//! The pick was stored only on the editing slot, nothing recorded it, and the next resolution
//! fell back to 默认 — the binary page's own "十六进制查看" button did nothing at all.

fn app_with(text: &str) -> crate::App {
    let mut app = crate::App::new();
    app.tabs.push(crate::Document::untitled());
    app.state.push(crate::TabState {
        edit: crate::TabEdit {
            editor: Some(crate::app::doc::Doc::new(text.to_owned())),
            saved: crate::Snapshot::of(text, false),
            ..Default::default()
        },
        ..Default::default()
    });
    app.active = 0;
    app
}

#[test]
fn a_page_pick_sticks() {
    let mut app = app_with("not text anyone can edit\n");
    let hex = crate::configure::hex::index().expect("the hex configuration");
    assert_eq!(app.chose_config(hex), hex, "the pick was refused");
    assert_eq!(app.resolved_config(), hex, "the tab fell back to another configuration");
    assert_eq!(app.mode, crate::configure::Mode::View, "a page owns no editing side");
}

#[test]
fn going_back_to_text_forgets_the_page() {
    let mut app = app_with("back to typing\n");
    let hex = crate::configure::hex::index().expect("the hex configuration");
    app.chose_config(hex);
    let plain = crate::configure::PLAIN_CONFIG;
    app.chose_config(plain);
    assert_eq!(app.resolved_config(), plain, "the page's pick outlived the switch back");
    assert_eq!(app.mode, crate::configure::Mode::Edit, "text is editable again");
}
