//! The prefix card lists the keys Helix lists, in the order the translator expects.

use super::{Action, Menu};

#[test]
fn the_space_card_offers_the_document_commands() {
    let menu = Menu::space();
    assert_eq!(menu.rows.len(), 5);
    assert_eq!(menu.rows[0].0, "f");
    assert_eq!(menu.action(0), Action::Open);
    assert_eq!(menu.action(1), Action::Save);
    assert_eq!(menu.action(2), Action::Undo);
    assert_eq!(menu.action(3), Action::Redo);
    assert_eq!(menu.action(4), Action::Close);
}

#[test]
fn the_goto_card_lists_every_g_binding() {
    let menu = Menu::goto();
    let keys: Vec<&str> = menu.rows.iter().map(|(key, _)| *key).collect();
    assert_eq!(keys, ["g", "G", "h", "l", "s"]);
    assert!(menu.is_goto());
}

#[test]
fn every_row_says_what_it_does() {
    for menu in [Menu::space(), Menu::goto()] {
        for (key, what) in &menu.rows {
            assert!(!key.is_empty(), "a row without a key");
            assert!(!what.is_empty(), "the {key} row says nothing");
        }
    }
}
