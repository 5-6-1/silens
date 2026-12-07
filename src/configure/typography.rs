//! The typography parameters every configuration offers.

use super::Parameter;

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
}
