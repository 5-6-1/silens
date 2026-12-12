//! The palette as a table of names and colours: what a pack file writes, what `--cmd theme`
//! reads back.
//!
//! One table serves both directions. A pack reader lays a key over the palette, a caller asks
//! for the same key and gets the colour in force, and the two lists cannot drift apart because
//! they are the same list.

use super::Palette;
use egui::Color32;

/// Every colour, in the order a pack file tends to list them.
///
/// The names are the canonical spellings. `set` also takes the older aliases a pack may still
/// carry (`bg`, `panel`, `fg`); this table lists the name each one lands on, so reading a colour
/// back always gives a name that is safe to write down.
pub(crate) fn entries(palette: &Palette) -> Vec<(&'static str, Color32)> {
    vec![
        ("chrome", palette.chrome),
        ("card", palette.card),
        ("border", palette.border),
        ("border_soft", palette.border_soft),
        ("text", palette.text),
        ("text2", palette.text2),
        ("text3", palette.text3),
        ("accent", palette.accent),
        ("accent_soft", palette.accent_soft),
        ("link", palette.link),
        ("selection", palette.selection),
        ("hover", palette.hover),
        ("pressed", palette.pressed),
        ("close_hover", palette.close_hover),
        ("line_band", palette.line_band),
        ("guide", palette.guide),
        ("gutter", palette.gutter),
        ("error", palette.error),
        ("syntax_keyword", palette.syntax.keyword),
        ("syntax_string", palette.syntax.string),
        ("syntax_number", palette.syntax.number),
        ("syntax_comment", palette.syntax.comment),
        ("syntax_function", palette.syntax.function),
        ("syntax_kind", palette.syntax.kind),
    ]
}

/// One colour by name, aliases included.
pub(crate) fn get(palette: &Palette, key: &str) -> Option<Color32> {
    let canonical = canonical(key)?;
    entries(palette).into_iter().find(|(name, _)| *name == canonical).map(|(_, colour)| colour)
}

/// Lay one key over the palette. Returns false for a name no colour answers to.
pub(crate) fn set(palette: &mut Palette, key: &str, value: Color32) -> bool {
    let Some(canonical) = canonical(key) else {
        return false;
    };
    let mut held = entries(palette);
    if let Some(slot) = held.iter_mut().find(|(name, _)| *name == canonical) {
        slot.1 = value;
    }
    // Write the table back, so a field can only be assigned through this one place.
    for (name, colour) in held {
        match name {
            "chrome" => palette.chrome = colour,
            "card" => palette.card = colour,
            "border" => palette.border = colour,
            "border_soft" => palette.border_soft = colour,
            "text" => palette.text = colour,
            "text2" => palette.text2 = colour,
            "text3" => palette.text3 = colour,
            "accent" => palette.accent = colour,
            "accent_soft" => palette.accent_soft = colour,
            "link" => palette.link = colour,
            "selection" => palette.selection = colour,
            "hover" => palette.hover = colour,
            "pressed" => palette.pressed = colour,
            "close_hover" => palette.close_hover = colour,
            "line_band" => palette.line_band = colour,
            "guide" => palette.guide = colour,
            "gutter" => palette.gutter = colour,
            "error" => palette.error = colour,
            "syntax_keyword" => palette.syntax.keyword = colour,
            "syntax_string" => palette.syntax.string = colour,
            "syntax_number" => palette.syntax.number = colour,
            "syntax_comment" => palette.syntax.comment = colour,
            "syntax_function" => palette.syntax.function = colour,
            "syntax_kind" => palette.syntax.kind = colour,
            _ => {}
        }
    }
    true
}

/// The name a key lands on, or `None` when no colour answers to it.
fn canonical(key: &str) -> Option<&'static str> {
    Some(match key {
        "bg" | "card" => "card",
        "panel" | "chrome" => "chrome",
        "fg" | "text" => "text",
        "text2" => "text2",
        "text3" => "text3",
        "border" => "border",
        "border_soft" => "border_soft",
        "hover" => "hover",
        "pressed" => "pressed",
        "accent" => "accent",
        "accent_soft" => "accent_soft",
        "link" => "link",
        "selection" => "selection",
        "close_hover" => "close_hover",
        "line_band" => "line_band",
        "guide" => "guide",
        "gutter" => "gutter",
        "error" => "error",
        "syntax_keyword" => "syntax_keyword",
        "syntax_string" => "syntax_string",
        "syntax_number" => "syntax_number",
        "syntax_comment" => "syntax_comment",
        "syntax_function" => "syntax_function",
        "syntax_kind" => "syntax_kind",
        _ => return None,
    })
}

#[cfg(test)]
#[path = "theme_fields_tests.rs"]
mod tests;
