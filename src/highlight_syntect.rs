//! Turning a palette into a syntect theme, and naming that theme so it can be cached.
//!
//! syntect draws tokens from a TextMate theme, so the port has to hand it one built out of the pack
//! in force: the page colour becomes the theme background, the text colour the default foreground,
//! and each token scope takes the colour the pack states for it. That is the whole reason a reader
//! can switch packs and see the strings change colour.

use egui::Color32;
use syntect::highlighting::{ScopeSelectors, StyleModifier, Theme, ThemeItem, ThemeSettings};

use crate::theme::Palette;

/// What makes two palettes want different token colours.
///
/// The cache in `highlight.rs` keeps one built theme per key: a pack, a brightness step or a
/// reader's own syntax override all land here as a different set of colours.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Key {
    text: u32,
    card: u32,
    keyword: u32,
    string: u32,
    number: u32,
    comment: u32,
    function: u32,
    kind: u32,
}

impl Key {
    pub(crate) fn of(palette: &Palette) -> Self {
        let value = |colour: Color32| u32::from_be_bytes([colour.r(), colour.g(), colour.b(), 0]);
        Self {
            text: value(palette.text),
            card: value(palette.card),
            keyword: value(palette.syntax.keyword),
            string: value(palette.syntax.string),
            number: value(palette.syntax.number),
            comment: value(palette.syntax.comment),
            function: value(palette.syntax.function),
            kind: value(palette.syntax.kind),
        }
    }
}

/// A syntect theme built from one palette, so a token is drawn in the pack's own colour.
///
/// The selectors name the scopes a grammar actually emits: a function name, a type name, a
/// comment, a string, a number and a keyword each get their own colour, and everything else falls
/// back to the page's text colour. Each selector is ONE dotted scope, because syntect compares a
/// selector against a single stack entry atom by atom.
pub(crate) fn theme_for(palette: &Palette) -> Theme {
    let item = |selector: &str, colour: Color32| ThemeItem {
        scope: selector.parse::<ScopeSelectors>().expect("a scope selector this crate writes"),
        style: StyleModifier {
            foreground: Some(to_syntect(colour)),
            background: None,
            font_style: None,
        },
    };
    let scopes = vec![
        item("comment", palette.syntax.comment),
        item("string", palette.syntax.string),
        item("constant.numeric", palette.syntax.number),
        item("constant.character.escape", palette.syntax.number),
        item("entity.name.function, support.function, variable.function", palette.syntax.function),
        item(
            "entity.name.type, entity.name.class, entity.name.struct, entity.name.enum, support.type, entity.other.inherited-class",
            palette.syntax.kind,
        ),
        item("keyword, storage.type, storage.modifier, keyword.control", palette.syntax.keyword),
        item("constant.language, constant.other, variable.language", palette.syntax.number),
        item("invalid", palette.error),
    ];
    Theme {
        name: Some("just-open".to_owned()),
        author: None,
        settings: ThemeSettings {
            foreground: Some(to_syntect(palette.text)),
            background: Some(to_syntect(palette.card)),
            ..ThemeSettings::default()
        },
        scopes,
    }
}

fn to_syntect(colour: Color32) -> syntect::highlighting::Color {
    syntect::highlighting::Color { r: colour.r(), g: colour.g(), b: colour.b(), a: 255 }
}
