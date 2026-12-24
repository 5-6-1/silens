//! The settings form: a separate slot beside the ordinary format handlers, never one of them.
//!
//! `settings.conf` opens as a regular tab, but its body belongs to the shell (the settings page
//! owns every control and saves the one file), so the renderer asks the host to draw that body.
//! Ordinary `.conf` files never resolve here: they use the normal fallback and suffix handlers.

use super::{Configure, Host, Identity, Render, RenderConfigure, View};
use silens::types::document::Document;

#[derive(Clone, Copy)]
pub(crate) struct SettingsConfigure;

pub(crate) struct SettingsRender;

/// Whether `path` names the one settings file. Canonical paths make junctions and relative
/// spellings of the same file agree.
pub(crate) fn owns(path: &std::path::Path) -> bool {
    let Some(settings) = crate::settings::settings::path() else {
        return false;
    };
    if path == settings {
        return true;
    }
    match (std::fs::canonicalize(path), std::fs::canonicalize(&settings)) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

impl Identity for SettingsConfigure {
    fn name(&self) -> &'static str {
        "设置"
    }

    fn aspect(&self) -> super::Aspect {
        super::Aspect::Edit
    }

    fn suit(&self) -> &'static [&'static str] {
        &[]
    }

    fn admits(&self, _suffix: Option<&str>) -> bool {
        false
    }
}

impl Render for SettingsRender {
    fn draw(&mut self, _ui: &mut egui::Ui, _view: &mut View<'_>) {}

    fn body(&mut self, ui: &mut egui::Ui, host: &mut dyn Host) -> bool {
        host.settings_body(ui);
        true
    }
}

impl RenderConfigure for SettingsConfigure {
    fn render(&self, _doc: &Document) -> Option<Box<dyn Render>> {
        Some(Box::new(SettingsRender))
    }

    fn is_page(&self) -> bool {
        true
    }

    fn parameters(&self) -> Vec<super::Parameter> {
        Vec::new()
    }
}

impl Configure for SettingsConfigure {
    fn editable(&self) -> bool {
        true
    }

    fn opens_editing(&self) -> bool {
        false
    }
}
