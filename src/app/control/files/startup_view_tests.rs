//! Per-configuration defaults belong to the window or to parameters that configuration declares.

use super::{apply_saved_typography, config_defaults, resolve_config};
use crate::configure::{CONFIGURES, PLAIN_CONFIG};
use std::collections::BTreeMap;

#[test]
fn every_configuration_carries_the_view_settings_it_needs() {
    // Size, family and wrapping are the window's, so no configuration's defaults may carry
    // them: a table that did would outrank `[window]`, which is how one number used to live in
    // three places. A renderer typesets nothing, so its one control is a zoom; 默认 and the
    // image page need no default of their own. Markdown and Settings carry the outline switch.
    for (index, values) in config_defaults().iter().enumerate() {
        let name = CONFIGURES[index].name();
        for key in ["size", "font", "wrap", "readonly"] {
            assert!(!values.contains_key(key), "{name} still carries a {key}");
        }
        let declared = CONFIGURES[index].parameters();
        assert!(
            values.keys().all(|key| declared.iter().any(|p| p.key == *key)),
            "{name} carries undeclared defaults: {values:?}"
        );
        let expected = values.contains_key("zoom")
            || (matches!(name, "Markdown" | "设置") && values.number("outline") == Some(1.0));
        assert!(
            values.len() == usize::from(expected),
            "{name} carries unexpected defaults: {values:?}"
        );
    }
}

#[test]
fn a_saved_row_for_a_removed_configuration_is_ignored_without_erasing_choices() {
    let mut values = config_defaults();
    let before = values.clone();
    let mut settings = crate::settings::Settings::default();
    settings.typography.insert("已移除的配置".to_owned(), "size=99".to_owned());
    // A stale hand-edited line may also carry keys that are not global typography.
    settings.typography.insert("默认".to_owned(), "size=20,wrap=1,readonly=1".to_owned());
    apply_saved_typography(&mut values, &settings);
    let plain = &values[PLAIN_CONFIG];
    assert_eq!(plain.number("size"), Some(20.0), "a real typography key still applies");
    for key in ["wrap", "readonly"] {
        assert!(!plain.contains_key(key), "{key} leaked into the plain table");
    }
    for (index, table) in values.iter().enumerate() {
        if index != PLAIN_CONFIG {
            assert_eq!(table, &before[index], "another configuration changed");
        }
    }
}

#[test]
fn a_stored_choice_for_the_removed_read_only_config_falls_back() {
    let mut stored = BTreeMap::new();
    stored.insert("md".to_owned(), "只读".to_owned());
    let index = resolve_config(Some("md"), 10, &stored);
    assert_eq!(CONFIGURES[index].name(), "Markdown");
}
