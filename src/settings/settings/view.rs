//! The 视图 menu's remembered state (`view.conf`).
//!
//! Font, size, wrap, theme, brightness, language and the directory toggle take effect on the
//! press and must not wait for a settings Save. They are still typed configuration, written
//! and read through the same field table; only their owner and timing differ.

use super::{Settings, fields, typed};

const HEADER: &str = "# silens view state v1";

pub(super) fn render(settings: &Settings) -> String {
    let mut out = String::from(HEADER);
    out.push_str("\n\n[View]\n");
    for field in fields::ALL.iter().filter(|field| fields::immediate(field.id)) {
        fields::write_line(field, settings, &mut out);
        fields::write_hints(field, &mut out);
    }
    out
}

/// Overlay the quick fields on settings read from `settings.conf`. A damaged view file is
/// ignored as a whole, leaving the legacy values (or defaults) already in force.
pub(super) fn overlay(text: &str, settings: &mut Settings) -> bool {
    let Some(view) = typed::parse(text) else {
        return false;
    };
    settings.font_size = view.font_size;
    settings.font_file = view.font_file;
    settings.font = view.font;
    settings.wrap = view.wrap;
    settings.theme = view.theme;
    settings.theme_name = view.theme_name;
    settings.lang = view.lang;
    settings.brightness = view.brightness;
    settings.sidebar_open = view.sidebar_open;
    true
}
