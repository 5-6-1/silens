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
    /// `theme [name]`: the colours in force — every one, or the one named.
    Theme(Option<String>),
    /// `icons`: the names the icon set draws.
    Icons,
    /// Language services: configuration, running servers, diagnostics and the open popup.
    Lsp,
    /// `settings get <key>`: one value.
    SettingsGet(String),
    /// `settings set <key> <value>`: change one value; empty clears a per-suffix entry.
    SettingsSet(String, String),
    /// `undo` / `redo`: the model's own history.
    Undo,
    Redo,
    /// `typography [key value]`: the window's size / family / wrapping.
    Typography(Option<(String, f32)>),
    /// `lang <code>`: the interface language (`auto` follows the system).
    Lang(String),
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
    /// A verb that exists, given arguments it cannot use: the text says what shape it wants.
    /// Reporting these as `Unknown` told a caller its spelling was wrong when the verb was
    /// right, and left it to guess the syntax (#C10, #C11, #C19).
    Usage(String),
    /// Something the parser did not understand.
    Unknown(String),
}

/// The shape a `settings` line wants, said once and asked for from three places.
const SETTINGS_SHAPE: &str = "settings: settings / settings get KEY / settings set KEY VALUE";

/// `lang auto | lang de | …`, derived from the catalogues that ship.
///
/// It used to be a hand-written string that still offered only English and Simplified Chinese
/// after five more catalogues had landed, so a reader had no way to discover the language they
/// had just seen in the menu.
fn lang_usage() -> String {
    let mut codes: Vec<_> = crate::i18n::ALL.iter().map(|locale| locale.code()).collect();
    codes.sort_unstable_by_key(|code| (*code != "en", *code));
    let mut usage = "lang auto".to_owned();
    for code in codes {
        usage.push_str(" | lang ");
        usage.push_str(code);
    }
    usage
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
            "theme" => Self::Theme((!rest.is_empty()).then(|| rest.to_owned())),
            "icons" => Self::Icons,
            "lsp" if rest.is_empty() => Self::Lsp,
            "lsp" => Self::Usage("lsp takes no arguments".to_owned()),
            "open" if !rest.is_empty() => Self::Open(PathBuf::from(rest)),
            "open" => Self::Usage("open needs a file path: open notes.md".to_owned()),
            "goto" => rest.parse::<usize>().map(Self::Goto).unwrap_or_else(|_| {
                Self::Usage("goto needs a line number from 1: goto 12".to_owned())
            }),
            "find" if !rest.is_empty() => Self::Find(rest.to_owned()),
            "find" => Self::Usage("find needs a search term: find hello".to_owned()),
            "matches" => Self::Matches,
            "view" if rest.is_empty() => Self::View,
            "view" => Self::Usage("view takes no arguments".to_owned()),
            "select" => {
                // Two numbers, both byte offsets.
                let mut parts = rest.split_whitespace();
                match (
                    parts.next().and_then(|start| start.parse().ok()),
                    parts.next().and_then(|end| end.parse().ok()),
                ) {
                    (Some(start), Some(end)) => Self::Select(start, end),
                    _ => Self::Usage("select needs two byte offsets: select 0 5".to_owned()),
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
                    _ => Self::Usage(
                        "insert needs a line, a column and text: insert 3 1 hello".to_owned(),
                    ),
                }
            }
            "replace" => match rest.split_once(char::is_whitespace) {
                Some((query, text)) => Self::Replace(query.to_owned(), text.to_owned()),
                None => Self::Usage(
                    "replace needs a search term and a replacement: replace old new".to_owned(),
                ),
            },
            // No name asks which configuration is in force, instead of looking like a typo.
            "config" => Self::Config(rest.to_owned()),
            "syntax" => Self::Syntax(rest.to_owned()),
            "outline" if rest.is_empty() => Self::Outline,
            "outline" => match rest {
                "on" => Self::OutlinePanel(true),
                "off" => Self::OutlinePanel(false),
                _ => Self::Usage("outline takes on or off: outline off".to_owned()),
            },
            "history" if rest.is_empty() => Self::History(None),
            "history" => rest
                .parse::<usize>()
                .map(|count| Self::History(Some(count)))
                .unwrap_or_else(|_| Self::Usage("history needs a count: history 3".to_owned())),
            "lang" if !rest.is_empty() => Self::Lang(rest.trim().to_owned()),
            "lang" => Self::Usage(lang_usage()),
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
                    None => Self::Usage(SETTINGS_SHAPE.to_owned()),
                },
                _ => Self::Usage(SETTINGS_SHAPE.to_owned()),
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
                    _ => Self::Usage("read takes line numbers from 1: read 10 20".to_owned()),
                }
            }
            "tab" => rest
                .parse::<usize>()
                .map(Self::Tab)
                .unwrap_or_else(|_| Self::Usage("tab needs a number from 1: tab 2".to_owned())),
            "typography" => match rest.split_once(' ') {
                Some((key, value)) => match value.trim().parse() {
                    Ok(value) => Self::Typography(Some((key.trim().to_owned(), value))),
                    Err(_) => {
                        Self::Usage("typography needs a number: typography body 14".to_owned())
                    }
                },
                // A bare `typography` asks for every value; `typography body` without a number
                // used to be answered as that same question, dropping the key (#C11).
                None if rest.is_empty() => Self::Typography(None),
                None => Self::Usage(
                    "typography needs a key and a number: typography body 14".to_owned(),
                ),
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
                    None => Self::Usage(
                        "pack export needs a name and a path: pack export NAME FILE.json"
                            .to_owned(),
                    ),
                },
                _ => Self::Usage(
                    "pack: pack import PATH / pack export NAME PATH / pack remove NAME".to_owned(),
                ),
            },
            "fold" => match rest {
                "" => Self::Fold(None),
                rest => match rest.parse::<usize>() {
                    Ok(line) if line > 0 => Self::Fold(Some(line)),
                    _ => Self::Usage("fold takes one line number from 1: fold 12".to_owned()),
                },
            },
            "unfold" => Self::Unfold,
            "quit" => Self::Quit,
            "keys" if !rest.is_empty() => Self::Keys(rest.to_owned()),
            "keys" => Self::Usage("keys needs a chord: keys \"Ctrl+S\"".to_owned()),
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
        assert_eq!(Command::parse("lang en"), Command::Lang("en".to_owned()));
        assert_eq!(Command::parse("lang auto"), Command::Lang("auto".to_owned()));
    }

    /// The help line must name every catalogue that ships, or a reader cannot discover the
    /// language they just saw in the menu.
    #[test]
    fn the_lang_help_line_names_every_shipped_language() {
        let line = lang_usage();
        assert!(line.starts_with("lang auto"), "{line}");
        for locale in crate::i18n::ALL {
            let code = locale.code();
            assert!(line.contains(&format!("lang {code}")), "{code} missing from: {line}");
        }
    }

    #[test]
    fn a_malformed_command_is_reported_not_guessed() {
        assert!(matches!(Command::parse(""), Command::Unknown(_)));
        assert!(matches!(Command::parse("nonsense"), Command::Unknown(_)));
    }

    /// A verb the parser knows, given arguments it cannot use, must say how it is spelled:
    /// "不认识这条命令" made the reader doubt the verb, which was spelled right (#C10).
    #[test]
    fn a_bad_argument_says_how_the_verb_is_spelled() {
        for (line, verb) in [
            ("goto abc", "goto"),
            ("goto", "goto"),
            ("open", "open"),
            ("find", "find"),
            ("select 3", "select"),
            ("insert 3", "insert"),
            ("replace 旧", "replace"),
            ("tab x", "tab"),
            ("history x", "history"),
            ("outline sideways", "outline"),
            ("typography body", "typography"),
            ("pack", "pack"),
            ("keys", "keys"),
            ("settings set", "settings"),
            ("lang", "lang"),
        ] {
            match Command::parse(line) {
                Command::Usage(text) => {
                    assert!(text.starts_with(verb), "{line} 的建议没提到动词：{text}")
                }
                other => panic!("{line} 应报用法，实际是 {other:?}"),
            }
        }
        // A bare `config` asks which configuration is in force, the way a bare `syntax` does.
        assert_eq!(Command::parse("config"), Command::Config(String::new()));
    }
}
