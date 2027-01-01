//! The language-service section of the typed settings document.

use super::write::text;
use super::{Settings, chosen, switch};
use crate::configure::conf::{Setting, SettingValue};

/// Shape of an `lsp.*` key; `None` means the key is not ours.
pub(super) fn well_typed(key: &str, setting: &Setting) -> Option<bool> {
    let value = &setting.value;
    match key {
        "lsp.enabled" | "lsp.inlay_hints" | "lsp.on_type_formatting" | "lsp.semantic_colors" => {
            Some(matches!(value, SettingValue::Bool(_)))
        }
        _ if key.starts_with("lsp.server.") || key.starts_with("lsp.approved.") => {
            Some(matches!(value, SettingValue::Text(_) | SettingValue::Choice(_)))
        }
        _ => None,
    }
}

/// Read one `lsp.*` setting into the parsed settings.
pub(super) fn apply(setting: &Setting, key: &str, out: &mut Settings) -> Option<()> {
    match key {
        "lsp.enabled" => out.lsp_enabled = switch(setting)?,
        "lsp.inlay_hints" => out.lsp_inlay_hints = switch(setting)?,
        "lsp.on_type_formatting" => out.lsp_on_type_formatting = switch(setting)?,
        "lsp.semantic_colors" => out.lsp_semantic_colors = switch(setting)?,
        _ if key.starts_with("lsp.server.") => {
            if let Some(value) = chosen(setting) {
                out.lsp_servers.insert(key[11..].to_owned(), value);
            }
        }
        _ if key.starts_with("lsp.approved.") => {
            if let Some(value) = chosen(setting) {
                out.lsp_approved.push(value);
            }
        }
        _ => {}
    }
    Some(())
}

/// Write the section with every switch and its explanation, then the recorded custom entries.
pub(super) fn render(settings: &Settings, out: &mut String) {
    out.push_str(&format!("\n[{}]\n", crate::i18n::t("view-language-services")));
    let switches = [
        ("lsp.enabled", settings.lsp_enabled, "settings-hint-lsp-enabled"),
        ("lsp.inlay_hints", settings.lsp_inlay_hints, "settings-hint-lsp-inlay_hints"),
        (
            "lsp.on_type_formatting",
            settings.lsp_on_type_formatting,
            "settings-hint-lsp-on_type_formatting",
        ),
        ("lsp.semantic_colors", settings.lsp_semantic_colors, "settings-hint-lsp-semantic_colors"),
    ];
    for (key, value, hint) in switches {
        out.push_str(&format!(
            "{key} = {value}\n{key}.hint = {}\n",
            crate::configure::conf::quote(&crate::i18n::t(hint))
        ));
    }
    if !settings.lsp_servers.is_empty() || !settings.lsp_approved.is_empty() {
        for (language, command) in &settings.lsp_servers {
            text(out, &format!("lsp.server.{language}"), command);
        }
        for (index, approved) in settings.lsp_approved.iter().enumerate() {
            text(out, &format!("lsp.approved.{index}"), approved);
        }
    }
}

#[cfg(test)]
#[path = "lsp_tests.rs"]
mod lsp_tests;
