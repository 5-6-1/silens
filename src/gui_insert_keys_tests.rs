//! hx's insert-mode keys: the chords that are the editor's own, not the platform's.
//!
//! hx's `[insert]` table is small and specific (`helix-term/src/keymap/default.rs`), and every
//! case here is one line of it: the keys that would mean something else to a plain editor —
//! `Ctrl-w` closing a window, `Ctrl-d` paging — and must mean hx's thing while inserting.
//!
//! The expects were measured on hx 25.07.1 where the reading was not obvious (`Ctrl-u` on the
//! line start takes the break, `Alt-d` stops at the word end).

use crate::gui_tests_all::gui_tutor_tests::{Case, run_all};

const CASES: &[Case] = &[
    Case { name: "insert word backward", text: "one two\n", keys: "A C-w Esc", want: "one \n" },
    Case {
        name: "insert word backward alt",
        text: "one two three\n",
        keys: "A A-Backspace Esc",
        want: "one two \n",
    },
    Case { name: "insert word forward", text: "one two\n", keys: "i A-d Esc", want: " two\n" },
    Case {
        name: "insert kill to line start",
        text: "    indented\n",
        keys: "A C-u Esc",
        want: "    \n",
    },
    Case {
        name: "insert kill from the line start",
        text: "abc\ndef\n",
        keys: "j i C-u Esc",
        want: "abcdef\n",
    },
    Case {
        name: "insert kill to line end",
        text: "abc def\nxyz\n",
        keys: "A C-k Esc",
        want: "abc defxyz\n",
    },
    Case { name: "insert ctrl h deletes back", text: "abc\n", keys: "A C-h Esc", want: "ab\n" },
    Case { name: "insert ctrl d deletes forward", text: "abc\n", keys: "i C-d Esc", want: "bc\n" },
    Case { name: "insert ctrl j breaks the line", text: "ab\n", keys: "A C-j Esc", want: "ab\n\n" },
    Case {
        name: "insert shift tab types the unit",
        text: "ab\n",
        keys: "A S-Tab Esc",
        want: "ab \n",
    },
    Case {
        name: "insert word backward at two cursors",
        text: "one two\nabc def\n",
        keys: "l l C i C-w Esc",
        want: "e two\nc def\n",
    },
    // `Ctrl-r`: the next character names a register, and its text is typed instead.
    Case { name: "insert register", text: "abc\n", keys: "x i C-r \"", want: "abc\n" },
    // `Ctrl-s`: the undo group ends here, so one `u` takes back only what came after it.
    Case {
        name: "insert checkpoint splits the undo",
        text: "ab\n",
        keys: "A Z C-s Y Esc u",
        want: "abZ\n",
    },
];

#[test]
fn the_insert_table_acts_as_hx_binds_it() {
    run_all(CASES);
}

/// `Ctrl-x` is hx's completion chord. There is no language server here, so it asks for this
/// port's own list: the words the file already uses. The list must actually open on that key,
/// not only when a word is being typed.
#[test]
fn ctrl_x_asks_for_the_word_list() {
    let ctx = egui::Context::default();
    let mut app = crate::gui_tests_all::gui_tutor_tests::app_with("alpha beta alphabet\n");
    crate::gui_tests_all::gui_tutor_tests::frame_with(&ctx, &mut app, Vec::new());
    let events = crate::app::control_keys::parse("i a l C-x").expect("the keys parse");
    for event in events {
        crate::gui_tests_all::gui_tutor_tests::frame_with(&ctx, &mut app, vec![event]);
    }
    let popup = &app.state[0].view.complete;
    assert!(popup.open, "Ctrl-x did not open the completion list");
    let wanted = popup.items.iter().any(|item| item.text == "alphabet");
    assert!(wanted, "the list does not offer the word the file already contains");
}
