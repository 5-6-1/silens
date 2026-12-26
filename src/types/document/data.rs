use std::io;

use crate::types::kind::Kind;

use super::source::Source;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ty {
    Suffix(String),
    Dir,
    Text,
    Container,
    Binary,
    Unknown,
}

impl From<String> for Ty {
    fn from(ty: String) -> Self {
        Ty::Suffix(ty)
    }
}

impl From<Kind> for Ty {
    fn from(kind: Kind) -> Self {
        match kind {
            Kind::Text => Ty::Text,
            Kind::Container => Ty::Container,
            Kind::Binary => Ty::Binary,
            Kind::Unknown => Ty::Unknown,
        }
    }
}

#[derive(Clone, Debug)]
pub enum Data {
    Text(TextData),
    Container(ContainerData),
    Binary(BinaryData),
    Unknown(UnknownData),
}

impl Data {
    pub fn kind(&self) -> Kind {
        match self {
            Data::Text(_) => Kind::Text,
            Data::Container(_) => Kind::Container,
            Data::Binary(_) => Kind::Binary,
            Data::Unknown(_) => Kind::Unknown,
        }
    }
}

impl From<Data> for Kind {
    fn from(data: Data) -> Self {
        data.kind()
    }
}

impl From<Kind> for Data {
    fn from(data: Kind) -> Self {
        match data {
            Kind::Text => Data::Text(Default::default()),
            Kind::Container => Data::Container(Default::default()),
            Kind::Binary => Data::Binary(Default::default()),
            Kind::Unknown => Data::Unknown(Default::default()),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct TextData {
    pub text: String,
    pub line_starts: Vec<usize>,
    /// Source byte offset of the beginning of this window.
    pub offset: u64,
    /// How many source bytes were read for this window.
    pub loaded_size: u64,
    pub eof: bool,
    /// Encoding that produced `text`, for the status bar.
    pub encoding: &'static str,
    /// Whether the source uses CRLF line endings.
    pub crlf: bool,
}

impl TextData {
    /// Load a window starting at `offset`; only that window is kept in memory.
    pub fn ensure_window(
        &mut self, source: &Source, offset: u64, max_len: usize,
    ) -> io::Result<()> {
        self.ensure_window_as(source, offset, max_len, None)
    }

    /// The same load, with the encoding named instead of detected.
    ///
    /// A reader who says "this is GBK" is overruling a guess, not asking for a second detector:
    /// the bytes are read again and decoded with the name given, and the name is kept so the
    /// next save writes the file back the way they asked.
    pub fn ensure_window_as(
        &mut self, source: &Source, offset: u64, max_len: usize, forced: Option<&'static str>,
    ) -> io::Result<()> {
        let bytes = source.read_range(offset, max_len)?;

        let (text, encoding, consumed) = match forced {
            Some(label) => {
                let text = decode_with(&bytes, label);
                (text, label, bytes.len())
            }
            None => decode(&bytes),
        };
        let eof = offset.saturating_add(consumed as u64) >= source.len()?;
        // Decide from the decoded text: a UTF-16 CRLF is `0D 00 0A 00` (LE) or `00 0D 00 0A` (BE),
        // never the adjacent UTF-8 bytes this used to search for. The model normalises to LF, so
        // this flag is what lets Save restore the file's own endings.
        self.crlf = text.contains("\r\n");
        self.text = text;
        self.encoding = encoding;
        self.offset = offset;
        self.loaded_size = consumed as u64;
        self.eof = eof;
        self.rebuild_line_starts();

        Ok(())
    }

    pub fn line_count(&self) -> usize {
        self.line_starts.len()
    }

    pub fn line(&self, index: usize) -> Option<&str> {
        let start = *self.line_starts.get(index)?;
        let end = self.line_starts.get(index + 1).copied().unwrap_or(self.text.len());
        let mut line = &self.text[start..end];
        if let Some(stripped) = line.strip_suffix('\n') {
            line = stripped;
        }
        if let Some(stripped) = line.strip_suffix('\r') {
            line = stripped;
        }
        Some(line)
    }

    fn rebuild_line_starts(&mut self) {
        self.line_starts.clear();
        self.line_starts.push(0);
        for (index, byte) in self.text.bytes().enumerate() {
            if byte == b'\n' {
                self.line_starts.push(index + 1);
            }
        }
    }

    /// Re-index lines after the buffer was edited in place.
    pub fn rebuild_lines(&mut self) {
        self.rebuild_line_starts();
        self.loaded_size = self.text.len() as u64;
    }

    /// Read the next window of the file and append it.
    ///
    /// The chunk is trimmed to a character boundary in the document's own
    /// encoding, so the concatenated buffer never contains a broken character.
    /// Returns `true` when more bytes were appended.
    pub fn extend(&mut self, source: &Source, max_len: usize) -> io::Result<bool> {
        if self.eof {
            return Ok(false);
        }
        let next = self.offset + self.loaded_size;
        let bytes = source.read_range(next, max_len)?;
        if bytes.is_empty() {
            self.eof = true;
            return Ok(false);
        }
        let bytes = trim_incomplete(&bytes, self.encoding);
        if bytes.is_empty() {
            // A boundary that cannot advance: stop rather than spin.
            self.eof = true;
            return Ok(false);
        }
        self.text.push_str(&decode_with(bytes, self.encoding));
        self.loaded_size += bytes.len() as u64;
        self.eof = next + bytes.len() as u64 >= source.len()?;
        self.rebuild_line_starts();
        Ok(true)
    }
}

#[derive(Clone, Debug, Default)]
pub struct ContainerData {
    pub members: Vec<Member>,
    pub loaded: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    pub name: String,
    pub is_dir: bool,
    pub size: u64,
    pub compressed_size: Option<u64>,
}

#[derive(Clone, Debug, Default)]
pub struct BinaryData {
    pub head: Vec<u8>,
}

#[derive(Clone, Debug, Default)]
pub struct UnknownData {
    pub head: Vec<u8>,
}

/// Decode bytes that are known to belong to `encoding`.
///
/// Kept as a thin name so this file reads as window code; the rules live in `crate::encoding`.
fn decode_with(bytes: &[u8], encoding: &'static str) -> String {
    crate::encoding::decode_with(bytes, encoding)
}

/// Trim a chunk so it ends on a character boundary for the given encoding.
fn trim_incomplete<'a>(bytes: &'a [u8], encoding: &'static str) -> &'a [u8] {
    match encoding {
        "UTF-16 LE" | "UTF-16 BE" => &bytes[..bytes.len() & !1],
        "GBK" => {
            // A trailing lead byte (0x81..=0xFE) would start a two-byte char.
            match bytes.last() {
                Some(byte) if (0x81..=0xFE).contains(byte) => &bytes[..bytes.len() - 1],
                _ => bytes,
            }
        }
        _ => {
            for back in 0..=3.min(bytes.len()) {
                let cut = bytes.len() - back;
                if std::str::from_utf8(&bytes[..cut]).is_ok() {
                    return &bytes[..cut];
                }
            }
            bytes
        }
    }
}

/// Decode a window of bytes, reporting the encoding and how many bytes were actually
/// consumed (a window may end mid-character).
///
/// The decoding rules — BOM, UTF-8, UTF-16, GBK, binary — live in `crate::encoding`, because a
/// second copy of them is how the window and the editable model labelled one file differently.
/// What stays here is the window's own problem: a cut in the middle of a character.
fn decode(bytes: &[u8]) -> (String, &'static str, usize) {
    let decoded = crate::encoding::decode(bytes);
    if decoded.binary {
        return (String::new(), decoded.label, 0);
    }
    // A window that ends inside a multi-byte character is not a lossy file: trim the tail and
    // report how much was consumed, so the next window starts on a boundary.
    if decoded.label == "UTF-8" {
        for back in 0..=3.min(bytes.len()) {
            let cut = bytes.len() - back;
            if std::str::from_utf8(&bytes[..cut]).is_ok() {
                let text = String::from_utf8_lossy(&bytes[..cut]).into_owned();
                return (text, decoded.label, cut);
            }
        }
    }
    (decoded.text, decoded.label, bytes.len())
}
#[cfg(test)]
mod window_label_tests {
    use super::decode;

    /// Every fixture, as bytes: what a file looks like on disk.
    fn fixtures() -> Vec<(&'static str, Vec<u8>)> {
        let mut bom = vec![0xEF, 0xBB, 0xBF];
        bom.extend_from_slice("中文".as_bytes());
        let mut utf16 = vec![0xFF, 0xFE];
        for unit in "hi".encode_utf16() {
            utf16.extend_from_slice(&unit.to_le_bytes());
        }
        vec![
            ("utf8", "中文 and ASCII".as_bytes().to_vec()),
            ("bom", bom),
            ("gbk", vec![0xD6, 0xD0, 0xCE, 0xC4, 0xB2, 0xE2, 0xCA, 0xD4]),
            ("utf16", utf16),
            ("binary", vec![0u8; 4096]),
        ]
    }

    #[test]
    fn a_window_and_the_model_agree_on_the_label_of_one_file() {
        // Two decoders named one file differently, and the status bar told the reader one
        // answer while the editor used another.
        for (name, bytes) in fixtures() {
            let model = crate::encoding::decode(&bytes);
            let (_, label, _) = decode(&bytes);
            assert_eq!(label, model.label, "{name}: window and model disagree");
        }
    }
}
