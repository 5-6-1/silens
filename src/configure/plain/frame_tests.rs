use super::*;
use crate::app::view::view_snapshot::Snapshot;
use crate::app::view::wrap::Metrics;
use crate::app::view::wrap_hold::Phase;
use crate::app::view::wrap_map::WrapMap;
use silens::types::document::TextData;

fn text(source: &str) -> TextData {
    TextData { text: source.to_string(), ..TextData::default() }
}

fn model(source: &str) -> TabState {
    let mut state = TabState::default();
    super::super::model::prepare_model(&mut state, &text(source), None, false);
    state
}

#[test]
fn a_frame_begin_builds_the_model_and_places_a_revealed_byte() {
    let mut state = TabState::default();
    state.view.reveal = Some(5);
    state.view.edit_pending = true;
    state.view.cached_dark = !crate::theme::snapshot_is_dark();
    let window = text("alpha\nbeta\ngamma\n");
    let ctx = egui::Context::default();
    let mut rows_before = 0;
    crate::test_frame::run(&ctx, egui::RawInput::default(), |ui| {
        rows_before = begin(
            ui,
            &mut state,
            FrameStart {
                text: &window,
                path: None,
                read_only: false,
                wrap_on: false,
                key_mode: crate::settings::KeyMode::Normal,
                editable: true,
                overlay: None,
                lsp_completion: false,
            },
        );
    });
    assert_eq!(rows_before, 4);
    let doc = state.edit.editor.as_ref().expect("the model");
    assert_eq!(doc.text(), "alpha\nbeta\ngamma\n");
    assert_eq!(doc.caret(), 5, "the revealed byte lands on the rebuilt model");
    assert_eq!(state.view.followed_caret, usize::MAX, "the follow looks again");
    assert!(state.view.reveal.is_none(), "a reveal is taken once");
    assert!(!state.view.edit_pending);
    assert_eq!(state.view.cached_dark, crate::theme::snapshot_is_dark());
}

#[test]
fn a_frame_outcome_is_settled_into_the_tab_state() {
    let mut state = model("one\ntwo\n");
    let rows_before = state.edit.editor.as_ref().expect("a model").line_count();
    state
        .edit
        .editor
        .as_mut()
        .expect("a model")
        .commit_current(&[crate::text_edit::TextEdit::new(3, 3, "!")])
        .expect("the insertion is valid");
    let snapshot = Snapshot { row_h: 16.0, mode: "edit", ..Snapshot::default() };
    let outcome = ViewOutcome::new(
        true,
        24.0,
        2.5,
        None,
        None,
        Phase::Building { measured: 1, rows: 2 },
        None,
        Some(egui::pos2(10.0, 20.0)),
        None,
        snapshot,
    );
    let mut outcome = Some(outcome);
    let mut next_gen = 41;
    let ctx = egui::Context::default();
    let mut settled = None;
    crate::test_frame::run(&ctx, egui::RawInput::default(), |ui| {
        settled = Some(settle(
            ui,
            &mut state,
            None,
            false,
            rows_before,
            &mut next_gen,
            outcome.take().expect("one frame"),
        ));
    });
    let settled = settled.expect("the frame ran");
    assert_eq!(state.view.edit_offset, 24.0);
    assert_eq!(state.view.x_offset, 2.5);
    assert_eq!(state.view.wrap_phase, Phase::Building { measured: 1, rows: 2 });
    assert!(state.edit.dirty);
    assert_eq!(next_gen, 42);
    assert_eq!(state.edit.generation, 42);
    assert_eq!(settled.caret_anchor, Some(egui::pos2(10.0, 20.0)));
    assert!(settled.menu.is_none());
    assert!(settled.long_row.is_none());
    assert!(state.view.report.json().contains("\"row_h\":16"));
}

#[test]
fn a_long_row_drops_the_wrap_index_before_the_shell_is_told() {
    let mut state = model("one\ntwo\nthree\n");
    let rows_before = state.edit.editor.as_ref().expect("a model").line_count();
    state.view.wrap_cache = Some(WrapMap::new(60.0, Metrics::estimate(13.0), 3));
    let outcome = ViewOutcome::new(
        false,
        0.0,
        0.0,
        None,
        None,
        Phase::Idle,
        Some(2),
        None,
        None,
        Snapshot::default(),
    );
    let mut outcome = Some(outcome);
    let mut next_gen = 7;
    let ctx = egui::Context::default();
    let mut settled = None;
    crate::test_frame::run(&ctx, egui::RawInput::default(), |ui| {
        settled = Some(settle(
            ui,
            &mut state,
            None,
            false,
            rows_before,
            &mut next_gen,
            outcome.take().expect("one frame"),
        ));
    });
    let settled = settled.expect("the frame ran");
    assert_eq!(settled.long_row, Some(2));
    assert!(state.view.wrap_cache.is_none());
    assert_eq!(next_gen, 7);
    assert!(!state.edit.dirty);
}
