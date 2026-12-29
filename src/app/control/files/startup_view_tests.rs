//! Per-configuration defaults belong to the window or to parameters that configuration declares.

use super::config_defaults;
use crate::configure::CONFIGURES;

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
            || (matches!(name, "Markdown" | "设置") && values.get("outline") == Some(&1.0));
        assert!(
            values.len() == usize::from(expected),
            "{name} carries unexpected defaults: {values:?}"
        );
    }
}
