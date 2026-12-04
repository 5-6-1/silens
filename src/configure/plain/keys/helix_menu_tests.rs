//! The prefix card lists the keys Helix lists, in the order the translator expects.

use super::{Action, Menu};

#[test]
fn the_space_card_offers_the_document_commands() {
    let menu = Menu::space();
    let keys: Vec<&str> = menu.rows.iter().map(|(key, _)| key.as_str()).collect();
    // hx's card has no save row (`w` there is the window menu; saving is `:w`), so neither
    // does this one.
    assert_eq!(keys, ["f", "b", "y", "p", "Esc"]);
    assert_eq!(menu.action(0), Action::PickFile);
    assert_eq!(menu.action(1), Action::Buffers);
    assert_eq!(menu.action(2), Action::YankClipboard);
    assert_eq!(menu.action(3), Action::PasteClipboard);
    assert_eq!(menu.action(4), Action::Close);
}

/// `Space b` is hx's buffer picker: one row per open tab, and the row the reader takes is the tab
/// index itself.
#[test]
fn the_buffer_card_lists_one_row_per_tab() {
    let names = ["one.txt".to_owned(), "two.txt".to_owned()];
    let menu = Menu::buffers(&names);
    assert_eq!(menu.rows, [("".to_owned(), names[0].clone()), ("".to_owned(), names[1].clone())]);
    assert_eq!(menu.action(0), Action::Buffer(0));
    assert_eq!(menu.action(1), Action::Buffer(1));
    assert!(!menu.is_goto(), "the buffer card does not hand keys to the translator like `g` does");
}

#[test]
fn the_goto_card_lists_every_g_binding() {
    let menu = Menu::goto();
    let keys: Vec<&str> = menu.rows.iter().map(|(key, _)| key.as_str()).collect();
    // `ge` is hx's last-line jump; hx has no `G` at all.
    assert_eq!(keys, ["g", "e", "h", "l", "s"]);
    assert!(menu.is_goto());
}

#[test]
fn every_row_says_what_it_does() {
    for menu in [Menu::space(), Menu::goto(), Menu::buffers(&["one.txt".to_owned()])] {
        for (key, what) in &menu.rows {
            assert!(!key.is_empty() || !what.is_empty(), "a row with neither a key nor a word");
            assert!(!what.is_empty(), "the {key} row says nothing");
        }
    }
}

/// The key printed on a row is what picks it, the way hx's menu reads: `Space` then `b` opens the
/// buffer list rather than closing the card and running `b` as a word motion.
#[test]
fn typing_the_key_on_a_row_picks_it() {
    let ctx = egui::Context::default();
    let mut menu = Menu::space();
    // The frame that opens the card still holds the key that opened it, so draw it once first.
    let _ = crate::test_frame::run(&ctx, egui::RawInput::default(), |_ui| {
        let _ = super::show(&ctx, &mut menu);
    });
    let input =
        egui::RawInput { events: vec![egui::Event::Text("b".to_owned())], ..Default::default() };
    let mut picked = None;
    let _ = crate::test_frame::run(&ctx, input, |_ui| {
        picked = super::show(&ctx, &mut menu);
    });
    assert_eq!(picked, Some(Action::Buffers));
}

#[test]
fn a_card_hangs_above_the_status_strip_and_the_prompt_row() {
    let screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1000.0, 800.0));
    let at = super::card_anchor(screen, 252.0, 100.0);
    let below = crate::theme::STRIPS_H + 8.0;
    assert_eq!(at.x, 14.0, "the card starts where reading starts");
    assert_eq!(at.y, 800.0 - 100.0 - below, "the card clears both bottom rows");
}
