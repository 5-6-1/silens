//! What the narrow port answers for a real `App`: one implementation, no configuration names.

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
fn the_port_walks_the_ring() {
    let mut app = app_with_a_tab();
    app.tabs.push(crate::Document::untitled());
    app.state.push(crate::TabState::default());
    app.active = 0;
    let host: &mut dyn Host = &mut app;
    host.next_tab();
    assert_eq!(host.index(), 1, "next walks the ring");
    host.previous_tab();
    assert_eq!(host.index(), 0, "and back");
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

#[test]
fn the_port_is_narrow_and_typed() {
    let host = include_str!("../../../configure/dispatch/host.rs");
    assert!(!host.contains("render_as_mut"), "no Any downcast on the port");
    assert!(!host.contains("fn apply("), "no catch-all action escape hatch");
    assert!(!host.contains("fn notice("), "notices are not a configuration capability");
    let traits = include_str!("../../../configure/dispatch/traits.rs");
    assert!(!traits.contains("as_any"), "renderers no longer expose dyn Any");
    assert!(!traits.contains("BodyEnv"), "the body environment is gone");
    let dispatch = include_str!("../render/body_dispatch.rs");
    assert!(
        !dispatch.contains("mem::replace") && !dispatch.contains("mem::take"),
        "the text body borrows the document tool's state instead of taking it"
    );
    let instances = include_str!("../render/instance.rs");
    assert!(!instances.contains("PlainSessionOwner"), "sessions are not lent and returned");
    assert!(!instances.contains("take_plain_session"), "the instance keeps its session handle");
}
