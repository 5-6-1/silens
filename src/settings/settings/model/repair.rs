//! Rewrite a damaged settings document into the complete self-describing form.
//!
//! Repair is about the file, not the running window: every readable row is kept, rows the reader
//! can no longer use are dropped, and every field the defaults know is written back. Rows are
//! tested one by one so a single broken line cannot take its neighbours down with it.

use super::legacy;
use super::typed;
use crate::configure::conf::ConfigDocument;

/// The attribute suffixes a typed choice or number may carry.
const ATTRIBUTES: [&str; 10] =
    ["now", "min", "max", "step", "unit", "show", "pick", "filter", "default", "hint"];

/// The repaired text for `text`. A typed file is read row by row; an old `key = value` file is
/// first read the way it always was, then written out completely and checked once more.
pub(super) fn document(text: &str) -> String {
    if looks_typed(text) {
        typed::render_settings(&typed::salvage(&cleaned(text)))
    } else {
        typed::render_settings(&legacy::parse(text))
    }
}

/// Whether the file was written in the self-describing form. A damaged header does not hide the
/// form: a typed file still carries notes, attributes or a choice list.
fn looks_typed(text: &str) -> bool {
    if typed::is_typed(text) {
        return true;
    }
    text.lines().any(|line| {
        let trimmed = line.trim();
        if trimmed.starts_with("##") {
            return true;
        }
        let Some((key, value)) = trimmed.split_once('=') else {
            return false;
        };
        let key = key.trim();
        if attribute(key).is_some() {
            return true;
        }
        value.trim_start().starts_with('[')
    })
}

fn attribute(key: &str) -> Option<(&str, &str)> {
    let (base, suffix) = key.rsplit_once('.')?;
    (!base.is_empty() && ATTRIBUTES.contains(&suffix)).then_some((base, suffix))
}

/// The readable `key = value` rows of a typed file, grouped under their base keys.
fn groups(text: &str) -> Vec<Vec<String>> {
    let rows: Vec<(&str, &str)> = text
        .lines()
        .filter_map(|line| {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with('[') {
                return None;
            }
            let (key, _) = trimmed.split_once('=')?;
            let key = key.trim();
            // Labels can contain spaces ("Tab width"); only the characters the document
            // parser itself refuses disqualify a row here.
            if key.is_empty() || key.chars().any(|c| matches!(c, '[' | ']' | '"' | '=' | '\t')) {
                return None;
            }
            Some((key, trimmed))
        })
        .collect();
    let mut groups: Vec<(String, Vec<String>)> = Vec::new();
    let mut index: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    for (key, line) in &rows {
        let is_attribute = attribute(key).is_some_and(|(base, _)| rows.iter().any(|(k, _)| k == &base));
        if is_attribute {
            continue;
        }
        if index.contains_key(key) {
            continue;
        }
        index.insert(key, groups.len());
        groups.push(((*key).to_owned(), vec![(*line).to_owned()]));
    }
    for (key, line) in &rows {
        let Some((base, _)) = attribute(key) else {
            continue;
        };
        if let Some(&at) = index.get(base) {
            groups[at].1.push((*line).to_owned());
        }
    }
    groups.into_iter().map(|(_, lines)| lines).collect()
}

/// Whether one category of these rows parses without a single structural or value error.
fn valid(lines: &[String]) -> bool {
    let mut snippet = String::from("[Repair]\n");
    for line in lines {
        snippet.push_str(line);
        snippet.push('\n');
    }
    ConfigDocument::parse(&snippet).errors.is_empty()
}

/// Keep every group whose base row is valid, then every attribute that still fits beside it.
fn kept(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for group in groups(text) {
        let (base, attributes) = group.split_first().expect("a group holds its base row");
        if !valid(std::slice::from_ref(base)) {
            continue;
        }
        let mut mine = vec![base.clone()];
        for attribute in attributes {
            let mut trial = mine.clone();
            trial.push(attribute.clone());
            if valid(&trial) {
                mine = trial;
            }
        }
        out.extend(mine);
    }
    out
}

fn cleaned(text: &str) -> String {
    let mut out = String::from("[Repair]\n");
    for line in kept(text) {
        out.push_str(&line);
        out.push('\n');
    }
    out
}

#[cfg(test)]
#[path = "repair_tests.rs"]
mod repair_tests;
