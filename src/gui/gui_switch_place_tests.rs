//! Does a configuration switch land where the reader was?
//!
//! The promise is old and written down (`docs/invariants.md` §11: `keep_caret` holds the
//! *visible* position, so a switch keeps the reader's place). What this probe asks is the part
//! the reader actually sees: after the model is rebuilt under new rules, is line 300 still on
//! the screen, or does the page fall back to line 1 while the status line keeps saying 300:1?

use super::gui_caret_tests::{app_with, frame};

/// 400 numbered lines, so a viewport that fell back to the top is obvious.
fn long_text() -> String {
    (0..400).map(|n| format!("line {n}\n")).collect()
}

/// The 0-based rows the last frame drew, read from the frame's own snapshot.
fn drawn_rows(ctx: &egui::Context) -> Vec<usize> {
    let text = crate::app::view_snapshot::json(ctx);
    let mut rows = Vec::new();
    for line in text.lines().filter(|line| line.starts_with('{')) {
        let Ok(value) = serde_json::from_str::<serde_json::Value>(line.trim_end_matches(','))
        else {
            continue;
        };
        if let Some(visual) = value.get("visual").and_then(|v| v.as_u64()) {
            rows.push(visual as usize);
        }
    }
    rows
}

#[test]
fn a_jump_to_a_far_line_puts_that_line_on_the_screen() {
    let mut app = app_with(&long_text());
    let ctx = egui::Context::default();
    frame(&ctx, &mut app, Vec::new());
    app.jump_to_line(300);
    // One frame applies the move, the next one is the state the reader looks at.
    frame(&ctx, &mut app, Vec::new());
    frame(&ctx, &mut app, Vec::new());
    let rows = drawn_rows(&ctx);
    assert!(
        rows.iter().any(|row| (290..=310).contains(row)),
        "line 300 should be on the screen after a jump, and the rows were {rows:?}"
    );
}

#[test]
fn a_switch_keeps_the_line_the_reader_was_on() {
    let mut app = app_with(&long_text());
    let ctx = egui::Context::default();
    frame(&ctx, &mut app, Vec::new());
    app.jump_to_line(300);
    frame(&ctx, &mut app, Vec::new());
    frame(&ctx, &mut app, Vec::new());

    let markdown = crate::configure::by_name("Markdown").expect("a markdown configuration");
    app.switch_config(markdown);
    for _ in 0..3 {
        frame(&ctx, &mut app, Vec::new());
    }
    let rows = drawn_rows(&ctx);
    assert!(
        rows.iter().any(|row| (290..=310).contains(row)),
        "a switch must not move the reader, and the rows were {rows:?}"
    );
}

/// The same place, the other way round: a page that keeps its own scroll must not drop the
/// reader at the top when they come back to plain text.
#[test]
fn coming_back_from_a_page_lands_on_the_same_line() {
    let mut app = app_with(&long_text());
    let ctx = egui::Context::default();
    frame(&ctx, &mut app, Vec::new());
    let markdown = crate::configure::by_name("Markdown").expect("a markdown configuration");
    app.switch_config(markdown);
    for _ in 0..3 {
        frame(&ctx, &mut app, Vec::new());
    }
    app.jump_to_line(300);
    for _ in 0..3 {
        frame(&ctx, &mut app, Vec::new());
    }

    let plain = crate::configure::by_name("默认").expect("the plain configuration");
    app.switch_config(plain);

    for _ in 0..4 {
        frame(&ctx, &mut app, Vec::new());
    }
    let rows = drawn_rows(&ctx);
    assert!(
        rows.iter().any(|row| (290..=310).contains(row)),
        "coming back to plain text must keep line 300 on the screen, and the rows were {rows:?}"
    );
}
