//! Pointer hover is opportunistic: only word glyphs count, and late answers are matched to the
//! word and revision they were asked for.

use super::*;
use crate::lsp::LspSession;
use crate::lsp::Popup;
use crate::lsp::transport::{HoverOrigin, Pending};
use std::collections::HashMap;
use std::time::Instant;

#[test]
fn whitespace_and_punctuation_have_no_hover_word() {
    let text = "foo::bar + 1";
    assert_eq!(word_char_at(text, 0), Some(0));
    assert_eq!(
        word_char_at(text, 3),
        Some(2),
        "the right half of the letter before a colon is still part of the word"
    );
    assert_eq!(word_char_at(text, 4), None, "a colon is not a word character");
    assert_eq!(word_char_at(text, 5), Some(5));
    assert_eq!(word_char_at(text, 8), Some(7), "right half of the last letter");
    assert_eq!(word_char_at(text, 9), None, "the operator after the space is inert");
    assert_eq!(word_at(text, 2), Some((0, 3)));
    assert_eq!(word_at(text, 3), Some((0, 3)));
    assert_eq!(word_at(text, 4), None);
    assert_eq!(word_at(text, 6), Some((5, 8)));
}

#[test]
fn utf8_word_bounds_are_byte_offsets() {
    let text = "let 变量_2 = 3;";
    assert_eq!(word_char_at(text, 1), Some(1), "ASCII letters are single-byte characters");
    assert_eq!(word_char_at(text, 5), None, "a byte inside a character is never a hit");
    assert_eq!(word_char_at(text, 6), None);
    assert_eq!(word_char_at(text, 3), Some(2), "right edge of the keyword before the space");
    assert_eq!(word_char_at(text, 4), Some(4), "first byte of 变");
    assert_eq!(word_char_at(text, 7), Some(7), "first byte of 量");
    assert_eq!(word_at(text, 9), None, "inside 量's three-byte encoding");
    assert_eq!(word_at(text, 10), Some((4, 12)));
    assert_eq!(word_at(text, 11), Some((4, 12)));
    assert_eq!(word_char_at(text, 12), Some(11), "right half of the last letter");
    assert_eq!(word_char_at(text, 13), None, "the equals sign after the space");
}

fn pending(start: usize, hash: u64, path: &str) -> Pending {
    Pending {
        method: "textDocument/hover".to_owned(),
        path: PathBuf::from(path),
        sent: Instant::now(),
        versions: HashMap::new(),
        hash: Some(hash),
        hover: Some(HoverOrigin::Pointer { start }),
        format_range: None,
        pointer: false,
        owner: None,
    }
}

fn tracked(start: usize, hash: u64) -> (LspSession, HoverKey) {
    let key =
        HoverKey { path: PathBuf::from("C:/work/demo/src/main.rs"), hash, start, end: start + 3 };
    let host = LspSession {
        hover_track: Some(HoverTrack {
            key: key.clone(),
            screen: egui::pos2(120.0, 80.0),
            since: Instant::now(),
            requested: true,
        }),
        ..LspSession::default()
    };
    (host, key)
}

#[test]
fn a_pointer_answer_is_shown_only_for_the_word_and_revision_under_the_mouse() {
    let (mut host, key) = tracked(10, 42);
    let wanted = pending(10, 42, "C:/work/demo/src/main.rs");
    assert_eq!(host.pointer_hover_wanted(&wanted), Some(key.clone()));
    assert!(host.show_pointer_hover(&wanted));
    assert_eq!(host.hover_active.as_ref(), Some(&key));
    assert_eq!(host.hover_anchor, Some(egui::pos2(120.0, 80.0)));

    assert!(host.pointer_hover_wanted(&pending(11, 42, "C:/work/demo/src/main.rs")).is_none());
    assert!(host.pointer_hover_wanted(&pending(10, 43, "C:/work/demo/src/main.rs")).is_none());
    assert!(host.pointer_hover_wanted(&pending(10, 42, "C:/work/demo/src/lib.rs")).is_none());

    let (mut untracked, _) = tracked(10, 42);
    untracked.hover_track = None;
    assert!(!untracked.show_pointer_hover(&wanted));
    assert!(untracked.hover_active.is_none());
}

#[test]
fn an_automatic_answer_never_replaces_a_list_or_a_manual_card() {
    let (mut host, _) = tracked(10, 42);
    host.popup = Some(Popup {
        kind: PopupKind::Completion,
        items: Vec::new(),
        candidates: Vec::new(),
        query: String::new(),
        text: String::new(),
        selected: 0,
        title: String::new(),
        automatic: false,
        origin: None,
    });
    assert!(!host.show_pointer_hover(&pending(10, 42, "C:/work/demo/src/main.rs")));
    assert!(host.hover_active.is_none());
    assert!(matches!(host.popup.as_ref().map(|p| &p.kind), Some(PopupKind::Completion)));

    host.popup = Some(Popup {
        kind: PopupKind::Hover,
        items: Vec::new(),
        candidates: Vec::new(),
        query: String::new(),
        text: "from F12".to_owned(),
        selected: 0,
        title: String::new(),
        automatic: false,
        origin: None,
    });
    host.hover_active = Some(HoverKey {
        path: PathBuf::from("C:/work/demo/src/main.rs"),
        hash: 42,
        start: 10,
        end: 13,
    });
    host.hide_pointer_hover();
    assert!(host.popup.is_none(), "moving away closes the automatic hover card");
    assert!(host.hover_active.is_none());
    assert!(host.hover_anchor.is_none());
}

#[test]
fn a_pointer_card_lingers_long_enough_to_reach_and_resets_its_scroll_only_when_new() {
    let start = Instant::now();
    assert!(lingering(start, start));
    assert!(lingering(start, start + HOVER_GRACE - Duration::from_millis(1)));
    assert!(!lingering(start, start + HOVER_GRACE));
    assert!(!lingering(start, start + HOVER_GRACE + Duration::from_millis(1)));

    let (mut host, _) = tracked(10, 42);
    let wanted = pending(10, 42, "C:/work/demo/src/main.rs");
    assert!(host.show_pointer_hover(&wanted));
    assert!(host.hover_scroll_fresh, "a newly shown card starts at the top");
    host.hover_scroll_fresh = false;
    assert!(host.show_pointer_hover(&wanted));
    assert!(!host.hover_scroll_fresh, "a repeated answer does not move the reader's scroll");
    host.hover_active = None;
    assert!(host.show_pointer_hover(&wanted));
    assert!(host.hover_scroll_fresh, "reopening the card starts at the top again");
}

#[test]
fn hiding_a_pointer_card_forgets_its_rect_grace_timer_and_scroll_reset() {
    let (mut host, _) = tracked(10, 42);
    let now = Instant::now();
    host.hover_card =
        Some(egui::Rect::from_min_size(egui::pos2(140.0, 100.0), egui::vec2(260.0, 180.0)));
    host.hover_left = Some(now);
    host.hover_scroll_fresh = true;
    assert!(host.hover_waiting(), "the grace timer keeps the frame driver awake");
    host.hide_pointer_hover();
    assert!(host.hover_card.is_none());
    assert!(host.hover_left.is_none());
    assert!(!host.hover_scroll_fresh);
    assert!(!host.hover_waiting());
}
