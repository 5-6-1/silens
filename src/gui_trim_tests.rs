//! `_`: trim the blanks off both ends of every selection, hx's `trim_selections`.
//!
//! hx leaves a range that is nothing but blanks out of the result, keeps each range's direction,
//! and puts the primary on the trimmed range that still covers the old one. The expects are whole
//! buffers through the real frame path, so a trim that does not reach the selection fails here.

use crate::gui_tests_all::gui_tutor_tests::{Case, run_all};

const CASES: &[Case] = &[
    Case {
        name: "a trimmed line leaves only its word",
        text: "  hello  \n",
        keys: "x _ d",
        want: "    \n",
    },
    Case {
        name: "the trim lands on the word, not on the blanks",
        text: "  hi\n",
        keys: "x _ i Z",
        want: "  Zhi\n",
    },
    Case {
        name: "a selection that only ends on a blank keeps its word",
        text: "one two\n",
        keys: "w _ d",
        want: " two\n",
    },
];

#[test]
fn the_underscore_trims_every_selection() {
    run_all(CASES);
}
