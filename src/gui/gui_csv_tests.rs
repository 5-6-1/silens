//! Editing a table cell where it is drawn.
//!
//! The failure this guards: a cell could be selected and copied but never changed, because the
//! table configuration was read-only and had no way back into the text.

fn open_table(text: &str) -> crate::App {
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
    let table = crate::CONFIGURES
        .iter()
        .position(|configure| configure.name() == "表格")
        .expect("the table configuration");
    assert_eq!(app.chose_config(table), table, "the table was refused");
    app
}

#[test]
fn a_table_is_an_editing_configuration() {
    let app = open_table("a,b\n1,2\n");
    assert!(app.editable(), "a table opens on its editing side");
    assert_eq!(app.mode, crate::configure::Mode::Edit);
}

#[test]
fn a_cell_commit_writes_its_own_bytes() {
    let mut app = open_table("a,b\n1,2\n");
    let (_, text) = app.active_text().expect("the tab has text");
    let span = crate::configure::csv_cells::field_span(&text, 1, 1, b',').expect("the cell");
    app.edit_span(span, "9");
    let (_, after) = app.active_text().expect("the tab still has text");
    assert_eq!(after, "a,b\n1,9\n");
    assert!(app.state[0].edit.dirty, "the tab is modified, so it can be saved");
}

#[test]
fn a_cell_with_a_comma_is_written_back_quoted() {
    let mut app = open_table("a,b\n1,2\n");
    let (_, text) = app.active_text().expect("the tab has text");
    let span = crate::configure::csv_cells::field_span(&text, 1, 1, b',').expect("the cell");
    let written = crate::configure::csv_cells::encode_field("x,y", b',');
    app.edit_span(span, &written);
    let (_, after) = app.active_text().expect("the tab still has text");
    assert_eq!(after, "a,b\n1,\"x,y\"\n");
}

#[test]
fn a_table_says_it_is_a_table_not_a_line_and_column() {
    // `--cmd status` used to answer "1:1 · 3 行" for a table: a caret position the screen does
    // not have. The page name is the honest answer, and `--cmd view` needs it too.
    let app = open_table("a,b\n1,2\n");
    assert_eq!(app.page_name(), "表格");
    assert_eq!(app.position_text(), "表格");
}
