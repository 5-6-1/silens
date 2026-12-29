//! What the port answers for a real `App`: one implementation, no configuration names.

use crate::configure::Host;

fn app_with_a_tab() -> crate::App {
    let mut app = crate::App::new();
    app.tabs.push(crate::Document::untitled());
    app.state.push(crate::TabState {
        edit: crate::TabEdit {
            editor: Some(crate::app::doc::Doc::new("one two\n".to_owned())),
            saved: crate::Snapshot::of("one two\n", false),
            ..crate::TabEdit::default()
        },
        ..crate::TabState::default()
    });
    app.active = 0;
    app
}

#[test]
fn the_port_hands_out_the_active_tab_and_its_document() {
    let mut app = app_with_a_tab();
    app.tabs.push(crate::Document::untitled());
    app.state.push(crate::TabState::default());
    app.active = 1;
    {
        let host: &mut dyn Host = &mut app;
        assert_eq!(host.index(), 1, "the port reports which tab is being drawn");
        let tab = host.tab().expect("a tab for the active index");
        assert_eq!(tab.index, 1);
        assert!(tab.state.edit.editor.is_none(), "the second tab was never loaded");
    }
    // And the tab it hands out is the live one: a write through it is in the app afterwards.
    app.active = 0;
    {
        let host: &mut dyn Host = &mut app;
        let tab = host.tab().expect("a tab");
        let doc = tab.state.edit.editor.as_mut().expect("the first tab has a model");
        doc.move_caret(0, false);
        let _ = doc.commit_current(&[crate::app::doc::TextEdit::new(0, 0, ">")]);
    }
    let doc = app.state[0].edit.editor.as_ref().expect("model");
    assert_eq!(doc.text(), ">one two\n", "a body types into the reader's file through the port");
}

#[test]
fn the_port_walks_the_ring_and_reports_through_the_strip() {
    let mut app = app_with_a_tab();
    app.tabs.push(crate::Document::untitled());
    app.state.push(crate::TabState::default());
    app.active = 0;
    {
        let host: &mut dyn Host = &mut app;
        host.next_tab();
        assert_eq!(host.index(), 1, "next walks the ring");
        host.previous_tab();
        assert_eq!(host.index(), 0, "and back");
        host.notice("从配置里说的".to_owned());
    }
    assert_eq!(app.notice_text(), Some("从配置里说的"), "the notice lands in the strip");
}

#[test]
fn the_frame_snapshot_comes_from_the_accessors_the_viewer_uses() {
    let mut app = app_with_a_tab();
    let (size, font, wrap) = (app.body_size(), app.body_font(), app.body_wrap());
    let host: &mut dyn Host = &mut app;
    let frame = host.frame();
    assert!((frame.font_size - size).abs() < f32::EPSILON, "the size is the viewer's");
    assert_eq!(frame.font, font, "and so is the face");
    assert_eq!(frame.wrap, wrap, "and the wrap");
    assert!(!frame.read_only, "a text tab is writable");
    assert!(frame.editable, "and the reader is on the editing side");
    assert!(frame.indent.is_none(), "prose has no indent unit");
    assert!(frame.highlight.is_none(), "and no grammar");
    assert!(frame.matches.is_empty(), "no search has run");
}

#[test]
fn a_read_only_tab_says_so_in_the_frame() {
    let mut app = app_with_a_tab();
    let plain = crate::CONFIGURES.iter().position(|c| c.name() == "默认").expect("默认");
    app.state[0].file.edit_config = Some(plain);
    assert!(app.editable(), "默认 is where the reader types");
    app.set_parameter("readonly", 1.0);
    let host: &mut dyn Host = &mut app;
    let frame = host.frame();
    assert!(frame.read_only, "the file's readonly parameter refuses writes");
    assert!(!frame.editable, "so the frame is not editable");
    // A large file is guarded without setting the parameter, and the guard wins.
    app.set_parameter("readonly", 0.0);
    app.state[0].file.forced_read_only = crate::ForcedReadOnly::Large;
    let host: &mut dyn Host = &mut app;
    let frame = host.frame();
    assert!(frame.read_only && !frame.editable, "a large file stays guarded read-only");
}
