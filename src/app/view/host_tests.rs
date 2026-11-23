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
        doc.replace_range(0, 0, ">");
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
