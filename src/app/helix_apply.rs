//! Applying one helix step to the document.
//!
//! The range in [`Helix`] is the truth: a step moves it, edits through it, and then the range is
//! copied back onto the document's caret and selection so the editor draws and types where helix
//! says. `d`, `c`, `y` act on the range's `min_width_1` — an empty range still covers the
//! character it sits on, which is why `d` alone deletes one character.
use super::doc::Doc;
use super::helix::{Helix, InsertKind, Mode, Motion, Range, Step};
use super::helix_motion;

#[derive(Default)]
pub(crate) struct Done {
    pub(crate) changed: bool,
    /// One entry per selection the step took text from; hx keeps them as separate register values.
    pub(crate) yanked: Vec<String>,
    pub(crate) insert: bool,
    /// `Some(forward)` when the step asks the window to switch buffers instead of the document.
    pub(crate) tab: Option<bool>,
    /// A sentence for the prompt row, when the step has nothing to do but say why.
    pub(crate) note: Option<&'static str>,
}

pub(crate) fn apply(doc: &mut Doc, step: Step, helix: &mut Helix, clipboard: Option<&str>) -> Done {
    let mut done = Done::default();
    match step {
        Step::Move { motion, count } => {
            helix.range = helix_motion::apply(doc, helix.range, motion, count, false);
            sync(doc, helix.range);
        }
        Step::Extend { motion, count } => {
            helix.range = extend(doc, helix.range, motion, count);
            sync(doc, helix.range);
        }
        Step::Collapse => {
            // hx's `collapse_selection` keeps the cursor, and the cursor of a forward range is the
            // character before its head — `w;` on "one two three" lands on the blank, not on `t`.
            let at = helix.range.cursor(doc);
            helix.range = Range::point(at);
            sync(doc, helix.range);
        }
        Step::Line { count } => {
            helix.range = select_line(doc, helix.range, count);
            sync(doc, helix.range);
        }
        Step::SelectMode => {
            // hx's `select_mode` only switches mode, because its normal-mode selection is already
            // one character wide. This port keeps a point there, so an empty range becomes the
            // block here and a range that already covers text is left exactly as it was —
            // extending the latter ate the comma after a match in `A-*` + `v n c`.
            helix.range = widen(doc, helix.range);
            helix.others = helix.others.iter().map(|range| widen(doc, *range)).collect();
            sync(doc, helix.range);
        }
        Step::LineBounds => {
            helix.range = line_bounds(doc, helix.range);
            sync(doc, helix.range);
        }
        Step::Delete | Step::Change | Step::Yank | Step::DeleteNoyank | Step::ChangeNoyank => {
            // hx's `delete_by_selection` takes every range exactly as it is: a linewise `x`
            // already reaches past the line break, so nothing is extended here. `c` then opens a
            // line above the cursor, which is what keeps `x c` on "abc\ndef" at "\ndef".
            let (from, to) = helix.range.min_width_1(doc);
            let text = doc.slice(from, to);
            // `Alt-d` and `Alt-c` leave the register alone: hx spells them `_noyank`.
            let noyank = matches!(step, Step::DeleteNoyank | Step::ChangeNoyank);
            match step {
                Step::Yank => done.yanked.push(text),
                _ => {
                    if from < to {
                        doc.replace_range(from, to, "");
                        done.changed = true;
                        if !noyank {
                            done.yanked.push(text);
                        }
                        // hx's `change_selection` on whole lines deletes the line and then opens
                        // one above the cursor (`open(Open::Above)`), so `x c` leaves an empty
                        // line to type on instead of eating the break: "abc\ndef" + `xc` is
                        // "\ndef", not "def".
                        if helix.range.linewise && matches!(step, Step::Change | Step::ChangeNoyank)
                        {
                            doc.replace_range(from, from, "\n");
                        }
                    }
                    helix.range = Range::point(from);
                    sync(doc, helix.range);
                    if matches!(step, Step::Change | Step::ChangeNoyank) {
                        helix.set_mode(Mode::Insert);
                        done.insert = true;
                    }
                }
            }
        }
        Step::Replace => {
            // hx's `R` writes the yank over the selection and stays in normal mode, unlike `c`
            // which opens a hole for typing.
            let text = clipboard.unwrap_or(&helix.paste).to_owned();
            if !text.is_empty() {
                let (from, to) = helix.range.min_width_1(doc);
                doc.replace_range(from, to, &text);
                done.changed = true;
                // hx selects what it wrote — `lyhR` on "ab" leaves "bb" with the cursor on the
                // first `b`, not after it.
                helix.range = Range::new(from, from + text.len());
                sync(doc, helix.range);
            }
        }
        Step::ReplaceChar(ch) => {
            // hx's `r` writes the character once per character the selection covers: `x r X` on
            // "abcd" fills the whole line, and a two-character selection becomes two copies.
            let (from, to) = helix.range.min_width_1(doc);
            let text: String = doc.slice(from, to).chars().map(|_| ch).collect();
            doc.replace_range(from, to, &text);
            done.changed = true;
            helix.range = Range::new(from, from + text.len());
            sync(doc, helix.range);
        }
        Step::SwitchCase | Step::ToLower | Step::UpperCase => {
            // The selection keeps its extent: `~` on "ab" leaves "AB" selected, so the next key
            // acts on the same characters. A case change can alter the byte length (`ß`), so the
            // range is rebuilt from the text that replaced it instead of being left alone.
            let (from, to) = helix.range.min_width_1(doc);
            let text = doc.slice(from, to);
            let swapped = match step {
                Step::ToLower => text.to_lowercase(),
                Step::UpperCase => text.to_uppercase(),
                _ => text
                    .chars()
                    .map(|ch| {
                        if ch.is_uppercase() {
                            ch.to_lowercase().collect::<String>()
                        } else {
                            ch.to_uppercase().collect::<String>()
                        }
                    })
                    .collect::<String>(),
            };
            if swapped != text {
                doc.replace_range(from, to, &swapped);
                done.changed = true;
                let backwards = helix.range.head < helix.range.anchor;
                let end = from + swapped.len();
                helix.range = if backwards { Range::new(end, from) } else { Range::new(from, end) };
                sync(doc, helix.range);
            }
        }
        Step::Paste { before } => {
            let text = clipboard.unwrap_or(&helix.paste).to_owned();
            if !text.is_empty() {
                // hx's selection covers one character, so `p` goes after it: `ylp` gives "xyzx".
                let (from, to) = helix.range.min_width_1(doc);
                let at = if before { from } else { to };
                doc.replace_range(at, at, &text);
                done.changed = true;
                // hx selects the pasted text: `ywp` on "abc def" puts the cursor on the `a` it
                // pasted (1:5), it does not step past it.
                helix.range = Range::new(at, at + text.len());
                sync(doc, helix.range);
            }
        }
        Step::Insert(kind) => {
            // A fresh insert starts a fresh recording; `.` reads it when the session is over.
            helix.last_insert = Some((kind, String::new()));
            // `o` and `O` open a NEW line: hx inserts a break and leaves the caret there.
            let at = match kind {
                InsertKind::LineBelow => {
                    let at = line_break_start(doc, doc.line_col(helix.range.cursor(doc)).0);
                    doc.replace_range(at, at, "\n");
                    doc.next_char(at)
                }
                InsertKind::LineAbove => {
                    let at = doc.index_of(doc.line_col(helix.range.cursor(doc)).0, 0);
                    doc.replace_range(at, at, "\n");
                    at
                }
                kind => insert_point(doc, helix.range, kind),
            };
            helix.range = Range::point(at);
            sync(doc, helix.range);
            helix.set_mode(Mode::Insert);
            doc.session(true);
            done.insert = true;
        }
        Step::Join | Step::JoinSelections => {
            done.changed = join(doc, helix.range);
            helix.range = Range::point(helix.range.cursor(doc).min(doc.len()));
            sync(doc, helix.range);
        }
        Step::Undo => {
            done.changed = doc.undo();
            helix.range = Range::point(helix.range.cursor(doc));
            sync(doc, helix.range);
        }
        Step::Redo => {
            done.changed = doc.redo();
            helix.range = Range::point(helix.range.cursor(doc));
            sync(doc, helix.range);
        }
        Step::SelectAll => {
            helix.range = Range::new(0, doc.len());
            sync(doc, helix.range);
        }
        Step::SwitchTab { forward } => done.tab = Some(forward),
        Step::CopyOnNextLine { .. }
        | Step::CopyOnPrevLine { .. }
        | Step::KeepPrimary
        | Step::FlipSelections
        | Step::ForwardSelections
        | Step::RemovePrimary
        | Step::MergeSelections
        | Step::MergeConsecutive
        | Step::ShrinkToLineBounds
        | Step::SearchSelection
        | Step::RotateForward
        | Step::RotateBackward
        | Step::AlignSelections
        | Step::RotateSelections { .. } => {}
        Step::Leave => doc.session(false),
    }
    // hx leaves SELECT mode as soon as a command edits the text; the range stays.
    if done.changed && helix.mode == Mode::Select {
        helix.set_mode(Mode::Normal);
    }
    done
}

/// Joins the lines a selection covers, transcribing hx's `join_selections_impl`; `Alt-J` writes
/// a run of lines with each line break turned into one space.
///
/// One edit per line break inside the selection: the break and the next line's leading blanks go,
/// a single space takes their place, and a next line that holds nothing but blanks adds no space.
/// The first line's own trailing blanks stay — hx measures `a  \n  b` joined as `a   b`.
fn join(doc: &mut Doc, range: Range) -> bool {
    let (first, mut last) = rows_touched(doc, range);
    if first == last {
        if last + 1 >= doc.line_count() {
            return false;
        }
        last += 1;
    }
    let mut changed = false;
    for line in (first..last).rev() {
        let start = line_break_start(doc, line);
        let mut end = doc.index_of(line + 1, 0);
        while end < doc.len() {
            let ch = super::helix_word::char_at(doc, end);
            if ch != ' ' && ch != '\t' {
                break;
            }
            end += ch.len_utf8();
        }
        let blank = end == line_break_start(doc, line + 1);
        doc.replace_range(start, end, if blank { "" } else { " " });
        changed = true;
    }
    changed
}

/// The rows a selection touches, by hx's `Range::line_range` rule: the row of `from` through the
/// row of the character before `to`.
fn rows_touched(doc: &Doc, range: Range) -> (usize, usize) {
    let (first, _) = doc.line_col(range.from());
    let last = doc.prev_char(range.to()).max(range.from());
    let (last, _) = doc.line_col(last);
    (first, last)
}

/// Mirrors the range onto the document, so drawing and typing follow helix.
///
/// The document keeps an anchor and one caret, and the caret is the block hx draws. A
/// backwards range (`b` leaves anchor 6, head 4) has to put the caret at `from`, or the block
/// sat on the word's last character instead of its first.
pub(crate) fn sync(doc: &mut Doc, range: Range) {
    let from = range.from().min(doc.len());
    let to = range.to().min(doc.len());
    if range.head < range.anchor {
        doc.move_caret(to, false);
        if to != from {
            doc.move_caret(from, true);
        }
    } else {
        doc.move_caret(from, false);
        if to != from {
            doc.move_caret(to, true);
        }
    }
}

/// hx's `extend_word_impl`: the word motion decides where the caret goes and the anchor stays,
/// which is what makes `w` in Select mode grow the selection instead of replacing it.
/// hx's `select_mode`: a point becomes the one-character block its normal mode already has.
fn widen(doc: &Doc, range: Range) -> Range {
    if range.from() != range.to() || range.to() >= doc.len() {
        return range;
    }
    Range::new(range.anchor, doc.next_char(range.to()))
}

fn extend(doc: &Doc, range: Range, motion: Motion, count: usize) -> Range {
    let moved = helix_motion::apply(doc, range, motion, count, true);
    let word = matches!(
        motion,
        Motion::WordNext
            | Motion::WordPrev
            | Motion::WordEnd
            | Motion::LongWordNext
            | Motion::LongWordPrev
            | Motion::LongWordEnd
    );
    if word {
        // hx measures `vww` as one word further each time: the head lands on the far end of the
        // word motion, not one character short of it.
        if moved.head >= moved.anchor {
            Range::new(range.anchor, moved.to())
        } else {
            // A backward word motion keeps the whole character the caret sits on, which is why
            // `v b` in the middle of "one" takes the three characters, not two.
            Range::new(range.min_width_1(doc).1, moved.from())
        }
    } else {
        moved
    }
}

/// hx's `select_line_impl(Extend::Below)`: `x` takes the lines the selection covers, and one
/// more line per count once the selection already fills them. The range runs through the last
/// line's break, which is why `xd` removes the whole line.
fn select_line(doc: &Doc, range: Range, count: usize) -> Range {
    let fewest = |a: usize, b: usize| (a + b).min(doc.line_count());
    let (start_line, end_line) = (doc.line_col(range.from()).0, doc.line_col(range.to()).0);
    let start = doc.index_of(start_line, 0);
    // hx counts lines, not presses: `2x` on "aaa\nbbb\nccc" takes the first two lines, and `x x`
    // lands on the same selection, so a range that already spans whole lines extends from its end.
    let count = count.max(1);
    // The last line the range already covers comes from the character before `to`, so a selection
    // ending exactly on a line break still belongs to the line it covers.
    let last_line = doc.line_col(doc.prev_char(range.to()).max(range.from())).0;
    let at_bounds = range.from() == start && range.to() == doc.index_of(last_line + 1, 0);
    let target = if at_bounds { fewest(last_line, count + 1) } else { fewest(start_line, count) };
    // hx records the selection as linewise here (`Selection::with_direction` plus the line check
    // in `selection_is_linewise`), which is what makes `c` keep the break and `C` skip the short
    // lines instead of sliding a column.
    let mut picked = if range.head >= range.anchor {
        Range::new(start, doc.index_of(target, 0))
    } else {
        Range::new(doc.index_of(fewest(end_line, 1), 0), doc.index_of(fewest(start_line, count), 0))
    };
    picked.linewise = true;
    picked
}

/// hx's `extend_to_line_bounds` (`X`): the whole lines the selection touches, its direction kept.
fn line_bounds(doc: &Doc, range: Range) -> Range {
    // hx's `Range::line_range` reads the line of the character BEFORE `to`, so a selection whose
    // end sits exactly on a line break belongs to the line it covers. Reading `to`'s own line
    // instead makes `X` grow a line on every second press — `XX` has to be `X`.
    let (start_line, _) = doc.line_col(range.from());
    let last = doc.prev_char(range.to()).max(range.from());
    let (end_line, _) = doc.line_col(last);
    let start = doc.index_of(start_line, 0);
    let end = doc.index_of((end_line + 1).min(doc.line_count()), 0);
    if range.head < range.anchor { Range::new(end, start) } else { Range::new(start, end) }
}

pub(crate) fn line_break_start(doc: &Doc, row: usize) -> usize {
    let next = doc.index_of(row + 1, 0);
    if next == 0 { doc.len() } else { doc.prev_char(next) }
}

fn insert_point(doc: &Doc, range: Range, kind: InsertKind) -> usize {
    let (row, _) = doc.line_col(range.cursor(doc));
    match kind {
        InsertKind::Before => range.from(),
        InsertKind::After => doc.next_char(range.to().saturating_sub(1).max(range.from())),
        InsertKind::LineStart => doc.index_of(row, 0),
        InsertKind::LineEnd => line_break_start(doc, row),
        InsertKind::LineBelow => {
            let end = line_break_start(doc, row);
            if end == doc.len() { doc.len() } else { doc.next_char(end) }
        }
        InsertKind::LineAbove => doc.index_of(row, 0),
    }
}
