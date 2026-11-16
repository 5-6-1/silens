//! Helix key mode: keys in, intents out.
//!
//! Helix is not "vim with different defaults" — its first rule is *selection first*: `d`, `c`,
//! `y` act on what is selected, and the motion that follows them is a range, not a jump. The
//! translator is a pure function of (state, key), so every rule is testable without a window:
//! [`Helix::feed`] says what a key means, [`super::helix_apply::apply`] is the only place that
//! touches a document.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Mode {
    Normal,
    Insert,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Key {
    Char(char),
    Escape,
}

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
    /// The whole row, line break included: `dd`, `cc`, `yy`.
    Line,
    FileStart,
    FileEnd,
    Find {
        target: char,
        forward: bool,
        till: bool,
    },
    GotoLine(usize),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Insert {
    Before,
    After,
    LineStart,
    LineEnd,
    LineBelow,
    LineAbove,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Step {
    Move {
        motion: Motion,
        count: usize,
        extend: bool,
    },
    /// `motion` is None when the operator acts on the selection it was given.
    Delete {
        motion: Option<Motion>,
        count: usize,
    },
    Change {
        motion: Option<Motion>,
        count: usize,
    },
    Yank {
        motion: Option<Motion>,
        count: usize,
    },
    Paste {
        before: bool,
        count: usize,
    },
    Insert(Insert),
    /// Leave whatever was pending and drop the selection.
    Escape,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Pending {
    Goto,
    Find { forward: bool, till: bool },
}

#[derive(Clone)]
pub(crate) struct Helix {
    mode: Mode,
    count: Option<usize>,
    pending: Option<Pending>,
    operator: Option<char>,
    selecting: bool,
    /// Helix's own register: `y` fills it, `p` reads it, so a test can drive a whole round trip
    /// without a clipboard.
    yank: String,
}

impl Default for Helix {
    fn default() -> Self {
        Self {
            mode: Mode::Normal,
            count: None,
            pending: None,
            operator: None,
            selecting: false,
            yank: String::new(),
        }
    }
}

impl Helix {
    pub(crate) fn mode(&self) -> Mode {
        self.mode
    }

    /// The text `p` would paste.
    pub(crate) fn yank(&self) -> &str {
        &self.yank
    }

    pub(crate) fn set_yank(&mut self, text: String) {
        self.yank = text;
    }

    pub(crate) fn set_mode(&mut self, mode: Mode) {
        self.mode = mode;
        if mode == Mode::Normal {
            self.clear();
        }
    }

    fn take_count(&mut self) -> usize {
        self.count.take().unwrap_or(1).max(1)
    }

    fn clear(&mut self) {
        self.count = None;
        self.pending = None;
        self.operator = None;
        self.selecting = false;
    }

    /// What this key means, given what is already half-typed.
    pub(crate) fn feed(&mut self, key: Key) -> Option<Step> {
        if self.mode == Mode::Insert {
            return match key {
                Key::Escape => {
                    self.set_mode(Mode::Normal);
                    Some(Step::Escape)
                }
                // Everything else is text, and text belongs to the editor.
                Key::Char(_) => None,
            };
        }

        if key == Key::Escape {
            let selecting = self.selecting;
            self.set_mode(Mode::Normal);
            return selecting.then_some(Step::Escape);
        }

        let Key::Char(ch) = key else { return None };

        // A half-typed prefix takes the next key first: `g`, `f`, `t`.
        if let Some(pending) = self.pending.take() {
            return match (pending, ch) {
                (Pending::Goto, 'g') => Some(self.motion(Motion::FileStart)),
                (Pending::Find { forward, till }, target) => {
                    Some(self.motion(Motion::Find { target, forward, till }))
                }
                _ => {
                    self.clear();
                    None
                }
            };
        }

        // A count in front of anything: `3w`, `12G`. A bare `0` is "start of line".
        if ch.is_ascii_digit() && !(ch == '0' && self.count.is_none()) {
            let digit = ch.to_digit(10).unwrap_or(0) as usize;
            let count = self.count.unwrap_or(0) * 10 + digit;
            self.count = Some(count.min(100_000));
            return None;
        }

        if let Some(operator) = self.operator.take() {
            return self.with_operator(operator, ch);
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
            'G' => {
                let count = self.count.take();
                Some(Step::Move {
                    motion: count.map_or(Motion::FileEnd, Motion::GotoLine),
                    count: 1,
                    extend: self.selecting,
                })
            }
            'g' => {
                self.pending = Some(Pending::Goto);
                None
            }
            'f' | 'F' | 't' | 'T' => {
                self.pending = Some(Pending::Find {
                    forward: ch == 'f' || ch == 't',
                    till: ch == 't' || ch == 'T',
                });
                None
            }
            'i' => self.insert(Insert::Before),
            'a' => self.insert(Insert::After),
            'I' => self.insert(Insert::LineStart),
            'A' => self.insert(Insert::LineEnd),
            'o' => self.insert(Insert::LineBelow),
            'O' => self.insert(Insert::LineAbove),
            'v' => {
                self.selecting = !self.selecting;
                // Keep the caret; the selection starts where it stands.
                Some(Step::Move { motion: Motion::Right, count: 0, extend: true })
            }
            'x' => {
                let count = self.take_count();
                Some(Step::Delete { motion: Some(Motion::Right), count })
            }
            // Selection first: with a range in hand the operators act on it, no motion asked.
            'd' if self.selecting => {
                self.selecting = false;
                Some(Step::Delete { motion: None, count: 1 })
            }
            'c' if self.selecting => {
                self.selecting = false;
                Some(Step::Change { motion: None, count: 1 })
            }
            'y' if self.selecting => {
                self.selecting = false;
                Some(Step::Yank { motion: None, count: 1 })
            }
            'd' | 'c' | 'y' => {
                self.operator = Some(ch);
                None
            }
            'p' => Some(Step::Paste { before: false, count: self.take_count() }),
            'P' => Some(Step::Paste { before: true, count: self.take_count() }),
            _ => {
                self.clear();
                None
            }
        }
    }

    fn insert(&mut self, kind: Insert) -> Option<Step> {
        self.set_mode(Mode::Insert);
        Some(Step::Insert(kind))
    }

    fn motion(&mut self, motion: Motion) -> Step {
        let count = self.take_count();
        Step::Move { motion, count, extend: self.selecting }
    }

    /// The key that follows an operator. The same key twice means "the whole line".
    fn with_operator(&mut self, operator: char, ch: char) -> Option<Step> {
        let count = self.take_count();
        let motion = match ch {
            'h' => Motion::Left,
            'j' => Motion::Down,
            'k' => Motion::Up,
            'l' => Motion::Right,
            'w' => Motion::WordForward,
            'b' => Motion::WordBack,
            'e' => Motion::WordEnd,
            '0' => Motion::LineStart,
            '$' => Motion::LineEnd,
            'G' => Motion::FileEnd,
            _ if ch == operator => Motion::Line,
            _ => {
                self.clear();
                return None;
            }
        };
        Some(match operator {
            'd' => Step::Delete { motion: Some(motion), count },
            'c' => Step::Change { motion: Some(motion), count },
            'y' => Step::Yank { motion: Some(motion), count },
            _ => return None,
        })
    }
}

#[cfg(test)]
#[path = "helix_tests.rs"]
mod helix_tests;
