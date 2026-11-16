//! Helix's key map, translated: a key becomes an intent, and nothing else.
//!
//! Helix is not vim with different letters. A normal-mode cursor is a **one-character
//! selection**, every motion *extends* that selection, and `d`, `c` and `y` act on whatever is
//! selected — there is no `d` waiting for a motion. That is why the tutor's first exercise is
//! "move to the extra character and press `d`": the selection is already that character.
//!
//! So this module keeps one anchor alongside the mode. A motion in normal mode anchors at the
//! cursor it started from; the same motion in select mode (`v`) keeps the anchor it had. The
//! document owns the other end — its caret — and `helix_apply` turns the pair into a real
//! selection. Nothing here touches text.

/// The three modes a reader can be in. `Select` is Helix's `v`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum Mode {
    #[default]
    Normal,
    Select,
    Insert,
}

/// One key, already stripped of modifiers. Helix's own bindings are unmodified; the chords that
/// stay (`Ctrl+S`, `Ctrl+F`) are the editor's, not the mode's.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Key {
    Char(char),
    Escape,
}

/// Where a motion takes the cursor.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Motion {
    Left,
    Right,
    Up,
    Down,
    WordForward,
    WordBack,
    WordEnd,
    LineStart,
    LineEnd,
    FirstNonBlank,
    FileStart,
    FileEnd,
    GotoLine(usize),
    Find { target: char, forward: bool, till: bool },
}

/// Where `i`, `a`, `I`, `A`, `o` and `O` put the caret before inserting.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum InsertKind {
    Before,
    After,
    LineStart,
    LineEnd,
    LineBelow,
    LineAbove,
}

/// What a key asked for, in terms of the document. `Move` carries the whole selection decision
/// so that the caller does not have to remember what mode it was in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Step {
    Move {
        motion: Motion,
        count: usize,
        extend: bool,
    },
    /// `x`: select the line the cursor is on.
    Line,
    Delete,
    Change,
    Yank,
    Paste {
        before: bool,
    },
    Insert(InsertKind),
    Leave,
    /// `v`: start selecting, keeping the character under the cursor as the first one.
    Select,
    /// `v` again: one character under the cursor, as in normal mode.
    Unselect,
    Undo,
    Redo,
    SelectAll,
}

#[derive(Clone, Copy)]
enum Pending {
    Goto,
    Find { forward: bool, till: bool },
}

/// The translator's whole state: a mode, an anchor, a count, and a key waiting for its argument.
#[derive(Clone, Default)]
pub(crate) struct Helix {
    mode: Mode,
    anchor: usize,
    count: Option<usize>,
    pending: Option<Pending>,
    last_find: Option<(char, bool, bool)>,
    /// What `y` and `d` put aside. Helix's register is not the system clipboard: a click in
    /// another window must not change what `p` pastes.
    paste: String,
}

impl Helix {
    pub(crate) fn mode(&self) -> Mode {
        self.mode
    }

    /// The end the selection was anchored at.
    pub(crate) fn anchor(&self) -> usize {
        self.anchor
    }

    pub(crate) fn set_anchor(&mut self, anchor: usize) {
        self.anchor = anchor;
    }

    pub(crate) fn paste_buffer(&self) -> &str {
        &self.paste
    }

    pub(crate) fn set_paste_buffer(&mut self, text: String) {
        self.paste = text;
    }

    pub(crate) fn set_mode(&mut self, mode: Mode) {
        self.mode = mode;
        self.count = None;
        self.pending = None;
        if mode != Mode::Select {
            // A new normal-mode selection is whatever the next motion says; leaving select mode
            // must not keep extending from an anchor the reader has forgotten about.
            self.anchor = 0;
        }
    }

    fn set_count(&mut self, count: Option<usize>) {
        self.count = count;
    }

    /// Read one key. `None` means "nothing to do" — the key was a count, a prefix, or unknown.
    pub(crate) fn feed(&mut self, key: Key) -> Option<Step> {
        if self.mode == Mode::Insert {
            if key == Key::Escape {
                self.mode = Mode::Normal;
                return Some(Step::Leave);
            }
            return None;
        }
        if let Some(pending) = self.pending {
            self.pending = None;
            return match (pending, key) {
                (Pending::Goto, Key::Char('g')) => Some(self.motion(Motion::FileStart)),
                (Pending::Goto, Key::Char('h')) => Some(self.motion(Motion::LineStart)),
                (Pending::Goto, Key::Char('l')) => Some(self.motion(Motion::LineEnd)),
                (Pending::Goto, Key::Char('s')) => Some(self.motion(Motion::FirstNonBlank)),
                (Pending::Find { forward, till }, Key::Char(target)) => {
                    self.last_find = Some((target, forward, till));
                    Some(self.motion(Motion::Find { target, forward, till }))
                }
                _ => None,
            };
        }
        let Key::Char(ch) = key else {
            // Escape in normal or select mode: one selection again, nothing pending.
            self.set_mode(Mode::Normal);
            return Some(Step::Unselect);
        };
        if ch.is_ascii_digit() && !(ch == '0' && self.count.is_none()) {
            let digit = ch.to_digit(10).expect("a digit") as usize;
            let count = self.count.unwrap_or(0) * 10 + digit;
            self.set_count(Some(count));
            return None;
        }
        match ch {
            'h' => Some(self.motion(Motion::Left)),
            'j' => Some(self.motion(Motion::Down)),
            'k' => Some(self.motion(Motion::Up)),
            'l' => Some(self.motion(Motion::Right)),
            'w' => Some(self.motion(Motion::WordForward)),
            'b' => Some(self.motion(Motion::WordBack)),
            'e' => Some(self.motion(Motion::WordEnd)),
            '0' => Some(self.motion(Motion::LineStart)),
            '$' => Some(self.motion(Motion::LineEnd)),
            'g' => {
                self.count = None;
                self.pending = Some(Pending::Goto);
                None
            }
            'G' => {
                let step = match self.count.take() {
                    Some(line) => Step::Move {
                        motion: Motion::GotoLine(line),
                        count: 1,
                        extend: self.mode == Mode::Select,
                    },
                    None => self.motion(Motion::FileEnd),
                };
                Some(step)
            }
            'f' | 'F' | 't' | 'T' => {
                self.count = None;
                self.pending = Some(Pending::Find {
                    forward: ch == 'f' || ch == 't',
                    till: ch == 't' || ch == 'T',
                });
                None
            }
            ';' | ',' => {
                let (target, forward, till) = self.last_find?;
                let forward = if ch == ';' { forward } else { !forward };
                Some(self.motion(Motion::Find { target, forward, till }))
            }
            // `x` selects the line; `d` next to it is how you delete a line in Helix.
            'x' => {
                self.count = None;
                Some(Step::Line)
            }
            'd' => {
                self.count = None;
                Some(Step::Delete)
            }
            'c' => {
                self.count = None;
                Some(Step::Change)
            }
            'y' => {
                self.count = None;
                Some(Step::Yank)
            }
            'p' => Some(Step::Paste { before: false }),
            'P' => Some(Step::Paste { before: true }),
            'i' => Some(self.insert(InsertKind::Before)),
            'a' => Some(self.insert(InsertKind::After)),
            'I' => Some(self.insert(InsertKind::LineStart)),
            'A' => Some(self.insert(InsertKind::LineEnd)),
            'o' => Some(self.insert(InsertKind::LineBelow)),
            'O' => Some(self.insert(InsertKind::LineAbove)),
            'v' => {
                let select = self.mode == Mode::Select;
                self.set_mode(if select { Mode::Normal } else { Mode::Select });
                Some(if select { Step::Unselect } else { Step::Select })
            }
            'u' => {
                self.count = None;
                Some(Step::Undo)
            }
            'U' => {
                self.count = None;
                Some(Step::Redo)
            }
            '%' => {
                self.count = None;
                Some(Step::SelectAll)
            }
            _ => {
                self.count = None;
                None
            }
        }
    }

    fn motion(&mut self, motion: Motion) -> Step {
        let count = self.count.take().unwrap_or(1).max(1);
        Step::Move { motion, count, extend: self.mode == Mode::Select }
    }

    fn insert(&mut self, kind: InsertKind) -> Step {
        self.count = None;
        self.mode = Mode::Insert;
        Step::Insert(kind)
    }
}

#[cfg(test)]
#[path = "helix_tests.rs"]
mod tests;
