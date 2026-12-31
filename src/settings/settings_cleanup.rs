//! Remove saved configuration data that no current configuration can read.
//!
//! Stale entries used to survive in memory and in `settings.conf` forever: an old typography line, a
//! rule naming a retired parameter, a suffix mapping to a configuration that no longer serves the
//! format, or a shortcut for an action that was removed. Loading and saving share these predicates so
//! the file learns the same truth the running editor uses.

use super::settings::Settings;
use crate::configure::{self, Parameter, ParameterValues, typography};

/// A saved `typography.<name>` line reduced to the fields that still exist and differ from defaults.
pub(crate) fn live_typography_line(name: &str, line: &str) -> Option<String> {
    let index = configure::handler_by_name(name)?;
    let declared = configure::configure(index).parameters();
    let mut values = ParameterValues::default();
    typography::apply_saved(line, &mut values, &declared);
    typography::saved_line(&values, &declared)
}

/// Whether a suffix still opens with any configuration that declares `field` as a rule parameter.
pub(crate) fn rule_is_live(suffix: &str, field: &str) -> bool {
    if field == configure::READONLY_PARAMETER.key || field == configure::HELIX_PARAMETER.key {
        return false;
    }
    configure::handler_names(Some(suffix)).iter().any(|name| {
        let Some(index) = configure::handler_by_name(name) else {
            return false;
        };
        let declared: Vec<Parameter> = configure::configure(index).parameters();
        declared.iter().any(|parameter| parameter.key == field)
    })
}

impl Settings {
    /// Drop configuration data that names a retired configuration, parameter, suffix or action.
    pub(crate) fn sanitize_stale(&mut self) {
        self.typography.retain(|name, line| match live_typography_line(name, line) {
            Some(clean) => {
                *line = clean;
                true
            }
            None => false,
        });
        self.config_for.retain(|suffix, name| {
            let Some(index) = configure::handler_by_name(name) else {
                return false;
            };
            if !configure::handler_available(index, Some(suffix)) {
                return false;
            }
            *name = configure::configure(index).name().to_owned();
            true
        });
        self.rule.retain(|suffix, fields| {
            fields.retain(|field, _| rule_is_live(suffix, field));
            !fields.is_empty()
        });
        self.keys.retain(|name, _| crate::settings::settings::typed::is_known_action(name));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stale_typography_rules_mappings_and_bindings_are_removed() {
        let mut settings = Settings::default();
        settings.typography.insert("Gone".to_owned(), "size=16".to_owned());
        settings.typography.insert("Markdown".to_owned(), "size=16,wrap=1,bogus=3".to_owned());
        settings.rule.insert(
            "txt".to_owned(),
            [("size".to_owned(), 14.0), ("nonsense".to_owned(), 3.0)].into(),
        );
        settings.rule.insert("gone".to_owned(), [("nonsense".to_owned(), 3.0)].into());
        settings.config_for.insert("txt".to_owned(), "纯文本".to_owned());
        settings.config_for.insert("gone".to_owned(), "Retired".to_owned());
        settings.keys.insert("save".to_owned(), "ctrl+shift+s".to_owned());
        settings.keys.insert("retired-action".to_owned(), "ctrl+q".to_owned());

        settings.sanitize_stale();

        assert_eq!(settings.typography.get("Markdown").map(String::as_str), Some("v=2,size=16"));
        assert!(!settings.typography.contains_key("Gone"));
        assert_eq!(settings.rule.get("txt").and_then(|fields| fields.get("size")), Some(&14.0));
        assert!(!settings.rule.get("txt").is_some_and(|fields| fields.contains_key("nonsense")));
        assert!(!settings.rule.contains_key("gone"));
        assert_eq!(settings.config_for.get("txt").map(String::as_str), Some("默认"));
        assert!(!settings.config_for.contains_key("gone"));
        assert_eq!(settings.keys.get("save").map(String::as_str), Some("ctrl+shift+s"));
        assert!(!settings.keys.contains_key("retired-action"));
    }

    #[test]
    fn saved_settings_never_write_stale_configuration_data() {
        let mut settings = Settings::default();
        settings.typography.insert("Gone".to_owned(), "size=16".to_owned());
        settings.typography.insert("Markdown".to_owned(), "size=16,bogus=3".to_owned());
        settings.rule.insert(
            "txt".to_owned(),
            [("size".to_owned(), 14.0), ("nonsense".to_owned(), 3.0)].into(),
        );
        settings.rule.insert("gone".to_owned(), [("nonsense".to_owned(), 3.0)].into());

        let text = settings.render_settings();

        assert!(text.contains("typography.Markdown = \"v=2,size=16\""), "{text}");
        assert!(text.contains("rule.txt.size = 14"), "{text}");
        for stale in ["Gone", "bogus", "nonsense", "rule.gone"] {
            assert!(!text.contains(stale), "{stale} survived:\n{text}");
        }
    }

    #[test]
    fn loading_an_old_file_drops_retired_configuration_data() {
        let settings = Settings::parse(
            "font_size = 13\ntypography.Gone = size=16\ntypography.Markdown = size=16,bogus=3\nrule.txt.size = 14\nrule.txt.nonsense = 3\nkey.retired-action = ctrl+q\nconfig_for.txt = 纯文本\n",
        );

        assert_eq!(settings.typography.get("Markdown").map(String::as_str), Some("v=2,size=16"));
        assert!(!settings.typography.contains_key("Gone"));
        assert_eq!(settings.rule.get("txt").and_then(|fields| fields.get("size")), Some(&14.0));
        assert!(!settings.rule.get("txt").is_some_and(|fields| fields.contains_key("nonsense")));
        assert!(!settings.keys.contains_key("retired-action"));
        assert_eq!(settings.config_for.get("txt").map(String::as_str), Some("默认"));
    }
}
