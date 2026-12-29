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
fn the_port_lends_only_the_renderer_the_body_asks_for() {
    let mut app = app_with_a_tab();
    let markdown = crate::CONFIGURES.iter().position(|c| c.name() == "Markdown").expect("Markdown");
    app.state[0].file.edit_config = Some(markdown);
    let host: &mut dyn Host = &mut app;
    host.ensure_instance();
    assert!(
        host.render_as_mut()
            .and_then(|any| any.downcast_mut::<crate::configure::markdown::MarkdownRender>())
            .is_some(),
        "the active configuration's own renderer is reachable"
    );
    assert!(
        host.render_as_mut().and_then(|any| any.downcast_mut::<crate::app::doc::Doc>()).is_none(),
        "the document is not reachable through the port"
    );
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
fn the_port_reports_the_selection_a_dialog_answer_will_replace() {
    let mut app = app_with_a_tab();
    let doc = app.state[0].edit.editor.as_mut().expect("the tab has a buffer");
    doc.move_caret(4, false);
    doc.move_caret(7, true);
    let host: &mut dyn Host = &mut app;
    let (span, text) = host.selection().expect("there is a buffer to ask about");
    assert_eq!(span, 4..7);
    assert_eq!(text, "two");
}
