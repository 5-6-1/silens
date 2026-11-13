//! Deciding how a file is encoded, and refusing a file that is not text at all.
//!
//! The window path already decoded GBK and UTF-16 for the 64 KB it shows; the editable path went
//! through `String::from_utf8` and turned every GBK file into replacement characters, which reads
//! as a broken viewer rather than a different encoding. This module is the one detector both paths
//! ask, so a file opens the same way whichever side of the app loads it.

/// Bytes that are certainly not text: a run of NULs is what a binary starts with.
const NUL_SAMPLE: usize = 8 * 1024;
/// Above this share of NUL bytes, call it binary rather than guess an encoding.
const NUL_LIMIT: f64 = 0.02;

pub struct Decoded {
    pub text: String,
    /// Shown in the status bar: "UTF-8", "UTF-8 BOM", "UTF-16 LE", "GBK".
    pub label: &'static str,
    /// True when the bytes are not text; `text` is then empty.
    pub binary: bool,
}

impl Decoded {
    fn text_with(text: String, label: &'static str) -> Self {
        Self { text, label, binary: false }
    }

    fn binary() -> Self {
        Self { text: String::new(), label: "二进制", binary: true }
    }
}

/// Decode `bytes` as text: BOM first, then UTF-8, then GBK, and binary before any guess.
pub fn decode(bytes: &[u8]) -> Decoded {
    if looks_binary(bytes) {
        return Decoded::binary();
    }
    // A byte-order mark is a statement, not a guess: trust it even when the body would also be
    // valid UTF-8 (a UTF-16 file whose ASCII half happens to decode as UTF-8 is not rare).
    if let Some(rest) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        return Decoded::text_with(String::from_utf8_lossy(rest).into_owned(), "UTF-8 BOM");
    }
    if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        let (text, _, _) = encoding_rs::UTF_16LE.decode(rest);
        return Decoded::text_with(text.into_owned(), "UTF-16 LE");
    }
    if let Some(rest) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        let (text, _, _) = encoding_rs::UTF_16BE.decode(rest);
        return Decoded::text_with(text.into_owned(), "UTF-16 BE");
    }
    if let Ok(text) = std::str::from_utf8(bytes) {
        return Decoded::text_with(text.to_owned(), "UTF-8");
    }
    // Not UTF-8. GB18030 is a superset of GBK and maps every byte pair, so it never fails; the
    // question is whether the answer looks like text, which the replacement count answers.
    let (text, _, replaced) = encoding_rs::GB18030.decode(bytes);
    if replaced {
        Decoded::text_with(String::from_utf8_lossy(bytes).into_owned(), "UTF-8 有损")
    } else {
        Decoded::text_with(text.into_owned(), "GBK")
    }
}

/// Rewrite `\r` endings as `\n`: the rope treats a lone `\r` inconsistently by a byte, which
/// made `line_col` and `index_of` disagree. Normalising on the way in keeps later maths honest.
pub fn normalise_endings(text: String) -> String {
    if !text.contains('\r') {
        return text;
    }
    text.replace("\r\n", "\n").replace('\r', "\n")
}

/// Whether the bytes are binary rather than text.
/// Whether the bytes are binary rather than text.
///
/// NUL bytes are the giveaway; a high share of control characters is the second. Both are counted
/// over a sample, so a 500 MB archive is not walked to decide it is not a document.
pub(crate) fn looks_binary(bytes: &[u8]) -> bool {
    let sample = &bytes[..bytes.len().min(NUL_SAMPLE)];
    if sample.is_empty() {
        return false;
    }
    let nuls = sample.iter().filter(|byte| **byte == 0).count();
    let controls =
        sample.iter().filter(|byte| **byte < 0x09 || (**byte > 0x0D && **byte < 0x20)).count();
    // A percentage of eleven bytes is noise: one NUL in "hello\0world" is a mistake, not a
    // format. Short samples are judged by counting, long ones by share.
    if sample.len() < 64 {
        return nuls >= 4;
    }
    (nuls as f64 / sample.len() as f64) > NUL_LIMIT
        || (controls as f64 / sample.len() as f64) > NUL_LIMIT
}

/// Decode `bytes` as `encoding`, which the caller already knows.
///
/// A later window of a file whose encoding is settled does not re-detect (its BOM is long gone)
/// but it must decode with the same rules — a second table here is how one file got two texts.
pub fn decode_with(bytes: &[u8], encoding: &str) -> String {
    match encoding {
        "UTF-16 LE" => encoding_rs::UTF_16LE.decode(bytes).0.into_owned(),
        "UTF-16 BE" => encoding_rs::UTF_16BE.decode(bytes).0.into_owned(),
        "GBK" => encoding_rs::GB18030.decode(bytes).0.into_owned(),
        _ => String::from_utf8_lossy(bytes).into_owned(),
    }
}

/// The same answer, taking ownership: a UTF-8 body *moves* into the `String` instead of being
/// copied, which on a 500 MB file is most of what decoding cost (459 ms measured).
pub fn decode_owned(bytes: Vec<u8>, encoding: &str) -> String {
    // The label was decided by `decode`, which took the mark off before reading the body; a
    // whole-file read starts at the mark again, so it has to take it off here too — otherwise a
    // big file that the window shows without a mark would be editable with one in front of it,
    // and saving would write it back.
    if encoding == "UTF-8 BOM" {
        // `drain` shifts the rest down in place: one pass over the bytes, no second copy.
        let bytes = if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
            let mut bytes = bytes;
            bytes.drain(..3);
            bytes
        } else {
            bytes
        };
        return decode_owned(bytes, "UTF-8");
    }
    if encoding != "UTF-8" {
        return decode_with(&bytes, encoding);
    }
    match String::from_utf8(bytes) {
        Ok(text) => text,
        // Invalid UTF-8 is replaced the same way the borrowed path does it.
        Err(error) => String::from_utf8_lossy(error.as_bytes()).into_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_whole_file_read_takes_the_mark_off_too() {
        // The label says the mark was there; a whole-file read starts at the mark again, and the
        // model must not end up with it as a character.
        let mut bytes = vec![0xEF, 0xBB, 0xBF];
        bytes.extend_from_slice("中文".as_bytes());
        assert_eq!(decode_owned(bytes.clone(), "UTF-8 BOM"), "中文");
        // A window that starts later in the same file has no mark to take off: decode_with must
        // keep whatever bytes it is given.
        assert!(decode_with("中文".as_bytes(), "UTF-8 BOM").starts_with('中'));
    }
    #[test]
    fn plain_utf8_is_recognised_without_a_bom() {
        let decoded = decode("中文 and ASCII".as_bytes());
        assert_eq!(decoded.label, "UTF-8");
        assert_eq!(decoded.text, "中文 and ASCII");
        assert!(!decoded.binary);
    }

    #[test]
    fn a_utf8_bom_is_named_and_stripped() {
        let mut bytes = vec![0xEF, 0xBB, 0xBF];
        bytes.extend_from_slice("中文".as_bytes());
        let decoded = decode(&bytes);
        assert_eq!(decoded.label, "UTF-8 BOM");
        assert_eq!(decoded.text, "中文", "the mark itself must not reach the document");
    }

    #[test]
    fn gbk_chinese_decodes_instead_of_becoming_replacement_characters() {
        // "中文测试" in GBK, which is not valid UTF-8.
        let bytes = [0xD6, 0xD0, 0xCE, 0xC4, 0xB2, 0xE2, 0xCA, 0xD4];
        let decoded = decode(&bytes);
        assert_eq!(decoded.label, "GBK");
        assert_eq!(decoded.text, "中文测试");
        assert!(!decoded.text.contains('\u{FFFD}'));
    }

    #[test]
    fn a_file_full_of_nuls_is_binary_not_an_encoding() {
        let mut bytes = vec![0u8; 1024];
        bytes.extend_from_slice(b"PK\x03\x04");
        let decoded = decode(&bytes);
        assert!(decoded.binary);
        assert!(decoded.text.is_empty());
        assert_eq!(decoded.label, "二进制");
    }

    #[test]
    fn a_short_text_file_with_one_nul_is_still_read_as_text() {
        // One NUL in a small file is a mistake, not a format; refusing it would hide the content.
        let mut bytes = b"hello".to_vec();
        bytes.push(0);
        bytes.extend_from_slice(b"world");
        assert!(!looks_binary(&bytes));
    }
}
