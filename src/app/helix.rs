//! What helix's normal mode actually is: a range with an anchor and a head.
//!
//! Read from `helix-core/src/selection.rs` and `movement.rs`: a single cursor is a zero-width
//! [`Range`] (`Range::new(p, p)`), moving collapses the range onto the character (`put_cursor`),
//! and a motion that selects a word builds a range over that word alone. The block you see is
//! the range drawn one character wide — not the range itself.
use super::doc::Doc;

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

/// What a key sequence means once the count and any pending prefix are taken into account.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Step {
    Move {
        motion: Motion,
        count: usize,
    },
    Extend {
        motion: Motion,
        count: usize,
    },
    /// `;`: keep the head, drop the anchor.
    Collapse,
    /// `x`: select the line, then the next one, and so on.
    Line,
    /// `X`: grow the selection one line up.
    LineUp,
    Delete,
    Change,
    Yank,
    /// `R`: write the yank over the selection, staying in normal mode.
    Replace,
    /// `~`: swap the case of every character the selection covers.
    SwitchCase,
    /// `` ` ``: make the selection lowercase.
    ToLower,
    Paste {
        before: bool,
    },
    Insert(InsertKind),
    /// `J`: pull the next line onto this one.
    Join,
    Undo,
    Redo,
    SelectAll,
    Leave,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Key {
    Char(char),
    Escape,
}

/// A key that waits for one more character: `g` for `gg`, `f` for a find target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pending {
    Goto,
    Find { forward: bool, till: bool },
}

#[derive(Clone, Debug)]
pub(crate) struct Helix {
    pub(crate) mode: Mode,
    pub(crate) range: Range,
    pub(crate) count: Option<usize>,
    pending: Option<Pending>,
    /// Remembered for `xp`-style copies; the system clipboard is written alongside.
    pub(crate) paste: String,
}

impl Default for Helix {
    fn default() -> Self {
        Self {
            mode: Mode::Normal,
            range: Range::point(0),
            count: None,
            pending: None,
            paste: String::new(),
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
    /// then the key of the prefix that is waiting for the rest of the command (`3`, `2g`, `f`).
    ///
    /// hx keeps this beside the count because the two are typed together: `2g` is a count and a
    /// prefix, not two unrelated states.
    pub(crate) fn pending_text(&self) -> Option<String> {
        let mut text = self.count.map(|count| count.to_string()).unwrap_or_default();
        if let Some(pending) = &self.pending {
            text.push(match pending {
                Pending::Goto => 'g',
                Pending::Find { forward: true, till: false } => 'f',
                Pending::Find { forward: false, till: false } => 'F',
                Pending::Find { forward: true, till: true } => 't',
                Pending::Find { forward: false, till: true } => 'T',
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
            'G' if count > 1 => self.simple(Motion::GotoLine(count), 1),
            'G' => self.simple(Motion::FileEnd, count),
            ';' => Some(Step::Collapse),
            'x' => Some(Step::Line),
            'X' => Some(Step::LineUp),
            'J' => Some(Step::Join),
            'd' => Some(Step::Delete),
            'c' => Some(Step::Change),
            'y' => Some(Step::Yank),
            'R' => Some(Step::Replace),
            '~' => Some(Step::SwitchCase),
            '`' => Some(Step::ToLower),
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
            'v' => {
                if self.mode == Mode::Select {
                    self.mode = Mode::Normal;
                    None
                } else {
                    // Entering select mode takes the character under the cursor, so each
                    // following motion grows the range by one more.
                    self.mode = Mode::Select;
                    Some(Step::Extend { motion: Motion::Right, count: 1 })
                }
            }
            'g' => {
                // The count belongs to the command the prefix is starting, so it has to survive
                // until the second key arrives: `2g` is still waiting, not already a motion.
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
            _ => {
                self.count = None;
                None
            }
        }
    }

    fn after_pending(&mut self, pending: Pending, ch: char) -> Option<Step> {
        match pending {
            Pending::Goto => {
                // Every goto sub-command here jumps to a fixed place, so a count typed before
                // `g` has nothing to scale: it is dropped when the second key arrives.
                self.count = None;
                match ch {
                    'g' => self.simple(Motion::FileStart, 1),
                    'h' => self.simple(Motion::LineStart, 1),
                    'l' => self.simple(Motion::LineEnd, 1),
                    's' => self.simple(Motion::FirstNonBlank, 1),
                    'e' => self.simple(Motion::WordEnd, 1),
                    _ => None,
                }
            }
            Pending::Find { forward, till } => {
                let count = self.take_count();
                self.simple(Motion::Find { target: ch, forward, till }, count)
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
