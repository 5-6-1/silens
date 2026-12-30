//! The language-service section of the typed settings document.

use super::{Settings, chosen, switch, text};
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

/// Write the section only when the reader changed something away from defaults.
pub(super) fn render(settings: &Settings, out: &mut String) {
    if settings.lsp_enabled
        || !settings.lsp_inlay_hints
        || settings.lsp_on_type_formatting
        || !settings.lsp_semantic_colors
        || !settings.lsp_servers.is_empty()
        || !settings.lsp_approved.is_empty()
    {
        out.push_str(&format!("\n[{}]\n", crate::i18n::t("view-language-services")));
        out.push_str(&format!("lsp.enabled = {}\n", settings.lsp_enabled));
        out.push_str(&format!("lsp.inlay_hints = {}\n", settings.lsp_inlay_hints));
        out.push_str(&format!(
            "lsp.on_type_formatting = {}\n",
            settings.lsp_on_type_formatting
        ));
        out.push_str(&format!("lsp.semantic_colors = {}\n", settings.lsp_semantic_colors));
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
