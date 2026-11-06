//! The typography parameters every configuration offers.

use super::Parameter;

/// The typography every configuration offers: size, family and wrapping.
///
/// It lives here so a file type and the two sides of its view all read the same values —
/// changing the body font of Markdown must not change how the edit side draws it.
pub fn typography_parameters() -> Vec<Parameter> {
    vec![
        Parameter { key: "size", label: "字号", min: 10.0, max: 28.0, default: 13.0 },
        Parameter { key: "font", label: "字体", min: 0.0, max: 2.0, default: 0.0 },
        Parameter { key: "wrap", label: "折行", min: 0.0, max: 1.0, default: 0.0 },
    ]
}
