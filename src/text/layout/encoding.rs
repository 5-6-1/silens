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
    // UTF-16 text contains NUL bytes by construction, so binary detection must not run before
    // the byte-order marks above have had their say.
    if looks_binary(bytes) {
        return Decoded::binary();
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
    if let Some(mark) = match encoding {
        "UTF-16 LE" => Some(&[0xFF, 0xFE][..]),
        "UTF-16 BE" => Some(&[0xFE, 0xFF][..]),
        _ => None,
    } {
        // Unlike UTF-8 BOM, a non-UTF-8 label used to fall straight through to `decode_with`
        // with the mark still attached, which left U+FEFF as the first editable character.
        let bytes = if bytes.starts_with(mark) {
            let mut bytes = bytes;
            bytes.drain(..2);
            bytes
        } else {
            bytes
        };
        return decode_with(&bytes, encoding);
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

/// Encode text back into the bytes it came from.
///
/// The whole point of naming the encoding on the way in is to use the same name on the way out:
/// [`decode`] reported "GBK" or "UTF-16 LE" for this file, so a save that wrote UTF-8 would
/// change the file's bytes behind the reader's back and the next open would show mojibake.
/// A byte-order mark is part of the answer too — it was taken off before the text reached the
/// model, so it has to be put back here or the mark silently disappears from a file that had one.
pub fn encode(text: &str, encoding: &str) -> Vec<u8> {
    match encoding {
        // The label says the mark was there. Restore it; the body is plain UTF-8.
        "UTF-8 BOM" => {
            let mut bytes = Vec::with_capacity(text.len() + 3);
            bytes.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
            bytes.extend_from_slice(text.as_bytes());
            bytes
        }
        "UTF-16 LE" => with_mark(&utf16_body(text, true), &[0xFF, 0xFE]),
        "UTF-16 BE" => with_mark(&utf16_body(text, false), &[0xFE, 0xFF]),
        "GBK" => encode_through(text, encoding_rs::GB18030, &[]),
        // "UTF-8 有损" means the original bytes never decoded cleanly; UTF-8 is the only honest
        // answer left, and the label has already told the reader the content was damaged.
        _ => text.as_bytes().to_vec(),
    }
}

/// UTF-16 is decode-only in `encoding_rs` — its `output_encoding()` answers UTF-8, so asking it
/// for UTF-16 bytes silently produces UTF-8. The standard library's `encode_utf16` is the exact
/// answer, and a mark is added by the caller.
fn utf16_body(text: &str, little: bool) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(text.len() * 2);
    for unit in text.encode_utf16() {
        let pair = if little { unit.to_le_bytes() } else { unit.to_be_bytes() };
        bytes.extend_from_slice(&pair);
    }
    bytes
}

/// Encode `text` *into* `table`.
///
/// `Encoding::encode` is not this: it encodes into whichever encoding avoids the identity case,
/// so asking UTF-16 for the bytes gave back UTF-8. The encoder is the one call that means "the
/// bytes as this encoding spells them".
fn encode_through(text: &str, table: &'static encoding_rs::Encoding, mark: &[u8]) -> Vec<u8> {
    // `encode_from_utf8` writes into a *slice*; handing it a `Vec` passes an empty slice and it
    // answers `OutputFull` forever, which grew the buffer to 112 GB and aborted the test. The
    // `_to_vec` form uses the vector's spare capacity, so a reserve is a real grow.
    let mut encoder = table.new_encoder();
    let mut body = Vec::with_capacity(text.len() * 4 + 16);
    let mut consumed = 0;
    loop {
        let (result, read, _) = encoder.encode_from_utf8_to_vec(&text[consumed..], &mut body, true);
        consumed += read;
        if result == encoding_rs::CoderResult::InputEmpty {
            return with_mark(&body, mark);
        }
        body.reserve(body.len() + 64);
    }
}

fn with_mark(body: &[u8], mark: &[u8]) -> Vec<u8> {
    if mark.is_empty() {
        return body.to_vec();
    }
    let mut bytes = Vec::with_capacity(mark.len() + body.len());
    bytes.extend_from_slice(mark);
    bytes.extend_from_slice(body);
    bytes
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

    #[test]
    fn a_file_written_back_keeps_the_encoding_it_was_read_in() {
        // GBK in, GBK out: the point of naming the encoding is not to change it on save.
        let gbk = [0xD6, 0xD0, 0xCE, 0xC4];
        let decoded = decode(&gbk);
        assert_eq!(decoded.label, "GBK");
        assert_eq!(encode(&decoded.text, decoded.label), gbk, "GBK must round-trip byte for byte");
        // A mark that was taken off on the way in is put back on the way out.
        let mut bom = vec![0xEF, 0xBB, 0xBF];
        bom.extend_from_slice("中文".as_bytes());
        let decoded = decode(&bom);
        assert_eq!(decoded.label, "UTF-8 BOM");
        assert_eq!(encode(&decoded.text, decoded.label), bom, "the mark belongs in the file");
        // UTF-16 in either byte order comes back with its own mark.
        for (mark, label) in [(&[0xFFu8, 0xFE][..], "UTF-16 LE"), (&[0xFE, 0xFF][..], "UTF-16 BE")]
        {
            let mut bytes = mark.to_vec();
            bytes.extend_from_slice(&[0x2D, 0x4E, 0x87, 0x65]);
            let decoded = decode(&bytes);
            assert_eq!(decoded.label, label);
            assert_eq!(encode(&decoded.text, decoded.label), bytes, "{label} must round-trip");
        }
        assert_eq!(encode("plain", "UTF-8"), b"plain".to_vec());
    }

    #[test]
    fn utf16_marks_win_over_binary_nul_detection_and_are_removed_for_editing() {
        for (mark, label, little) in
            [(&[0xFFu8, 0xFE][..], "UTF-16 LE", true), (&[0xFE, 0xFF][..], "UTF-16 BE", false)]
        {
            let text = "hello\r\n中文\r\n";
            let mut bytes = mark.to_vec();
            for unit in text.encode_utf16() {
                bytes.extend_from_slice(&if little {
                    unit.to_le_bytes()
                } else {
                    unit.to_be_bytes()
                });
            }
            let decoded = decode(&bytes);
            assert!(!decoded.binary, "{label} has NUL bytes but is text");
            assert_eq!(decoded.label, label);
            assert_eq!(decoded.text, text);
            let owned = decode_owned(bytes.clone(), label);
            assert_eq!(owned, text, "{label} editing must not begin with U+FEFF");
            assert_eq!(&encode(&owned, label)[..2], mark);
        }
    }
}
