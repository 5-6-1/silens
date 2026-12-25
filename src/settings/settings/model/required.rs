//! Required rows in a typed settings document.
//!
//! Hand-written `.conf` files use the lenient document view; only files carrying the typed
//! settings header make the canonical persistent rows mandatory. Optional inputs and shortcut
//! overrides may still be omitted.

use super::super::words;
use super::{
    Problem,
    fields::{self, Field, FieldKind},
};
use crate::configure::conf::{ConfigDocument, Item, SettingValue};

fn missing(field: &Field) -> Problem {
    let name = words::label(field, crate::i18n::current());
    Problem {
        line: 0,
        key: Some(field.key.to_owned()),
        message: crate::i18n::tf(
            "settings-required-missing",
            &[("name", crate::i18n::Val::Text(&name))],
        ),
    }
}

/// Check the required persistent rows of a successfully parsed typed document.
pub(super) fn check(document: &ConfigDocument) -> Vec<Problem> {
    let settings: Vec<_> = document
        .sections
        .iter()
        .flat_map(|section| &section.items)
        .filter_map(|item| match item {
            Item::Setting(setting) => Some(setting),
            _ => None,
        })
        .collect();
    let mut problems = Vec::new();
    for field in fields::ALL.iter().filter(|field| field.required()) {
        let row = settings
            .iter()
            .find(|setting| words::find(&setting.key).is_some_and(|found| found.id == field.id));
        let Some(row) = row else {
            problems.push(missing(field));
            continue;
        };
        if matches!(field.kind, FieldKind::Choice(_))
            && !matches!(row.value, SettingValue::Text(_))
            && row.now.is_none()
        {
            let mut problem = missing(field);
            problem.key = Some(format!("{}.now", field.key));
            problems.push(problem);
        }
    }
    problems
}

/// Strict parsing for the typed format. The lenient `parse` remains for older flat files and
/// view overlays; callers that put settings into force use this gate instead.
pub(crate) fn parse_checked(text: &str) -> Option<super::Settings> {
    if !super::diagnose(text).is_empty() {
        return None;
    }
    super::parse(text)
}

#[cfg(test)]
#[path = "required_tests.rs"]
mod tests;
