//! Expectations measured from the real thing: `hx 25.07.1` in tmux, `send-keys` for the keys,
//! `capture-pane` for the buffer and the status line. The status column it prints is 1-based and
//! is the range's *cursor*, and the cursor of a forward range is the character before its head.
//! So `w` on "one two three" reporting `1:4` means the cursor sits on the blank (index 3) while
//! the range itself is `0..4` — which is why `d` right after deletes four bytes and leaves
//! "two three". A word motion keeps a width; only the cursor lands on the word start.
//!
//! Cases are written as (text, keys, buffer after, caret byte offset). A caret is where the
//! *next* movement starts, so it is `range.head` for a forward range and `range.anchor.min(head)`
//! for a collapsed one.
use super::super::doc::Doc;
use super::super::helix::{Helix, Key, Step};

fn run(text: &str, keys: &str) -> (String, usize, usize, usize) {
    let mut doc = Doc::new(text.to_owned());
    let mut helix = Helix::default();
    for ch in keys.chars() {
        if let Some(step) = helix.feed(Key::Char(ch)) {
            let paste = helix.paste.clone();
            let done = super::super::helix_apply::apply(&mut doc, step, &mut helix, Some(&paste));
            // The unnamed register is the translator's own paste buffer; `helix_run` does this
            // write so a named register can take the yank instead.
            if !done.yanked.is_empty() {
                helix.paste = done.yanked.join("\n");
            }
        }
    }
    let body = doc.slice(0, doc.len());
    (body, helix.range.anchor, helix.range.head, doc.caret())
}

#[test]
fn the_keys_move_the_range_the_way_hx_does() {
    let text = "one two three\nfour five\nsix\n";
    // `l` once: hx says 1:2, so the head is 1.
    let (_, anchor, head, _) = run(text, "l");
    assert_eq!((anchor, head), (1, 1), "hx collapses the range on the character it moved to");
    // `h` back: 1:1.
    let (_, anchor, head, _) = run(text, "lh");
    assert_eq!((anchor, head), (0, 0), "back to the first character");
    // `3l`: 1:4.
    let (_, anchor, head, _) = run(text, "3l");
    assert_eq!((anchor, head), (3, 3), "three steps right");
}

#[test]
fn a_short_line_does_not_lose_the_column() {
    // hx, from 1:10 of the line "0123456789": 2:3, 3:10, 4:10.
    let text = "0123456789\nab\n0123456789\nfour five\n0123456789\n";
    let (_, _, head, _) = run(text, "9lj");
    assert_eq!(head, 12, "down onto a two-character line lands on its last character");
    let (_, _, head, _) = run(text, "9ljj");
    assert_eq!(head, 23, "and the next line finds the column again");
    let (_, _, head, _) = run(text, "9ljjj");
    assert_eq!(head, 33, "a long line keeps it too");
}

#[test]
fn words_select_the_word_itself() {
    let text = "one two three\nfour five\nsix\n";
    // `w` reports 1:4 in hx: the cursor is on the blank, the range is "one " (0..4), and `d`
    // takes all four bytes.
    let (_, anchor, head, _) = run(text, "w");
    assert_eq!((anchor, head), (0, 4));
    // `ww`: 1:8, i.e. the range is "two " (4..8), not "one two".
    let (_, anchor, head, _) = run(text, "ww");
    assert_eq!((anchor, head), (4, 8), "each press takes the next word and the blank with it");
    // `wwb`: 1:5 — hx keeps the width and only moves the head, so the range runs backwards and
    // `d` after it still deletes "two ".
    let (_, anchor, head, _) = run(text, "wwb");
    assert_eq!(
        (anchor, head),
        (8, 4),
        "b lands on the previous word start with the anchor left behind"
    );
}

#[test]
fn d_on_a_bare_cursor_deletes_the_character_under_it() {
    let text = "one two three\n";
    let (body, anchor, head, _) = run(text, "d");
    assert_eq!(body, "ne two three\n", "hx leaves the rest of the word");
    assert_eq!((anchor, head), (0, 0), "and the cursor stays put");
}

#[test]
fn d_after_w_deletes_exactly_the_word() {
    let text = "one two three\n";
    let (body, _, _, _) = run(text, "wd");
    assert_eq!(body, "two three\n", "`w` took the word and the blank after it");
}

#[test]
fn x_selects_the_whole_line_and_again_grows_it() {
    let text = "one two three\nfour five\nsix\n";
    // `x` alone leaves the buffer alone; `xd` takes the line and its newline.
    let (body, _, _, _) = run(text, "xd");
    assert_eq!(body, "four five\nsix\n", "the whole first line goes, newline included");
    // `xx` reports 2:10 in hx: two lines, still ending at the second line's end.
    let (_, anchor, head, _) = run(text, "xx");
    assert_eq!((anchor, head), (0, 24), "two lines reach through the second line break");
}

#[test]
fn semicolon_keeps_the_head() {
    let text = "one two three\n";
    let (_, anchor, head, _) = run(text, "w;");
    assert_eq!((anchor, head), (3, 3), "`;` collapses onto the cursor, which is the blank");
}

#[test]
fn select_mode_grows_instead_of_moving() {
    let text = "one two three\n";
    let (_, anchor, head, _) = run(text, "vll");
    assert_eq!((anchor, head), (0, 3), "v keeps the anchor and each l extends");
    let (body, _, _, _) = run(text, "vlld");
    assert_eq!(body, " two three\n", "deleting the selection takes three characters");
}

#[test]
fn counts_multiply_and_lone_zero_is_the_line_start() {
    let doc = "one two three\n";
    let (_, _, head, _) = run(doc, "10l");
    assert_eq!(head, 10, "a count of ten");
    let (_, anchor, head, _) = run(doc, "5l0");
    assert_eq!((anchor, head), (0, 0), "a zero with no count is the line start, not a digit");
}

#[test]
fn insert_kinds_land_where_hx_puts_them() {
    let mut doc = Doc::new("one\ntwo\n".to_owned());
    let mut helix = Helix::default();
    let step = helix.feed(Key::Char('o')).expect("o opens a line below");
    assert_eq!(step, Step::Insert(super::super::helix::InsertKind::LineBelow));
    let done = super::super::helix_apply::apply(&mut doc, step, &mut helix, None);
    assert!(done.insert);
    assert_eq!(helix.mode, super::super::helix::Mode::Insert);
}

#[test]
fn w_takes_the_word_itself() {
    // hx: `wd` on "one two three" leaves "two three" — the unit is the word plus its trailing
    // blank, so four bytes go.
    let (_, anchor, head, _) = run("one two three\n", "w");
    assert_eq!((anchor, head), (0, 4), "the word and the blank after it");
    let (body, _, _, _) = run("one two three\n", "wd");
    assert_eq!(body, "two three\n");
}

/// hx's `w` from the comma selects `", "` and its `d` leaves "ab"; `range_to_target` produces
/// exactly that, punctuation and the blank behind it being one unit.
#[test]
fn w_carries_the_blank_after_punctuation() {
    let (_, anchor, head, _) = run("a, b\n", "w");
    assert_eq!((anchor, head), (1, 3), "the unit is `, `");
    let (body, _, _, _) = run("a, b\n", "wd");
    assert_eq!(body, "ab\n");
}

#[test]
fn w_inside_a_word_takes_the_rest_of_it() {
    // The user's case: the cursor on the `c` of "pencil" and `w` gives "cil", with the block
    // left on the `l` (head is exclusive, so the cursor is head - 1).
    let (_, anchor, head, _) = run("pencil.\n", "lllw");
    assert_eq!((anchor, head), (3, 6), "from the `c` to just past the `l`");
    assert_eq!(head - 1, 5, "the block sits on the `l`");
}

/// hx shows the keys a command is still waiting for (`2g`, `f`), so the count has to survive the
/// prefix that is going to use it: a prefix that ate the count would report `g` where the reader
/// typed `2g`, and the command that follows would lose its scale.
#[test]
fn a_count_survives_the_prefix_it_belongs_to() {
    let mut helix = Helix::default();
    assert_eq!(helix.pending_text(), None, "nothing typed, nothing waiting");
    helix.feed(Key::Char('3'));
    assert_eq!(helix.pending_text().as_deref(), Some("3"), "a bare count waits too");
    helix.feed(Key::Char('g'));
    assert_eq!(helix.pending_text().as_deref(), Some("3g"));
    helix.feed(Key::Char('g'));
    assert_eq!(helix.pending_text(), None, "the command ran, so nothing is waiting");
    helix.feed(Key::Char('f'));
    assert_eq!(helix.pending_text().as_deref(), Some("f"), "a find waits for its target");
    helix.feed(Key::Char(' '));
    assert_eq!(helix.pending_text(), None, "the target arrived, so nothing is waiting");
}

/// hx selects what a verb wrote: `ywp` leaves the cursor on the pasted `a` (status 1:5), and
/// `lyhR` on "ab" leaves "bb" with the cursor on the first `b` (1:1). A port that stepped past the
/// insertion would report one column too far, and that is the column `d` then deletes.
#[test]
fn a_write_leaves_the_cursor_on_what_it_wrote() {
    let (body, anchor, head, _) = run("abc def\n", "ywp");
    assert_eq!(body, "abc adef\n", "`p` pastes after the word");
    assert_eq!((anchor, head), (4, 5), "the pasted `a` is the selection");
    let (body, anchor, head, _) = run("ab\n", "lyhR");
    assert_eq!(body, "bb\n", "`R` overwrites the selection with the yank");
    assert_eq!((anchor, head), (0, 1), "and selects what it wrote");
}

/// Case verbs touch the selection and nothing else: hx's `~` on "abc def" gives "Abc def" with
/// the cursor still at 1:1, `vl~` gives "ABc def" at 1:2, and the backtick key lowercases only
/// what is selected — "ABc" becomes "aBc", not "abc".
#[test]
fn case_verbs_touch_only_the_selection() {
    let (body, anchor, head, _) = run("abc def\n", "~");
    assert_eq!(body, "Abc def\n");
    assert_eq!((anchor, head), (0, 1));
    let (body, anchor, head, _) = run("abc def\n", "vl~");
    assert_eq!(body, "ABc def\n");
    assert_eq!((anchor, head), (0, 2));
    let (body, _, _, _) = run("ABc def\n", "`");
    assert_eq!(body, "aBc def\n");
}

/// A forward find takes the cursor with it: hx selects from where the cursor was through the
/// character it landed on, so `d` after `f.` on "abc.def" leaves "def" and `d` after `t.` leaves
/// ".def" (pty measurements), where a port that collapsed to the found character would leave
/// "bc.def" and ".def" with the dot kept.
#[test]
fn a_find_selects_what_the_cursor_crossed() {
    let (body, anchor, head, _) = run("abc.def\n", "f.");
    assert_eq!(body, "abc.def\n");
    assert_eq!((anchor, head), (0, 4), "`f.` selects from the cursor through the dot");
    let (body, _, _, _) = run("abc.def\n", "f.d");
    assert_eq!(body, "def\n", "so `d` takes the dot with it");
    let (body, _, _, _) = run("abc.def\n", "t.d");
    assert_eq!(body, ".def\n", "`t.` stops before the dot");
}

/// `%` is hx's `select_all`: one selection over the whole buffer. Measured with the pty
/// harness — `%` reports `1:1` and `1 sel`, and a following `d` leaves an empty file.
#[test]
fn percent_takes_the_whole_buffer() {
    let text = "abc\ndef\n";
    let (body, anchor, head, _) = run(text, "%");
    assert_eq!(body, text, "selecting all does not change the text");
    assert_eq!((anchor, head), (0, text.len()), "the selection covers the whole buffer");
    let (body, _, _, _) = run(text, "%d");
    assert_eq!(body, "", "so `d` empties the file, like hx");
    let (body, _, _, _) = run(text, "%y");
    assert_eq!(body, text, "`y` takes everything without touching the text");
}

#[test]
fn a_paste_goes_after_the_character_under_the_cursor() {
    // hx keeps a one-character selection, so `y l l p` on "xyz" leaves "xyzx"; a point cursor
    // that pasted at its own index would leave "xyxz".
    let (body, _, _, _) = run("xyz\n", "yllp");
    assert_eq!(body, "xyzx\n");
    let (body, _, _, _) = run("xyz\n", "yllP");
    assert_eq!(body, "xyxz\n", "`P` still goes before the character");
}

/// The rows a reader reported after trying the editor, measured against hx 25.07.1 and pinned here
/// so the two regressions they describe cannot come back: `b`/`B` keeping the character they come
/// from, and a select-mode word motion taking in the words it crosses.
#[test]
fn the_rows_a_reader_reported_hold_to_hx() {
    let text = "one two three\n";
    // Report 4/7: a word motion leaves the anchor and moves the head, so `b` from mid-word still
    // covers the character under the cursor (`bd` deletes "tw" in hx, not "w").
    assert_eq!(run(text, "lllllbd").0, "one o three\n");
    assert_eq!(run(text, "lllllBd").0, "one o three\n");
    assert_eq!(run("foo.bar baz\n", "lllllBd").0, "r baz\n");
    // Report 6: in select mode a word motion grows the selection instead of replacing it.
    assert_eq!(run(text, "vwwd").0, "three\n");
    assert_eq!(run(text, "ved").0, " two three\n");
    assert_eq!(run(text, "llvbd").0, " two three\n");
    // Reports 9-11: `x` counts lines, `X` selects the lines it touches, and `<n>gg` is goto-line.
    let lines = "a\nb\nc\nd\ne\n";
    assert_eq!(run(lines, "3xd").0, "d\ne\n");
    assert_eq!(run(lines, "xXd").0, "c\nd\ne\n");
    assert_eq!(run(lines, "3ggd").0, "a\nb\n\nd\ne\n");
    // Report 12: `;` collapses onto the selection's cursor, so `w;d` leaves the blank in place and
    // `e;d` takes the word and leaves its last character.
    assert_eq!(run(text, "w;d").0, "onetwo three\n");
    assert_eq!(run(text, "lle;d").0, "one tw three\n");
}
