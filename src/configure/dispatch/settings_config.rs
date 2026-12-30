//! The settings form: a regular configuration that presents a `.conf` file as editable cards.
//!
//! It is not tied to the program's own `settings.conf`. Any `.conf` file can use it; the host
//! draws its controls and saves the draft back to the tab's own path.

use super::{BodyEnv, Configure, Identity, Render, RenderConfigure, View};
use silens::types::document::Document;

#[derive(Clone, Copy)]
pub(crate) struct SettingsConfigure;

pub(crate) struct SettingsRender;

/// Whether `path` names the program's own settings file. This is about applying the values to
/// the running window, not about deciding how the file is shown. Canonical paths make junctions
/// and relative spellings of the same file agree.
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
        &["conf"]
    }
}

impl Render for SettingsRender {
    fn draw(&mut self, _ui: &mut egui::Ui, _view: &mut View<'_>) {}

    fn body(&mut self, ui: &mut egui::Ui, env: &mut BodyEnv<'_>, _editable: bool) -> bool {
        if let Some(form) = env.form.as_deref_mut() {
            form.show(ui);
        }
        true
    }

    fn wants_conf_form(&self) -> bool {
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
        // The directory is a real per-configuration view knob, just like Markdown's headings
        // column: the configuration popup draws it as a tick and Save remembers its value.
        vec![super::Parameter {
            key: "outline",
            label: "config-outline",
            min: 0.0,
            max: 1.0,
            default: 1.0,
        }]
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
