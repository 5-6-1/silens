//! The font stack: egui ships no CJK glyphs and no Windows-like UI face.

/// Fonts: egui ships neither CJK glyphs nor a Windows-like UI face, so pull the
/// system ones. Segoe UI first (Latin), Microsoft YaHei as the CJK fallback —
/// the same pair Windows Notepad uses.
pub(crate) fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    if let Ok(bytes) = std::fs::read("C:/Windows/Fonts/seguisym.ttf") {
        fonts
            .font_data
            .insert("symbol".to_owned(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
    }
    if let Ok(bytes) = std::fs::read("C:/Windows/Fonts/segoeui.ttf") {
        fonts
            .font_data
            .insert("segoe".to_owned(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
    }
    // Body text families: a code face for monospace, Georgia for serif, Segoe for sans.
    for (name, paths) in [
        ("mono", &["C:/Windows/Fonts/consola.ttf", "C:/Windows/Fonts/Cousine.ttf"][..]),
        ("serif", &["C:/Windows/Fonts/georgia.ttf", "C:/Windows/Fonts/times.ttf"][..]),
    ] {
        if let Some(bytes) = paths.iter().find_map(|path| std::fs::read(path).ok()) {
            fonts
                .font_data
                .insert(name.to_owned(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
        }
    }

    const CJK: [&str; 3] =
        ["C:/Windows/Fonts/msyh.ttc", "C:/Windows/Fonts/msyh.ttf", "C:/Windows/Fonts/simhei.ttf"];
    if let Some(bytes) = CJK.iter().find_map(|path| std::fs::read(path).ok()) {
        fonts
            .font_data
            .insert("cjk".to_owned(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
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
        if has_symbol {
            chain.push("symbol".to_owned());
        }
        if has_emoji {
            chain.push("NotoEmoji-Regular".to_owned());
        }
    }
    // Three body families, each ending with the CJK face: `sans` reuses Segoe UI, `serif`
    // and `mono` take the faces loaded above, and every chain keeps the symbol fallbacks.
    let mut build = |name: &str, first: Vec<String>| {
        let mut chain = first;
        if has_cjk {
            chain.push("cjk".to_owned());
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

    ctx.set_fonts(fonts);
}
