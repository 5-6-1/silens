//! Reading a font's own family name, so the picker can offer "微软雅黑" instead of `msyh.ttc`.
//!
//! A file name is a poor label for a face: `msyh.ttc` says nothing to a reader, and the same
//! family ships under different file names on different machines. The name table inside the
//! font is the authority, and it is only a small structure: a header, one record per name, and
//! the strings themselves. Parsing it needs no crate — the layout is stable since OpenType 1.0.

/// The family name a face calls itself, preferring the typographic name over the legacy one.
///
/// `None` when the file is not a font or carries no readable name; the caller falls back to the
/// file name then, which is still better than hiding the face.
pub(crate) fn family_name(bytes: &[u8]) -> Option<String> {
    let tables = table_directory(bytes)?;
    let name = tables.iter().find(|(tag, _, _)| *tag == *b"name")?;
    let offset = name.1 as usize;
    let length = name.2 as usize;
    let table = bytes.get(offset..offset.checked_add(length)?)?;

    let count = u16_at(table, 2)? as usize;
    let strings = u16_at(table, 4)? as usize;
    let records = table.get(6..)?;
    let mut legacy: Option<String> = None;
    let mut typographic: Option<String> = None;
    for index in 0..count {
        let record = records.get(index * 12..index * 12 + 12)?;
        let platform = u16_at(record, 0)?;
        let encoding = u16_at(record, 2)?;
        let name_id = u16_at(record, 6)?;
        let size = u16_at(record, 8)? as usize;
        let start = u16_at(record, 10)? as usize;
        let raw = table.get(strings.checked_add(start)?..strings.checked_add(start + size)?)?;
        let text = decode(raw, platform, encoding)?;
        if text.trim().is_empty() {
            continue;
        }
        match name_id {
            // 16 is the typographic family ("Segoe UI Semilight" style grouping), 1 the legacy
            // family that older software shows. Prefer 16, keep 1 as the fallback.
            16 if typographic.is_none() => typographic = Some(text),
            1 if legacy.is_none() => legacy = Some(text),
            _ => {}
        }
    }
    typographic.or(legacy)
}

/// The tables a font file declares, as `(tag, offset, length)`.
///
/// A `.ttc` collection holds several fonts; the first one is used, which is what a picker wants
/// — the faces in a collection are the same family in different weights.
fn table_directory(bytes: &[u8]) -> Option<Vec<([u8; 4], u32, u32)>> {
    let base = if bytes.get(..4)? == b"ttcf" { u32_at(bytes, 12)? as usize } else { 0 };
    let count = u16_at(bytes, base + 4)? as usize;
    let mut tables = Vec::with_capacity(count.min(64));
    for index in 0..count {
        let record = base + 12 + index * 16;
        let tag = bytes.get(record..record + 4)?;
        let mut name = [0u8; 4];
        name.copy_from_slice(tag);
        let offset = u32_at(bytes, record + 8)?;
        let length = u32_at(bytes, record + 12)?;
        tables.push((name, offset, length));
    }
    Some(tables)
}

/// Decode one name record. Windows names are UTF-16 big endian; the Mac platform is a single
/// byte per character.
fn decode(raw: &[u8], platform: u16, encoding: u16) -> Option<String> {
    if platform == 3 || platform == 0 {
        let (pairs, _odd) = raw.as_chunks::<2>();
        let units: Vec<u16> = pairs.iter().map(|pair| u16::from_be_bytes(*pair)).collect();
        return Some(String::from_utf16_lossy(&units));
    }
    if platform == 1 && (encoding == 0 || encoding == 1) {
        return Some(raw.iter().map(|byte| *byte as char).collect());
    }
    None
}

fn u16_at(bytes: &[u8], offset: usize) -> Option<u16> {
    Some(u16::from_be_bytes([*bytes.get(offset)?, *bytes.get(offset + 1)?]))
}

fn u32_at(bytes: &[u8], offset: usize) -> Option<u32> {
    Some(u32::from_be_bytes([
        *bytes.get(offset)?,
        *bytes.get(offset + 1)?,
        *bytes.get(offset + 2)?,
        *bytes.get(offset + 3)?,
    ]))
}

/// Families installed on this system, as `(name, file)`, sorted by name and deduplicated.
///
/// The scan happens once: a font folder does not change while the window is open, and reading
/// a hundred files to build a list is not something to repeat per frame.
pub(crate) fn installed() -> &'static [(String, String)] {
    static FACES: std::sync::OnceLock<Vec<(String, String)>> = std::sync::OnceLock::new();
    FACES.get_or_init(|| {
        // One row per family. A family ships as several files (regular, bold, italic...)
        // and all of them call themselves the same name, so the *plainest* file wins:
        // `arial.ttf` over `arialbd.ttf`, because that is the face a reader means.
        let mut by_name: std::collections::BTreeMap<String, String> = Default::default();
        for file in super::fonts::system_faces() {
            let Ok(bytes) = std::fs::read(super::fonts::font_path(&file)) else {
                continue;
            };
            let Some(name) = family_name(&bytes) else {
                continue;
            };
            match by_name.get(&name) {
                Some(existing) if plainness(existing) <= plainness(&file) => {}
                _ => {
                    by_name.insert(name, file);
                }
            }
        }
        by_name.into_iter().collect()
    })
}

/// Lower is plainer: a regular face before a bold, italic or condensed variant.
fn plainness(file: &str) -> (u8, usize) {
    let stem = file.trim_end_matches(".ttf").trim_end_matches(".ttc").to_lowercase();
    let marked = ["bd", "bi", "it", "bo", "lt", "li", "n", "z"]
        .iter()
        .any(|suffix| stem.len() > 2 && stem.ends_with(suffix));
    (u8::from(marked), file.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_buffer_is_not_a_font() {
        assert_eq!(family_name(b""), None);
        assert_eq!(family_name(b"not a font at all"), None);
    }

    /// The system ships real faces; this checks the parser against them rather than against a
    /// hand-made fixture, which would only prove the parser agrees with itself.
    #[test]
    fn the_system_faces_report_readable_names() {
        let faces = installed();
        if !std::path::Path::new("C:/Windows/Fonts").exists() {
            return;
        }
        assert!(!faces.is_empty(), "a Windows font folder holds faces");
        for (name, file) in faces.iter().take(20) {
            assert!(!name.is_empty(), "{file} has an empty name");
            assert!(
                !name.ends_with(".ttf") && !name.ends_with(".ttc"),
                "{file} fell back to its file name, the name table did not parse"
            );
        }
        let has_cjk = faces.iter().any(|(name, _)| name.contains("雅黑") || name.contains("YaHei"));
        assert!(has_cjk, "Microsoft YaHei is installed on every Windows 11 machine");
    }

    #[test]
    fn a_utf16_name_decodes() {
        let raw =
            "微软雅黑".encode_utf16().flat_map(|unit| unit.to_be_bytes()).collect::<Vec<u8>>();
        assert_eq!(decode(&raw, 3, 1).as_deref(), Some("微软雅黑"));
    }
    #[test]
    fn a_regular_face_beats_its_variants() {
        assert!(plainness("arial.ttf") < plainness("arialbd.ttf"));
        assert!(plainness("georgia.ttf") < plainness("georgiai.ttf"));
    }
}
