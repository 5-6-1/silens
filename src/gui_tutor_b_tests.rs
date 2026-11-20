//! Tutor chapters 7–12 (7.1–12.6), one case per exercise the tutor asks the reader to perform.
//!
//! The buffers and the keys are the tutor's. Two spellings need a note: hx's `*`, `Alt-(` and
//! `Alt-)` have no key of their own in egui, so they are written as the chords this editor binds
//! them to (`S-A-8`, `S-A-9`, `S-A-0`), and `>` indents by this editor's unit for a file of unknown
//! kind — one space, not hx's tab. 9.4 (two-character jump labels) is left out: this editor has no
//! `gw` label mode at all, and hx's labels are picked per jump, so no key sequence can name one.

use crate::gui_tests_all::gui_tutor_tests::{Case, run_lists};

pub(crate) const CASES: &[Case] = &[
    Case {
        name: "7.1 yank a word and put it over another",
        text: "I like watermelons because oranges are refreshing.\n",
        keys: "wweywweR",
        want: "I like watermelons because watermelons are refreshing.\n",
    },
    Case {
        name: "7.2 join lines",
        text: "This sentence\nis spilling over\nonto other\nlines.\n",
        keys: "4xJ",
        want: "This sentence is spilling over onto other lines.\n",
    },
    Case {
        name: "7.3 indent and unindent",
        text: "These lines\nare indented\n    very poorly.\n",
        keys: "j>j<",
        want: "These lines\n are indented\n   very poorly.\n",
    },
    Case {
        name: "7.4 increment and decrement",
        text: "1) First point.\n2) Added point.\n2) Next point.\n3) Another point.\n6) Last point.\n",
        keys: "jj C-a j C-a j C-x",
        want: "1) First point.\n2) Added point.\n3) Next point.\n4) Another point.\n5) Last point.\n",
    },
    Case {
        name: "8.1 yank into a register and replace",
        text: "I like watermelons and bananas because my favorite fruits\nare mangoes and pineapples.\n",
        keys: r#"wweywwe"byjghweRwwe"bR"#,
        want: "I like watermelons and bananas because my favorite fruits\nare watermelons and bananas.\n",
    },
    Case {
        name: "8.2 record and replay a macro",
        text: "... sentence doesn't have its first and last ... .\n... sentence doesn't have its first and last ... .\n",
        keys: "Qxc This Space sentence Space doesn't Space have Space its Space first Space and Space last Space word. Esc Q j q",
        want: "This sentence doesn't have its first and last word.\nThis sentence doesn't have its first and last word.\n",
    },
    Case {
        name: "9.1 star then n takes the next match",
        text: "A horse is a horse, of course, of course,\nAnd no one can talk to a horse of course.\n",
        // `*` is the key the tutorial names — not `Alt-*`, which only fills the register. `*` puts
        // `\b` around a whole-word selection, so `n` finds the same word again. The want names
        // WHICH horse disappeared, so a `*` that did nothing cannot pass this case.
        keys: "we* n d",
        want: "A horse is a, of course, of course,\nAnd no one can talk to a horse of course.\n",
    },
    Case {
        name: "9.1 n twice walks to the word on the next line",
        text: "A horse is a horse, of course, of course,\nAnd no one can talk to a horse of course.\n",
        keys: "we* n n d",
        want: "A horse is a horse, of course, of course,\nAnd no one can talk to a of course.\n",
    },
    Case {
        name: "9.2 add a selection on the next match",
        text: " --> Everybody wants to be a bat,\n --> because a cat's the only bat\n --> who knows where it's at.\n",
        // The tutorial's own keys: `e` on the first "bat", `*` to set register `/`, `v` for Select
        // mode, `n` to add the other "bat", then `c` and the replacement. Driving it through
        // `Alt-*` or through `/bat` hid both the `*`-as-text path and the select-mode append.
        keys: "6 w l e* v n c cat Esc",
        want: " --> Everybody wants to be a cat,\n --> because a cat's the only cat\n --> who knows where it's at.\n",
    },
    Case {
        name: "9.3 jump back with Ctrl-o",
        text: "alpha\nbeta\ngamma\ndelta\nepsilon\n",
        keys: "C-s G C-o d",
        want: "lpha\nbeta\ngamma\ndelta\nepsilon\n",
    },
    Case {
        name: "9.4 jump to a word by its label",
        // The tutorial's own exercise: `gw` labels the words on screen, then two characters jump
        // to the one they name. The cursor's own word gets no label, so the pairs run from `aa` at
        // `This` and `at` lands on the `here` the tutorial points at.
        text: "This is just a simple line of text.\nThere may be many such lines\nBut you really want to jump here!\nThis is fast with the 2-character labels.\n",
        keys: "jj gw as d",
        want: "This is just a simple line of text.\nThere may be many such lines\nBut you really want to jump ere!\nThis is fast with the 2-character labels.\n",
    },
    Case {
        name: "10.1 remove a selection from the set",
        text: "How much would would a wouldchuck chuck\nif a wouldchuck could chuck would?\n",
        keys: "2x s would Enter ( A-, c wood Esc",
        want: "How much wood wood a woodchuck chuck\nif a woodchuck could chuck would?\n",
    },
    Case {
        name: "10.2 rotate the selections' contents",
        // The tutorial's own lines (it marks them with `--> `) and its own keys: `2x`, `s` with the
        // pattern, then `Alt-)` once. hx measured on 25.07.1 gives "know the through" for one press
        // — `A-)` is `rotate_selection_contents_forward`, i.e. `rotate_right(1)` over the fragments.
        text: " --> Jumping through the water,\n --> daring to know.\n",
        keys: "2x s through|water|know Enter S-A-9",
        want: " --> Jumping know the through,\n --> daring to water.\n",
    },
    Case {
        name: "10.2 a second press keeps every word whole",
        // The widths differ (through 7, water 5, know 4), so the ranges have to follow the running
        // width change; rebuilding them from the old offsets came apart on this second press.
        text: " --> Jumping through the water,\n --> daring to know.\n",
        keys: "2x s through|water|know Enter S-A-9 S-A-9",
        want: " --> Jumping water the know,\n --> daring to through.\n",
    },
];

pub(crate) const CASES2: &[Case] = &[
    Case {
        name: "10.3 change the case of a selection",
        text: "thIs sENtencE hAs MIS-cApitalIsed leTTerS.\nthis SENTENCE SHOULD all be in LOWERCASE.\nTHIS sentence should ALL BE IN uppercase!\n",
        keys: "x ` gh ~ j x ` j x A-`",
        want: "This sentence has mis-capitalised letters.\nthis sentence should all be in lowercase.\nTHIS SENTENCE SHOULD ALL BE IN UPPERCASE!\n",
    },
    Case {
        name: "10.4 split selections with a regex",
        text: "these are sentences. some sentences don't start with uppercase\nletters! that is not good grammar. you can fix this.\n",
        keys: "2x S \\. Space | ! Space Enter A-; ; A-`",
        want: "These are sentences. Some sentences don't start with uppercase\nletters! That is not good grammar. You can fix this.\n",
    },
    Case {
        name: "11.1 comment a line",
        text: "Comment me please\n",
        keys: "C-c",
        want: "# Comment me please\n",
    },
    Case {
        name: "11.2 comment several lines",
        text: "How many are you going to comment?\nIs this enough for a comment?\nWhat are you doing?!?\nStop commenting me!\nAAAAaargh!!!\n",
        keys: "5x C-c",
        want: "# How many are you going to comment?\n# Is this enough for a comment?\n# What are you doing?!?\n# Stop commenting me!\n# AAAAaargh!!!\n",
    },
    Case {
        name: "12.1 jump to the matching bracket",
        text: "you can (jump between matching parentheses)\nor between matching [ square brackets ]\nnow { you know the drill: this works with brackets too }\n",
        keys: "f(mmdjghf]mmdjghf{mmd",
        want: "you can (jump between matching parentheses\nor between matching  square brackets ]\nnow { you know the drill: this works with brackets too \n",
    },
    Case {
        name: "12.2 select inside the brackets",
        text: "outside and (inside x parentheses) - and outside again\n",
        keys: "fxmi(d",
        want: "outside and () - and outside again\n",
    },
    Case {
        name: "12.3 select around the brackets",
        text: "you ( select x around ) to include delimiters in the select\n",
        keys: "fxma(d",
        want: "you  to include delimiters in the select\n",
    },
    Case {
        name: "12.4 surround the selection",
        text: "so, select all of this, and surround it with ()\n",
        keys: "/select Enter Esc v 4e ms(",
        want: "so, (select all of this,) and surround it with ()\n",
    },
    Case {
        name: "12.5 delete the surrounding pair",
        text: "delete (the x pair of parentheses) from within!\n",
        keys: "fxmd(",
        want: "delete the x pair of parentheses from within!\n",
    },
    Case {
        name: "12.6 replace the surrounding pair",
        text: "replace the (pair from x within), with something else\n",
        keys: "fxmr([",
        want: "replace the [pair from x within], with something else\n",
    },
];

#[test]
fn the_tutor_chapters_seven_to_twelve_pass() {
    run_lists(&[CASES, CASES2]);
}
