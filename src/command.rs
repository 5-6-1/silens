//! What a caller can ask for, and how a line of text becomes it.

use std::path::PathBuf;

/// What the caller asked for.
#[derive(Debug, PartialEq)]
pub(crate) enum Command {
    /// One line per tab: index, dirty mark, config, path.
    Tabs,
    /// Caret, selection, binding of the active tab.
    Status,
    /// `open <path>`: open or switch to a file.
    Open(PathBuf),
    /// `goto <line>`: move the caret to a 1-based line.
    Goto(usize),
    /// `find <text>`: run the find bar's search and report the count.
    Find(String),
    /// `matches`: report the search the find bar already holds, without starting another one.
    Matches,
    /// `view`: report the window the last frame drew — rows, selection, cursors.
    View,
    /// `select <start> <end>`: select a byte range (what `find` reports).
    Select(usize, usize),
    /// `insert <row> <column> <text>`: caret to a 1-based row, then type.
    Insert(usize, usize, String),
    /// `replace <query> <text>`: replace every literal occurrence and report the count.
    Replace(String, String),
    /// `config <name>`: switch the active tab to a named configuration.
    Config(String),
    /// `syntax <language>`: pin the 语法 of the active file's suffix (empty clears it).
    Syntax(String),
    /// `outline`: list the declarations and headings of the active tab.
    Outline,
    /// `outline on|off`: show or hide the outline panel.
    OutlinePanel(bool),
    /// `history [count]`: the last messages, newest first.
    History(Option<usize>),
    /// `settings`: the settings file as text.
    Settings,
    /// `settings get <key>`: one value.
    SettingsGet(String),
    /// `settings set <key> <value>`: change one value; empty clears a per-suffix entry.
    SettingsSet(String, String),
    /// `undo` / `redo`: the model's own history.
    Undo,
    Redo,
    /// `typography [key value]`: the active configuration's size / wrap / family.
    Typography(Option<(String, f32)>),
    /// `fold [line]`: fold the block on a 1-based line (the caret's line when omitted), or
    /// unfold it when it is already folded.
    Fold(Option<usize>),
    /// `unfold`: open every folded block in the active tab.
    Unfold,
    /// `read [from] [to]`: the text of a line range of the active tab, 1-based and inclusive.
    Read(Option<usize>, Option<usize>),
    /// `tab <index>`: make the tab at that 0-based index the active one.
    Tab(usize),
    /// `save`: write the active tab.
    Save,
    /// `close`: close the active tab.
    Close,
    /// `profiles`: every configuration layer on offer, and which are mounted.
    Profiles,
    /// `syntaxes`: every grammar pack file on offer, and whether it parses.
    Syntaxes,
    /// `packs`: the configuration packs this reader imported.
    Packs,
    /// `pack import <path>`: take a pack's files in.
    PackImport(String),
    /// `pack export <name> <path>`: write one back out.
    PackExport(String, String),
    /// `pack remove <name>`: take its files away again.
    PackRemove(String),
    /// `attach <name>`: mount a layer, last in the list.
    Attach(String),
    /// `detach <name>`: unmount it, leaving its file alone.
    Detach(String),
    /// `remove <name>`: delete a layer the reader wrote, and unmount it.
    Remove(String),
    /// `quit`: close the window.
    Quit,
    /// `keys <spec>`: type into the window as if the reader had pressed these keys.
    Keys(String),
    /// Something the parser did not understand.
    Unknown(String),
}

impl Command {
    /// Parse one command line.
    pub(crate) fn parse(line: &str) -> Self {
        let line = line.trim();
        let (verb, rest) = match line.split_once(char::is_whitespace) {
            Some((verb, rest)) => (verb, rest.trim()),
            None => (line, ""),
        };
        match verb {
            "tabs" => Self::Tabs,
            "status" => Self::Status,
            "open" if !rest.is_empty() => Self::Open(PathBuf::from(rest)),
            "goto" => rest
                .parse::<usize>()
                .map(Self::Goto)
                .unwrap_or_else(|_| Self::Unknown(line.to_owned())),
            "find" if !rest.is_empty() => Self::Find(rest.to_owned()),
            "matches" => Self::Matches,
            "view" if rest.is_empty() => Self::View,
            "select" => {
                // Two numbers, both byte offsets.
                let mut parts = rest.split_whitespace();
                match (
                    parts.next().and_then(|start| start.parse().ok()),
                    parts.next().and_then(|end| end.parse().ok()),
                ) {
                    (Some(start), Some(end)) => Self::Select(start, end),
                    _ => Self::Unknown(line.to_owned()),
                }
            }
            "insert" => {
                // `insert row column text…`: the text is the rest of the line, spaces and all.
                let mut parts = rest.splitn(3, char::is_whitespace);
                match (
                    parts.next().and_then(|row| row.parse().ok()),
                    parts.next().and_then(|column| column.parse().ok()),
                    parts.next(),
                ) {
                    (Some(row), Some(column), Some(text)) if !text.is_empty() => {
                        Self::Insert(row, column, text.to_owned())
                    }
                    _ => Self::Unknown(line.to_owned()),
                }
            }
            "replace" => match rest.split_once(char::is_whitespace) {
                Some((query, text)) => Self::Replace(query.to_owned(), text.to_owned()),
                None => Self::Unknown(line.to_owned()),
            },
            "config" if !rest.is_empty() => Self::Config(rest.to_owned()),
            "syntax" => Self::Syntax(rest.to_owned()),
            "outline" if rest.is_empty() => Self::Outline,
            "outline" => match rest {
                "on" => Self::OutlinePanel(true),
                "off" => Self::OutlinePanel(false),
                _ => Self::Unknown(line.to_owned()),
            },
            "history" if rest.is_empty() => Self::History(None),
            "history" => rest
                .parse::<usize>()
                .map(|count| Self::History(Some(count)))
                .unwrap_or_else(|_| Self::Unknown(line.to_owned())),
            "settings" => match rest.split_once(char::is_whitespace) {
                None if rest.is_empty() => Self::Settings,
                Some(("get", key)) if !key.trim().is_empty() => {
                    Self::SettingsGet(key.trim().to_owned())
                }
                Some(("set", pair)) => match pair.trim().split_once(char::is_whitespace) {
                    Some((key, value)) => {
                        Self::SettingsSet(key.trim().to_owned(), value.trim().to_owned())
                    }
                    // `settings set key` with nothing after it clears the value.
                    None if !pair.trim().is_empty() => {
                        Self::SettingsSet(pair.trim().to_owned(), String::new())
                    }
                    None => Self::Unknown(line.to_owned()),
                },
                _ => Self::Unknown(line.to_owned()),
            },
            "undo" => Self::Undo,
            "redo" => Self::Redo,
            "read" => {
                // `read`, `read 10`, `read 10 40` — a range, or the whole file.
                let mut parts = rest.split_whitespace();
                match (parts.next().map(str::parse::<usize>), parts.next().map(str::parse::<usize>))
                {
                    (None, None) => Self::Read(None, None),
                    (Some(Ok(from)), None) if from > 0 => Self::Read(Some(from), None),
                    (Some(Ok(from)), Some(Ok(to))) if from > 0 => Self::Read(Some(from), Some(to)),
                    _ => Self::Unknown(line.to_owned()),
                }
            }
            "tab" => rest
                .parse::<usize>()
                .map(Self::Tab)
                .unwrap_or_else(|_| Self::Unknown(line.to_owned())),
            "typography" => match rest.split_once(' ') {
                Some((key, value)) => match value.trim().parse() {
                    Ok(value) => Self::Typography(Some((key.trim().to_owned(), value))),
                    Err(_) => Self::Unknown(line.to_owned()),
                },
                None => Self::Typography(None),
            },
            "save" => Self::Save,
            "close" => Self::Close,
            "profiles" => Self::Profiles,
            "attach" => Self::Attach(rest.to_owned()),
            "detach" => Self::Detach(rest.to_owned()),
            "remove" => Self::Remove(rest.to_owned()),
            "syntaxes" => Self::Syntaxes,
            "packs" => Self::Packs,
            "pack" => match rest.split_once(' ') {
                Some(("import", path)) => Self::PackImport(path.trim().to_owned()),
                Some(("remove", name)) => Self::PackRemove(name.trim().to_owned()),
                Some(("export", both)) => match both.trim().split_once(' ') {
                    Some((name, path)) => Self::PackExport(name.to_owned(), path.to_owned()),
                    None => Self::Unknown(line.to_owned()),
                },
                _ => Self::Unknown(line.to_owned()),
            },
            "fold" => match rest {
                "" => Self::Fold(None),
                rest => match rest.parse::<usize>() {
                    Ok(line) if line > 0 => Self::Fold(Some(line)),
                    _ => Self::Unknown(line.to_owned()),
                },
            },
            "unfold" => Self::Unfold,
            "quit" => Self::Quit,
            "keys" if !rest.is_empty() => Self::Keys(rest.to_owned()),
            _ => Self::Unknown(line.to_owned()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_verb_parses_into_its_command() {
        assert_eq!(Command::parse("tabs"), Command::Tabs);
        assert_eq!(Command::parse("status"), Command::Status);
        assert_eq!(Command::parse("save"), Command::Save);
        assert_eq!(Command::parse("close"), Command::Close);
        assert_eq!(Command::parse("goto 42"), Command::Goto(42));
        assert_eq!(
            Command::parse("open C:\\a b\\c.txt"),
            Command::Open(PathBuf::from("C:\\a b\\c.txt")),
            "a path may contain spaces; only the verb is split off"
        );
        assert_eq!(Command::parse("find 中文 词"), Command::Find("中文 词".to_owned()));
        assert_eq!(Command::parse("keys 4C"), Command::Keys("4C".to_owned()));
    }

    #[test]
    fn a_malformed_command_is_reported_not_guessed() {
        assert!(matches!(Command::parse("goto abc"), Command::Unknown(_)));
        assert!(matches!(Command::parse("open"), Command::Unknown(_)));
        assert!(matches!(Command::parse("find"), Command::Unknown(_)));
        assert!(matches!(Command::parse(""), Command::Unknown(_)));
        assert!(matches!(Command::parse("nonsense"), Command::Unknown(_)));
    }
}
