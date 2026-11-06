//! The font stack: egui ships no CJK glyphs and no Windows-like UI face.

/// Fonts: egui ships neither CJK glyphs nor a Windows-like UI face, so pull the
/// system ones. Segoe UI first (Latin), Microsoft YaHei as the CJK fallback —
/// the same pair Windows Notepad uses.
pub(crate) fn install_fonts(ctx: &egui::Context, custom: Option<&str>) {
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

    // A face the reader picked out of the system's own folder, under a fixed key so
    // switching it is just another call to this function.
    if let Some(bytes) = custom.and_then(|name| std::fs::read(font_path(name)).ok()) {
        fonts
            .font_data
            .insert("custom".to_owned(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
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
    build(
        "custom",
        if fonts.font_data.contains_key("custom") { vec!["custom".to_owned()] } else { Vec::new() },
    );

    ctx.set_fonts(fonts);
}

/// Full path of an installed face.
pub(crate) fn font_path(name: &str) -> String {
    format!("C:/Windows/Fonts/{name}")
}

/// Faces installed on this system, as file names, sorted and capped.
///
/// Only the file name is kept: the folder is a constant, and a name is what the settings
/// file stores. `.ttc` collections are accepted because Windows ships its CJK faces that
/// way and egui's loader takes the first face of the collection.
pub(crate) fn system_faces() -> Vec<String> {
    let Ok(entries) = std::fs::read_dir("C:/Windows/Fonts") else {
        return Vec::new();
    };
    let mut faces: Vec<String> = entries
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
            (name.ends_with(".ttf") || name.ends_with(".ttc")).then_some(name)
        })
        .collect();
    faces.sort();
    faces.dedup();
    faces.truncate(400);
    faces
}

/// The face saved in the settings, read once when the window is created.
pub(crate) fn chosen_face() -> Option<String> {
    crate::settings::Settings::load().font_file
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_system_offers_usable_faces() {
        let faces = system_faces();
        if !std::path::Path::new("C:/Windows/Fonts").exists() {
            return;
        }
        assert!(!faces.is_empty(), "a Windows font folder holds faces");
        for face in &faces {
            assert!(face.ends_with(".ttf") || face.ends_with(".ttc"), "{face}");
        }
        assert!(faces.len() <= 400, "the list is capped");
    }

    #[test]
    fn a_face_name_becomes_a_path() {
        assert_eq!(font_path("consola.ttf"), "C:/Windows/Fonts/consola.ttf");
    }
}
