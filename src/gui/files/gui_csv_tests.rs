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
    app.edit_span(span, "9", crate::configure::EditRun::Alone);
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
    app.edit_span(span, &written, crate::configure::EditRun::Alone);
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

/// A table types with the ordinary key table even when the reader picked Helix.
///
/// The failure this guards: `key_mode` defaulted to `None`, so every page but Markdown followed the
/// setting — a Helix reader opening a `.csv` got `NOR` on the strip and a `d` that erased a cell
/// character they never saw, because the grid draws cells, not characters.
#[test]
fn a_table_types_with_the_ordinary_keys_whatever_the_setting_says() {
    let mut app = open_table("a,b\n1,2\n");
    app.settings.key_mode = crate::settings::KeyMode::Helix;
    assert_eq!(
        app.active_key_mode(),
        crate::settings::KeyMode::Normal,
        "the table's own answer wins over the setting"
    );
    // The strip follows the same answer, so it names no mode over a table.
    let ctx = egui::Context::default();
    app.ensure_instance();
    for _ in 0..3 {
        crate::test_frame::run(
            &ctx,
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(900.0, 600.0),
                )),
                ..Default::default()
            },
            |ui| app.frame_body(ui),
        );
    }
    assert!(
        !crate::app::helix_run::enabled(app.session().expect("session")),
        "the mode is off over a table"
    );
}

/// Under 默认 the same setting puts the mode back in charge, so the gate is the configuration's and
/// not a global refusal.
#[test]
fn the_plain_configuration_still_follows_the_helix_setting() {
    let mut app = open_table("a,b\n1,2\n");
    app.settings.key_mode = crate::settings::KeyMode::Helix;
    app.run(crate::app::control::op::Op::Config("默认".to_owned()));
    assert_eq!(
        app.active_key_mode(),
        crate::settings::KeyMode::Helix,
        "plain text is the surface the mode was written for"
    );
}

fn csv_frame(
    ctx: &egui::Context, app: &mut crate::App, time: f64, events: Vec<egui::Event>,
) -> egui::FullOutput {
    crate::test_frame::run(
        ctx,
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1100.0, 720.0),
            )),
            time: Some(time),
            events,
            ..Default::default()
        },
        |ui| app.frame_body(ui),
    )
}

fn painted_cell(out: &egui::FullOutput, text: &str) -> egui::Pos2 {
    out.shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(drawn) if drawn.galley.text() == text => Some(drawn.pos),
            _ => None,
        })
        .unwrap_or_else(|| panic!("nothing painted the cell {text:?}"))
}

fn button_at(at: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    }
}

fn key_event(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Default::default(),
    }
}

/// A real double click opens the cell, typing replaces its value, and Enter commits the CSV.
#[test]
fn double_clicking_a_cell_types_and_commits_through_the_pointer_path() {
    let ctx = egui::Context::default();
    let mut app = open_table("a,b\n1,2\n");
    let mut settled = csv_frame(&ctx, &mut app, 0.0, vec![]);
    for frame in 1..5 {
        settled = csv_frame(&ctx, &mut app, f64::from(frame) * 0.02, vec![]);
    }
    let at = painted_cell(&settled, "2") + egui::vec2(2.0, 1.0);
    let _ = csv_frame(&ctx, &mut app, 0.10, vec![egui::Event::PointerMoved(at)]);
    let _ = csv_frame(&ctx, &mut app, 0.15, vec![button_at(at, true)]);
    let _ = csv_frame(&ctx, &mut app, 0.17, vec![button_at(at, false)]);
    let _ = csv_frame(&ctx, &mut app, 0.25, vec![button_at(at, true)]);
    let _ = csv_frame(&ctx, &mut app, 0.27, vec![button_at(at, false)]);
    let _ = csv_frame(&ctx, &mut app, 0.30, vec![]);
    let _ = csv_frame(
        &ctx,
        &mut app,
        0.36,
        vec![key_event(egui::Key::Backspace), egui::Event::Text("20".to_owned())],
    );
    let _ = csv_frame(&ctx, &mut app, 0.45, vec![key_event(egui::Key::Enter)]);
    let (_, text) = app.active_text().expect("the table has text");
    assert_eq!(text, "a,b\n1,20\n", "the cell editor's draft did not reach the document");
    assert!(app.state[0].edit.dirty, "a committed cell edit marks the tab modified");
}

/// Ten long columns are wider than the window. Each cell has to stay inside its own column
/// (truncating with an ellipsis) instead of painting its text over the next column's text.
#[test]
fn a_wide_table_keeps_every_cell_inside_its_own_column() {
    let headers: Vec<String> = (0..10).map(|index| format!("column_{index}_long_header")).collect();
    let row: Vec<String> = (0..10).map(|index| format!("value_{index}_that_is_long")).collect();
    let text = format!("{}\n{}\n", headers.join(","), row.join(","));
    let ctx = egui::Context::default();
    let mut app = open_table(&text);
    let mut out = csv_frame(&ctx, &mut app, 0.0, vec![]);
    for frame in 1..5 {
        out = csv_frame(&ctx, &mut app, f64::from(frame) * 0.02, vec![]);
    }
    let mut painted = 0;
    for clipped in &out.shapes {
        let egui::Shape::Text(drawn) = &clipped.shape else {
            continue;
        };
        let label = drawn.galley.text();
        if !(label.contains("long_header") || label.contains("that_is_long")) {
            continue;
        }
        painted += 1;
        let right = drawn.pos.x + drawn.galley.size().x;
        assert!(
            right <= clipped.clip_rect.right() + 0.5,
            "{label:?} paints to {right}, past its column edge {}",
            clipped.clip_rect.right()
        );
    }
    assert!(painted >= 10, "the long headers should have been painted: {painted}");
}
