use crate::app::doc::Doc;
use crate::app::icons::Glyph;

fn app_with(text: &str) -> crate::App {
    let mut app = crate::App::new();
    app.tabs.push(crate::Document::untitled());
    app.state.push(crate::TabState {
        edit: crate::TabEdit {
            editor: Some(Doc::new(text.to_owned())),
            saved: crate::Snapshot::of(text, false),
            ..crate::TabEdit::default()
        },
        ..crate::TabState::default()
    });
    app.active = 0;
    app
}

fn text_of(app: &crate::App) -> String {
    let doc = app.state[0].edit.editor.as_ref().expect("a document");
    doc.slice(0, doc.len())
}

#[test]
fn a_pasted_text_lands_at_the_caret_as_one_edit() {
    let mut app = app_with("one\n");
    app.paste_text("two");
    assert_eq!(text_of(&app), "twoone\n");
    assert!(app.state[0].edit.dirty, "a paste is an edit");
}

#[test]
fn a_paste_replaces_the_selection_the_way_typing_does() {
    let mut app = app_with("one\ntwo\n");
    if let Some(doc) = app.state[0].edit.editor.as_mut() {
        doc.select_all();
    }
    app.paste_text("three");
    assert_eq!(text_of(&app), "three");
}

#[test]
fn an_empty_clipboard_is_not_an_edit() {
    let mut app = app_with("one\n");
    app.paste_text("");
    assert_eq!(text_of(&app), "one\n");
    assert!(!app.state[0].edit.dirty, "nothing was pasted, nothing changed");
}

#[test]
fn the_menu_offers_each_action_once_and_nothing_the_reader_cannot_press() {
    let rows: Vec<(Glyph, &str, crate::Action)> = super::ITEMS.iter().flatten().copied().collect();
    let mut labels = Vec::new();
    let mut actions = Vec::new();
    for (_glyph, label, action) in &rows {
        assert!(!label.is_empty(), "a row without a label");
        assert!(!labels.contains(label), "「{label}」 appears twice");
        labels.push(*label);
        assert!(!actions.contains(action), "「{label}」 repeats an action already offered");
        actions.push(*action);
    }
    for wanted in [
        crate::Action::Undo,
        crate::Action::Redo,
        crate::Action::Copy,
        crate::Action::Cut,
        crate::Action::Paste,
        crate::Action::SelectAll,
        crate::Action::FoldBlock,
        crate::Action::UnfoldAll,
        crate::Action::Save,
        crate::Action::CloseTab,
    ] {
        assert!(actions.contains(&wanted), "the menu stopped offering {wanted:?}");
    }
}

#[test]
fn a_menu_with_nothing_clicked_answers_nothing() {
    let ctx = egui::Context::default();
    let mut answer = Some(crate::Action::Quit);
    let _ = crate::test_frame::run(&ctx, Default::default(), |ui| {
        answer = super::body(ui);
    });
    assert_eq!(answer, None, "drawing the menu is not choosing from it");
}

#[test]
fn every_row_fills_the_same_narrow_column() {
    let ctx = egui::Context::default();
    let _ = crate::test_frame::run(&ctx, Default::default(), |ui| {
        let (_, rows) = super::rows(ui);
        assert_eq!(rows.len(), super::ITEMS.iter().flatten().count());
        let left = rows[0].1.left();
        for (_, rect) in rows {
            assert_eq!(rect.left(), left, "a row leaves the shortcut column");
            assert_eq!(rect.width(), super::CONTEXT_W);
            assert!(rect.width() < 236.0 * 2.0 / 3.0 + 2.0);
        }
    });
}

#[test]
fn language_rows_are_only_offered_while_the_server_is_ready() {
    let ctx = egui::Context::default();
    let mut without = Vec::new();
    let _ = crate::test_frame::run(&ctx, Default::default(), |ui| {
        without = super::rows_with(ui, super::SemanticMenu::default()).1;
    });
    assert_eq!(without.len(), super::ITEMS.iter().flatten().count());

    let ctx = egui::Context::default();
    let mut with = Vec::new();
    let _ = crate::test_frame::run(&ctx, Default::default(), |ui| {
        let state = super::SemanticMenu { ready: true, has_selection: false };
        with = super::rows_with(ui, state).1;
    });
    let extra = with.len() - without.len();
    assert_eq!(extra, 8);
    assert_eq!(with[extra].0, crate::Action::Undo, "language actions lead the menu");
    for expected in [
        crate::Action::LspDefinition,
        crate::Action::LspDeclaration,
        crate::Action::LspTypeDefinition,
        crate::Action::LspImplementation,
        crate::Action::LspReferences,
        crate::Action::LspRename,
        crate::Action::LspCodeActions,
        crate::Action::LspFormat,
    ] {
        assert!(with[..extra].iter().any(|(action, _)| *action == expected));
    }
}

#[test]
fn language_rows_are_grouped_from_navigation_to_formatting() {
    let ctx = egui::Context::default();
    let mut with = Vec::new();
    let _ = crate::test_frame::run(&ctx, Default::default(), |ui| {
        with = super::rows_with(ui, super::SemanticMenu { ready: true, has_selection: false }).1;
    });
    let language_actions: Vec<_> = with[..8].iter().map(|(action, _)| *action).collect();
    assert_eq!(
        language_actions,
        [
            crate::Action::LspDefinition,
            crate::Action::LspDeclaration,
            crate::Action::LspTypeDefinition,
            crate::Action::LspImplementation,
            crate::Action::LspReferences,
            crate::Action::LspRename,
            crate::Action::LspCodeActions,
            crate::Action::LspFormat,
        ]
    );
    let top = |row: usize| with[row].1.top();
    assert!(top(5) - top(4) > top(1) - top(0), "navigation and refactoring are separated");
    assert!(top(7) - top(6) > top(1) - top(0), "formatting is separated from refactoring");
}

#[test]
fn formatting_names_the_selection_only_when_there_is_one() {
    assert_eq!(super::lsp::format_label(true), "menu-lsp-format-selection");
    assert_eq!(super::lsp::format_label(false), "menu-lsp-format-document");
}

#[test]
fn semantic_menu_availability_lives_in_the_plain_session() {
    let mut session = crate::configure::plain::session::PlainSession::default();
    super::publish(&mut session, super::SemanticMenu { ready: true, has_selection: true });
    let published = super::semantic_state(&session);
    assert!(published.ready && published.has_selection);

    let fresh = crate::configure::plain::session::PlainSession::default();
    let fresh = super::semantic_state(&fresh);
    assert!(!fresh.ready && !fresh.has_selection, "another tab starts with no language rows");
}
