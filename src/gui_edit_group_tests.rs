//! One command is one `u`: an edit and the typing that follows it share a single undo step.
//!
//! hx hands the whole of `c` (and the line `o` opens) to the typing that comes after it, so `c w X
//! Esc u` restores the word and `o X Esc u` closes the line again — the measured hx behaviour.
//! The expects are whole buffers through the real frame path, not model calls, because the split
//! only showed up once the keys went through the frame.

use crate::gui_tests_all::gui_tutor_tests::{Case, run_all};

const CASES: &[Case] = &[
    Case {
        name: "a surround and its two brackets are one step",
        text: "one two\n",
        keys: "m s [ u",
        want: "one two\n",
    },
    Case {
        name: "a prompt that cancels leaves no undo step",
        text: "one two\n",
        keys: "i A Esc m Esc u",
        want: "one two\n",
    },
    Case {
        name: "a new edit drops the redo branch",
        text: "one two\n",
        keys: "i A Esc u i B Esc U",
        want: "Bone two\n",
    },
    Case {
        name: "a change and the typing after it are one step",
        text: "one two\n",
        keys: "c w X Esc u",
        want: "one two\n",
    },
    Case {
        name: "an opened line and its typing are one step",
        text: "one\n",
        keys: "o X Esc u",
        want: "one\n",
    },
    Case { name: "an insert session is one step", text: "\n", keys: "i a b c Esc u", want: "\n" },
    Case {
        name: "two insert sessions are two steps",
        text: "\n",
        keys: "i a Esc i b Esc u",
        want: "a\n",
    },
    // The list takes Escape out of the frame, so the translator never saw the key that ended the
    // insert and the edit stayed open: the next typing joined it and one `u` took both back.
    Case {
        name: "an escape taken by the list still ends the step",
        text: "alpha beta alphabet\n",
        keys: "i a l C-x Esc i x Esc u",
        want: "alalpha beta alphabet\n",
    },
    // `Alt-u` / `Alt-U` are hx's `earlier` / `later`: the same history walk, spelled so a reader
    // who learned them in hx does not have to relearn `u` / `U`.
    Case { name: "alt u walks back one change", text: "abc\n", keys: "x d A-u", want: "abc\n" },
    Case {
        name: "alt shift u walks forward again",
        text: "abc\n",
        keys: "x d A-u S-A-U",
        want: "",
    },
];

#[test]
fn a_command_and_its_typing_undo_together() {
    run_all(CASES);
}
