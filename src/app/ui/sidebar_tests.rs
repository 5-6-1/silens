//! The sidebar's listing rules, away from the drawing code.

use super::Sidebar;
use std::path::PathBuf;

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("just-open-sidebar-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a temp folder");
    dir
}

#[test]
fn a_shortcut_to_a_folder_lists_as_that_folder() {
    let root = temp_dir("link");
    let real = root.join("real");
    std::fs::create_dir_all(&real).expect("a folder");
    std::fs::write(real.join("note.txt"), "hello").expect("a file");
    let link = root.join("alias.lnk");
    let target = real.to_string_lossy().into_owned();
    std::fs::write(&link, super::super::shortcut::sample_link(&target)).expect("a link");

    let entries = Sidebar::list(&root);
    let alias = entries.iter().find(|entry| entry.path == link).expect("listed");
    assert!(alias.is_dir, "a shortcut to a folder is a folder in the tree");
    assert_eq!(alias.name, "alias", "the folder row shows the folder's name");

    let mut sidebar = Sidebar::new(root.clone());
    sidebar.ensure(&link);
    let children = sidebar.listings.get(&link).expect("a listing for the shortcut");
    assert!(
        children.iter().any(|child| child.name == "note.txt"),
        "the target's children are listed under the shortcut"
    );
}
