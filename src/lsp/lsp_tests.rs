//! The language host is inert until the reader turns it on and approves a project.

use super::*;
use crate::app::ui::lsp as ui;
use crate::i18n::t;
use std::path::Path;

fn item(label: &str) -> PopupItem {
    PopupItem {
        label: label.to_owned(),
        detail: String::new(),
        insert: label.to_owned(),
        target: None,
        edit: None,
        resolve: None,
        command: None,
        range: None,
        ..Default::default()
    }
}

fn popup(kind: PopupKind, items: Vec<PopupItem>) -> Option<Popup> {
    let candidates = if matches!(kind, PopupKind::Completion) { items.clone() } else { Vec::new() };
    Some(Popup {
        kind,
        items,
        candidates,
        query: String::new(),
        text: String::new(),
        selected: 0,
        title: String::new(),
        automatic: false,
        origin: None,
    })
}

fn key(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

fn drive(popup: &mut Option<Popup>, events: Vec<egui::Event>) -> ui::PopupOutcome {
    let ctx = egui::Context::default();
    let mut outcome = None;
    let mut output = ctx.run_ui(egui::RawInput { events, ..Default::default() }, |_ui| {
        let input = crate::configure::input_facts::InputFacts::capture(&ctx);
        outcome = Some(ui::popup_action(popup, &input))
    });
    output.textures_delta.clear();
    outcome.expect("the frame ran")
}

#[test]
fn a_default_host_is_off_and_starts_nothing() {
    let host = LspHost::default();
    assert!(!host.config.enabled);
    assert!(host.clients.is_empty());
    assert!(host.config.approved.is_empty());
}

#[test]
fn stopping_a_server_is_remembered_and_suppresses_automatic_start() {
    let root = Path::new("C:/work/demo");
    let mut host = LspHost::default();
    host.config.enabled = true;
    host.config.approve(root, "rust", "rust-analyzer");
    assert!(host.auto_start_allowed(root, "rust", "rust-analyzer"));

    host.stop(root, "rust");
    assert!(host.is_stopped(root, "rust"));
    assert!(!host.auto_start_allowed(root, "rust", "rust-analyzer"));
    assert!(host.config.is_approved(root, "rust", "rust-analyzer"));

    host.disable();
    assert!(host.stopped.is_empty());
    assert!(!host.config.enabled);
}

#[test]
fn a_disabled_host_refuses_to_start_even_an_approved_project() {
    let root = Path::new("C:/work/demo");
    let mut host = LspHost::default();
    host.config.approve(root, "rust", "rust-analyzer");
    host.start(root, "rust", "rust-analyzer");
    assert!(host.clients.is_empty(), "the global switch must guard the start call itself");
    assert!(host.failed_starts.is_empty(), "being off is not a failed start");
    assert!(host.notice.is_none());
}

#[test]
fn only_warnings_count_as_warnings() {
    let path = PathBuf::from("C:/work/demo/src/main.rs");
    let mut host = LspHost::default();
    let diagnostic = |severity| Diagnostic {
        line: 0,
        column: 0,
        end_column: 1,
        severity,
        message: String::new(),
        source: String::new(),
        raw: None,
        end_line: 0,
        start_byte: 0,
        end_byte: 0,
        code: None,
        code_href: None,
        tags: 0,
        related: Vec::new(),
    };
    host.diagnostics
        .insert(path.clone(), vec![diagnostic(1), diagnostic(2), diagnostic(3), diagnostic(4)]);
    assert_eq!(host.counts(&path), (1, 1));
}

#[test]
fn diagnostics_must_match_the_sent_version_and_a_clean_buffer() {
    let mut sync = DocumentSync {
        version: 2,
        hash: 0,
        sent_text: String::new(),
        clean: true,
        last_change: Instant::now(),
    };
    assert!(events::describes_current(&sync, Some(2)));
    assert!(events::describes_current(&sync, None));
    assert!(!events::describes_current(&sync, Some(1)), "an old publish must be dropped");

    sync.clean = false;
    assert!(
        !events::describes_current(&sync, Some(2)),
        "an edit after sending version 2 makes its ranges stale"
    );
    assert!(!events::describes_current(&sync, None), "version-less stale ranges are unsafe too");
}

#[test]
fn pulled_diagnostics_need_a_full_report_for_the_same_clean_text() {
    let report =
        serde_json::json!({"kind": "full", "items": [{"message": "mismatch", "range": {}}]});
    assert_eq!(events::full_report(&report).unwrap().len(), 1);
    assert!(events::full_report(&serde_json::json!({"kind": "unchanged"})).is_none());
    assert!(events::full_report(&serde_json::json!({"items": []})).is_none());
    assert_eq!(events::full_report(&serde_json::json!({"kind": "full"})).unwrap().len(), 0);

    let mut sync = DocumentSync {
        version: 3,
        hash: 11,
        sent_text: String::new(),
        clean: true,
        last_change: Instant::now(),
    };
    assert!(events::pull_matches(&sync, Some(11)));
    assert!(!events::pull_matches(&sync, Some(10)), "an older pull is stale");
    assert!(!events::pull_matches(&sync, None));
    sync.clean = false;
    assert!(!events::pull_matches(&sync, Some(11)), "a dirty buffer cannot use pulled ranges");
}

#[test]
fn pulled_semantics_and_pushed_rustc_reports_keep_each_other() {
    let diagnostic = |source: &str| Diagnostic {
        line: 0,
        column: 0,
        end_column: 1,
        severity: 1,
        message: source.to_owned(),
        source: source.to_owned(),
        raw: None,
        end_line: 0,
        start_byte: 0,
        end_byte: 0,
        code: None,
        code_href: None,
        tags: 0,
        related: Vec::new(),
    };
    let pushed = vec![diagnostic("rustc"), diagnostic("rustc")];
    let pulled = vec![diagnostic("rust-analyzer")];

    let both = events::merge_reports(pushed.clone(), pulled.clone(), true);
    assert_eq!(both.len(), 3);
    assert_eq!(both.iter().filter(|d| d.source == "rustc").count(), 2);
    assert_eq!(both.iter().filter(|d| d.source == "rust-analyzer").count(), 1);

    let after_fresh_push = events::merge_reports(both.clone(), pushed, false);
    assert_eq!(after_fresh_push.len(), 3, "a new rustc report must not erase semantics");
    let after_fresh_pull = events::merge_reports(both, pulled, true);
    assert_eq!(after_fresh_pull.len(), 3, "a new semantic report must not erase rustc warnings");
}

#[test]
fn popup_navigation_and_acceptance_are_consumed() {
    let mut list = popup(PopupKind::Completion, vec![item("a"), item("b"), item("c")]);
    assert_eq!(drive(&mut list, vec![key(egui::Key::ArrowDown)]), ui::PopupOutcome::Swallow);
    assert_eq!(list.as_ref().map(|p| p.selected), Some(1));
    assert_eq!(drive(&mut list, vec![key(egui::Key::PageDown)]), ui::PopupOutcome::Swallow);
    assert_eq!(list.as_ref().map(|p| p.selected), Some(2));
    assert_eq!(drive(&mut list, vec![key(egui::Key::ArrowUp)]), ui::PopupOutcome::Swallow);
    assert_eq!(list.as_ref().map(|p| p.selected), Some(1));
    assert_eq!(drive(&mut list, vec![key(egui::Key::Enter)]), ui::PopupOutcome::Activate(1));
}

#[test]
fn popup_handled_keys_are_removed_before_the_editor_sees_them() {
    for (event, expected) in [
        (key(egui::Key::ArrowDown), ui::PopupOutcome::Swallow),
        (key(egui::Key::Enter), ui::PopupOutcome::Activate(0)),
        (key(egui::Key::Tab), ui::PopupOutcome::Activate(0)),
        (key(egui::Key::Escape), ui::PopupOutcome::Swallow),
    ] {
        let ctx = egui::Context::default();
        let mut list = popup(PopupKind::Completion, vec![item("a"), item("b")]);
        let mut outcome = None;
        let mut left = Vec::new();
        let mut output =
            ctx.run_ui(egui::RawInput { events: vec![event], ..Default::default() }, |_| {
                let input = crate::configure::input_facts::InputFacts::capture(&ctx);
                outcome = Some(ui::popup_action(&mut list, &input));
                left = ctx.input(|i| i.events.clone());
            });
        output.textures_delta.clear();
        assert_eq!(outcome, Some(expected));
        assert!(left.is_empty(), "a handled popup key must not reach the editor");
    }
}

#[test]
fn hover_and_escape_dismiss_without_swallowing_typed_input() {
    let mut hover = popup(PopupKind::Hover, Vec::new());
    hover.as_mut().unwrap().text = "String".to_owned();
    assert_eq!(
        drive(&mut hover, vec![egui::Event::Text("a".to_owned())]),
        ui::PopupOutcome::PassThrough
    );
    assert!(hover.is_none());

    let mut list = popup(PopupKind::Completion, vec![item("a")]);
    assert_eq!(drive(&mut list, vec![key(egui::Key::Escape)]), ui::PopupOutcome::Swallow);
    assert!(list.is_none());
}

#[test]
fn shortcuts_dismiss_a_popup_and_still_reach_the_editor() {
    let shortcut = egui::Event::Key {
        key: egui::Key::Z,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::COMMAND,
    };
    let mut list = popup(PopupKind::Completion, vec![item("alpha")]);
    assert_eq!(drive(&mut list, vec![shortcut.clone()]), ui::PopupOutcome::PassThrough);
    assert!(list.is_none());

    let mut hover = popup(PopupKind::Hover, Vec::new());
    assert_eq!(drive(&mut hover, vec![shortcut]), ui::PopupOutcome::PassThrough);
    assert!(hover.is_none());
}

#[test]
fn the_services_entry_waits_for_approval_then_reports_a_stop() {
    let root = Path::new("C:/work/demo");
    let path = root.join("main.rs");
    let mut host = LspHost::default();
    assert!(status_view(&host, Some(&path)).is_none());
    host.config.enabled = true;
    let waiting = status_view(&host, Some(&path)).unwrap();
    assert_eq!(waiting.label, format!("rust · {}", t("lsp-status-needs-approval")));
    assert_eq!(waiting.tone, StatusTone::Active);

    host.config.approve(root, "rust", "rust-analyzer");
    let approved = status_view(&host, Some(&path)).unwrap();
    assert_eq!(approved.label, format!("rust · {}", t("lsp-status-starting")));

    host.stop(root, "rust");
    let stopped = status_view(&host, Some(&path)).unwrap();
    assert_eq!(stopped.label, format!("rust · {}", t("lsp-status-stopped")));
    assert_eq!(stopped.tone, StatusTone::Quiet);
}

#[test]
fn the_editors_own_focus_does_not_swallow_language_shortcuts() {
    let ctx = egui::Context::default();
    let mut app = crate::gui::harness::app_with("text");
    let facts = || crate::configure::input_facts::InputFacts::capture(&ctx);
    assert!(ui::shortcuts_allowed(&app, &facts()));

    // The plain editor is an interactive egui widget and asks for focus on click, but it is not a
    // text field: F12 and Ctrl+K must still reach the language layer.
    ctx.memory_mut(|memory| memory.request_focus(egui::Id::unique("plain-editor")));
    assert!(ctx.egui_wants_keyboard_input());
    assert!(!ctx.text_edit_focused());
    assert!(
        ui::shortcuts_allowed(&app, &facts()),
        "focus on the document itself must not block language shortcuts"
    );

    app.lsp.panel_open = true;
    assert!(
        ui::shortcuts_allowed(&app, &facts()),
        "the read-only language panel must not send language shortcuts to the editor"
    );
    app.lsp.panel_open = false;
    app.settings_page.open = true;
    assert!(!ui::shortcuts_allowed(&app, &facts()), "another page owns the keyboard");
}

#[test]
fn ctrl_k_with_the_language_panel_open_is_a_hover_and_never_edits_the_document() {
    let ctx = egui::Context::default();
    let mut app = crate::gui::harness::app_with("let value = 1;\n");
    app.ensure_instance();
    app.lsp.panel_open = true;
    let before = app.state[app.active].edit.editor.as_ref().unwrap().text().into_owned();
    let hover = egui::Event::Key {
        key: egui::Key::K,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::COMMAND,
    };
    let mut left = Vec::new();
    let input = egui::RawInput {
        events: vec![egui::Event::ModifiersChanged(egui::Modifiers::COMMAND), hover],
        ..Default::default()
    };
    let mut output = ctx.run_ui(input, |_| {
        let input = crate::configure::input_facts::InputFacts::capture(&ctx);
        ui::handle_keys(&mut app, &ctx, &input);
        left = ctx.input(|input| input.events.clone());
    });
    output.textures_delta.clear();
    let still_has_k = left
        .iter()
        .any(|event| matches!(event, egui::Event::Key { key: egui::Key::K, pressed: true, .. }));
    assert!(!still_has_k, "Ctrl+K belongs to the language layer while the panel is open");
    assert!(app.lsp.panel_open, "asking for a hover does not dismiss the services panel");
    let after = app.state[app.active].edit.editor.as_ref().unwrap().text().into_owned();
    assert_eq!(after, before, "Ctrl+K must not fall through to Helix's insert-mode kill binding");
}

#[path = "completion_tests.rs"]
mod completion_tests;
