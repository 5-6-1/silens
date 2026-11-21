//! The palettes that ship inside the program: the Material Theme UI family, by its own names.
//!
//! They are text, in the same `key = value` form a file in `themes/` uses, so one parser serves
//! both and a reader can copy a built-in into their folder and edit it. Keeping them as data
//! rather than as a table of tuples is what lets the menu show them without any file on disk.

/// Name and body of each built-in pack. The bodies stay close to the plugin's own colours: a
/// reader who knows Material Ocean should recognise it here.
pub(crate) const BUILT_IN: &[(&str, &str)] = &[
    (
        "Material Ocean",
        "bg = #0F111A\npanel = #090B10\nfg = #8F93A2\ntext2 = #7A8194\ntext3 = #4B526D\n\
         border = #1F2233\nhover = #1F2233\nselection = #1B2B4B\naccent = #84FFFF\n\
         accent_soft = #1B3B4B\nline_band = #131722\ngutter = #4B5263\nguide = #1F2233",
    ),
    (
        "Material Palenight",
        "bg = #292D3E\npanel = #1B1E2B\nfg = #A6ACCD\ntext2 = #8A91B4\ntext3 = #676E95\n\
         border = #3A3F58\nhover = #33374C\nselection = #444267\naccent = #C792EA\n\
         accent_soft = #3B2E4E\nline_band = #2E3248\ngutter = #676E95\nguide = #3A3F58",
    ),
    (
        "Material Darker",
        "bg = #212121\npanel = #1A1A1A\nfg = #EEFFFF\ntext2 = #B8C4C4\ntext3 = #6A737D\n\
         border = #333333\nhover = #2C2C2C\nselection = #404040\naccent = #82AAFF\n\
         accent_soft = #26344D\nline_band = #262626\ngutter = #6E6E6E\nguide = #333333",
    ),
    (
        "Material Lighter",
        "bg = #FAFAFA\npanel = #F0F0F0\nfg = #546E7A\ntext2 = #6A8189\ntext3 = #8796B0\n\
         border = #E0E0E0\nhover = #EDEDED\nselection = #D6E6F5\naccent = #6182B8\n\
         accent_soft = #DCE6F5\nline_band = #F2F4F5\ngutter = #9AA0A6\nguide = #E4E7E9",
    ),
    (
        "Material Oceanic",
        "bg = #263238\npanel = #1E272C\nfg = #B0BEC5\ntext2 = #90A4AE\ntext3 = #607D8B\n\
         border = #37474F\nhover = #32424A\nselection = #1B3A4B\naccent = #29B6F6\n\
         accent_soft = #14364A\nline_band = #2B3A40\ngutter = #546E7A\nguide = #37474F",
    ),
    (
        "Material Deep Ocean",
        "bg = #0B1116\npanel = #060A0E\nfg = #8FA9C0\ntext2 = #7A93A8\ntext3 = #4A5F70\n\
         border = #1A2733\nhover = #16222C\nselection = #14304A\naccent = #4FC3F7\n\
         accent_soft = #10304A\nline_band = #101A22\ngutter = #4A6070\nguide = #1A2733",
    ),
    (
        "Material Palenight Contrast",
        "bg = #1B1E2B\npanel = #14161F\nfg = #D0D4EE\ntext2 = #A6ACCD\ntext3 = #7A82A8\n\
         border = #2A2E42\nhover = #262A3D\nselection = #3D4A85\naccent = #C792EA\n\
         accent_soft = #2E2547\nline_band = #20232F\ngutter = #7A82A8\nguide = #2A2E42",
    ),
    (
        "Material Lighter Contrast",
        "bg = #FFFFFF\npanel = #F2F2F2\nfg = #222222\ntext2 = #4A4A4A\ntext3 = #767676\n\
         border = #D8D8D8\nhover = #EDEDED\nselection = #CFE3FF\naccent = #007ACC\n\
         accent_soft = #DCEBFF\nline_band = #F7F7F7\ngutter = #8A8A8A\nguide = #D8D8D8",
    ),
];

/// The body of the built-in pack called `name`, if there is one.
pub(crate) fn body(name: &str) -> Option<&'static str> {
    BUILT_IN.iter().find(|(pack, _)| *pack == name).map(|(_, body)| *body)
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
    /// menu strips; otherwise one row would read "Material Ocean" next to "Palenight".
    #[test]
    fn every_built_in_name_carries_the_family_prefix() {
        for (name, _) in BUILT_IN {
            assert!(name.starts_with("Material "), "{name} is not named as a Material pack");
        }
        assert!(BUILT_IN.len() >= 8, "the family has more than the four it started with");
    }
}
