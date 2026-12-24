use super::rules::{default_of, validate};
use super::syntax::{Base, parse_base, parse_chords, value_token};
use super::*;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug)]
pub(super) struct Raw {
    pub(super) key: String,
    pub(super) line: usize,
    pub(super) parsed: Result<Base, String>,
    pub(super) span: Range<usize>,
    pub(super) comment: Option<String>,
}

enum Part {
    Note { line: usize, text: String },
    Comment { line: usize, text: String },
    Raw(Raw),
}

struct Pending {
    title: String,
    line: usize,
    parts: Vec<Part>,
}

fn push_error(doc: &mut ConfigDocument, line: usize, message: impl Into<String>) {
    doc.errors.push(LineError { line, message: message.into() });
}

pub(super) fn parse(source: &str) -> ConfigDocument {
    let mut doc = ConfigDocument { source: source.to_owned(), ..ConfigDocument::default() };
    let mut pending: Vec<Pending> = Vec::new();
    let mut start = 0usize;
    for (index, piece) in source.split_inclusive('\n').enumerate() {
        let line = index + 1;
        let content = piece.trim_end_matches('\n').trim_end_matches('\r');
        let trimmed = content.trim_start();
        if trimmed.is_empty() {
            start += piece.len();
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("##") {
            if let Some(section) = pending.last_mut() {
                section.parts.push(Part::Note { line, text: rest.trim_start().to_owned() });
            } else {
                doc.leading.push(Item::Note { line, text: rest.trim_start().to_owned() });
            }
            start += piece.len();
            continue;
        }
        if trimmed.starts_with('#') {
            if trimmed != TYPED_HEADER {
                let text = trimmed.to_owned();
                if let Some(section) = pending.last_mut() {
                    section.parts.push(Part::Comment { line, text });
                } else {
                    doc.leading.push(Item::Comment { line, text });
                }
            }
            start += piece.len();
            continue;
        }
        if trimmed.starts_with('[') {
            match trimmed.strip_prefix('[').and_then(|text| text.strip_suffix(']')) {
                Some(title) if !title.trim().is_empty() => {
                    pending.push(Pending {
                        title: title.trim().to_owned(),
                        line,
                        parts: Vec::new(),
                    });
                }
                Some(_) => {
                    push_error(&mut doc, line, "a category needs a title");
                    pending.push(Pending { title: String::new(), line, parts: Vec::new() });
                }
                None => {
                    push_error(&mut doc, line, "the category header is not closed");
                    pending.push(Pending { title: String::new(), line, parts: Vec::new() });
                    pending.last_mut().unwrap().line = 0;
                }
            }
            start += piece.len();
            continue;
        }
        let Some(eq) = content.find('=') else {
            push_error(&mut doc, line, "expected `key = value`");
            start += piece.len();
            continue;
        };
        let key = content[..eq].trim().to_owned();
        if pending.last().is_none() || pending.last().is_some_and(|p| p.line == 0) {
            push_error(&mut doc, line, "setting is outside a [category]");
            start += piece.len();
            continue;
        }
        if key.is_empty()
            || key.chars().any(|c| matches!(c, '[' | ']' | '"' | '=' | '\t' | '\r' | '\n'))
        {
            push_error(&mut doc, line, "a setting needs a name without brackets, quotes or `=`");
            start += piece.len();
            continue;
        }
        let rest = &content[eq + 1..];
        match value_token(rest) {
            Ok((raw, from, to)) => {
                let offset = start + eq + 1;
                let span = offset + from..offset + to;
                let parsed = parse_base(raw);
                let tail = rest[to..].trim();
                let mut entry = Raw { key, line, parsed, span, comment: None };
                if tail.starts_with('#') {
                    entry.comment = Some(tail.to_owned());
                }
                pending.last_mut().unwrap().parts.push(Part::Raw(entry));
            }
            Err(message) => push_error(&mut doc, line, message),
        }
        start += piece.len();
    }
    for section in pending {
        if section.line != 0 {
            let finished = finish_section(section, &mut doc);
            doc.sections.push(finished);
        }
    }
    doc.errors.sort_by_key(|error| error.line);
    doc
}

fn finish_section(section: Pending, doc: &mut ConfigDocument) -> Section {
    let raw_keys: HashSet<&str> = section
        .parts
        .iter()
        .filter_map(|part| match part {
            Part::Raw(raw) => Some(raw.key.as_str()),
            _ => None,
        })
        .collect();
    let is_attribute =
        |raw: &Raw| split_suffix(&raw.key).is_some_and(|(base, _)| raw_keys.contains(base));
    let mut values: Vec<Setting> = Vec::new();
    let mut invalid: HashSet<usize> = HashSet::new();
    let mut by_key: HashMap<String, usize> = HashMap::new();
    let mut by_line: HashMap<usize, usize> = HashMap::new();
    for part in &section.parts {
        let Part::Raw(raw) = part else { continue };
        if is_attribute(raw) {
            continue;
        }
        let parsed = match &raw.parsed {
            Ok(parsed) => parsed,
            Err(message) => {
                push_error(doc, raw.line, message.clone());
                continue;
            }
        };
        if by_key.contains_key(&raw.key) {
            push_error(
                doc,
                raw.line,
                format!("`{}` is declared more than once in this category", raw.key),
            );
            continue;
        }
        match make_setting(raw, parsed) {
            Ok(setting) => {
                let at = values.len();
                by_key.insert(raw.key.clone(), at);
                by_line.insert(raw.line, at);
                values.push(setting);
            }
            Err(message) => push_error(doc, raw.line, message),
        }
    }
    for part in &section.parts {
        let Part::Raw(raw) = part else { continue };
        let Some((base, suffix)) = split_suffix(&raw.key) else { continue };
        if !raw_keys.contains(base) {
            continue;
        }
        let Some(&at) = by_key.get(base) else {
            push_error(doc, raw.line, format!("`{}` has no valid base setting", raw.key));
            continue;
        };
        if let Err(message) = apply_attribute(&mut values[at], suffix, raw) {
            push_error(doc, raw.line, message);
            invalid.insert(at);
        }
    }
    for (at, setting) in values.iter().enumerate() {
        if invalid.contains(&at) {
            continue;
        }
        if let Err(message) = validate(setting) {
            push_error(doc, setting.line, message);
            invalid.insert(at);
        }
    }
    let mut items = Vec::new();
    for part in section.parts {
        match part {
            Part::Note { line, text } => items.push(Item::Note { line, text }),
            Part::Comment { line, text } => items.push(Item::Comment { line, text }),
            Part::Raw(raw) => {
                if let Some(&at) = by_line.get(&raw.line)
                    && !invalid.contains(&at)
                    && !by_key.get(&raw.key).is_some_and(|&first| first != at)
                {
                    items.push(Item::Setting(Box::new(values[at].clone())));
                    if let Some(text) = raw.comment {
                        items.push(Item::Comment { line: raw.line, text });
                    }
                }
            }
        }
    }
    Section { title: section.title, line: section.line, items }
}

fn make_setting(raw: &Raw, parsed: &Base) -> Result<Setting, String> {
    let value = match parsed {
        Base::Bool(value) => SettingValue::Bool(*value),
        Base::Number(value) => SettingValue::Number(*value),
        Base::Array(options) => {
            if options.is_empty() {
                return Err("a choice needs at least one option".to_owned());
            }
            let mut seen = HashSet::new();
            if options.iter().any(|option| !seen.insert(option.as_str())) {
                return Err("a choice lists the same option more than once".to_owned());
            }
            SettingValue::Choice(options.clone())
        }
        Base::Quoted(text) => SettingValue::Text(text.clone()),
        Base::Bare(text) => {
            if let Some(keys) = parse_chords(text) {
                SettingValue::Keys(keys)
            } else {
                return Err(
                    "editable text must be quoted; bare values are booleans, numbers or shortcuts"
                        .to_owned(),
                );
            }
        }
    };
    Ok(Setting {
        key: raw.key.clone(),
        line: raw.line,
        value,
        now: None,
        min: None,
        max: None,
        step: None,
        unit: None,
        show: None,
        pick: None,
        filter: None,
        notes: None,
        span: raw.span.clone(),
        now_span: None,
    })
}

fn text_of(raw: &Raw) -> Result<&str, String> {
    match raw.parsed.as_ref().map_err(Clone::clone)? {
        Base::Quoted(text) | Base::Bare(text) => Ok(text),
        _ => Err(format!("`{}` must be text", raw.key)),
    }
}

fn apply_attribute(setting: &mut Setting, suffix: &str, raw: &Raw) -> Result<(), String> {
    match suffix {
        "now" => {
            let SettingValue::Choice(options) = &setting.value else {
                return Err(format!("`{}` only applies to a choice", raw.key));
            };
            let chosen = text_of(raw)?;
            if chosen == "none" {
                setting.now = None;
            } else if options.iter().any(|option| option == chosen) {
                setting.now = Some(chosen.to_owned());
            } else {
                return Err(format!("`{chosen}` is not an option of `{}`", setting.key));
            }
            setting.now_span = Some(raw.span.clone());
        }
        "min" | "max" | "step" => {
            let SettingValue::Number(_) = setting.value else {
                return Err(format!("`{}` only applies to a number", raw.key));
            };
            let Ok(Base::Number(number)) = &raw.parsed else {
                return Err(format!("`{}` must be a number", raw.key));
            };
            match suffix {
                "min" => setting.min = Some(*number),
                "max" => setting.max = Some(*number),
                _ => setting.step = Some(*number),
            }
        }
        "unit" => {
            if !matches!(setting.value, SettingValue::Number(_)) {
                return Err(format!("`{}` only applies to a number", raw.key));
            }
            setting.unit = Some(text_of(raw)?.to_owned());
        }
        "show" => {
            if !matches!(setting.value, SettingValue::Text(_)) {
                return Err(format!("`{}` only applies to text", raw.key));
            }
            setting.show = Some(text_of(raw)?.to_owned());
        }
        "pick" => {
            if !matches!(setting.value, SettingValue::Text(_)) {
                return Err(format!("`{}` only applies to text", raw.key));
            }
            setting.pick = Some(match text_of(raw)? {
                "file" => Pick::File,
                "folder" => Pick::Folder,
                _ => return Err(format!("`{}` must be file or folder", raw.key)),
            });
        }
        "filter" => {
            if !matches!(setting.value, SettingValue::Text(_)) {
                return Err(format!("`{}` only applies to text", raw.key));
            }
            setting.filter = Some(text_of(raw)?.to_owned());
        }
        "hint" => {
            setting.notes.get_or_insert_with(|| Box::new(SettingNotes::default())).hint =
                Some(text_of(raw)?.to_owned());
        }
        "default" => {
            let default = default_of(setting, raw)?;
            setting.notes.get_or_insert_with(|| Box::new(SettingNotes::default())).default =
                Some(default);
        }
        _ => {}
    }
    Ok(())
}

fn split_suffix(key: &str) -> Option<(&str, &str)> {
    let (base, suffix) = key.rsplit_once('.')?;
    matches!(
        suffix,
        "now" | "min" | "max" | "step" | "unit" | "show" | "pick" | "filter" | "default" | "hint"
    )
    .then_some((base, suffix))
}
