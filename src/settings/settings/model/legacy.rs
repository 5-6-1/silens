//! Reading the old sectioned `key = value` settings form.
//!
//! New files use the typed document; this lenient reader keeps existing files and mounted
//! profiles working, ignoring unknown keys and malformed lines.

use super::{KeyMode, Settings, fields, tool_names, words};
use std::path::PathBuf;

pub(super) fn parse(text: &str) -> Settings {
    let mut settings = Settings::default();
    // Whether `[window]` spoke for itself. An older build wrote the same size into every
    // `typography.<配置>` line and that line outranked `[window]`, so a file written by it
    // says the size twice; the migration below needs to know which half was the reader's
    // decision and which half was the panel copying itself around.
    let mut size_set = false;
    let mut font_set = false;
    let mut theme_pack_set = false;
    for line in text.lines() {
        let line = line.trim();
        // `[section]` headings group the keys for a human; the reader does not need them, and
        // skipping them is what makes an old flat file and a new sectioned one the same input.
        if line.is_empty() || line.starts_with('#') || line.starts_with('[') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();
        let key = key.trim();
        // The width can be written with the same translated name the settings page shows.
        // The old flat format still has to understand it; normalization stays in one table.
        if let Some(field) = words::find(key)
            && field.id == fields::FieldId::SidebarWidth
        {
            if let Ok(width) = value.parse::<f64>()
                && width.is_finite()
            {
                fields::write(field, &mut settings, fields::Value::Number(width));
            }
            continue;
        }
        match key {
            "font_size" => {
                if let Ok(size) = value.parse() {
                    settings.font_size = size;
                    size_set = true;
                }
            }
            "font" => {
                if let Ok(code) = value.parse::<u8>() {
                    settings.font = code.min(3);
                    font_set = true;
                }
            }
            "wrap" => settings.wrap = value == "true",
            "auto_load_large" => settings.auto_load_large = value != "false",
            "mica" => settings.mica = value == "true",
            "tab_width" => {
                if let Ok(width) = value.parse::<u8>() {
                    settings.tab_width = width.clamp(1, 16);
                }
            }
            "indent_tabs" => settings.indent_tabs = value == "true",
            "theme" => settings.theme = value.to_owned(),
            "lang" => settings.lang = value.to_owned(),
            "theme_pack" => {
                settings.theme_pack = value == "true";
                theme_pack_set = true;
            }
            "theme_name" => settings.theme_name = value.to_owned(),
            "brightness" => {
                if let Ok(offset) = value.parse() {
                    settings.brightness = offset;
                }
            }
            "renderer" => settings.renderer = value.to_owned(),
            "adapter" => settings.software_adapter = value.trim().eq_ignore_ascii_case("software"),
            // A comma list of tool names; an empty value means "no tools", which is a real
            // choice rather than "unset", so it is written and honoured.
            "tools" => settings.tools = tool_names(value),
            "font_file" => settings.font_file = Some(value.to_owned()),
            // The mount list is the reader's decision about layers, so it lives in their
            // file; a profile may not mount another profile (`layers::apply` skips it).
            "mount" => {
                settings.mount = value
                    .split(',')
                    .map(str::trim)
                    .filter(|name| !name.is_empty())
                    .map(str::to_owned)
                    .collect();
            }
            "session" => settings.session.push(value.to_owned()),
            "last_path" => settings.last_path = Some(PathBuf::from(value)),
            key if key.starts_with("typography.") => {
                let name = key.trim_start_matches("typography.").to_owned();
                settings.typography.insert(name, value.to_owned());
            }
            key if key.starts_with("config_for.") => {
                let suffix = key.trim_start_matches("config_for.").to_owned();
                if let Some(index) = crate::configure::handler_by_name(value) {
                    settings
                        .config_for
                        .insert(suffix, crate::configure::CONFIGURES[index].name().to_owned());
                }
            }
            key if key.starts_with("syntax.") => {
                let suffix = key.trim_start_matches("syntax.").to_owned();
                settings.syntax.insert(suffix, value.to_owned());
            }
            key if key.starts_with("rule.") => {
                // The parameter name is the last part, so `rule.tar.gz.size` keeps its dots.
                let Some((suffix, field)) = key.trim_start_matches("rule.").rsplit_once('.') else {
                    continue;
                };
                let Ok(number) = value.parse::<f32>() else {
                    continue;
                };
                settings
                    .rule
                    .entry(suffix.to_owned())
                    .or_default()
                    .insert(field.to_owned(), number);
            }
            key if key.starts_with("key.") => {
                // `key.mode` chooses the editing language; every other `key.*` binds one
                // action to a chord.
                if key == "key.mode" {
                    settings.key_mode = KeyMode::parse(value);
                } else {
                    settings
                        .keys
                        .insert(key.trim_start_matches("key.").to_owned(), value.to_owned());
                }
            }
            "sidebar_open" => settings.sidebar_open = value == "true",
            "sidebar_width" => {
                if let Ok(width) = value.parse() {
                    settings.sidebar_width = width;
                }
            }
            _ => {}
        }
    }
    // An older file named a pack without a switch: a non-empty name meant it was in use.
    if !theme_pack_set && !settings.theme_name.is_empty() {
        settings.theme_pack = true;
    }
    settings.migrate_typography(size_set, font_set);
    settings.sanitize_stale();
    settings
}
