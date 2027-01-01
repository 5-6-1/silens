//! Completion filtering keeps the typed prefix in the editor and in the server's item range.

use super::*;
use crate::app::ui::lsp as ui;

#[test]
fn completion_typing_narrows_the_list_without_swallowing_the_character() {
    let mut list =
        popup(PopupKind::Completion, vec![item("alpha"), item("aria"), item("beta"), item("Br")]);
    assert_eq!(drive(&mut list, vec![key(egui::Key::ArrowDown)]), ui::PopupOutcome::Swallow);
    assert_eq!(list.as_ref().map(|p| p.selected), Some(1));

    let ctx = egui::Context::default();
    let typed = egui::Event::Text("a".to_owned());
    let mut outcome = None;
    let mut left = Vec::new();
    let mut output =
        ctx.run_ui(egui::RawInput { events: vec![typed], ..Default::default() }, |_| {
            let input = crate::configure::input_facts::InputFacts::capture(&ctx);
            outcome = Some(ui::popup_action(&mut list, &input, None));
            left = ctx.input(|i| i.events.clone());
        });
    output.textures_delta.clear();
    assert_eq!(outcome, Some(ui::PopupOutcome::PassThrough));
    assert!(left.iter().any(|event| matches!(event, egui::Event::Text(text) if text == "a")));
    let shown = list.as_ref().unwrap();
    assert_eq!(shown.query, "a");
    assert_eq!(shown.selected, 0, "narrowing starts again at the first match");
    assert_eq!(shown.items.iter().map(|item| &item.label).collect::<Vec<_>>(), ["alpha", "aria"]);

    assert_eq!(
        drive(&mut list, vec![egui::Event::Text("r".to_owned())]),
        ui::PopupOutcome::PassThrough
    );
    assert_eq!(list.as_ref().unwrap().items.iter().map(|i| &i.label).collect::<Vec<_>>(), ["aria"]);
    assert_eq!(drive(&mut list, vec![key(egui::Key::Backspace)]), ui::PopupOutcome::PassThrough);
    let shown = list.as_ref().unwrap();
    assert_eq!(shown.query, "a");
    assert_eq!(shown.items.iter().map(|item| &item.label).collect::<Vec<_>>(), ["alpha", "aria"]);

    let mut cased =
        popup(PopupKind::Completion, vec![item("alpha"), item("aria"), item("beta"), item("Br")]);
    assert_eq!(
        drive(&mut cased, vec![egui::Event::Text("b".to_owned())]),
        ui::PopupOutcome::PassThrough
    );
    assert_eq!(cased.as_ref().unwrap().items.len(), 2, "matching ignores ASCII case");
}

#[test]
fn erasing_a_completion_prefix_widens_it_and_removing_the_last_match_dismisses() {
    let mut list = popup(PopupKind::Completion, vec![item("alpha"), item("aria"), item("beta")]);
    assert_eq!(
        drive(&mut list, vec![egui::Event::Text("bet".to_owned())]),
        ui::PopupOutcome::PassThrough
    );
    assert_eq!(list.as_ref().unwrap().items.iter().map(|i| &i.label).collect::<Vec<_>>(), ["beta"]);
    assert_eq!(drive(&mut list, vec![key(egui::Key::Backspace)]), ui::PopupOutcome::PassThrough);
    assert_eq!(list.as_ref().unwrap().query, "be");
    assert_eq!(list.as_ref().unwrap().items.iter().map(|i| &i.label).collect::<Vec<_>>(), ["beta"]);
    assert_eq!(
        drive(&mut list, vec![egui::Event::Text("t".to_owned())]),
        ui::PopupOutcome::PassThrough
    );
    assert_eq!(
        drive(&mut list, vec![egui::Event::Text("z".to_owned())]),
        ui::PopupOutcome::PassThrough
    );
    assert!(
        list.is_none(),
        "no matching candidate closes the list while the text still reaches the editor"
    );

    let mut empty = popup(PopupKind::Completion, vec![item("alpha")]);
    assert_eq!(drive(&mut empty, vec![key(egui::Key::Backspace)]), ui::PopupOutcome::PassThrough);
    assert!(empty.is_none(), "Backspace with nothing to erase dismisses the completion list");
}

#[test]
fn every_text_event_in_one_frame_narrows_completion() {
    let mut list = popup(PopupKind::Completion, vec![item("beta"), item("beam"), item("alpha")]);
    let ctx = egui::Context::default();
    let events = vec![
        egui::Event::Text("b".to_owned()),
        egui::Event::Text("e".to_owned()),
        egui::Event::Text("a".to_owned()),
    ];
    let mut outcome = None;
    let mut output = ctx.run_ui(egui::RawInput { events, ..Default::default() }, |_| {
        let input = crate::configure::input_facts::InputFacts::capture(&ctx);
        outcome = Some(ui::popup_action(&mut list, &input, None));
    });
    output.textures_delta.clear();
    assert_eq!(outcome, Some(ui::PopupOutcome::PassThrough));
    let shown = list.as_ref().unwrap();
    assert_eq!(shown.query, "bea");
    assert_eq!(shown.items.iter().map(|item| item.label.as_str()).collect::<Vec<_>>(), ["beam"]);
}

#[test]
fn accepting_a_filtered_completion_uses_the_only_visible_match() {
    let mut list = popup(PopupKind::Completion, vec![item("alpha"), item("aria"), item("beta")]);
    assert_eq!(
        drive(&mut list, vec![egui::Event::Text("b".to_owned())]),
        ui::PopupOutcome::PassThrough
    );
    assert_eq!(list.as_ref().unwrap().items.iter().map(|i| &i.label).collect::<Vec<_>>(), ["beta"]);
    assert_eq!(drive(&mut list, vec![key(egui::Key::Enter)]), ui::PopupOutcome::Activate(0));
}

#[test]
fn completion_filter_ranges_follow_characters_typed_and_erased_in_the_editor() {
    let mut items = vec![item("print"), item("println"), item("push")];
    for item in &mut items {
        item.range = Some((10, 12));
    }
    let mut list = Some(Popup::completion(items, PathBuf::from("main.rs"), "pr".to_owned(), false));
    assert_eq!(list.as_ref().unwrap().items.len(), 3, "the server list opens as returned");

    assert_eq!(
        drive(&mut list, vec![egui::Event::Text("i".to_owned())]),
        ui::PopupOutcome::PassThrough
    );
    let shown = list.as_ref().unwrap();
    assert_eq!(shown.query, "pri");
    assert_eq!(shown.items.len(), 2);
    assert!(shown.items.iter().all(|item| item.range == Some((10, 13))));

    assert_eq!(drive(&mut list, vec![key(egui::Key::Backspace)]), ui::PopupOutcome::PassThrough);
    let shown = list.as_ref().unwrap();
    assert_eq!(shown.query, "pr");
    assert_eq!(shown.items.len(), 2);
    assert!(shown.items.iter().all(|item| item.range == Some((10, 12))));

    assert_eq!(drive(&mut list, vec![key(egui::Key::Backspace)]), ui::PopupOutcome::PassThrough);
    let shown = list.as_ref().unwrap();
    assert_eq!(shown.query, "p");
    assert_eq!(shown.items.len(), 3);
    assert!(shown.items.iter().all(|item| item.range == Some((10, 11))));

    assert_eq!(drive(&mut list, vec![key(egui::Key::Backspace)]), ui::PopupOutcome::PassThrough);
    let shown = list.as_ref().unwrap();
    assert!(shown.query.is_empty());
    assert!(
        shown.items.iter().all(|item| item.range == Some((10, 10))),
        "the range is empty at the original word start"
    );

    assert_eq!(drive(&mut list, vec![key(egui::Key::Backspace)]), ui::PopupOutcome::PassThrough);
    assert!(list.is_none());
}

#[test]
fn non_filtering_keys_dismiss_a_completion_and_reach_the_editor() {
    for event in [
        egui::Event::Paste("text".to_owned()),
        egui::Event::Text(" ".to_owned()),
        egui::Event::Text("(".to_owned()),
        key(egui::Key::ArrowLeft),
        key(egui::Key::Home),
    ] {
        let mut list = popup(PopupKind::Completion, vec![item("alpha"), item("beta")]);
        assert_eq!(drive(&mut list, vec![event]), ui::PopupOutcome::PassThrough);
        assert!(list.is_none(), "non-identifier input dismisses the completion list");
    }
    let mut list = popup(PopupKind::Completion, vec![item("alpha")]);
    assert_eq!(drive(&mut list, vec![key(egui::Key::Delete)]), ui::PopupOutcome::PassThrough);
    assert!(list.is_none());
}

fn snapshot(path: &str, text: &str, caret: usize, hash: u64) -> completion::Snapshot {
    completion::Snapshot { path: PathBuf::from(path), hash, caret, len: text.len() }
}

#[test]
fn typing_starts_completion_only_for_inserted_identifiers_or_advertised_triggers() {
    let triggers = vec![".".to_owned(), "(".to_owned()];
    let base = "fn main() {\n    ac.";
    let before = snapshot("main.rs", base, base.len(), 1);
    for ch in ['d', '_', '7', '中'] {
        let next = format!("{base}{ch}");
        let after = snapshot("main.rs", &next, next.len(), 2);
        assert_eq!(completion::inserted_char(&before, &after, &next, &triggers), Some(ch));
    }
    for ch in ['.', '('] {
        let next = format!("{base}{ch}");
        let after = snapshot("main.rs", &next, next.len(), 2);
        assert_eq!(completion::inserted_char(&before, &after, &next, &triggers), Some(ch));
    }
    let next = format!("{base}!");
    let after = snapshot("main.rs", &next, next.len(), 2);
    assert_eq!(completion::inserted_char(&before, &after, &next, &triggers), None);
    assert_eq!(
        completion::inserted_char(&before, &before, base, &triggers),
        None,
        "moving the caret without adding text does not open a list"
    );
    let erased = "fn main() {\n    ac";
    let after = snapshot("main.rs", erased, erased.len(), 2);
    assert_eq!(completion::inserted_char(&before, &after, erased, &triggers), None);
}

#[test]
fn advertised_trigger_characters_use_the_trigger_context() {
    let triggers = vec![".".to_owned(), "(".to_owned()];
    assert_eq!(
        completion::trigger_for('.', &triggers),
        serde_json::json!({"triggerKind": 2, "triggerCharacter": "."})
    );
    assert_eq!(completion::trigger_for('d', &triggers), serde_json::json!({"triggerKind": 1}));
    assert_eq!(
        completion::trigger_for('.', &[]),
        serde_json::json!({"triggerKind": 1}),
        "a server that did not advertise a trigger character gets an ordinary invocation"
    );
}

#[test]
fn only_the_newest_completion_request_can_answer() {
    let host = LspHost::default();
    let mut session = LspSession::default();
    let app = crate::App::new();
    let path = Path::new("main.rs");
    completion::remember(&mut session, 1, 7, path, 4, 42, true);
    assert!(completion::latest(&host, &mut session, &app, 0, 7).is_none());
    assert!(completion::latest(&host, &mut session, &app, 1, 8).is_none());
    assert!(
        session.completion_request.is_some(),
        "an older reply must not consume the newest token"
    );
    assert!(completion::latest(&host, &mut session, &app, 1, 7).is_none());
    assert!(session.completion_request.is_none(), "the matching reply consumes its token");
}

#[test]
fn automatic_completion_failures_are_silent_and_manual_transients_are_dropped() {
    let mut session = LspSession::default();
    let path = Path::new("main.rs");
    completion::remember(&mut session, 0, 3, path, 4, 42, true);
    assert!(completion::failed(&mut session, 0, 3, &serde_json::json!({"code": -32603})));
    assert!(session.completion_request.is_none());

    completion::remember(&mut session, 0, 4, path, 4, 42, false);
    assert!(completion::failed(&mut session, 0, 4, &serde_json::json!({"code": -32801})));
    assert!(session.completion_request.is_none());

    completion::remember(&mut session, 0, 5, path, 4, 42, false);
    assert!(!completion::failed(&mut session, 0, 5, &serde_json::json!({"code": -32603})));
    assert!(session.completion_request.is_none());
}

#[test]
fn a_configured_enabled_service_owns_completion_before_a_server_is_ready() {
    let rust = Path::new("C:/work/demo/src/main.rs");
    let root = Path::new("C:/work/demo");
    let mut host = LspHost::default();
    assert!(!host.owns_completion(Some(rust)), "off by default leaves the local list");
    host.config.enabled = true;
    assert!(host.clients.is_empty());
    assert!(
        host.owns_completion(Some(rust)),
        "ownership does not wait for an approved or ready server"
    );
    host.stop(root, "rust");
    assert!(host.owns_completion(Some(rust)), "stopping the server does not hand completion back");
    assert!(
        !host.owns_completion(Some(Path::new("C:/work/demo/notes.txt"))),
        "a language without a service keeps the local list"
    );
    assert!(!host.owns_completion(None), "unsaved buffers keep the local list");
    host.config.enabled = false;
    assert!(!host.owns_completion(Some(rust)), "turning the service off restores the local list");
}
