use super::*;
use crate::lsp::client::DocumentSync;
use std::time::Instant;

#[test]
fn signature_help_waits_for_the_matching_change_to_be_sent() {
    let mut sync = DocumentSync {
        version: 4,
        hash: 23,
        sent_text: String::new(),
        clean: true,
        last_change: Instant::now(),
    };
    assert!(signature_synced(Some(&sync), 23));
    assert!(!signature_synced(Some(&sync), 22), "the document moved on");
    assert!(!signature_synced(None, 23), "no open document means no help");
    sync.clean = false;
    assert!(!signature_synced(Some(&sync), 23), "a pending change is not on the server");
}
