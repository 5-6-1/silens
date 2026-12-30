//! One general configuration text: categories, typed values and their constraints.
//!
//! The file itself says what shape each value has. A bare `true` or `false` is a switch, a
//! number is a stepper, `[a, b]` plus `key.now` is a chooser, double-quoted text is an input
//! and unquoted chords are a shortcut. `##` lines are read-only notes. Names are written in
//! the reader's language; optional `key.hint` text appears on hover, and `key.default` is
//! reserved for the few values that have a built-in fallback. Nothing here knows a setting's
//! identity or its meaning. The same document drives window settings and every `Configure`.

use std::ops::Range;

pub(crate) mod chord;
mod parse;
mod rules;
pub(crate) mod syntax;
#[cfg(test)]
#[path = "tests.rs"]
mod tests;

/// A parsed `settings.conf`-style document. Keeping the source lets us write back a changed
/// literal without disturbing comments, ordering or unknown keys.
#[derive(Clone, Debug, Default)]
pub(crate) struct ConfigDocument {
    source: String,
    /// Notes and comments written before the first category.
    pub(crate) leading: Vec<Item>,
    pub(crate) sections: Vec<Section>,
    pub(crate) errors: Vec<LineError>,
}

/// The magic first line of silens' own structured settings file.
pub(crate) const TYPED_HEADER: &str = "# silens settings v2";

/// One `[Category]` block. The title is shown exactly as written.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Section {
    pub(crate) title: String,
    pub(crate) line: usize,
    pub(crate) items: Vec<Item>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Item {
    Setting(Box<Setting>),
    /// A `## …` line: read-only explanatory text, shown at this position.
    Note {
        line: usize,
        text: String,
    },
    /// A plain `#` comment, shown verbatim and never interpreted as markup.
    Comment {
        line: usize,
        text: String,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LineError {
    pub(crate) line: usize,
    pub(crate) message: String,
}

/// A value as it is shown in the file. Properties such as `now` and `min` are parsed from
/// sibling lines and do not create settings of their own.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum SettingValue {
    Bool(bool),
    Number(f64),
    Text(String),
    Choice(Vec<String>),
    Keys(Vec<String>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pick {
    File,
    Folder,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Setting {
    pub(crate) key: String,
    /// One-based line of the base `key = …` entry.
    pub(crate) line: usize,
    pub(crate) value: SettingValue,
    /// Chosen option of a choice; `None` means missing `.now` or `.now = none`.
    pub(crate) now: Option<String>,
    pub(crate) min: Option<f64>,
    pub(crate) max: Option<f64>,
    pub(crate) step: Option<f64>,
    pub(crate) unit: Option<String>,
    pub(crate) show: Option<String>,
    pub(crate) pick: Option<Pick>,
    pub(crate) filter: Option<String>,
    /// Rare optional add-ons, boxed so one ordinary setting keeps its small footprint.
    pub(crate) notes: Option<Box<SettingNotes>>,
    span: Range<usize>,
    /// Where `.now` keeps its literal, so choosing another option edits only that line.
    pub(crate) now_span: Option<Range<usize>>,
}

/// Only used by the few settings that need a fallback or an extra hover sentence.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct SettingNotes {
    pub(crate) default: Option<String>,
    pub(crate) hint: Option<String>,
}

impl Setting {
    pub(crate) fn default(&self) -> Option<&str> {
        self.notes.as_ref().and_then(|notes| notes.default.as_deref())
    }

    pub(crate) fn hint(&self) -> Option<&str> {
        self.notes.as_ref().and_then(|notes| notes.hint.as_deref())
    }
}

impl ConfigDocument {
    /// Parse without guessing: every ill-formed or contradictory line becomes a [`LineError`].
    pub(crate) fn parse(source: &str) -> Self {
        parse::parse(source)
    }

    pub(crate) fn source(&self) -> &str {
        &self.source
    }

    pub(crate) fn section(&self, title: &str) -> Option<&Section> {
        self.sections.iter().find(|section| section.title == title)
    }

    /// The literal as written for one setting, quotes and all.
    pub(crate) fn literal(&self, setting: &Setting) -> &str {
        &self.source[setting.span.clone()]
    }

    /// Replace exactly one value literal. Everything else in the file stays byte for byte.
    pub(crate) fn with_literal(&self, setting: &Setting, literal: &str) -> String {
        let mut next = String::with_capacity(self.source.len() + literal.len());
        next.push_str(&self.source[..setting.span.start]);
        next.push_str(literal);
        next.push_str(&self.source[setting.span.end..]);
        next
    }

    /// Choose another option, or clear it with `none`. A choice written without `.now` gets the
    /// property on the line after its base value; every other byte stays where it was.
    pub(crate) fn with_now(&self, setting: &Setting, option: Option<&str>) -> String {
        let literal = option.map_or_else(|| "none".to_owned(), quote);
        if let Some(span) = &setting.now_span {
            let mut next = String::with_capacity(self.source.len() + literal.len());
            next.push_str(&self.source[..span.start]);
            next.push_str(&literal);
            next.push_str(&self.source[span.end..]);
            return next;
        }
        let mut at = setting.span.end;
        while at < self.source.len() && self.source.as_bytes()[at] != b'\n' {
            at += 1;
        }
        let mut next = String::with_capacity(self.source.len() + setting.key.len() + literal.len());
        next.push_str(&self.source[..at]);
        next.push('\n');
        next.push_str(&setting.key);
        next.push_str(".now = ");
        next.push_str(&literal);
        next.push_str(&self.source[at..]);
        next
    }

    /// Write a whole validated document beside the old one first, then swap it in. A failed
    /// write never leaves half a settings file behind.
    pub(crate) fn write_atomic(&self, path: &std::path::Path) -> std::io::Result<()> {
        write_atomic(path, &self.source)
    }
}

pub(crate) fn write_atomic(path: &std::path::Path, text: &str) -> std::io::Result<()> {
    use std::io::Write;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let name = path.file_name().and_then(|name| name.to_str()).unwrap_or("settings.conf");
    let temp = path.with_file_name(format!(".{name}.tmp"));
    let result = (|| {
        let mut file = std::fs::File::create(&temp)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&temp, path)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&temp);
    }
    result
}

impl SettingValue {
    /// The value literal the writer would put in the file. Editable text is quoted and
    /// escaped; choice names are bare unless they contain list punctuation; booleans,
    /// numbers and shortcuts are bare.
    pub(crate) fn literal(&self) -> String {
        match self {
            Self::Bool(value) => value.to_string(),
            Self::Number(value) => number_literal(*value),
            Self::Text(text) => quote(text),
            Self::Choice(options) => {
                let inner: Vec<String> =
                    options.iter().map(|option| option_literal(option)).collect();
                format!("[{}]", inner.join(", "))
            }
            Self::Keys(keys) => {
                if keys.is_empty() {
                    "none".to_owned()
                } else {
                    keys.join(", ")
                }
            }
        }
    }
}

pub(crate) fn option_literal(option: &str) -> String {
    if option.is_empty()
        || option.starts_with(char::is_whitespace)
        || option.ends_with(char::is_whitespace)
        || option.contains([',', '[', ']', '"', '#', '\n', '\r'])
    {
        return quote(option);
    }
    option.to_owned()
}

/// Write a finite number without a trailing `.0` on whole values.
pub(crate) fn number_literal(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < 1e15 {
        format!("{value:.0}")
    } else {
        format!("{value}")
    }
}

/// Double-quote one string, escaping only what the grammar gives meaning to.
pub(crate) fn quote(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}
