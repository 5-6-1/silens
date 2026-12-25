//! An editable copy of the settings text. Controls change this draft; only an explicit save
//! checks the whole document and swaps it into the settings file.

#[cfg(test)]
use super::{Problem, Settings, diagnose};
use crate::configure::conf::{ConfigDocument, Item, Setting, SettingValue};
#[cfg(test)]
use std::path::Path;

#[derive(Clone, Debug)]
pub(crate) struct Draft {
    saved: String,
    text: String,
}

impl Draft {
    pub(crate) fn new(text: String) -> Self {
        Self { saved: text.clone(), text }
    }

    pub(crate) fn text(&self) -> &str {
        &self.text
    }

    #[cfg(test)]
    pub(crate) fn is_dirty(&self) -> bool {
        self.text != self.saved
    }

    /// A successful write makes the text that was written the new baseline.
    pub(crate) fn mark_saved(&mut self) {
        self.saved.clone_from(&self.text);
    }

    pub(crate) fn document(&self) -> ConfigDocument {
        ConfigDocument::parse(&self.text)
    }

    /// Replace the base value literal on one line. The rest of the draft stays byte for byte.
    pub(crate) fn set_literal(&mut self, line: usize, literal: &str) -> bool {
        let Some(span) = literal_span(&self.text, line) else {
            return false;
        };
        if &self.text[span.clone()] == literal {
            return false;
        }
        let mut next = String::with_capacity(self.text.len() + literal.len());
        next.push_str(&self.text[..span.start]);
        next.push_str(literal);
        next.push_str(&self.text[span.end..]);
        self.text = next;
        true
    }

    /// Choose one of a list's options, or clear it. Invalid options never enter the draft.
    pub(crate) fn set_now(&mut self, line: usize, option: Option<&str>) -> bool {
        let document = self.document();
        let Some(setting) = find(&document, line) else {
            return false;
        };
        let SettingValue::Choice(options) = &setting.value else {
            return false;
        };
        if option.is_some_and(|choice| !options.iter().any(|item| item == choice)) {
            return false;
        }
        if setting.now.as_deref() == option && setting.now_span.is_some() {
            return false;
        }
        if setting.now.as_deref() == option && option.is_none() {
            return false;
        }
        self.text = document.with_now(setting, option);
        true
    }

    /// Check the entire draft exactly as it would be saved; nothing is applied on failure.
    #[cfg(test)]
    pub(crate) fn validate(&self) -> Result<Settings, Vec<Problem>> {
        let problems = diagnose(&self.text);
        if !problems.is_empty() {
            return Err(problems);
        }
        let parsed = Settings::parse_checked(&self.text).map_err(|_| {
            vec![Problem {
                line: 0,
                key: None,
                message: "the settings file cannot be read as a whole".to_owned(),
            }]
        })?;
        Ok(parsed)
    }

    /// Validate and atomically replace the real file. A failure leaves both the file and the
    /// previously saved draft untouched.
    #[cfg(test)]
    pub(crate) fn save(&mut self, path: &Path) -> Result<Settings, Vec<Problem>> {
        let parsed = self.validate()?;
        crate::configure::conf::write_atomic(path, &self.text).map_err(|error| {
            vec![Problem {
                line: 0,
                key: None,
                message: format!("cannot write the settings file: {error}"),
            }]
        })?;
        self.saved.clone_from(&self.text);
        Ok(parsed)
    }
}

fn find(document: &ConfigDocument, line: usize) -> Option<&Setting> {
    document.sections.iter().flat_map(|section| &section.items).find_map(|item| match item {
        Item::Setting(setting) if setting.line == line => Some(setting.as_ref()),
        _ => None,
    })
}

/// A literal on a line that may currently be invalid: the form still has to be editable.
fn literal_span(text: &str, line: usize) -> Option<std::ops::Range<usize>> {
    let mut offset = 0;
    for (index, raw) in text.split_inclusive('\n').enumerate() {
        if index + 1 == line {
            let body = raw.strip_suffix('\n').unwrap_or(raw);
            let body = body.strip_suffix('\r').unwrap_or(body);
            if body.trim_start().starts_with('#') {
                return None;
            }
            let equals = body.find('=')?;
            let rest = &body[equals + 1..];
            let (_, start, end) = crate::configure::conf::syntax::value_token(rest).ok()?;
            let at = offset + equals + 1;
            return Some(at + start..at + end);
        }
        offset += raw.len();
    }
    None
}
