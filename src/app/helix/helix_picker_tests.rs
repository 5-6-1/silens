//! The file picker over a real directory: the filter, the arrows, and the path Enter hands back.
use std::path::PathBuf;

use crate::app::helix_picker;

fn tree(root: &std::path::Path) -> PathBuf {
    std::fs::create_dir_all(root.join("nested")).unwrap();
    std::fs::write(root.join("alpha.txt"), "a").unwrap();
    std::fs::write(root.join("beta.txt"), "b").unwrap();
    root.to_path_buf()
}

fn press(ctx: &egui::Context, typed: &str) -> Option<bool> {
    let chars: Vec<char> = typed.chars().collect();
    helix_picker::keys(ctx, &chars, false, false, false)
}

#[test]
fn typing_narrows_the_list_and_enter_hands_back_the_path() {
    let ctx = egui::Context::default();
    let root = tree(&std::env::temp_dir().join("jo-picker-narrows"));
    helix_picker::open(&ctx, root.clone());
    assert!(helix_picker::is_open(&ctx));
    assert_eq!(helix_picker::prompt(&ctx).as_deref(), Some("file:"));
    press(&ctx, "be");
    assert_eq!(helix_picker::prompt(&ctx).as_deref(), Some("file:be"));
    assert_eq!(helix_picker::keys(&ctx, &[], true, false, false), Some(false));
    assert!(!helix_picker::is_open(&ctx));
    assert_eq!(helix_picker::take(&ctx), Some(root.join("beta.txt")));
    // The choice is handed over once.
    assert_eq!(helix_picker::take(&ctx), None);
}

#[test]
fn escape_closes_without_choosing() {
    let ctx = egui::Context::default();
    let root = tree(&std::env::temp_dir().join("jo-picker-escape"));
    helix_picker::open(&ctx, root);
    assert_eq!(helix_picker::keys(&ctx, &[], false, false, true), Some(false));
    assert!(!helix_picker::is_open(&ctx));
    assert_eq!(helix_picker::take(&ctx), None);
}

#[test]
fn a_backspace_widens_the_list_again() {
    let ctx = egui::Context::default();
    let root = tree(&std::env::temp_dir().join("jo-picker-backspace"));
    helix_picker::open(&ctx, root);
    press(&ctx, "zz");
    assert_eq!(helix_picker::prompt(&ctx).as_deref(), Some("file:zz"));
    // Nothing matches, so Enter keeps the picker up with nothing chosen.
    assert_eq!(helix_picker::keys(&ctx, &[], true, false, false), Some(false));
    assert_eq!(helix_picker::take(&ctx), None);
    helix_picker::open(&ctx, tree(&std::env::temp_dir().join("jo-picker-backspace")));
    press(&ctx, "al");
    helix_picker::keys(&ctx, &[], false, true, false);
    assert_eq!(helix_picker::prompt(&ctx).as_deref(), Some("file:a"));
}
