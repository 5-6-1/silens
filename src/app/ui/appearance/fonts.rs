//! The font stack: egui ships no CJK glyphs and no Windows-like UI face.

/// Fonts: egui ships neither CJK glyphs nor a Windows-like UI face, so pull the
/// system ones. Segoe UI first (Latin), Microsoft YaHei as the CJK fallback —
/// the same pair Windows Notepad uses.
pub(crate) fn install_fonts(ctx: &egui::Context, custom: Option<&str>) {
    crate::software_shell::mem_facts::report("fonts_begin", &[]);
    let mut fonts = egui::FontDefinitions::default();

    if let Some(bytes) = read_face("seguisym.ttf") {
        fonts
            .font_data
            .insert("symbol".to_owned(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
    }
    if let Some(bytes) = read_face("segoeui.ttf") {
        fonts
            .font_data
            .insert("segoe".to_owned(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
    }
    // Body text families: a code face for monospace, Georgia for serif, Segoe for sans.
    for (name, faces) in [
        ("mono", &["consola.ttf", "Cousine.ttf"][..]),
        ("serif", &["georgia.ttf", "times.ttf"][..]),
    ] {
        if let Some(bytes) = faces.iter().find_map(|face| read_face(face)) {
            fonts
                .font_data
                .insert(name.to_owned(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
        }
    }

    // A face the reader picked out of the system's own folder, under a fixed key so
    // switching it is just another call to this function.
    let mut chosen: Option<std::path::PathBuf> = None;
    if let Some((path, bytes)) =
        custom.and_then(|name| std::fs::read(font_path(name)).ok().map(|b| (font_path(name), b)))
    {
        fonts
            .font_data
            .insert("custom".to_owned(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
        chosen = Some(std::path::PathBuf::from(path));
    }

    // The CJK face has to be the *reader's* CJK face. One Chinese face draws Japanese kana with
    // Chinese glyph shapes and Korean with nothing at all: the code points are shared, the shapes
    // are not, and a reader notices a wrong 直 or a missing 한 before anything else. Each
    // language names its own face first and keeps the others as a fallback, so a machine without
    // it still draws something.
    let (cjk_faces, bold_cjk) = cjk_preference(crate::i18n::current());
    // Emphasis faces. egui has one weight per family, so a bold word on the rendered page needs
    // a real bold face of its own — colour alone reads as a different word, not a stronger one.
    for (key, face) in [
        ("bold", "segoeuib.ttf"),
        ("italic", "segoeuii.ttf"),
        ("bolditalic", "segoeuiz.ttf"),
        ("cjk-bold", bold_cjk[0]),
    ] {
        // A family the reader picked usually ships its own emphases; only when it does not does
        // the stack fall back on the faces Windows brought.
        let near = chosen.as_deref().and_then(|face| sibling(face, key));
        if let Some(bytes) = near.map_or_else(|| read_face(face), |path| std::fs::read(path).ok()) {
            fonts
                .font_data
                .insert(key.to_owned(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
        }
    }

    if let Some(bytes) = cjk_faces.iter().find_map(|face| read_face(face)) {
        fonts
            .font_data
            .insert("cjk".to_owned(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
    }

    // One face per reader is not one face per *script*. The interface-language menu prints every
    // language's own name inside a single popup, so the chain has to carry every script that
    // list can show — and it did not: under 简体中文 the row for 한국어 drew three empty boxes,
    // because Microsoft YaHei has no Hangul and epaint stops at the end of the chain instead of
    // guessing a system face. Measured over the eleven names, two faces cover all of them:
    // Microsoft YaHei has every Han and both kana sets but no Hangul, Malgun Gothic has the
    // Hangul but misses the simplified Han. So those two, and none of the other CJK faces, are
    // what a reader's own face is supplemented with — skipped when it is already one of them.
    // Every chain gets them, the document's as well: the interface's language says nothing about
    // what a document is written in (see the note on the body families below).
    let mut scripts: Vec<String> = Vec::new();
    let own = cjk_faces.first().copied().unwrap_or_default();
    for (key, face) in [("han-simplified", "msyh.ttc"), ("hangul", "malgun.ttf")] {
        if own.starts_with(&face[..face.len() - 4]) {
            continue;
        }
        if let Some(bytes) = read_face(face) {
            fonts
                .font_data
                .insert(key.to_owned(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
            scripts.push(key.to_owned());
        }
    }

    let has_segoe = fonts.font_data.contains_key("segoe");
    let has_cjk = fonts.font_data.contains_key("cjk");
    // egui bundles a monochrome emoji font, but only for the proportional family;
    // the editor uses monospace, so add it there too.
    let has_symbol = fonts.font_data.contains_key("symbol");
    let has_emoji = fonts.font_data.contains_key("NotoEmoji-Regular");

    for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        let chain = fonts.families.entry(family.clone()).or_default();
        if has_segoe && family == egui::FontFamily::Proportional {
            chain.insert(0, "segoe".to_owned());
        }
        if has_cjk {
            chain.push("cjk".to_owned());
        }
        // Both families: the editor's own text is monospace, and a Chinese word in a Korean
        // window was boxes there too.
        chain.extend(scripts.iter().cloned());
        // Segoe UI carries Hebrew and Arabic, which no code face does: without it a right-to-left
        // row is drawn with nothing in it, because a glyph missing from every face in the chain
        // draws as nothing at all rather than as a box.
        if has_segoe {
            chain.push("segoe".to_owned());
        }
        if has_symbol {
            chain.push("symbol".to_owned());
        }
        if has_emoji {
            chain.push("NotoEmoji-Regular".to_owned());
        }
    }
    // Three body families, each ending with the CJK face: `sans` reuses Segoe UI, `serif`
    // and `mono` take the faces loaded above, and every chain keeps the symbol fallbacks.
    //
    // The body carries the same script supplements as the interface, and for a while it did not:
    // the reader's own face was the whole of a document's CJK coverage, so a Korean window drew a
    // Chinese quotation out of Malgun Gothic, which has the Hanja and not the simplified forms —
    // 有些字 became boxes while German or French, whose fallback face happens to be Microsoft
    // YaHei, showed the same words. A document is not written in the interface's language, so its
    // chain cannot be decided by the interface's language either.
    let mut build = |name: &str, first: Vec<String>| {
        let mut chain = first;
        if has_cjk {
            chain.push("cjk".to_owned());
        }
        chain.extend(scripts.iter().cloned());
        if has_segoe {
            chain.push("segoe".to_owned());
        }
        if has_symbol {
            chain.push("symbol".to_owned());
        }
        if has_emoji {
            chain.push("NotoEmoji-Regular".to_owned());
        }
        fonts.families.insert(egui::FontFamily::Name(name.into()), chain);
    };
    build(
        "serif",
        if fonts.font_data.contains_key("serif") { vec!["serif".to_owned()] } else { Vec::new() },
    );
    build("sans", if has_segoe { vec!["segoe".to_owned()] } else { Vec::new() });
    build(
        "custom",
        if fonts.font_data.contains_key("custom") { vec!["custom".to_owned()] } else { Vec::new() },
    );
    // Emphasis chains: the bold/italic face first, then the CJK face for 中文 words, then the
    // symbol fallbacks every chain keeps. The plain CJK face comes before the bold one on the
    // italic chains: an upright word reads as emphasis, a bold one reads as bold.
    let emphasis: Vec<(&str, bool, bool)> =
        [("bold", "bold", true), ("italic", "italic", false), ("bolditalic", "bolditalic", true)]
            .into_iter()
            .map(|(name, face, heaviest)| (name, fonts.font_data.contains_key(face), heaviest))
            .collect();
    let has_bold_cjk = fonts.font_data.contains_key("cjk-bold");
    for (name, loaded, heaviest) in emphasis {
        let mut chain = Vec::new();
        if loaded {
            chain.push(name.to_owned());
        }
        if heaviest && has_bold_cjk {
            chain.push("cjk-bold".to_owned());
        }
        if has_cjk {
            chain.push("cjk".to_owned());
        }
        // A bold Chinese word in a Korean window was a bold row of boxes for the same reason.
        chain.extend(scripts.iter().cloned());
        if has_segoe {
            chain.push("segoe".to_owned());
        }
        if has_symbol {
            chain.push("symbol".to_owned());
        }
        if has_emoji {
            chain.push("NotoEmoji-Regular".to_owned());
        }
        fonts.families.insert(egui::FontFamily::Name(name.into()), chain);
    }

    crate::software_shell::mem_facts::fonts(&fonts);
    ctx.set_fonts(fonts);
}

/// The faces to try for CJK glyphs, in order, and the bold face for emphasis.
///
/// One Chinese face draws Japanese kana with Chinese shapes and Korean with nothing at all: the
/// code points are shared, the shapes are not. Each language names its own face first and keeps
/// the others as a fallback, so a machine without it still draws something.
pub(crate) fn cjk_preference(
    locale: crate::i18n::Locale,
) -> (&'static [&'static str], &'static [&'static str]) {
    use crate::i18n::Locale;
    match locale {
        Locale::ZhHans => {
            (&["msyh.ttc", "msyh.ttf", "simhei.ttf", "simsun.ttc"], &["msyhbd.ttc", "simhei.ttf"])
        }
        // `msjh` is Microsoft JhengHei, the face Windows uses for 繁體中文; it is a different
        // file from `msyh`, and the two differ in the shapes a reader of either expects.
        Locale::ZhHant => {
            (&["msjh.ttc", "msjh.ttf", "mingliu.ttc", "msyh.ttc"], &["msjhbd.ttc", "msyhbd.ttc"])
        }
        // Yu Gothic is what Windows 10/11 sets for Japanese; Meiryo and MS Gothic are older
        // installs. Kana come from this face, kanji from its own tables.
        Locale::Ja => (
            &["YuGothR.ttc", "YuGothM.ttc", "meiryo.ttc", "msgothic.ttc", "msyh.ttc"],
            &["YuGothB.ttc", "meiryob.ttc", "msgothic.ttc"],
        ),
        // Malgun Gothic for Korean; Gulim for older installs.
        Locale::Ko => (&["malgun.ttf", "gulim.ttc", "msyh.ttc"], &["malgunbd.ttf", "msyhbd.ttc"]),
        // Cyrillic and Latin-script languages read Segoe UI; the CJK fallback is only there for
        // a word quoted from another language, so any of them will do.
        _ => (&["msyh.ttc", "msyh.ttf", "simhei.ttf"], &["msyhbd.ttc"]),
    }
}

use super::font_files::read_face;
pub(crate) use super::font_files::{chosen_face, font_path, system_faces};

/// File names a font family usually gives its emphasis faces, most likely first.
///
/// Families name them after the upright face: `segoeui.ttf` brings `segoeuib.ttf`,
/// `segoeuii.ttf` and `segoeuiz.ttf`, while several free families write `-Bold` instead of `b`.
fn emphasis_names(face: &str, key: &str) -> Vec<String> {
    let (stem, ext) = face.rsplit_once('.').unwrap_or((face, "ttf"));
    let suffixes: &[&str] = match key {
        "bold" => &["b", "bd", "-Bold", "_Bold"],
        "italic" => &["i", "it", "-Italic", "_Italic"],
        "bolditalic" => &["z", "bi", "-BoldItalic", "_BoldItalic"],
        _ => &[],
    };
    suffixes.iter().map(|suffix| format!("{stem}{suffix}.{ext}")).collect()
}

/// The emphasis face of the chosen family, if the file sits beside the upright one.
fn sibling(face: &std::path::Path, key: &str) -> Option<std::path::PathBuf> {
    let name = face.file_name()?.to_str()?;
    let folder = face.parent()?;
    emphasis_names(name, key)
        .into_iter()
        .map(|candidate| folder.join(candidate))
        .find(|path| path.is_file())
}

#[cfg(test)]
#[path = "fonts_tests.rs"]
mod fonts_tests;
