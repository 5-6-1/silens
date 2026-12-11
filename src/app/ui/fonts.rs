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
    let mut chosen: Option<std::path::PathBuf> = None;
    if let Some((path, bytes)) =
        custom.and_then(|name| std::fs::read(font_path(name)).ok().map(|b| (font_path(name), b)))
    {
        fonts
            .font_data
            .insert("custom".to_owned(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
        chosen = Some(std::path::PathBuf::from(path));
    }

    // Emphasis faces. egui has one weight per family, so a bold word on the rendered page needs
    // a real bold face of its own — colour alone reads as a different word, not a stronger one.
    for (key, path) in [
        ("bold", "C:/Windows/Fonts/segoeuib.ttf"),
        ("italic", "C:/Windows/Fonts/segoeuii.ttf"),
        ("bolditalic", "C:/Windows/Fonts/segoeuiz.ttf"),
        ("cjk-bold", "C:/Windows/Fonts/msyhbd.ttc"),
    ] {
        // A family the reader picked usually ships its own emphases; only when it does not does
        // the stack fall back on the faces Windows brought.
        let near = chosen.as_deref().and_then(|face| sibling(face, key));
        if let Ok(bytes) = near.map_or_else(|| std::fs::read(path), std::fs::read) {
            fonts
                .font_data
                .insert(key.to_owned(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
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
    let mut build = |name: &str, first: Vec<String>| {
        let mut chain = first;
        if has_cjk {
            chain.push("cjk".to_owned());
        }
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

    ctx.set_fonts(fonts);
}

/// Full path of an installed face, looking in both folders.
///
/// The caller only has the file name, and a per-user face is not in the system folder, so
/// the search has to happen here rather than at the call sites.
pub(crate) fn font_path(name: &str) -> String {
    for folder in font_folders() {
        let candidate = format!("{folder}/{name}");
        if std::path::Path::new(&candidate).exists() {
            return candidate;
        }
    }
    format!("C:/Windows/Fonts/{name}")
}

/// Faces installed on this system, as file names, sorted and capped.
///
/// Only the file name is kept: the folder is a constant, and a name is what the settings
/// file stores. `.ttc` collections are accepted because Windows ships its CJK faces that
/// way and egui's loader takes the first face of the collection.
pub(crate) fn system_faces() -> Vec<String> {
    // Two folders: Windows ships faces in the system one, and every face installed for a
    // single user lands in the other. Reading only the first is why the list was short.
    let mut faces: Vec<String> = Vec::new();
    for folder in font_folders() {
        let Ok(entries) = std::fs::read_dir(&folder) else {
            continue;
        };
        faces.extend(entries.filter_map(|entry| entry.ok()).filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
            is_font_file(&name).then_some(name)
        }));
    }
    faces.sort();
    faces.dedup();
    faces.truncate(600);
    faces
}

/// Where Windows keeps fonts. The per-user folder exists since Windows 10 1809.
fn font_folders() -> Vec<String> {
    let mut folders = vec!["C:/Windows/Fonts".to_owned()];
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        folders.push(format!("{}/Microsoft/Windows/Fonts", local.to_string_lossy()));
    }
    folders
}

/// Every extension a single-face font or a collection uses.
fn is_font_file(name: &str) -> bool {
    [".ttf", ".ttc", ".otf", ".otc"].iter().any(|extension| name.ends_with(extension))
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
            assert!(is_font_file(face), "{face}");
        }
        assert!(faces.len() <= 400, "the list is capped");
    }

    #[test]
    fn a_face_name_becomes_a_path() {
        // The system folder holds this one, and both folders are searched.
        assert_eq!(font_path("consola.ttf"), "C:/Windows/Fonts/consola.ttf");
    }
    #[test]
    fn every_font_extension_counts() {
        for name in ["arial.ttf", "msyh.ttc", "font.otf", "font.otc"] {
            assert!(is_font_file(name), "{name}");
        }
        for name in ["readme.txt", "arial.fon", "font"] {
            assert!(!is_font_file(name), "{name}");
        }
    }

    #[test]
    fn the_user_font_folder_is_searched_too() {
        let folders = font_folders();
        assert!(folders.iter().any(|folder| folder == "C:/Windows/Fonts"));
        if std::env::var_os("LOCALAPPDATA").is_some() {
            assert!(
                folders.iter().any(|folder| folder.contains("Microsoft/Windows/Fonts")),
                "per-user faces are installed outside the system folder: {folders:?}"
            );
        }
    }
}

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
