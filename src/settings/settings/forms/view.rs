//! The 视图 menu's remembered state (`view.conf`).
//!
//! Immediate view choices — including font, size, wrap, theme, brightness, language, directory
//! visibility, font file, theme pack switch and theme pack name — take effect on the press and
//! must not wait for a settings Save. They are still typed configuration, written and read
//! through the same field table; only their owner and timing differ. Sidebar width is a required
//! preference in `settings.conf`, so it is not overlaid from this file.

use super::{Settings, fields, typed};
use crate::configure::conf::{self, ConfigDocument, Item};
use std::path::PathBuf;

const HEADER: &str = "# silens view state v1";

pub(super) fn render(settings: &Settings) -> String {
    let mut out = String::from(HEADER);
    out.push_str("\n\n[View]\n");
    for field in fields::ALL.iter().filter(|field| fields::immediate(field.id)) {
        fields::write_line(field, settings, &mut out);
        fields::write_hints(field, &mut out);
    }
    // Restoring tabs and remembered paths is window state, not a user preference. Keep it
    // beside the other private state so it never turns up as rows on the settings page.
    out.push_str("\n[Session]\n");
    if !settings.session.is_empty() {
        let entries: Vec<String> =
            settings.session.iter().map(|entry| conf::quote(entry)).collect();
        out.push_str(&format!("session = [{}]\n", entries.join(", ")));
    }
    if let Some(last) = &settings.last_path {
        out.push_str(&format!("last_path = {}\n", conf::quote(&last.display().to_string())));
    }
    out
}

/// Overlay the quick fields on settings read from `settings.conf`. A damaged view file is
/// ignored as a whole, leaving the legacy values (or defaults) already in force.
pub(super) fn overlay(text: &str, settings: &mut Settings) -> bool {
    let Some(view) = typed::parse(text) else {
        return false;
    };
    let document = ConfigDocument::parse(text);
    let has = |key: &str| {
        document
            .sections
            .iter()
            .flat_map(|section| &section.items)
            .any(|item| matches!(item, Item::Setting(setting) if setting.key == key))
    };
    settings.font_size = view.font_size;
    settings.font_file = view.font_file;
    settings.font = view.font;
    settings.wrap = view.wrap;
    settings.theme = view.theme;
    settings.theme_pack = view.theme_pack;
    settings.theme_name = view.theme_name;
    settings.lang = view.lang;
    settings.brightness = view.brightness;
    settings.sidebar_open = view.sidebar_open;
    // Older view files did not carry session state. In that case keep what was just read
    // from the legacy [Session] section of settings.conf until the next save writes it here.
    if has("session") {
        settings.session = view.session;
    }
    if has("last_path") {
        settings.last_path = view.last_path;
    }
    true
}

/// The shape of the settings page outline. Whether it is shown is the configuration's
/// `outline` parameter; this sidecar remembers only the width to restore when it is shown.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct OutlinePreference {
    pub(crate) open: bool,
    pub(crate) width: Option<f32>,
}

impl Default for OutlinePreference {
    fn default() -> Self {
        Self { open: true, width: None }
    }
}

fn outline_path() -> Option<PathBuf> {
    let view = Settings::view_path()?;
    let mut name = view.file_name()?.to_os_string();
    name.push(".outline");
    Some(view.with_file_name(name))
}

/// Read the remembered width. Older v1 sidecars also stored `open = false` and the collapsed
/// width reached at the end of a close drag. That width is no usable shape, so leave it unset
/// for the migration to convert into the configuration parameter.
pub(crate) fn outline_preference() -> OutlinePreference {
    let Some(path) = outline_path() else {
        return OutlinePreference::default();
    };
    let Ok(text) = std::fs::read_to_string(path) else {
        return OutlinePreference::default();
    };
    let mut out = OutlinePreference::default();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            return OutlinePreference::default();
        };
        match key.trim() {
            "open" => match value.trim().parse::<bool>() {
                Ok(open) => out.open = open,
                Err(_) => return OutlinePreference::default(),
            },
            "width" => {
                if value.trim() == "none" {
                    out.width = None;
                } else {
                    let Ok(width) = value.trim().parse::<f32>() else {
                        return OutlinePreference::default();
                    };
                    if !width.is_finite() || width <= 0.0 {
                        return OutlinePreference::default();
                    }
                    out.width = Some(width);
                }
            }
            _ => return OutlinePreference::default(),
        }
    }
    if !out.open {
        out.width = None;
    }
    out
}

/// Convert a v1 closed sidecar into the settings configuration's `outline=0`, unless that
/// value was already saved explicitly. The old closed width was the end of the drag, not a
/// usable width, so the sidecar is upgraded without it. Returns whether `settings` changed.
pub(crate) fn adopt_legacy_outline(
    values: &mut [crate::configure::ParameterValues], settings: &mut Settings,
) -> bool {
    if outline_preference().open {
        return false;
    }
    let configure = &crate::configure::CONFIGURES[crate::configure::SETTINGS_CONFIG];
    let declared = settings.typography.get(configure.name()).is_some_and(|saved| {
        saved
            .split(',')
            .any(|part| part.trim().split_once('=').is_some_and(|(key, _)| key.trim() == "outline"))
    });
    let mut changed = false;
    if !declared && let Some(table) = values.get_mut(crate::configure::SETTINGS_CONFIG) {
        table.insert("outline", 0.0);
        if let Some(line) = crate::configure::typography::saved_line(table, &configure.parameters())
        {
            settings.typography.insert(configure.name().to_owned(), line);
            changed = true;
        }
    }
    save_outline_preference(&OutlinePreference { open: true, width: None });
    changed
}

pub(crate) fn save_outline_preference(outline: &OutlinePreference) {
    let Some(path) = outline_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let width = outline.width.map_or_else(|| "none".to_owned(), |width| format!("{width:.1}"));
    let text = format!("# silens settings outline v2\nwidth = {width}\n");
    let _ = crate::configure::conf::write_atomic(&path, &text);
}
