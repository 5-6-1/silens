//! What helix's normal mode actually is: a range with an anchor and a head.
//!
//! Read from `helix-core/src/selection.rs` and `movement.rs`: a single cursor is a zero-width
//! [`Range`] (`Range::new(p, p)`), moving collapses the range onto the character (`put_cursor`),
//! and a motion that selects a word builds a range over that word alone. The block you see is
//! the range drawn one character wide — not the range itself.
use super::doc::Doc;
use super::helix_pending::Pending;
pub(crate) use super::helix_step::Step;

/// One selection. `anchor` is where it started, `head` where it ends; equal means a cursor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Range {
    pub(crate) anchor: usize,
    pub(crate) head: usize,
    /// The column a run of `j`/`k` aims at, kept across short lines (hx: `old_visual_position`).
    pub(crate) goal: Option<(usize, usize)>,
    /// `x` marks whole lines, so `d` takes the newline as well (hx's `linewise`).
    pub(crate) linewise: bool,
}

impl Range {
    pub(crate) const fn point(at: usize) -> Self {
        Self { anchor: at, head: at, goal: None, linewise: false }
    }

    pub(crate) const fn new(anchor: usize, head: usize) -> Self {
        Self { anchor, head, goal: None, linewise: false }
    }

    pub(crate) const fn is_empty(self) -> bool {
        self.anchor == self.head
    }

    pub(crate) fn from(&self) -> usize {
        self.anchor.min(self.head)
    }

    pub(crate) fn to(&self) -> usize {
        self.anchor.max(self.head)
    }

    /// The character the range sits on: the last one selected, or the head when empty.
    pub(crate) fn cursor(&self, doc: &Doc) -> usize {
        if self.head > self.anchor { doc.prev_char(self.head) } else { self.head }
    }

    /// What the editor paints and `d` deletes: an empty range still covers one character.
    pub(crate) fn min_width_1(&self, doc: &Doc) -> (usize, usize) {
        if self.is_empty() {
            (self.head, doc.next_char(self.head))
        } else {
            (self.from(), self.to())
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Mode {
    #[default]
    Normal,
    Select,
    Insert,
}

/// A motion. The names are helix's `WordMotionTarget` subset we implement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Motion {
    Left,
    Right,
    Up,
    Down,
    WordNext,
    WordPrev,
    WordEnd,
    LongWordNext,
    LongWordPrev,
    LongWordEnd,
    LineStart,
    LineEnd,
    FirstNonBlank,
    FileStart,
    FileEnd,
    GotoLine(usize),
    Find { target: char, forward: bool, till: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum InsertKind {
    Before,
    After,
    LineStart,
    LineEnd,
    LineBelow,
    LineAbove,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Key {
    Char(char),
    Escape,
}

#[derive(Clone, Debug)]
pub(crate) struct Helix {
    pub(crate) mode: Mode,
    pub(crate) range: Range,
    /// The selections after the primary one; `C` adds to them and every step runs at each.
    pub(crate) others: Vec<Range>,
    pub(crate) count: Option<usize>,
    pending: Option<Pending>,
    /// Remembered for `xp`-style copies; the system clipboard is written alongside.
    pub(crate) paste: String,
    /// What `.` repeats: the insert command that was used last and the text typed under it.
    pub(crate) last_insert: Option<(InsertKind, String)>,
    /// Where the last change started, for `g.` (hx's `goto_last_modification`).
    pub(crate) last_change: Option<usize>,
}

impl Default for Helix {
    fn default() -> Self {
        Self {
            mode: Mode::Normal,
            range: Range::point(0),
            others: Vec::new(),
            count: None,
            pending: None,
            paste: String::new(),
            last_insert: None,
            last_change: None,
        }
    }
}

impl Helix {
    pub(crate) fn set_mode(&mut self, mode: Mode) {
        self.mode = mode;
        self.pending = None;
        self.count = None;
    }

    fn take_count(&mut self) -> usize {
        self.count.take().unwrap_or(1)
    }

    /// The keys typed but not yet run, as hx spells them in its prompt line: the count first,
    /// then the prefix key (`3`, `2g`, `f`) — the two are typed together, not two states.
    pub(crate) fn pending_text(&self) -> Option<String> {
        let mut text = self.count.map(|count| count.to_string()).unwrap_or_default();
        if let Some(pending) = &self.pending {
            text.push(match pending {
                Pending::Goto => 'g',
                Pending::Find { forward: true, till: false } => 'f',
                Pending::Find { forward: false, till: false } => 'F',
                Pending::Find { forward: true, till: true } => 't',
                Pending::Find { forward: false, till: true } => 'T',
                Pending::Replace => 'r',
                Pending::View => 'z',
            });
        }
        (!text.is_empty()).then_some(text)
    }

    /// Reads one key. `None` means it starts nothing yet (a count, a prefix, an insert switch).
    pub(crate) fn feed(&mut self, key: Key) -> Option<Step> {
        if self.mode == Mode::Insert {
            if key == Key::Escape {
                self.set_mode(Mode::Normal);
                return Some(Step::Leave);
            }
            return None;
        }

        let Key::Char(ch) = key else {
            self.set_mode(Mode::Normal);
            self.pending = None;
            self.count = None;
            return Some(Step::Leave);
        };

        if let Some(pending) = self.pending.take() {
            return self.after_pending(pending, ch);
        }

        if ch.is_ascii_digit() && !(ch == '0' && self.count.is_none()) {
            let digit = ch.to_digit(10).unwrap_or(0) as usize;
            let count = self.count.unwrap_or(0);
            self.count = Some(count.saturating_mul(10).saturating_add(digit));
            return None;
        }

        let count = self.take_count();
        match ch {
            'h' => self.simple(Motion::Left, count),
            'j' => self.simple(Motion::Down, count),
            'k' => self.simple(Motion::Up, count),
            'l' => self.simple(Motion::Right, count),
            'w' => self.simple(Motion::WordNext, count),
            'b' => self.simple(Motion::WordPrev, count),
            'e' => self.simple(Motion::WordEnd, count),
            'W' => self.simple(Motion::LongWordNext, count),
            'B' => self.simple(Motion::LongWordPrev, count),
            'E' => self.simple(Motion::LongWordEnd, count),
            '0' => self.simple(Motion::LineStart, 1),
            '$' => self.simple(Motion::LineEnd, 1),
            // hx binds neither `G` nor `<n>G`: the last-line jump is `ge`, `G` is `Debug`.
            ';' => Some(Step::Collapse),
            'x' => Some(Step::Line { count }),
            'X' => Some(Step::LineBounds),
            'J' => Some(Step::Join),
            'd' => Some(Step::Delete),
            'c' => Some(Step::Change),
            'y' => Some(Step::Yank),
            'R' => Some(Step::Replace),
            'r' => {
                self.pending = Some(Pending::Replace);
                None
            }
            '~' => Some(Step::SwitchCase),
            '`' => Some(Step::ToLower),
            // `*` is hx's `search_selection_detect_word_boundaries`: the same register fill as
            // `Alt-*`, with `\b` around a selection that starts and ends on a word.
            '*' => Some(Step::SearchSelectionWord),
            'p' => Some(Step::Paste { before: false }),
            'P' => Some(Step::Paste { before: true }),
            'i' => self.enter(InsertKind::Before),
            'a' => self.enter(InsertKind::After),
            'I' => self.enter(InsertKind::LineStart),
            'A' => self.enter(InsertKind::LineEnd),
            'o' => self.enter(InsertKind::LineBelow),
            'O' => self.enter(InsertKind::LineAbove),
            'u' => Some(Step::Undo),
            'U' => Some(Step::Redo),
            '%' => Some(Step::SelectAll),
            // hx's `_` is `trim_selections`: every selection loses the blanks at its two ends.
            '_' => Some(Step::Trim),
            '&' => Some(Step::AlignSelections),
            '(' => Some(Step::RotateSelections { forward: false, count }),
            ')' => Some(Step::RotateSelections { forward: true, count }),
            'C' => Some(Step::CopyOnNextLine { count }),
            ',' => Some(Step::KeepPrimary),
            'v' => {
                // hx's `select_mode` only switches mode; a point needs the block made here.
                if self.mode == Mode::Select {
                    self.mode = Mode::Normal;
                    None
                } else {
                    self.mode = Mode::Select;
                    Some(Step::SelectMode)
                }
            }
            'g' => {
                // The count belongs to the command the prefix starts, so it survives `g`.
                self.count = (count > 1).then_some(count);
                self.pending = Some(Pending::Goto);
                None
            }
            'f' => {
                self.count = (count > 1).then_some(count);
                self.pending = Some(Pending::Find { forward: true, till: false });
                None
            }
            'F' => {
                self.count = (count > 1).then_some(count);
                self.pending = Some(Pending::Find { forward: false, till: false });
                None
            }
            't' => {
                self.count = (count > 1).then_some(count);
                self.pending = Some(Pending::Find { forward: true, till: true });
                None
            }
            'T' => {
                self.count = (count > 1).then_some(count);
                self.pending = Some(Pending::Find { forward: false, till: true });
                None
            }
            'z' | 'Z' => {
                // hx's view mode moves the window, not the selection; `Z` is its sticky twin,
                // which this port treats as one-shot.
                self.pending = Some(Pending::View);
                None
            }
            // `G` is hx's `goto_line` and needs its count; bare `G` is nothing.
            'G' if count > 1 => self.simple(Motion::GotoLine(count), 1),
            _ => {
                self.count = None;
                None
            }
        }
    }

    fn after_pending(&mut self, pending: Pending, ch: char) -> Option<Step> {
        match pending {
            Pending::Goto => {
                // `3gg` is hx's `goto_line`: the count a `g` prefix names is the line number.
                let count = self.take_count();
                match ch {
                    'g' if count > 1 => self.simple(Motion::GotoLine(count), 1),
                    'g' => self.simple(Motion::FileStart, 1),
                    'h' => self.simple(Motion::LineStart, 1),
                    'l' => self.simple(Motion::LineEnd, 1),
                    's' => self.simple(Motion::FirstNonBlank, 1),
                    // hx's `ge` is `goto_last_line`, not a word motion: `e` alone is the word
                    // end, `g e` goes to the end of the buffer.
                    'e' => self.simple(Motion::FileEnd, 1),
                    'n' | 'p' => Some(Step::SwitchTab { forward: ch == 'n' }),
                    // hx's `g.` is `goto_last_modification`.
                    '.' => Some(Step::LastChange),
                    // `gw` labels the words on screen; hx binds it to `goto_word`.
                    'w' => Some(Step::GotoWord),
                    _ => None,
                }
            }
            Pending::Find { forward, till } => {
                let count = self.take_count();
                self.simple(Motion::Find { target: ch, forward, till }, count)
            }
            Pending::Replace => {
                self.take_count();
                Some(Step::ReplaceChar(ch))
            }
            Pending::View => {
                self.take_count();
                Some(super::helix_pending::view_step(ch))
            }
        }
    }

    fn simple(&mut self, motion: Motion, count: usize) -> Option<Step> {
        Some(if self.mode == Mode::Select {
            Step::Extend { motion, count }
        } else {
            Step::Move { motion, count }
        })
    }

    fn enter(&mut self, kind: InsertKind) -> Option<Step> {
        self.mode = Mode::Insert;
        Some(Step::Insert(kind))
    }
}

#[cfg(test)]
#[path = "helix_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "helix_session_tests.rs"]
mod session_tests;
