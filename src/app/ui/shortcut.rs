//! Windows shortcuts.
//!
//! A `.lnk` is a small binary file, not a symbolic link, so the filesystem hands back the
//! shortcut itself when asked about it: the app used to try to read it as text and refuse it as
//! binary. What a reader means by double-clicking a shortcut is the thing it points at, so the
//! target is parsed out here and handed to the ordinary file/folder paths.

use std::path::{Path, PathBuf};

/// Where the fixed part of the header ends and the optional blocks begin.
const HEADER: usize = 0x4C;
const HAS_ID_LIST: u32 = 0x0001;
const HAS_LINK_INFO: u32 = 0x0002;
const HAS_RELATIVE_PATH: u32 = 0x0008;
const IS_UNICODE: u32 = 0x0080;
const LOCAL_AND_VOLUME: u32 = 0x0001;
/// The extra-data block that holds a path with `%VARS%` in it.
const ENVIRONMENT_BLOCK: u32 = 0xA000_0001;
/// The class id every shell link starts with (00021401-0000-0000-C000-000000000046).
const CLSID: [u8; 16] = [
    0x01, 0x14, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46,
];

pub(crate) fn is_shortcut(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("lnk"))
}

/// The folder a shortcut stands for, when it points at one that is still there.
///
/// The tree uses this to show a shortcut to a folder as a folder: it lists the target's
/// children, and clicking it expands in place instead of replacing the tree's root.
pub(crate) fn folder_target(path: &Path) -> Option<PathBuf> {
    if !is_shortcut(path) {
        return None;
    }
    let target = resolve(path)?;
    target.is_dir().then_some(target)
}

/// What a shortcut points at, or `None` when it cannot be read.
///
/// The path may still be missing: the caller decides what to say about a target that is gone.
pub(crate) fn resolve(path: &Path) -> Option<PathBuf> {
    let bytes = std::fs::read(path).ok()?;
    let folder = path.parent().unwrap_or_else(|| Path::new(""));
    target(&bytes, folder)
}

/// The target inside the bytes, with a relative one resolved against `folder` and `%VARS%` in
/// an environment block expanded.
fn target(bytes: &[u8], folder: &Path) -> Option<PathBuf> {
    if bytes.len() < HEADER || u32_at(bytes, 0)? != HEADER as u32 {
        return None;
    }
    if bytes.get(4..20)? != CLSID {
        return None;
    }
    let flags = u32_at(bytes, 0x14)?;
    let mut at = HEADER;
    if flags & HAS_ID_LIST != 0 {
        at += 2 + u16_at(bytes, at)? as usize;
    }
    let mut link_info_size = 0;
    if flags & HAS_LINK_INFO != 0 {
        link_info_size = u32_at(bytes, at)? as usize;
        if let Some(path) = local_path(bytes, at) {
            return Some(PathBuf::from(path));
        }
    }
    at += link_info_size;
    let (environment, after_extra) = extra_data(bytes, at);
    if let Some(path) = environment {
        return Some(PathBuf::from(expand(&path)));
    }
    if flags & HAS_RELATIVE_PATH != 0 {
        let at = after_extra;
        let unicode = flags & IS_UNICODE != 0;
        let length = u16_at(bytes, at)? as usize;
        let text = if unicode {
            utf16_at(bytes, at + 2, length)?
        } else {
            ansi_at(bytes, at + 2, length)?
        };
        return Some(folder.join(text));
    }
    None
}

/// The path in the LinkInfo block, when it names a local file.
fn local_path(bytes: &[u8], at: usize) -> Option<String> {
    let info_flags = u32_at(bytes, at + 8)?;
    if info_flags & LOCAL_AND_VOLUME == 0 {
        return None;
    }
    let header = u32_at(bytes, at + 4)? as usize;
    // A 0x24 header carries the same two paths again as UTF-16; prefer them, they survive
    // non-ASCII folder names.
    if header >= 0x24 {
        let base = u32_at(bytes, at + 28)? as usize;
        if base != 0 {
            let suffix = u32_at(bytes, at + 32)? as usize;
            let mut path = utf16_string(bytes, at + base)?;
            path.push_str(&utf16_string(bytes, at + suffix).unwrap_or_default());
            return Some(path);
        }
    }
    let base = u32_at(bytes, at + 16)? as usize;
    let suffix = u32_at(bytes, at + 24)? as usize;
    let mut path = ansi_string(bytes, at + base)?;
    path.push_str(&ansi_string(bytes, at + suffix).unwrap_or_default());
    (!path.is_empty()).then_some(path)
}

/// Walk the extra-data blocks that follow the LinkInfo one.
///
/// Returns the `%VAR%`-style path when one is there, and where the blocks end — the string data
/// (a relative path, for instance) starts right after the terminator.
fn extra_data(bytes: &[u8], mut at: usize) -> (Option<String>, usize) {
    while let Some(size) = u32_at(bytes, at) {
        let size = size as usize;
        if size < 4 {
            return (None, at + 4);
        }
        let Some(signature) = u32_at(bytes, at + 4) else {
            return (None, at + 4);
        };
        if signature == ENVIRONMENT_BLOCK {
            let wide = utf16_fixed(bytes, at + 8 + 260, 520);
            let narrow = ansi_fixed(bytes, at + 8, 260);
            return (wide.or(narrow), at + size);
        }
        at += size;
    }
    (None, at)
}

/// Replace `%NAME%` with the variable it names, leaving anything unknown alone.
fn expand(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('%') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = after.find('%') else {
            out.push_str(&rest[open..]);
            return out;
        };
        let name = &after[..close];
        match std::env::var(name) {
            Ok(value) => out.push_str(&value),
            Err(_) => {
                out.push('%');
                out.push_str(name);
                out.push('%');
            }
        }
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    out
}

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?))
}

/// A NUL-terminated ANSI string.
fn ansi_string(bytes: &[u8], at: usize) -> Option<String> {
    let end = bytes.get(at..)?.iter().position(|byte| *byte == 0)?;
    Some(String::from_utf8_lossy(&bytes[at..at + end]).into_owned())
}

/// An ANSI string of a known length, which is how the string data block stores its paths.
fn ansi_at(bytes: &[u8], at: usize, length: usize) -> Option<String> {
    Some(String::from_utf8_lossy(bytes.get(at..at + length)?).into_owned())
}

/// A NUL-terminated UTF-16 string.
fn utf16_string(bytes: &[u8], at: usize) -> Option<String> {
    let width = bytes.len().saturating_sub(at) / 2;
    utf16_at(bytes, at, width)
}

fn utf16_at(bytes: &[u8], at: usize, units: usize) -> Option<String> {
    let mut text = String::new();
    for unit in 0..units {
        let value = u16_at(bytes, at + unit * 2)?;
        if value == 0 {
            return Some(text);
        }
        text.push(char::from_u32(value as u32)?);
    }
    Some(text)
}

/// A fixed-size buffer rather than a NUL-terminated string.
fn utf16_fixed(bytes: &[u8], at: usize, size: usize) -> Option<String> {
    let text = utf16_at(bytes, at, size / 2)?;
    (!text.is_empty()).then_some(text)
}

fn ansi_fixed(bytes: &[u8], at: usize, size: usize) -> Option<String> {
    let slice = bytes.get(at..at + size)?;
    let end = slice.iter().position(|byte| *byte == 0).unwrap_or(slice.len());
    let text = String::from_utf8_lossy(&slice[..end]).into_owned();
    (!text.is_empty()).then_some(text)
}

#[cfg(test)]
/// Shortcut bytes for tests that need a real `.lnk` on disk.
pub(crate) fn sample_link(local: &str) -> Vec<u8> {
    let path = format!("{local}\0");
    let mut link_info = Vec::new();
    let base_at = 0x1C;
    let size = base_at + path.len();
    link_info.extend((size as u32).to_le_bytes());
    link_info.extend(0x1C_u32.to_le_bytes());
    link_info.extend(1u32.to_le_bytes());
    link_info.extend(0u32.to_le_bytes());
    link_info.extend((base_at as u32).to_le_bytes());
    link_info.extend(0u32.to_le_bytes());
    link_info.extend((size as u32).to_le_bytes());
    link_info.extend(path.as_bytes());

    let mut bytes = vec![0u8; HEADER];
    bytes[0..4].copy_from_slice(&(HEADER as u32).to_le_bytes());
    bytes[4..20].copy_from_slice(&CLSID);
    bytes[0x14..0x18].copy_from_slice(&HAS_LINK_INFO.to_le_bytes());
    bytes.extend(link_info);
    bytes.extend(0u32.to_le_bytes());
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A shortcut with the parts the parser cares about: header, LinkInfo, extra data, string.
    fn build(
        local: &str, suffix: &str, environment: Option<&str>, relative: Option<&str>,
    ) -> Vec<u8> {
        let mut link_info = Vec::new();
        let path = format!("{local}\0");
        let tail = format!("{suffix}\0");
        // Header 0x1C: size, header size, flags, volume id offset, local path offset, network
        // offset, suffix offset.
        let base_at = 0x1C;
        let suffix_at = base_at + path.len();
        let size = suffix_at + tail.len();
        link_info.extend((size as u32).to_le_bytes());
        link_info.extend(0x1C_u32.to_le_bytes());
        link_info.extend(1u32.to_le_bytes());
        link_info.extend(0u32.to_le_bytes());
        link_info.extend((base_at as u32).to_le_bytes());
        link_info.extend(0u32.to_le_bytes());
        link_info.extend((suffix_at as u32).to_le_bytes());
        link_info.extend(path.as_bytes());
        link_info.extend(tail.as_bytes());

        let mut extra = Vec::new();
        if let Some(environment) = environment {
            let mut wide = vec![0u8; 520];
            for (index, unit) in environment.encode_utf16().enumerate() {
                wide[index * 2..index * 2 + 2].copy_from_slice(&unit.to_le_bytes());
            }
            let mut block = vec![0u8; 8 + 260 + 520];
            let size = block.len() as u32;
            block[0..4].copy_from_slice(&size.to_le_bytes());
            block[4..8].copy_from_slice(&ENVIRONMENT_BLOCK.to_le_bytes());
            block[8 + 260..].copy_from_slice(&wide);
            extra.extend(block);
        }
        extra.extend(0u32.to_le_bytes());

        let mut flags = HAS_LINK_INFO;
        let mut string = Vec::new();
        if let Some(relative) = relative {
            flags |= HAS_RELATIVE_PATH | IS_UNICODE;
            string.extend((relative.encode_utf16().count() as u16).to_le_bytes());
            for unit in relative.encode_utf16() {
                string.extend(unit.to_le_bytes());
            }
        }

        let mut bytes = vec![0u8; HEADER];
        bytes[0..4].copy_from_slice(&(HEADER as u32).to_le_bytes());
        bytes[4..20].copy_from_slice(&CLSID);
        bytes[0x14..0x18].copy_from_slice(&flags.to_le_bytes());
        bytes.extend(link_info);
        bytes.extend(extra);
        bytes.extend(string);
        bytes
    }

    #[test]
    fn a_shortcut_points_at_the_file_it_names() {
        let bytes = build("C:\\prog\\demo.exe", "", None, None);
        assert_eq!(target(&bytes, Path::new("")), Some(PathBuf::from("C:\\prog\\demo.exe")));
    }

    #[test]
    fn the_suffix_of_a_link_info_path_is_joined_on() {
        let bytes = build("C:\\prog\\", "demo.exe", None, None);
        assert_eq!(target(&bytes, Path::new("")), Some(PathBuf::from("C:\\prog\\demo.exe")));
    }

    #[test]
    fn a_path_with_variables_is_expanded() {
        let bytes = build("", "", Some("%SystemDrive%\\Windows\\notepad.exe"), None);
        let resolved = target(&bytes, Path::new("")).expect("a target");
        let text = resolved.to_string_lossy().into_owned();
        assert!(!text.contains('%'), "the variable was left in: {text}");
        assert!(text.ends_with("\\Windows\\notepad.exe"), "unexpected tail: {text}");
    }

    #[test]
    fn a_relative_path_is_resolved_against_the_folder_of_the_shortcut() {
        let bytes = build("", "", None, Some("notes\\readme.txt"));
        assert_eq!(
            target(&bytes, Path::new("C:\\bag")),
            Some(PathBuf::from("C:\\bag").join("notes\\readme.txt"))
        );
    }

    #[test]
    fn something_that_is_not_a_shortcut_resolves_to_nothing() {
        assert_eq!(target(b"not a link at all", Path::new("")), None);
        assert_eq!(target(&[0u8; 4], Path::new("")), None);
    }
}
