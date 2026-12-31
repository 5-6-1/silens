//! The typography parameters a configuration may override.
//!
//! Size and family are the window's (`[window] font_size` / `[window] font`, see
//! [`crate::settings::Settings`]); a configuration lists them only so `rule.<后缀>.size` keeps its
//! meaning and so a saved line that disagrees with the window stays the override it was. Nothing
//! here is a default the page falls back to — a table seeded with 13 outranked `[window]`, which
//! is how one number came to live in three places.

use super::{Parameter, ParameterValues};

/// The body size a page is drawn at when nothing else says otherwise.
///
/// One constant, because this number had been written in five places — the settings default, the
/// parameter's default, the stepper's range, the panel's clamp and the scale JSON derives from it
/// — and a page drawn at a size the reader cannot pick is exactly what that produces.
pub(crate) const SIZE_DEFAULT: f32 = 13.0;

/// The narrowest and widest the 字号 stepper offers. A page laid out outside this range cannot be
/// brought back with the knob that is supposed to control it.
pub(crate) const SIZE_MIN: f32 = 10.0;
pub(crate) const SIZE_MAX: f32 = 28.0;

/// The keys [`typography_parameters`] owns, in the order it declares them.
///
/// A configuration's own popup leaves these out: family and size are one window-wide choice with
/// two doors — 排版… and the `typography` command — and both write `[window]`.
///
/// Wrapping is not here at all: it is one property of the window (`[window] wrap`), reached from
/// the toolbar, the view menu and the same sheet. It used to be declared beside the other two,
/// which gave it three scopes at once (a suffix's rule, a configuration's table, the window) and
/// two doors that wrote different ones: the toolbar wrote the configuration and 排版… wrote the
/// window, so the same switch moved different things depending on where it was pressed.
pub fn typography_keys() -> [&'static str; 2] {
    ["size", "font"]
}

/// Whether `key` is one of the window-wide typography knobs.
///
/// A configuration may declare per-file parameters beside them (the default configuration's
/// `readonly`); only the keys this module owns belong in the saved typography or its defaults.
pub(crate) fn is_typography_key(key: &str) -> bool {
    typography_keys().contains(&key)
}

/// The typography every configuration offers: size and family.
///
/// It lives here so a file type and the two sides of its view all read the same values —
/// changing the body font of Markdown must not change how the edit side draws it.
pub fn typography_parameters() -> Vec<Parameter> {
    vec![
        Parameter::range("size", "字号", SIZE_MIN, SIZE_MAX, SIZE_DEFAULT),
        // Three families plus "a face from the system": the range must cover the codes
        // the picker writes, or choosing a system face is clamped back to sans.
        Parameter::range("font", "字体", 0.0, 3.0, 0.0),
    ]
}

/// One configuration's saved parameters, as the settings file spells them: `size=16,wrap=1`.
///
/// Only keys that differ from this configuration's own defaults are written, so a file that has
/// never been touched stays empty and a value nobody chose never comes back as if they had.
pub const SCHEMA_VERSION: u32 = 2;

pub fn saved_line(values: &ParameterValues, parameters: &[Parameter]) -> Option<String> {
    let mut parts = Vec::new();
    for parameter in parameters {
        let value = values.get(parameter.key).unwrap_or(&parameter.default);
        if *value != parameter.default {
            parts.push(format!("{}={}", parameter.key, value.saved_text()));
        }
    }
    (!parts.is_empty()).then(|| format!("v={SCHEMA_VERSION},{}", parts.join(",")))
}

/// Read a saved line back into one configuration's table.
///
/// Two spellings are understood: `size=16`, and the older positional `0,16,1` meaning
/// family, size and wrapping (the third number is dropped now that wrapping belongs to the
/// window). Only keys the configuration declares are kept, the same bargain
/// `rule.<suffix>.<key>` makes: a name nothing reads is dropped rather than stored.
pub fn apply_saved(saved: &str, values: &mut ParameterValues, parameters: &[Parameter]) {
    let mut version = 0;
    for part in saved.split(',').map(str::trim) {
        if let Some(raw) = part.strip_prefix("v=")
            && let Ok(number) = raw.parse::<u32>()
        {
            version = number;
        }
    }
    if version > SCHEMA_VERSION {
        // Written by a newer build: guessing at unknown fields is worse than defaulting.
        return;
    }
    // v0/v1 saved wrapping as a per-configuration parameter; it is window-wide now, so the
    // field loop below drops it while keeping the fields that still have a meaning.
    let positional = ["font", "size"];
    for (index, part) in saved.split(',').enumerate() {
        let part = part.trim();
        let (key, text) = match part.split_once('=') {
            Some((key, text)) => (key.trim(), text),
            None => match positional.get(index) {
                Some(key) => (*key, part),
                None => continue,
            },
        };
        if Some(key) == Some("v") && text.parse::<u32>().is_ok() {
            continue;
        }
        if let Some(parameter) = parameters.iter().find(|parameter| parameter.key == key)
            && let Some(value) = parameter.parse_saved(text)
        {
            values.insert(parameter.key, value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::typography::Family;

    /// The size a page is drawn at and the range the 字号 stepper offers come from the same three
    /// numbers; this pins that the panel, the parameter and the settings default cannot drift.
    #[test]
    fn the_size_parameter_and_the_settings_default_are_one_number() {
        let parameters = typography_parameters();
        let size = parameters.iter().find(|p| p.key == "size").expect("size is declared");
        assert_eq!(
            (size.min, size.max, size.number_default()),
            (SIZE_MIN, SIZE_MAX, Some(SIZE_DEFAULT))
        );
        assert_eq!(crate::settings::Settings::default().font_size, SIZE_DEFAULT);
    }

    #[test]
    fn every_family_fits_the_parameter_range() {
        // The bug this pins: `font` stopped at 2, so the custom family's code 3 was clamped
        // to sans and the panel silently applied the wrong family.
        let font = typography_parameters()
            .into_iter()
            .find(|parameter| parameter.key == "font")
            .expect("the font parameter exists");
        for family in Family::ALL {
            assert!(
                (font.min..=font.max).contains(&family.code()),
                "{} is outside {}..={}",
                family.label(),
                font.min,
                font.max
            );
        }
    }

    #[test]
    fn a_knob_a_page_offers_is_saved_the_way_the_panel_writes_it() {
        // A configuration may add a knob of its own (a picture's zoom), and it is written and read
        // back through the same line as the body's knobs, not through a second format.
        let mut grid = typography_parameters();
        grid.push(Parameter::range("zoom", "缩放 %", 10.0, 400.0, 100.0));
        let mut values = ParameterValues::new();
        values.insert("size", 16.0);
        values.insert("zoom", 250.0);
        let line = saved_line(&values, &grid).expect("a line for a changed table");
        assert_eq!(line, "v=2,size=16,zoom=250", "wrote {line}");
        let mut back = ParameterValues::new();
        apply_saved(&line, &mut back, &grid);
        assert_eq!(back.number("size"), Some(16.0));
        assert_eq!(back.number("zoom"), Some(250.0));
    }

    #[test]
    fn a_positional_line_from_an_older_build_still_reads() {
        // Files written before the key=value spelling say `字体码,字号,折行`: three numbers with
        // no names. Losing the first two would silently reset the reader's face and size on
        // upgrade; the third named wrapping, which the window owns now.
        let parameters = typography_parameters();
        let mut values = ParameterValues::new();
        apply_saved("2,14,1", &mut values, &parameters);
        assert_eq!(values.number("font"), Some(2.0));
        assert_eq!(values.number("size"), Some(14.0));
        assert!(!values.contains_key("wrap"), "wrapping is the window's: {values:?}");
    }

    #[test]
    fn wrapping_is_not_a_configurations_business() {
        // The switch went three ways at once (a suffix rule, a configuration, the window) and
        // the two doors wrote different ones. It belongs to the window alone.
        let keys: Vec<&str> =
            typography_parameters().iter().map(|parameter| parameter.key).collect();
        assert!(!keys.contains(&"wrap"), "declared {keys:?}");
        let mut values = ParameterValues::new();
        apply_saved("wrap=1", &mut values, &typography_parameters());
        assert!(!values.contains_key("wrap"), "kept {values:?}");
    }

    #[test]
    fn a_key_no_configuration_declares_is_dropped() {
        // A knob that was removed must not come back as a number nothing reads, the same bargain
        // `rule.<suffix>.<key>` makes.
        let parameters = typography_parameters();
        let mut values = ParameterValues::new();
        apply_saved("size=15,retired=3", &mut values, &parameters);
        assert_eq!(values.number("size"), Some(15.0));
        assert!(!values.contains_key("retired"), "kept {values:?}");
    }

    #[test]
    fn an_untouched_configuration_writes_nothing() {
        let parameters = typography_parameters();
        assert_eq!(saved_line(&ParameterValues::new(), &parameters), None);
    }

    #[test]
    fn a_newer_schema_version_falls_back_to_defaults_instead_of_guessing() {
        let parameters = typography_parameters();
        let mut values = ParameterValues::new();
        apply_saved("v=99,size=16", &mut values, &parameters);
        assert!(values.is_empty(), "a newer schema must not be partially applied: {values:?}");
    }

    #[test]
    fn an_unversioned_line_migrates_to_the_current_schema() {
        let parameters = typography_parameters();
        let mut values = ParameterValues::new();
        apply_saved("v=1,size=16,wrap=1", &mut values, &parameters);
        assert_eq!(values.number("size"), Some(16.0));
        assert!(!values.contains_key("wrap"));
        assert_eq!(saved_line(&values, &parameters).as_deref(), Some("v=2,size=16"));
    }
}
