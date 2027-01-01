//! The language host is inert until the reader turns it on and approves a project.

use super::*;

#[test]
fn a_default_host_is_off_and_starts_nothing() {
    let host = LspHost::default();
    assert!(!host.config.enabled);
    assert!(host.clients.is_empty());
    assert!(host.config.approved.is_empty());
}

#[test]
fn choosing_a_custom_command_is_recorded_at_once() {
    let mut config = crate::lsp::config::Config::default();
    // The sheet decides whether to show its input from the stored servers, so the choice must
    // already be there on the next frame; no disk is touched here.
    assert_eq!(config.choose_custom_command("rust", "detected"), "rust-analyzer");
    assert_eq!(config.servers.get("rust").map(String::as_str), Some("rust-analyzer"));
    assert_eq!(config.choose_custom_command("text", "myserver --stdio"), "myserver --stdio");
    assert_eq!(config.servers.get("text").map(String::as_str), Some("myserver --stdio"));
    assert_eq!(config.command("rust").as_deref(), Some("rust-analyzer"));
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
