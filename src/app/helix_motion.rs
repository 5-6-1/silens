//! Motions, shaped by what the real hx does when you press the keys.
//!
//! Read from `helix-core/src/movement.rs` and checked against `hx 25.07.1` in tmux: a horizontal
//! move takes the range's cursor, walks characters and collapses onto a point; a vertical move
//! remembers the column it aims at (`hx`'s `old_visual_position`) so coming back through a short
//! line finds the column again; a word motion builds a range over the word itself, ending on the
//! character after it (`wd` on "one two" keeps the space, so the range was `0..3`).
use super::doc::Doc;
use super::helix::{Motion, Range};

/// How many characters one motion may walk before giving up. Guards a pathological line.
const WALK: usize = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Category {
    Eol,
    Whitespace,
    Word,
    Punctuation,
    Unknown,
}

fn category(ch: char) -> Category {
    if ch == '\n' || ch == '\r' {
        Category::Eol
    } else if is_whitespace(ch) {
        Category::Whitespace
    } else if ch.is_alphanumeric() || ch == '_' {
        Category::Word
    } else if is_punctuation(ch) {
        Category::Punctuation
    } else {
        Category::Unknown
    }
}

/// hx asks `unicode-general-category`; we do not carry that crate, so this is that set for ASCII
/// plus the CJK/fullwidth punctuation a Chinese document actually uses.
fn is_punctuation(ch: char) -> bool {
    ch.is_ascii_punctuation()
        || matches!(ch,
            '\u{3001}'..='\u{3003}' | '\u{3008}'..='\u{3011}' | '\u{3014}'..='\u{301F}'
            | '\u{FF01}'..='\u{FF0F}' | '\u{FF1A}'..='\u{FF20}' | '\u{FF3B}'..='\u{FF40}'
            | '\u{FF5B}'..='\u{FF65}' | '\u{2018}'..='\u{201F}' | '\u{2026}' | '\u{2014}')
}

fn is_whitespace(ch: char) -> bool {
    matches!(
        ch,
        '\t' | ' ' | '\u{A0}' | '\u{180E}' | '\u{202F}' | '\u{205F}' | '\u{3000}' | '\u{FEFF}'
    ) || ('\u{2000}'..='\u{200B}').contains(&ch)
}

fn is_eol(ch: char) -> bool {
    ch == '\n' || ch == '\r'
}

fn is_space(ch: char) -> bool {
    is_whitespace(ch) || is_eol(ch)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum WordTarget {
    Next,
    Prev,
}

/// Applies one motion. `extend` keeps the anchor (select mode); otherwise the range collapses.
pub(crate) fn apply(doc: &Doc, range: Range, motion: Motion, count: usize, extend: bool) -> Range {
    let count = count.max(1);
    match motion {
        Motion::Left => horizontal(doc, range, false, count, extend),
        Motion::Right => horizontal(doc, range, true, count, extend),
        Motion::Up => vertical(doc, range, false, count, extend),
        Motion::Down => vertical(doc, range, true, count, extend),
        //  also ends on the word's last character; selecting from the cursor is the next thing
        // to do here, and the buffer outcome (d deletes the word) already matches.
        Motion::WordNext | Motion::WordEnd => word(doc, range, WordTarget::Next, count, false),
        Motion::WordPrev => word(doc, range, WordTarget::Prev, count, false),
        Motion::LongWordNext | Motion::LongWordEnd => {
            word(doc, range, WordTarget::Next, count, true)
        }
        Motion::LongWordPrev => word(doc, range, WordTarget::Prev, count, true),
        Motion::LineStart => place(doc, range, line_start(doc, range.cursor(doc)), extend),
        Motion::LineEnd => place(doc, range, line_end(doc, range.cursor(doc)), extend),
        Motion::FirstNonBlank => {
            let at = first_non_blank(doc, range.cursor(doc));
            place(doc, range, at, extend)
        }
        Motion::FileStart => place(doc, range, 0, extend),
        Motion::FileEnd => {
            let at = doc.offset_of_last_row();
            place(doc, range, at, extend)
        }
        Motion::GotoLine(row) => {
            let at = doc.index_of(row.saturating_sub(1), 0);
            place(doc, range, at, extend)
        }
        Motion::Find { target, forward, till } => {
            let at = find(doc, range.cursor(doc), target, forward, till, count);
            place(doc, range, at, extend)
        }
    }
}

fn place(doc: &Doc, range: Range, at: usize, extend: bool) -> Range {
    let at = at.min(doc.len());
    if extend { Range::new(range.anchor, at) } else { Range::point(at) }
}

fn horizontal(doc: &Doc, range: Range, forward: bool, count: usize, extend: bool) -> Range {
    // In select mode the head is the end that moves; a collapsing move starts at the cursor.
    let mut at = if extend { range.head } else { range.cursor(doc) };
    for _ in 0..count {
        let next = if forward { doc.next_char(at) } else { doc.prev_char(at) };
        if next == at {
            break;
        }
        at = next;
    }
    place(doc, range, at, extend)
}

fn vertical(doc: &Doc, range: Range, down: bool, count: usize, extend: bool) -> Range {
    let from = if extend { range.head } else { range.cursor(doc) };
    let (row, column) = doc.line_col(from);
    let (goal_row, goal_column) = range.goal.unwrap_or((row, column));
    let last = doc.line_count().saturating_sub(1);
    let target = if down { (row + count).min(last) } else { row.saturating_sub(count) };
    let width = row_chars(doc, target);
    let at = doc.index_of(target, goal_column.min(width.saturating_sub(1)));
    let mut moved = place(doc, range, at, extend);
    // The aim only ever moves forward, so coming back through a short line finds the column.
    moved.goal = Some((target.max(goal_row), goal_column));
    moved
}

fn row_chars(doc: &Doc, row: usize) -> usize {
    let start = doc.index_of(row, 0);
    let end = doc.index_of(row + 1, 0);
    let text = doc.slice(start, end.max(start));
    text.chars().filter(|ch| !is_eol(*ch)).count()
}

fn line_start(doc: &Doc, at: usize) -> usize {
    let (row, _) = doc.line_col(at);
    doc.index_of(row, 0)
}

fn line_end(doc: &Doc, at: usize) -> usize {
    let (row, _) = doc.line_col(at);
    let start = doc.index_of(row, 0);
    let next = doc.index_of(row + 1, 0);
    let end = if next == 0 { doc.len() } else { doc.prev_char(next) };
    end.max(start)
}

fn first_non_blank(doc: &Doc, at: usize) -> usize {
    let (row, _) = doc.line_col(at);
    let start = doc.index_of(row, 0);
    let next = doc.index_of(row + 1, 0);
    let text = doc.slice(start, if next == 0 { doc.len() } else { next });
    let mut offset = start;
    for ch in text.chars() {
        if is_eol(ch) {
            break;
        }
        if !is_whitespace(ch) {
            return offset;
        }
        offset = doc.next_char(offset);
    }
    start
}

fn find(doc: &Doc, from: usize, target: char, forward: bool, till: bool, count: usize) -> usize {
    let mut at = from;
    let mut found = 0;
    for _ in 0..WALK {
        let next = if forward { doc.next_char(at) } else { doc.prev_char(at) };
        if next == at {
            break;
        }
        at = next;
        let ch = char_at(doc, at);
        if is_eol(ch) {
            break;
        }
        if ch == target {
            found += 1;
            if found == count {
                return if till && forward { doc.prev_char(at) } else { at };
            }
        }
    }
    from
}

fn word(doc: &Doc, range: Range, target: WordTarget, count: usize, long: bool) -> Range {
    let mut out = range;
    for _ in 0..count {
        out = one_word(doc, out, target, long);
    }
    out
}

fn one_word(doc: &Doc, range: Range, target: WordTarget, long: bool) -> Range {
    // One unit is a run of one character class, and the whitespace after it rides along:
    // "a, b" is "a", ", ", "b" (hx keeps the trailing blanks with the word).
    let at = if range.is_empty() { range.head } else { range.to() };
    match target {
        WordTarget::Next => {
            let on_word = !is_space(char_at(doc, at));
            if on_word && doc.next_char(at) != unit_end(doc, at, long) {
                // The rest of the word the cursor is in: "pencil" on the `c` takes "cil".
                return Range::new(at, unit_end(doc, at, long));
            }
            let mut from = if on_word { unit_end(doc, at, long) } else { at };
            while is_space(char_at(doc, from)) {
                let next = doc.next_char(from);
                if next == from {
                    break;
                }
                from = next;
            }
            if from == at {
                return range;
            }
            Range::new(from, unit_end(doc, from, long))
        }
        WordTarget::Prev => {
            let mut it = if range.is_empty() { at } else { range.from() };
            if it > 0 {
                it = doc.prev_char(it);
            }
            while it > 0 && is_space(char_at(doc, it)) {
                it = doc.prev_char(it);
            }
            let start = unit_start(doc, it, long);
            Range::new(start, unit_end(doc, start, long))
        }
    }
}

/// Where the unit that starts at `at` ends: its own run, then the blanks that follow it.
fn unit_end(doc: &Doc, at: usize, long: bool) -> usize {
    let mut end = at;
    for _ in 0..WALK {
        let next = doc.next_char(end);
        if next == end || !same_run(char_at(doc, end), char_at(doc, next), long) {
            break;
        }
        end = next;
    }
    // Punctuation carries the blanks that follow it, so ", " is one unit (a word does not:
    // one two is one, blank, 	wo).
    if category(char_at(doc, at)) == Category::Punctuation {
        for _ in 0..WALK {
            let next = doc.next_char(end);
            if next == end || !is_space(char_at(doc, next)) || is_eol(char_at(doc, next)) {
                break;
            }
            end = next;
        }
        return doc.next_char(end);
    }
    doc.next_char(end)
}

/// Where the unit containing `at` starts. A blank belongs to the unit before it.
fn unit_start(doc: &Doc, at: usize, long: bool) -> usize {
    let mut start = at;
    for _ in 0..WALK {
        if start == 0 {
            break;
        }
        let before = doc.prev_char(start);
        let a = char_at(doc, before);
        let b = char_at(doc, start);
        let joined = if is_space(a) || is_space(b) { true } else { same_run(a, b, long) };
        if !joined {
            break;
        }
        start = before;
    }
    start
}
fn same_run(a: char, b: char, long: bool) -> bool {
    if is_space(a) || is_space(b) {
        return false;
    }
    if long {
        return true;
    }
    category(a) == category(b)
}

fn char_at(doc: &Doc, at: usize) -> char {
    doc.slice(at, doc.next_char(at)).chars().next().unwrap_or('\0')
}
