use super::emphasis_names;

#[test]
fn a_windows_family_names_its_emphases_after_itself() {
    assert_eq!(emphasis_names("segoeui.ttf", "bold")[0], "segoeuib.ttf");
    assert_eq!(emphasis_names("segoeui.ttf", "italic")[0], "segoeuii.ttf");
    assert_eq!(emphasis_names("segoeui.ttf", "bolditalic")[0], "segoeuiz.ttf");
}

#[test]
fn a_free_family_can_spell_the_suffix_out() {
    let names = emphasis_names("LXGWWenKai-Regular.ttf", "bold");
    assert!(names.contains(&"LXGWWenKai-Regular-Bold.ttf".to_owned()), "{names:?}");
}

#[test]
fn an_emoji_face_keeps_its_own_extension() {
    assert_eq!(emphasis_names("font.otf", "italic")[0], "fonti.otf");
}

#[test]
fn a_family_beside_the_upright_face_answers_with_its_own_bold() {
    let face = std::path::Path::new("C:/Windows/Fonts/georgia.ttf");
    if !face.is_file() {
        return;
    }
    let bold = super::sibling(face, "bold").expect("Georgia ships a bold face");
    assert!(bold.is_file(), "{bold:?}");
    assert_ne!(bold, face.to_path_buf());
}

#[test]
fn a_hebrew_word_has_width_in_every_family() {
    let ctx = egui::Context::default();
    super::install_fonts(&ctx, None);
    let mut widths: Vec<f32> = Vec::new();
    let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
        for font in [
            egui::FontId::monospace(13.0),
            egui::FontId::proportional(13.0),
            egui::FontId::new(13.0, egui::FontFamily::Name("mono".into())),
            egui::FontId::new(13.0, egui::FontFamily::Name("sans".into())),
        ] {
            let galley = ui.ctx().fonts_mut(|fonts| {
                fonts.layout("שלום".to_owned(), font, egui::Color32::WHITE, 15.0)
            });
            widths.push(galley.size().x);
        }
    });
    // epaint panics if a frame's texture updates are dropped undelivered.
    out.textures_delta.clear();
    assert!(widths.iter().all(|w| *w > 0.0), "every family can draw Hebrew: {widths:?}");
}

#[test]
fn each_language_names_its_own_cjk_face_first() {
    use crate::i18n::Locale;
    // The preference order is what decides which face a kana or a hanzi is drawn with; the file
    // may be missing on a given machine, in which case the next one answers.
    let faces = |locale: Locale| super::cjk_preference(locale).0[0];
    assert_eq!(faces(Locale::ZhHans), "msyh.ttc");
    assert_eq!(faces(Locale::ZhHant), "msjh.ttc");
    assert_eq!(faces(Locale::Ja), "YuGothR.ttc");
    assert_eq!(faces(Locale::Ko), "malgun.ttf");
    // A Latin-script language has no CJK face of its own; any will do as a fallback — Cyrillic
    // included, since Russian is drawn by Segoe UI and only quotes CJK words from elsewhere.
    assert_eq!(faces(Locale::De), "msyh.ttc");
    assert_eq!(faces(Locale::Fr), "msyh.ttc");
    assert_eq!(faces(Locale::Ru), "msyh.ttc");
    assert_eq!(faces(Locale::It), "msyh.ttc");
}

#[test]
fn the_reader_s_script_is_drawn_by_the_reader_s_face() {
    use crate::i18n::Locale;
    let name_of = |locale: Locale, sample: &str| {
        crate::i18n::with_locale(locale, || {
            let ctx = egui::Context::default();
            super::install_fonts(&ctx, None);
            let mut width = 0.0;
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                let galley = ui.ctx().fonts_mut(|fonts| {
                    fonts.layout(
                        sample.to_owned(),
                        egui::FontId::proportional(13.0),
                        egui::Color32::WHITE,
                        15.0,
                    )
                });
                width = galley.size().x;
            });
            out.textures_delta.clear();
            width
        })
    };
    // Korean is the sharpest test: Microsoft YaHei has no Hangul, so a stack that ignores the
    // language draws nothing and the width is zero.
    assert!(name_of(Locale::Ko, "한글") > 0.0);
    assert!(name_of(Locale::Ja, "かな") > 0.0);
}

/// The menu that offers a language prints every language's name at once, so the stack must carry
/// a face for every script in that list — not only the reader's own.
///
/// The bug was 한국어 drawn as three empty boxes under 简体中文: Microsoft YaHei has no Hangul,
/// and epaint stops at the end of the chain. A width test cannot see this — a missing glyph is
/// painted as a box, and a box has a width — so this asks for the glyph itself.
#[test]
fn the_language_menu_can_print_every_name_it_lists() {
    use crate::i18n::ALL;
    if super::read_face("malgun.ttf").is_none() {
        return; // the one face measured to carry Hangul; nothing to check without it
    }
    for &reader in ALL {
        let missing: Vec<&'static str> = crate::i18n::with_locale(reader, || {
            let ctx = egui::Context::default();
            super::install_fonts(&ctx, None);
            let mut missing: Vec<&'static str> = Vec::new();
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                let font = egui::FontId::proportional(12.5);
                for &locale in ALL {
                    let drawn = ui.ctx().fonts_mut(|fonts| fonts.has_glyphs(&font, locale.name()));
                    if !drawn {
                        missing.push(locale.name());
                    }
                }
            });
            out.textures_delta.clear();
            missing
        });
        assert!(missing.is_empty(), "a {reader:?} window cannot draw {missing:?}");
    }
}

/// A document is not written in the interface's language, so the body families carry the same
/// script supplements the menu does.
///
/// The bug: a Korean window drew a Chinese file's 汉/说/们 as boxes. Malgun Gothic — the face a
/// Korean reader gets — has the Hanja (直, 漢) and not the simplified forms, so German or French,
/// whose own fallback face is Microsoft YaHei, showed the same words and Korean did not. Which
/// side was wrong: the document chain, which stopped at the reader's face; the menu chain had
/// been fixed for its own reason and the document's was left out.
#[test]
fn a_document_family_draws_the_han_the_reader_s_face_lacks() {
    use crate::i18n::Locale;
    if super::read_face("msyh.ttc").is_none() || super::read_face("malgun.ttf").is_none() {
        return; // the two faces the measurement is about; nothing to check on a machine without them
    }
    let word = "汉字说们国书";
    // The editor's own text is `Monospace`; the rest are the names `typography` hands out.
    let families = [
        egui::FontFamily::Name("sans".into()),
        egui::FontFamily::Name("serif".into()),
        egui::FontFamily::Monospace,
        egui::FontFamily::Name("bold".into()),
        egui::FontFamily::Name("italic".into()),
    ];
    for family in families {
        let drawn = crate::i18n::with_locale(Locale::Ko, || {
            let ctx = egui::Context::default();
            super::install_fonts(&ctx, None);
            let mut drawn = false;
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                let font = egui::FontId::new(13.0, family.clone());
                drawn = ui.ctx().fonts_mut(|fonts| fonts.has_glyphs(&font, word));
            });
            out.textures_delta.clear();
            drawn
        });
        assert!(drawn, "a Korean window cannot draw {word} in {family:?}");
    }
}
