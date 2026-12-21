//! The settings file in its self-describing form.
//!
//! The same text the settings page will show: booleans and numbers are bare, text is quoted,
//! known choices carry their option list and a `.now` value. Reading the old `key = value` form
//! stays in `Settings::parse`; a file written here starts with [`HEADER`] so the two never mix.

use super::Settings;
use crate::configure::conf::{self, ConfigDocument, Item, Setting, SettingValue};
use std::path::PathBuf;

const HEADER: &str = "# silens settings v2";

pub(super) fn is_typed(text: &str) -> bool {
    text.trim_start().starts_with(HEADER)
}

fn flag(setting: &Setting) -> Option<bool> {
    match setting.value {
        SettingValue::Bool(value) => Some(value),
        _ => None,
    }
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

/// Known keys promise a shape even though the general document accepts any value on any key.
fn well_typed(key: &str, setting: &Setting) -> bool {
    let value = &setting.value;
    match key {
        "wrap" | "auto_load_large" | "mica" | "indent_tabs" | "sidebar_open" => {
            matches!(value, SettingValue::Bool(_))
        }
        "font_size" | "font" | "tab_width" | "brightness" | "sidebar_width" => {
            matches!(value, SettingValue::Number(_))
        }
        "theme" | "lang" | "renderer" | "key.mode" => {
            matches!(value, SettingValue::Text(_) | SettingValue::Choice(_))
        }
        "theme_name" | "adapter" | "font_file" | "tools" | "last_path" | "mount" => {
            matches!(value, SettingValue::Text(_))
        }
        "session" => matches!(value, SettingValue::Text(_) | SettingValue::Choice(_)),
        _ if key.starts_with("rule.") => matches!(value, SettingValue::Number(_)),
        _ if key.starts_with("typography.")
            || key.starts_with("config_for.")
            || key.starts_with("syntax.") =>
        {
            matches!(value, SettingValue::Text(_))
        }
        _ if key.starts_with("key.") => matches!(value, SettingValue::Keys(_)),
        _ => true,
    }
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
            if !well_typed(key, setting) {
                return None;
            }
            match key {
                "font_size" => {
                    if let Some(value) = number(setting) {
                        out.font_size = value as f32;
                        size_set = true;
                    }
                }
                "font" => {
                    if let Some(value) = number(setting) {
                        out.font = (value as u8).min(3);
                        font_set = true;
                    }
                }
                "wrap" => {
                    if let Some(value) = flag(setting) {
                        out.wrap = value;
                    }
                }
                "auto_load_large" => {
                    if let Some(value) = flag(setting) {
                        out.auto_load_large = value;
                    }
                }
                "mica" => {
                    if let Some(value) = flag(setting) {
                        out.mica = value;
                    }
                }
                "tab_width" => {
                    if let Some(value) = number(setting) {
                        out.tab_width = (value as u8).clamp(1, 16);
                    }
                }
                "indent_tabs" => {
                    if let Some(value) = flag(setting) {
                        out.indent_tabs = value;
                    }
                }
                "theme" => {
                    if let Some(value) = chosen(setting) {
                        out.theme = value;
                    }
                }
                "lang" => {
                    if let Some(value) = chosen(setting) {
                        out.lang = value;
                    }
                }
                "theme_name" => {
                    if let Some(value) = chosen(setting) {
                        out.theme_name = (!value.is_empty()).then_some(value);
                    }
                }
                "brightness" => {
                    if let Some(value) = number(setting) {
                        out.brightness = value as i32;
                    }
                }
                "renderer" => {
                    if let Some(value) = chosen(setting) {
                        out.renderer = value;
                    }
                }
                "adapter" => {
                    if chosen(setting).as_deref() == Some("software") {
                        out.software_adapter = true;
                    }
                }
                "font_file" => {
                    if let Some(value) = chosen(setting) {
                        out.font_file = Some(value);
                    }
                }
                "sidebar_open" => {
                    if let Some(value) = flag(setting) {
                        out.sidebar_open = value;
                    }
                }
                "sidebar_width" => {
                    if let Some(value) = number(setting) {
                        out.sidebar_width = value as f32;
                    }
                }
                "tools" => {
                    if let Some(value) = chosen(setting) {
                        out.tools = crate::settings::tool_names(&value);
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
                _ if key.starts_with("typography.") => {
                    if let Some(value) = chosen(setting) {
                        out.typography.insert(key[11..].to_owned(), value);
                    }
                }
                _ if key.starts_with("config_for.") => {
                    if let Some(value) = chosen(setting) {
                        out.config_for.insert(key[11..].to_owned(), value);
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
                _ if key.starts_with("key.") => {
                    if let SettingValue::Keys(chords) = &setting.value
                        && !chords.is_empty()
                    {
                        out.keys.insert(key[4..].to_owned(), chords.join(", "));
                    }
                }
                _ => {}
            }
        }
    }
    out.migrate_typography(size_set, font_set);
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

/// The whole text written to `settings.conf`.
pub(super) fn render(settings: &Settings) -> String {
    let mut out = String::from(HEADER);
    out.push_str("\n\n[Window]\n");
    out.push_str(&format!("font_size = {}\n", conf::number_literal(f64::from(settings.font_size))));
    if settings.font > 0 {
        out.push_str(&format!("font = {}\n", settings.font));
    }
    out.push_str(&format!("wrap = {}\n", settings.wrap));
    out.push_str(&format!("auto_load_large = {}\n", settings.auto_load_large));
    if settings.mica {
        out.push_str("mica = true\n");
    }
    if settings.tab_width != 4 {
        out.push_str(&format!("tab_width = {}\n", settings.tab_width));
    }
    if settings.indent_tabs {
        out.push_str("indent_tabs = true\n");
    }
    let themes = ["system", "light", "dark"].map(str::to_owned).to_vec();
    choice(&mut out, "theme", &themes, &settings.theme);
    let mut languages = vec!["auto".to_owned()];
    languages.extend(crate::i18n::ALL.iter().map(|locale| locale.code().to_owned()));
    choice(&mut out, "lang", &languages, &settings.lang);
    if let Some(name) = &settings.theme_name {
        text(&mut out, "theme_name", name);
    }
    if settings.brightness != 0 {
        out.push_str(&format!("brightness = {}\n", settings.brightness));
    }
    let renderers = ["auto", "glow", "wgpu", "software"].map(str::to_owned).to_vec();
    choice(&mut out, "renderer", &renderers, &settings.renderer);
    if settings.software_adapter {
        text(&mut out, "adapter", "software");
    }
    if let Some(face) = &settings.font_file {
        text(&mut out, "font_file", face);
    }
    out.push_str(&format!("sidebar_open = {}\n", settings.sidebar_open));
    out.push_str(&format!(
        "sidebar_width = {}\n",
        conf::number_literal(f64::from(settings.sidebar_width))
    ));
    if settings.tools != crate::settings::default_tools() {
        text(&mut out, "tools", &settings.tools.join(", "));
    }
    out.push_str("\n[Session]\n");
    if !settings.session.is_empty() {
        let entries: Vec<String> =
            settings.session.iter().map(|entry| conf::quote(entry)).collect();
        out.push_str(&format!("session = [{}]\n", entries.join(", ")));
    }
    if let Some(last) = &settings.last_path {
        text(&mut out, "last_path", &last.display().to_string());
    }
    if !settings.mount.is_empty() {
        text(&mut out, "mount", &settings.mount.join(", "));
    }
    out.push_str("\n[Configuration]\n");
    for (name, values) in &settings.typography {
        text(&mut out, &format!("typography.{name}"), values);
    }
    for (suffix, language) in &settings.syntax {
        text(&mut out, &format!("syntax.{suffix}"), language);
    }
    for (suffix, name) in &settings.config_for {
        text(&mut out, &format!("config_for.{suffix}"), name);
    }
    for (suffix, values) in &settings.rule {
        for (field, value) in values {
            out.push_str(&format!(
                "rule.{suffix}.{field} = {}\n",
                conf::number_literal(f64::from(*value))
            ));
        }
    }
    for (action, chord) in &settings.keys {
        out.push_str(&format!("key.{action} = {chord}\n"));
    }
    if settings.key_mode == crate::settings::KeyMode::Helix {
        let modes = ["normal", "helix"].map(str::to_owned).to_vec();
        choice(&mut out, "key.mode", &modes, "helix");
    }
    out
}

#[cfg(test)]
#[path = "typed_tests.rs"]
mod typed_tests;
