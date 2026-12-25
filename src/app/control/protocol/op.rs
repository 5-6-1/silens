//! One intent, one outcome.
//!
//! The menu, a keystroke, `--cmd` and the MCP adapter all end up asking for the same thing — "save",
//! "go to line 900 000", "fold this block". Until they share a vocabulary each adapter repeats the
//! body and the answer, and the copies drift: a save that forgot to re-derive the modified mark, a
//! `--cmd save` that said `ok saved` while the file was untouched.
//!
//! So an [`Op`] is the verb as data, [`App::run`] is the only place that changes state for it, and
//! [`Reply`] is the outcome every adapter renders its own way (status line, one command line, JSON).

use crate::control::Command;

/// A state-changing intent. Queries (`status`, `tabs`, `outline`) are not ops: they change nothing
/// and answer from the live window directly.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Op {
    Open(std::path::PathBuf),
    Goto(usize),
    Select {
        start: usize,
        end: usize,
    },
    Insert {
        row: usize,
        column: usize,
        text: String,
    },
    Replace {
        query: String,
        text: String,
    },
    Config(String),
    Syntax(String),
    OutlinePanel(bool),
    Typography(Option<(String, f32)>),
    Save,
    Fold(Option<usize>),
    Unfold,
    /// `tab <index>`: make that tab the active one.
    Tab(usize),
    Undo,
    Redo,
    /// `lang <code>`: the interface language; `auto` follows the system.
    Lang(String),
    /// `settings set <key> <value>`: one value of the settings file.
    SettingsSet {
        key: String,
        value: String,
    },
    /// `attach <name>`: mount a configuration layer, last in the list.
    Attach(String),
    /// `pack import <path>`: take a configuration pack's files in.
    PackImport(String),
    /// `pack export <name> <path>`: write one back out.
    PackExport(String, String),
    /// `pack remove <name>`: take its files away again.
    PackRemove(String),
    /// `detach <name>`: unmount it, leaving its file alone.
    Detach(String),
    /// `remove <name>`: delete a layer the reader wrote, and unmount it.
    Remove(String),
    Close,
    Quit,
}

impl Op {
    /// The command channel names a subset of these; `None` means "not an op" — the caller should
    /// answer it as a query.
    pub(crate) fn from_command(command: &Command) -> Option<Self> {
        Some(match command {
            Command::Open(path) => Self::Open(path.clone()),
            Command::Goto(line) => Self::Goto(*line),
            Command::Select(start, end) => Self::Select { start: *start, end: *end },
            Command::Insert(row, column, text) => {
                Self::Insert { row: *row, column: *column, text: text.clone() }
            }
            Command::Replace(query, text) => {
                Self::Replace { query: query.clone(), text: text.clone() }
            }
            Command::Config(name) => Self::Config(name.clone()),
            Command::Syntax(language) => Self::Syntax(language.clone()),
            Command::OutlinePanel(open) => Self::OutlinePanel(*open),
            Command::Typography(change) => Self::Typography(change.clone()),
            Command::Save => Self::Save,
            Command::Fold(line) => Self::Fold(*line),
            Command::Unfold => Self::Unfold,
            Command::Tab(index) => Self::Tab(*index),
            Command::Undo => Self::Undo,
            Command::Redo => Self::Redo,
            Command::Lang(code) => Self::Lang(code.clone()),
            Command::SettingsSet(key, value) => {
                Self::SettingsSet { key: key.clone(), value: value.clone() }
            }
            Command::Attach(name) => Self::Attach(name.clone()),
            Command::Detach(name) => Self::Detach(name.clone()),
            Command::Remove(name) => Self::Remove(name.clone()),
            Command::PackImport(path) => Self::PackImport(path.clone()),
            Command::PackExport(name, path) => Self::PackExport(name.clone(), path.clone()),
            Command::PackRemove(name) => Self::PackRemove(name.clone()),
            Command::Close => Self::Close,
            Command::Quit => Self::Quit,
            Command::Tabs
            | Command::Status
            | Command::Find(_)
            | Command::Matches
            | Command::Outline
            | Command::History(_)
            | Command::Settings
            | Command::Theme(_)
            | Command::Icons
            | Command::Profiles
            | Command::Syntaxes
            | Command::Packs
            | Command::SettingsGet(_)
            | Command::Read(_, _)
            // Answered where it arrives: the window's last frame is read back, nothing moves.
            | Command::View
            // Answered where it arrives: the keys are queued for the window, not applied here.
            | Command::Keys(_)
            // Answered where it arrives: the sentence is the whole answer, nothing moves.
            | Command::Usage(_)
            | Command::Unknown(_) => return None,
        })
    }
}

/// What running an op produced. `text` is for a human; `failed` is what the command channel turns
/// into an `error:` prefix and a non-zero exit code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Reply {
    pub(crate) text: String,
    pub(crate) failed: bool,
}

impl Reply {
    pub(crate) fn ok(text: impl Into<String>) -> Self {
        Self { text: text.into(), failed: false }
    }

    pub(crate) fn error(text: impl Into<String>) -> Self {
        Self { text: text.into(), failed: true }
    }

    /// The one line the command channel sends back.
    pub(crate) fn to_line(&self) -> String {
        if self.failed { format!("error: {}\n", self.text) } else { format!("{}\n", self.text) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_reply_is_prefixed_so_a_caller_cannot_mistake_it_for_success() {
        assert_eq!(Reply::error("没有打开的标签").to_line(), "error: 没有打开的标签\n");
        assert_eq!(Reply::ok("saved").to_line(), "saved\n");
    }

    #[test]
    fn every_command_that_changes_state_has_an_op() {
        let changing = [
            Command::Open(std::path::PathBuf::from("x.txt")),
            Command::Goto(3),
            Command::Select(0, 1),
            Command::Insert(1, 0, "x".to_owned()),
            Command::Replace("a".to_owned(), "b".to_owned()),
            Command::Config("默认".to_owned()),
            Command::Syntax("rust".to_owned()),
            Command::OutlinePanel(true),
            Command::Typography(Some(("size".to_owned(), 15.0))),
            Command::Save,
            Command::Fold(Some(2)),
            Command::Unfold,
            Command::Undo,
            Command::Redo,
            Command::Close,
            Command::Quit,
        ];
        for command in changing {
            assert!(Op::from_command(&command).is_some(), "{command:?} should be an op");
        }
    }

    #[test]
    fn a_query_is_not_an_op() {
        for command in [Command::Tabs, Command::Status, Command::Outline] {
            assert!(Op::from_command(&command).is_none(), "{command:?} is a query");
        }
    }
}
