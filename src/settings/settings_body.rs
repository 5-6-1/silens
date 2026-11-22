//! Writing the settings file: one key per line, grouped by what changes them.
//!
//! Split out of `settings.rs`, which had grown past its line budget once the theme pack name,
//! the brightness and the indentation settings each added a branch. Reading, defaults and the
//! profile overlay stay there; only the text that goes to disk lives here.

impl crate::settings::Settings {
    /// The text of every key, in file order, sections included.
    pub(crate) fn body(&self) -> String {
        // Grouped by what changes them: the window, the session, and the per-suffix map that is
        // the real configuration surface. Headings are read back as nothing.
        let mut text = String::from("# just-open settings\n\n[window]\n");
        text.push_str(&format!("font_size = {}\n", self.font_size));
        text.push_str(&format!("wrap = {}\n", self.wrap));
        text.push_str(&format!("auto_load_large = {}\n", self.auto_load_large));
        if self.mica {
            text.push_str("mica = true\n");
        }
        // Written only when it differs from the default, like every other switch here.
        if !self.markdown_page {
            text.push_str("markdown_page = false\n");
        }
        // Only written once they differ from what Tab did before there was a setting, so the
        // file stays as short as the decision.
        if self.tab_width != 4 {
            text.push_str(&format!("tab_width = {}\n", self.tab_width));
        }
        if self.indent_tabs {
            text.push_str("indent_tabs = true\n");
        }
        text.push_str(&format!("theme = {}\n", self.theme));
        // Written only when they exist, so the plain file stays as short as the decision.
        if let Some(name) = &self.theme_name {
            text.push_str(&format!("theme_name = {name}\n"));
        }
        if self.brightness != 0 {
            text.push_str(&format!("brightness = {}\n", self.brightness));
        }
        text.push_str(&format!("renderer = {}\n", self.renderer));
        // Only the exceptional verdict is written: no line means the last launch found hardware.
        if self.software_adapter {
            text.push_str("adapter = software\n");
        }
        if let Some(face) = &self.font_file {
            text.push_str(&format!("font_file = {face}\n"));
        }
        text.push_str(&format!("sidebar_open = {}\n", self.sidebar_open));
        text.push_str(&format!("sidebar_width = {}\n", self.sidebar_width));
        // Only when it is not the default row of four, so the file stays as short as the decision.
        if self.tools != crate::settings::default_tools() {
            text.push_str(&format!("tools = {}\n", self.tools.join(", ")));
        }
        text.push_str("\n[session]\n");
        for tab in &self.session {
            text.push_str(&format!("session = {tab}\n"));
        }
        if let Some(last) = &self.last_path {
            text.push_str(&format!("last_path = {}\n", last.display()));
        }
        if !self.mount.is_empty() {
            text.push_str(&format!("mount = {}\n", self.mount.join(", ")));
        }
        text.push_str("\n[configuration]\n");
        for (name, values) in &self.typography {
            text.push_str(&format!("typography.{name} = {values}\n"));
        }
        // A configuration picked by hand for a suffix. The picker has always written this map,
        // and nothing has ever saved it — so the choice lasted until the next launch.
        for (suffix, language) in &self.syntax {
            text.push_str(&format!("syntax.{suffix} = {language}\n"));
        }
        for (suffix, name) in &self.config_for {
            text.push_str(&format!("config_for.{suffix} = {name}\n"));
        }
        for (suffix, values) in &self.rule {
            for (field, value) in values {
                text.push_str(&format!("rule.{suffix}.{field} = {value}\n"));
            }
        }
        for (action, chord) in &self.keys {
            text.push_str(&format!("key.{action} = {chord}\n"));
        }
        if self.key_mode == crate::settings::KeyMode::Helix {
            text.push_str("key.mode = helix\n");
        }
        text
    }
}
