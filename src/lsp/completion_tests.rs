//! Completion filtering keeps the typed prefix in the editor and in the server's item range.

use super::*;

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
            outcome = Some(ui::popup_action(&mut list, &ctx));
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
        outcome = Some(ui::popup_action(&mut list, &ctx));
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
    let mut list = Some(Popup::completion(items, PathBuf::from("main.rs"), "pr".to_owned()));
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
