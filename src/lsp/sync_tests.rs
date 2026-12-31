use super::super::completion;
use super::super::hover::{HoverKey, PointerHover};
use super::super::popup::Popup;
use super::super::semantic::{self, SemanticRole};
use super::*;
use crate::lsp::LspSession;
use crate::lsp::client::Client;

#[cfg(windows)]
const IDLE_TEST_COMMAND: &str = "cmd /C more";
#[cfg(not(windows))]
const IDLE_TEST_COMMAND: &str = "cat";

#[test]
fn an_initialized_client_without_documents_is_released() {
    let mut host = LspHost::default();
    let mut client =
        Client::spawn(std::env::temp_dir().as_path(), "test", IDLE_TEST_COMMAND).expect("helper");
    client.initialized = true;
    host.clients.push(client);

    assert!(host.release_idle_client(0));
    assert!(host.clients.is_empty());
}

#[test]
fn an_uninitialized_client_is_not_released_as_idle() {
    let mut host = LspHost::default();
    let client =
        Client::spawn(std::env::temp_dir().as_path(), "test", IDLE_TEST_COMMAND).expect("helper");
    host.clients.push(client);

    assert!(!host.release_idle_client(0));
    assert_eq!(host.clients.len(), 1);
}

#[test]
fn releasing_a_closed_document_drops_its_language_state_and_keeps_other_files() {
    let path = PathBuf::from("C:/work/demo/src/main.rs");
    let other = PathBuf::from("C:/work/demo/src/lib.rs");
    let mut host = LspHost::default();
    let mut session = LspSession::default();
    host.diagnostics.insert(path.clone(), Vec::new());
    host.inlay.insert(path.clone(), Vec::new());
    host.inlay_at.insert(path.clone(), 1);
    host.on_type_at.insert(path.clone(), 7);
    host.semantic.insert(path.clone(), semantic::test_overlay(&[(0, 3, SemanticRole::Keyword)]));
    host.diagnostics.insert(other.clone(), Vec::new());
    host.inlay.insert(other.clone(), Vec::new());
    session.popup = Some(Popup::locations(Vec::new(), path.clone(), "textDocument/references"));
    session.hover_active = Some(HoverKey { path: path.clone(), hash: 1, start: 0, end: 2 });
    session.hover_card = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(10.0, 10.0)));
    host.pointer_hover = Some(PointerHover { byte: 0, screen: egui::Pos2::ZERO });
    completion::remember(&mut session, 0, 41, &path, 3, 99, false);

    host.release_document(&path);
    let forget_paths = std::mem::take(&mut host.forget_paths);
    assert_eq!(forget_paths, vec![path.clone()]);
    for forget in &forget_paths {
        session.forget_path(forget);
    }

    assert!(!host.diagnostics.contains_key(&path));
    assert!(!host.inlay.contains_key(&path));
    assert!(!host.inlay_at.contains_key(&path));
    assert!(!host.on_type_at.contains_key(&path));
    assert!(!host.semantic.contains_key(&path));
    assert!(session.popup.is_none());
    assert!(session.hover_active.is_none());
    assert!(session.hover_card.is_none());
    assert!(host.pointer_hover.is_none());
    assert!(session.completion_request.is_none());
    assert!(host.diagnostics.contains_key(&other));
    assert!(host.inlay.contains_key(&other));
}

#[test]
fn leases_are_reference_counted_until_the_last_instance_returns_one() {
    let mut host = LspHost::default();
    let path = PathBuf::from("C:/work/demo/src/main.rs");
    host.lease_document(path.clone());
    host.lease_document(path.clone());
    assert_eq!(host.leases.get(&path), Some(&2));

    host.return_lease(&path);
    assert_eq!(host.leases.get(&path), Some(&1));
    host.return_lease(&path);
    assert!(!host.leases.contains_key(&path));
}
