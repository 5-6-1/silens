//! The palettes that ship inside the program: the Material Theme UI family, by its own names.
//!
//! They are text, in the same `key = value` form a file in `themes/` uses, so one parser serves
//! both and a reader can copy a built-in into their folder and edit it. Keeping them as data
//! rather than as a table of tuples is what lets the menu show them without any file on disk.
//!
//! Every pack below is taken from the plugin's own scheme files
//! (`material-theme-ui-lite/src/main/resources/colors/Material <Name>.xml`): `bg` is
//! `CONSOLE_BACKGROUND_KEY`, `panel` is `NOTIFICATION_BACKGROUND`, `fg` is the `TEXT` attribute's
//! `FOREGROUND`, `accent` is `CARET_COLOR`, `selection` is `SELECTION_BACKGROUND`, `line_band` is
//! `CARET_ROW_COLOR`, `gutter` is `LINE_NUMBERS_COLOR` and `border` is `TEARLINE_COLOR`. The
//! scheme has no value for the remaining keys, so they are mixes of the two it does have
//! (`text2` = `fg` 20% toward `bg`, `text3` = 45%, `accent_soft` = `accent` 75% toward `bg`,
//! `border_soft`/`guide` = `border` toward `bg`, `hover`/`pressed` = `bg` 6%/12% toward `fg`).

/// Name and body of each built-in pack, in the order the menu lists them.
pub(crate) const BUILT_IN: &[(&str, &str)] = &[
    (
        "Material Oceanic",
        "bg = #263238\npanel = #1E272C\nfg = #C3CEE3\ntext2 = #A4AFC1\ntext3 = #7C8896\n\
         border = #3B4950\nborder_soft = #2F3C43\nhover = #2F3B42\npressed = #39454D\n\
         accent = #FFCC00\naccent_soft = #5C582A\nselection = #314549\nline_band = #1B2529\n\
         gutter = #475F63\nguide = #344148\nsyntax_keyword = #C792EA\nsyntax_string = #C3E88D\n\
         syntax_number = #F78C6C\nsyntax_comment = #546E7A\nsyntax_function = #82AAFF\n\
         syntax_kind = #FFCB6B",
    ),
    (
        "Material Palenight",
        "bg = #292D3E\npanel = #202331\nfg = #959DCB\ntext2 = #7F87AF\ntext3 = #646B8C\n\
         border = #4E5579\nborder_soft = #3A3F59\nhover = #2F3446\npressed = #363A4F\n\
         accent = #FFCC00\naccent_soft = #5E552E\nselection = #424865\nline_band = #232235\n\
         gutter = #4C5374\nguide = #414764\nsyntax_keyword = #C792EA\nsyntax_string = #C3E88D\n\
         syntax_number = #F78C6C\nsyntax_comment = #676E95\nsyntax_function = #82AAFF\n\
         syntax_kind = #FFCB6B",
    ),
    (
        "Material Darker",
        "bg = #212121\npanel = #1A1A1A\nfg = #EEFFFF\ntext2 = #C5D3D3\ntext3 = #929B9B\n\
         border = #424242\nborder_soft = #303030\nhover = #2D2E2E\npressed = #3A3C3C\n\
         accent = #FFCC00\naccent_soft = #584C19\nselection = #353535\nline_band = #181818\n\
         gutter = #424242\nguide = #363636\nsyntax_keyword = #C792EA\nsyntax_string = #C3E88D\n\
         syntax_number = #F78C6C\nsyntax_comment = #616161\nsyntax_function = #82AAFF\n\
         syntax_kind = #FFCB6B",
    ),
    (
        "Material Lighter",
        "bg = #FAFAFA\npanel = #EAE8E8\nfg = #90A4AE\ntext2 = #A5B5BD\ntext3 = #C0CBD0\n\
         border = #E7EAEC\nborder_soft = #F1F3F4\nhover = #F4F5F5\npressed = #EDF0F1\n\
         accent = #272727\naccent_soft = #C5C5C5\nselection = #CCEAE7\nline_band = #ECF0F1\n\
         gutter = #CFD8DC\nguide = #EEF0F1\nsyntax_keyword = #945EB8\nsyntax_string = #91B859\n\
         syntax_number = #F76D47\nsyntax_comment = #AABFC9\nsyntax_function = #6182B8\n\
         syntax_kind = #E2931D",
    ),
    (
        "Material Deep Ocean",
        "bg = #0F111A\npanel = #090B10\nfg = #C3CEE3\ntext2 = #9FA8BB\ntext3 = #727989\n\
         border = #3B3F51\nborder_soft = #232633\nhover = #1A1C26\npressed = #252832\n\
         accent = #FFCC00\naccent_soft = #4B4014\nselection = #3B3F51\nline_band = #1B2529\n\
         gutter = #475F63\nguide = #2C2F3E\nsyntax_keyword = #C792EA\nsyntax_string = #C3E88D\n\
         syntax_number = #F78C6C\nsyntax_comment = #717CB4\nsyntax_function = #82AAFF\n\
         syntax_kind = #FFCB6B",
    ),
    (
        "Material Forest",
        "bg = #002020\npanel = #002020\nfg = #C3CEE3\ntext2 = #9CABBC\ntext3 = #6B808B\n\
         border = #005454\nborder_soft = #003737\nhover = #0C2A2C\npressed = #173537\n\
         accent = #FFCC80\naccent_soft = #404B38\nselection = #1E611E\nline_band = #002020\n\
         gutter = #1E621E\nguide = #004242\nsyntax_keyword = #C792EA\nsyntax_string = #C3E88D\n\
         syntax_number = #F78C6C\nsyntax_comment = #005454\nsyntax_function = #82AAFF\n\
         syntax_kind = #FFCB6B",
    ),
    (
        "Material Sandy Beach",
        "bg = #FFF8ED\npanel = #F6D7B0\nfg = #546E7A\ntext2 = #768A91\ntext3 = #A1ACAE\n\
         border = #E7EAEC\nborder_soft = #F4F2ED\nhover = #F5F0E6\npressed = #EAE7DF\n\
         accent = #272727\naccent_soft = #C9C4BC\nselection = #E7C496\nline_band = #ECF0F1\n\
         gutter = #888477\nguide = #EFEFEC\nsyntax_keyword = #945EB8\nsyntax_string = #91B859\n\
         syntax_number = #F76D47\nsyntax_comment = #888477\nsyntax_function = #6182B8\n\
         syntax_kind = #E2931D",
    ),
    (
        "Material Sky Blue",
        "bg = #F1FFFE\npanel = #E0EFF1\nfg = #005761\ntext2 = #307980\ntext3 = #6CA3A8\n\
         border = #E7EAEC\nborder_soft = #ECF6F6\nhover = #E3F5F5\npressed = #D4EBEB\n\
         accent = #272727\naccent_soft = #BEC9C8\nselection = #ADE2EB\nline_band = #ECF0F1\n\
         gutter = #CFD8DC\nguide = #EAF1F2\nsyntax_keyword = #945EB8\nsyntax_string = #91B859\n\
         syntax_number = #F76D47\nsyntax_comment = #01579B\nsyntax_function = #6182B8\n\
         syntax_kind = #E2931D",
    ),
    (
        "Material Space",
        "bg = #1B2240\npanel = #1B2240\nfg = #C3CEE3\ntext2 = #A1ACC2\ntext3 = #77819A\n\
         border = #313852\nborder_soft = #252C48\nhover = #252C4A\npressed = #2F3754\n\
         accent = #AD9BF6\naccent_soft = #40406E\nselection = #303C6A\nline_band = #383F56\n\
         gutter = #959DAA\nguide = #29304C\nsyntax_keyword = #C792EA\nsyntax_string = #C3E88D\n\
         syntax_number = #F78C6C\nsyntax_comment = #959DAA\nsyntax_function = #82AAFF\n\
         syntax_kind = #FFCB6B",
    ),
    (
        "Material Volcano",
        "bg = #200000\npanel = #300A0A\nfg = #C3CEE3\ntext2 = #A2A5B6\ntext3 = #7A717D\n\
         border = #400000\nborder_soft = #2E0000\nhover = #2A0C0E\npressed = #34191B\n\
         accent = #00BCD4\naccent_soft = #182F35\nselection = #700000\nline_band = #2A0000\n\
         gutter = #7F3C3C\nguide = #350000\nsyntax_keyword = #C792EA\nsyntax_string = #C3E88D\n\
         syntax_number = #F78C6C\nsyntax_comment = #7F6451\nsyntax_function = #82AAFF\n\
         syntax_kind = #FFCB6B",
    ),
];

/// The body of the built-in pack called `name`, if there is one.
pub(crate) fn body(name: &str) -> Option<&'static str> {
    BUILT_IN.iter().find(|(pack, _)| *pack == name).map(|(_, body)| *body)
}

/// The pack a written name lands on.
///
/// The family follows the plugin's own scheme folder, which ships `Material Oceanic` (not
/// `Material Ocean`) and no contrast variants; a settings file written before that change still
/// names one of those three, and it should keep its colours instead of falling back to the base
/// palette. Only the lookup is redirected — the menu offers the current names, so an old one never
/// survives a re-pick.
pub(crate) fn family(name: &str) -> &str {
    match name {
        "Material Ocean" => "Material Oceanic",
        "Material Palenight Contrast" => "Material Palenight",
        "Material Lighter Contrast" => "Material Lighter",
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::{BUILT_IN, body};

    #[test]
    fn every_built_in_pack_states_a_background_and_a_foreground() {
        for (name, text) in BUILT_IN {
            assert!(text.lines().any(|line| line.starts_with("bg = ")), "{name} has no bg");
            assert!(text.lines().any(|line| line.starts_with("fg = ")), "{name} has no fg");
            assert!(body(name).is_some());
        }
    }

    #[test]
    fn a_pack_that_is_not_built_in_has_no_body() {
        assert!(body("no-such-pack").is_none());
    }

    /// The menu shows the pack's own name, so every built-in has to share the family prefix the
    /// menu strips; otherwise one row would read "Material Oceanic" next to "Palenight".
    #[test]
    fn every_built_in_name_carries_the_family_prefix() {
        for (name, _) in BUILT_IN {
            assert!(name.starts_with("Material "), "{name} is not named as a Material pack");
        }
        assert_eq!(
            BUILT_IN.len(),
            10,
            "the family is the ten packs the plugin's scheme folder ships"
        );
    }

    /// The five values the plugin's own scheme files state for each pack, so a reader can check a
    /// built-in against `material-theme-ui-lite` without parsing the file twice.
    #[test]
    fn the_scheme_colours_are_the_plugin_ones() {
        let cases = [
            ("Material Oceanic", "#263238", "#314549", "#FFCC00", "#1B2529"),
            ("Material Palenight", "#292D3E", "#424865", "#FFCC00", "#232235"),
            ("Material Darker", "#212121", "#353535", "#FFCC00", "#181818"),
            ("Material Lighter", "#FAFAFA", "#CCEAE7", "#272727", "#ECF0F1"),
            ("Material Deep Ocean", "#0F111A", "#3B3F51", "#FFCC00", "#1B2529"),
            ("Material Forest", "#002020", "#1E611E", "#FFCC80", "#002020"),
            ("Material Sandy Beach", "#FFF8ED", "#E7C496", "#272727", "#ECF0F1"),
            ("Material Sky Blue", "#F1FFFE", "#ADE2EB", "#272727", "#ECF0F1"),
            ("Material Space", "#1B2240", "#303C6A", "#AD9BF6", "#383F56"),
            ("Material Volcano", "#200000", "#700000", "#00BCD4", "#2A0000"),
        ];
        for (name, bg, selection, accent, band) in cases {
            let text = body(name).unwrap_or_else(|| panic!("{name} has no body"));
            assert!(text.contains(&format!("bg = {bg}")), "{name} lost its background");
            assert!(
                text.contains(&format!("selection = {selection}")),
                "{name} lost its selection"
            );
            assert!(text.contains(&format!("accent = {accent}")), "{name} lost its caret colour");
            assert!(text.contains(&format!("line_band = {band}")), "{name} lost its caret row");
        }
    }
}
