//! The typography parameters every configuration offers.

use super::{Parameter, ParameterValues};

/// The keys [`typography_parameters`] owns, in the order it declares them.
///
/// A configuration's own popup leaves these out. Family, size and wrapping are one window-wide
/// choice with one door — 排版… — so a copy of their steppers in every configuration's popup said
/// the same screen twice and implied the choice was made per file type.
pub fn typography_keys() -> [&'static str; 3] {
    ["size", "font", "wrap"]
}

/// The typography every configuration offers: size, family and wrapping.
///
/// It lives here so a file type and the two sides of its view all read the same values —
/// changing the body font of Markdown must not change how the edit side draws it.
pub fn typography_parameters() -> Vec<Parameter> {
    vec![
        Parameter { key: "size", label: "字号", min: 10.0, max: 28.0, default: 13.0 },
        // Three families plus "a face from the system": the range must cover the codes
        // the picker writes, or choosing a system face is clamped back to sans.
        Parameter { key: "font", label: "字体", min: 0.0, max: 3.0, default: 0.0 },
        Parameter { key: "wrap", label: "折行", min: 0.0, max: 1.0, default: 0.0 },
    ]
}

/// The switch a page configuration offers for the column beside itself.
///
/// A page is the only thing that knows whether its bytes are worth mirroring, so this knob is
/// declared by the configurations that have something to put in the column rather than by the
/// shell. It is a plain on/off `Parameter` so it lands in the same grid as every other knob of
/// the configuration — its own popup, drawn by itself.
pub fn compare_parameter() -> Parameter {
    Parameter { key: "compare", label: "对照", min: 0.0, max: 1.0, default: 0.0 }
}

/// One configuration's saved parameters, as the settings file spells them: `size=16,wrap=1`.
///
/// Only keys that differ from this configuration's own defaults are written, so a file that has
/// never been touched stays empty and a value nobody chose never comes back as if they had.
pub fn saved_line(values: &ParameterValues, parameters: &[Parameter]) -> Option<String> {
    let mut parts = Vec::new();
    for parameter in parameters {
        let value = values.get(parameter.key).copied().unwrap_or(parameter.default);
        if value != parameter.default {
            parts.push(format!("{}={value}", parameter.key));
        }
    }
    (!parts.is_empty()).then(|| parts.join(","))
}

/// Read a saved line back into one configuration's table.
///
/// Two spellings are understood: `size=16,wrap=1`, and the older positional `0,16,1` meaning
/// family, size, wrapping. Only keys the configuration declares are kept, the same bargain
/// `rule.<suffix>.<key>` makes: a name nothing reads is dropped rather than stored.
pub fn apply_saved(saved: &str, values: &mut ParameterValues, parameters: &[Parameter]) {
    let positional = ["font", "size", "wrap"];
    for (index, part) in saved.split(',').enumerate() {
        let part = part.trim();
        let (key, text) = match part.split_once('=') {
            Some((key, text)) => (key.trim(), text),
            None => match positional.get(index) {
                Some(key) => (*key, part),
                None => continue,
            },
        };
        let Ok(number) = text.trim().parse::<f32>() else {
            continue;
        };
        if let Some(parameter) = parameters.iter().find(|parameter| parameter.key == key) {
            values.insert(parameter.key, number);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::typography::Family;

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
        // And a knob a page offers its own line is written the same way, so a reader who turns
        // the source column on for a grid gets it back for a grid and not for a document.
        let mut grid = typography_parameters();
        grid.push(compare_parameter());
        let mut values = ParameterValues::new();
        values.insert("size", 16.0);
        values.insert("compare", 1.0);
        let line = saved_line(&values, &grid).expect("a line for a changed table");
        assert_eq!(line, "size=16,compare=1", "wrote {line}");
        let mut back = ParameterValues::new();
        apply_saved(&line, &mut back, &grid);
        assert_eq!(back.get("size"), Some(&16.0));
        assert_eq!(back.get("compare"), Some(&1.0));
    }

    #[test]
    fn a_positional_line_from_an_older_build_still_reads() {
        // Files written before the key=value spelling say `字体码,字号,折行`: three numbers with
        // no names. Losing them would silently reset the reader's face and size on upgrade.
        let parameters = typography_parameters();
        let mut values = ParameterValues::new();
        apply_saved("2,14,1", &mut values, &parameters);
        assert_eq!(values.get("font"), Some(&2.0));
        assert_eq!(values.get("size"), Some(&14.0));
        assert_eq!(values.get("wrap"), Some(&1.0));
    }

    #[test]
    fn a_key_no_configuration_declares_is_dropped() {
        // A knob that was removed must not come back as a number nothing reads, the same bargain
        // `rule.<suffix>.<key>` makes.
        let parameters = typography_parameters();
        let mut values = ParameterValues::new();
        apply_saved("size=15,retired=3", &mut values, &parameters);
        assert_eq!(values.get("size"), Some(&15.0));
        assert!(!values.contains_key("retired"), "kept {values:?}");
    }

    #[test]
    fn an_untouched_configuration_writes_nothing() {
        let parameters = typography_parameters();
        assert_eq!(saved_line(&ParameterValues::new(), &parameters), None);
    }
}
