//! The settings file in its self-describing form.
//!
//! The same text the settings page shows: booleans and numbers are bare, text is quoted, known
//! choices carry their option list and a `.now` value. Built-in window fields come from the
//! declaration table in `fields.rs`; configuration rules, shortcuts and session state are dynamic
//! and stay here. Reading the old `key = value` form stays in `Settings::parse`; a file written
//! here starts with [`HEADER`] so the two never mix.

use super::Settings;
use super::fields::{self, FieldId};
use crate::configure::conf::{self, ConfigDocument, Item, Setting, SettingValue};
use std::path::PathBuf;

#[path = "required.rs"]
mod required;
#[path = "shortcuts.rs"]
mod shortcuts;
#[path = "lsp.rs"]
pub(super) mod lsp;
#[path = "extras.rs"]
mod extras;
pub(super) use required::parse_checked;

use crate::configure::conf::TYPED_HEADER as HEADER;

pub(super) fn is_typed(text: &str) -> bool {
    text.trim_start().starts_with(HEADER)
}

fn number(setting: &Setting) -> Option<f64> {
    match setting.value {
        SettingValue::Number(value) => Some(value),
        _ => None,
    }
}

/// A text value, or the chosen option of a list.
fn chosen(setting: &Setting) -> Option<String> {
    match &setting.value {
        SettingValue::Text(text) => Some(text.clone()),
        SettingValue::Choice(options) => setting.now.clone().or_else(|| options.first().cloned()),
        _ => None,
    }
}

fn strings(setting: &Setting) -> Vec<String> {
    match &setting.value {
        SettingValue::Text(text) => vec![text.clone()],
        SettingValue::Choice(options) => match &setting.now {
            Some(now) => vec![now.clone()],
            None => options.clone(),
        },
        _ => Vec::new(),
    }
}

/// A bare `true`/`false` value.
fn switch(setting: &Setting) -> Option<bool> {
    match setting.value {
        SettingValue::Bool(value) => Some(value),
        _ => None,
    }
}

/// Known keys promise a shape even though the general document accepts any value on any key.
/// Built-in window fields are checked by `fields::accepts`; these are the dynamic keys.
fn well_typed(key: &str, setting: &Setting) -> bool {
    if let Some(ok) = lsp::well_typed(key, setting) {
        return ok;
    }
    let value = &setting.value;
    match key {
        "adapter" | "last_path" | "mount" => matches!(value, SettingValue::Text(_)),
        "session" | "key.mode" => matches!(value, SettingValue::Text(_) | SettingValue::Choice(_)),
        _ if key.starts_with("rule.") => matches!(value, SettingValue::Number(_)),
        _ if key.starts_with("typography.")
            || key.starts_with("config_for.")
            || key.starts_with("syntax.") =>
        {
            matches!(value, SettingValue::Text(_) | SettingValue::Choice(_))
        }
        _ if key.starts_with("key.") => matches!(value, SettingValue::Keys(_)),
        _ => true,
    }
}

/// One reason the text on disk cannot be used, tied to the line the reader wrote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Problem {
    pub(crate) line: usize,
    pub(crate) key: Option<String>,
    pub(crate) message: String,
}

/// Find the base key a broken source line belongs to, so the page can point at its row.
fn line_key(text: &str, line: usize) -> Option<String> {
    let raw = text.lines().nth(line.checked_sub(1)?)?.trim();
    if raw.is_empty() || raw.starts_with('#') || raw.starts_with('[') {
        return None;
    }
    let head = raw.split('=').next()?.trim();
    let key = head.split('.').next()?.trim();
    (!key.is_empty()).then(|| key.to_owned())
}

fn expected(field: &fields::Field) -> &'static str {
    match field.kind {
        fields::FieldKind::Switch => "a switch, true or false",
        fields::FieldKind::Number { .. } => "a number",
        fields::FieldKind::Text => "quoted text",
        fields::FieldKind::Choice(_) => "text or a list of choices",
    }
}

/// Check a whole document without applying any of it. Structural errors win; otherwise every
/// setting with the wrong kind or an impossible choice is reported with its own line.
pub(crate) fn diagnose(text: &str) -> Vec<Problem> {
    let document = ConfigDocument::parse(text);
    if !document.errors.is_empty() {
        return document
            .errors
            .into_iter()
            .map(|error| Problem {
                key: line_key(text, error.line),
                line: error.line,
                message: error.message,
            })
            .collect();
    }
    let mut problems = Vec::new();
    for section in &document.sections {
        for item in &section.items {
            let Item::Setting(setting) = item else { continue };
            let key = setting.key.as_str();
            if let Some(message) = shortcuts::diagnose(key, setting) {
                problems.push(Problem { line: setting.line, key: Some(key.to_owned()), message });
                continue;
            }
            if matches!(setting.value, SettingValue::Keys(_)) && shortcuts::named(key).is_some() {
                continue;
            }
            if let Some(field) = super::words::find(key) {
                if super::words::from_setting(field, setting).is_none() {
                    problems.push(Problem {
                        line: setting.line,
                        key: Some(key.to_owned()),
                        message: format!("`{key}` expects {}", expected(field)),
                    });
                }
            } else if !well_typed(key, setting) {
                problems.push(Problem {
                    line: setting.line,
                    key: Some(key.to_owned()),
                    message: format!("`{key}` has the wrong kind of value"),
                });
            }
        }
    }
    problems.extend(shortcuts::conflicts(&document));
    if is_typed(text) {
        problems.extend(required::check(&document));
    }
    problems
}

/// Read a file that starts with [`HEADER`]. `None` means it has an error and must not be used.
pub(super) fn parse(text: &str) -> Option<Settings> {
    let document = ConfigDocument::parse(text);
    if !document.errors.is_empty() {
        return None;
    }
    let mut out = Settings::default();
    let mut size_set = false;
    let mut font_set = false;
    for section in &document.sections {
        for item in &section.items {
            let Item::Setting(setting) = item else {
                continue;
            };
            let key = setting.key.as_str();
            if matches!(setting.value, SettingValue::Keys(_)) && shortcuts::named(key).is_some() {
                if !shortcuts::apply(setting, &mut out) {
                    return None;
                }
                continue;
            }
            if let Some(field) = super::words::find(key) {
                if !super::words::apply(field, setting, &mut out) {
                    return None;
                }
                size_set |= field.id == FieldId::FontSize;
                font_set |= field.id == FieldId::Font;
                continue;
            }
            if shortcuts::named(key).is_some() {
                return None;
            }
            if !well_typed(key, setting) {
                return None;
            }
            match key {
                "adapter" => {
                    if chosen(setting).as_deref() == Some("software") {
                        out.software_adapter = true;
                    }
                }
                "session" => out.session.extend(strings(setting)),
                "last_path" => {
                    if let Some(value) = chosen(setting) {
                        out.last_path = Some(PathBuf::from(value));
                    }
                }
                "mount" => {
                    for value in strings(setting) {
                        out.mount.extend(
                            value
                                .split(',')
                                .map(str::trim)
                                .filter(|name| !name.is_empty())
                                .map(str::to_owned),
                        );
                    }
                }
                "key.mode" => {
                    if let Some(value) = chosen(setting) {
                        out.key_mode = crate::settings::KeyMode::parse(&value);
                    }
                }
                _ if key.starts_with("lsp.") => lsp::apply(setting, key, &mut out)?,
                _ if key.starts_with("typography.") => {
                    if let Some(value) = chosen(setting) {
                        out.typography.insert(key[11..].to_owned(), value);
                    }
                }
                _ if key.starts_with("config_for.") => {
                    if let Some(value) = chosen(setting)
                        && let Some(index) = crate::configure::handler_by_name(&value)
                        && crate::configure::handler_available(index, Some(&key[11..]))
                    {
                        out.config_for.insert(
                            key[11..].to_owned(),
                            crate::configure::CONFIGURES[index].name().to_owned(),
                        );
                    }
                }
                _ if key.starts_with("syntax.") => {
                    if let Some(value) = chosen(setting) {
                        out.syntax.insert(key[7..].to_owned(), value);
                    }
                }
                _ if key.starts_with("rule.") => {
                    let Some((suffix, field)) = key[5..].rsplit_once('.') else {
                        continue;
                    };
                    if let Some(value) = number(setting) {
                        out.rule
                            .entry(suffix.to_owned())
                            .or_default()
                            .insert(field.to_owned(), value as f32);
                    }
                }
                _ => {}
            }
        }
    }
    out.migrate_typography(size_set, font_set);
    out.sanitize_stale();
    Some(out)
}

fn text(out: &mut String, key: &str, value: &str) {
    out.push_str(&format!("{key} = {}\n", conf::quote(value)));
}

fn choice(out: &mut String, key: &str, fixed: &[String], current: &str) {
    let mut options = fixed.to_vec();
    if !options.iter().any(|option| option == current) {
        options.push(current.to_owned());
    }
    let list: Vec<String> = options.iter().map(|option| conf::quote(option)).collect();
    out.push_str(&format!("{key} = [{}]\n{key}.now = {}\n", list.join(", "), conf::quote(current)));
}

fn rendered(settings: &Settings, keep: impl Fn(FieldId) -> bool) -> String {
    let mut out = String::from(HEADER);
    for (index, group) in fields::GROUPS.iter().enumerate() {
        let mine = || {
            fields::ALL
                .iter()
                .filter(|field| fields::group_of(field.id) == *group && keep(field.id))
        };
        // The keyboard group keeps its note even before the new action-name keys own fields.
        if !mine().any(|_| true) && *group != fields::GROUPS[3] {
            continue;
        }
        out.push_str(&format!("\n\n[{}]\n", crate::i18n::t(group)));
        super::notes::write(&mut out, index);
        for field in mine() {
            let before = out.len();
            fields::write_line(field, settings, &mut out);
            if out.len() > before {
                fields::write_hints(field, &mut out);
            }
            if field.id == FieldId::Renderer && settings.software_adapter {
                text(&mut out, "adapter", "software");
            }
        }
        if *group == fields::GROUPS[3] {
            shortcuts::write(&mut out, settings);
            if settings.key_mode == crate::settings::KeyMode::Helix {
                let modes = ["normal", "helix"].map(str::to_owned).to_vec();
                choice(&mut out, "key.mode", &modes, "helix");
            }
        }
    }
    extras::write(settings, &mut out);
    super::notes::write_guide(&mut out);
    out
}

/// Every built-in field (tests, diagnostics and the in-memory view of the whole configuration).
pub(super) fn render(settings: &Settings) -> String {
    rendered(settings, |_| true)
}

/// Only the fields a settings draft owns; the immediate view state has its own file.
pub(super) fn render_settings(settings: &Settings) -> String {
    rendered(settings, |id| !fields::immediate(id))
}

/// Whether a saved shortcut names an action this build still has.
pub(crate) fn is_known_action(name: &str) -> bool {
    shortcuts::named(name).is_some()
}

#[cfg(test)]
#[path = "typed_tests.rs"]
mod typed_tests;
