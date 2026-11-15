//! Small pure helpers: char/byte conversion, bracket matching, caret maths, and
//! the file-type colours.

/// How many digits the gutter must hold, from the file size alone. Both the editor
/// and the rope viewer use this, so the text starts at the same x in both modes.
///
/// The tightest possible line is one byte plus its newline, so `size / 2` is an
/// upper bound on the line count; it is capped so a huge file does not push the text
/// off the window.
pub(crate) fn gutter_digits(lines: usize) -> f32 {
    // Three digits is what a short file needs; wider files get exactly what they
    // show, so no blank column is reserved for rows that do not exist.
    let digits = lines.max(9).ilog10() + 1;
    digits.clamp(2, 9) as f32
}
/// Byte offset of a character index.
///
/// egui's `CCursor` counts characters; every buffer operation here works on bytes.
/// Byte offsets of the bracket around `caret` and its matching partner.
///
/// Only `()[]{}` are considered, and only within 4000 bytes, which keeps a
/// keystroke in a huge file cheap.
pub(crate) fn bracket_pair(text: &str, caret: usize) -> Option<(usize, usize)> {
    let bytes = text.as_bytes();
    let open = |byte: u8| matches!(byte, b'(' | b'[' | b'{');
    let close = |byte: u8| matches!(byte, b')' | b']' | b'}');
    let partner = |byte: u8| match byte {
        b'(' => b')',
        b'[' => b']',
        b'{' => b'}',
        b')' => b'(',
        b']' => b'[',
        b'}' => b'{',
        _ => 0,
    };

    // Prefer the character right before the caret, like VSCode does after typing.
    let mut position = None;
    for index in [caret.saturating_sub(1), caret] {
        if index < bytes.len() && (open(bytes[index]) || close(bytes[index])) {
            position = Some(index);
            break;
        }
    }
    let position = position?;
    let target = partner(bytes[position]);
    let forward = open(bytes[position]);
    let mut depth = 0i32;
    let limit = 4000.min(bytes.len());

    let mut step = 0usize;
    while step < limit {
        let index = if forward { position + step } else { position.checked_sub(step)? };
        if index >= bytes.len() {
            return None;
        }
        if bytes[index] == bytes[position] {
            depth += 1;
        } else if bytes[index] == target {
            depth -= 1;
            if depth == 0 {
                return Some(if forward { (position, index) } else { (index, position) });
            }
        }
        step += 1;
    }
    None
}

/// Stable hash of a buffer, used to tell an edited buffer from one restored to
/// its original state (undo back to the file as loaded).
pub(crate) fn text_hash(text: &str) -> u64 {
    hash_chunks(std::iter::once(text))
}

/// A 64-bit FNV-1a over the bytes of `chunks`, without ever building the whole string.
///
/// `Doc::text()` allocates the document and `DefaultHasher` is SipHash, so checking a 150 MB
/// buffer cost about half a second — which is what an undo felt like. Hashing the rope's chunks
/// walks the same bytes without the copy, and the answer is only ever compared with another
/// answer from this function.
pub(crate) fn hash_chunks<'a>(chunks: impl Iterator<Item = &'a str>) -> u64 {
    hash_chunks_reported(chunks, &super::job::Progress::new(0))
}

/// The same hash, telling `progress` how far it has read (every 64 chunks, by byte count).
pub(crate) fn hash_chunks_reported<'a>(
    chunks: impl Iterator<Item = &'a str>, progress: &super::job::Progress,
) -> u64 {
    let mut hasher = Hasher::new();
    let mut read = 0u64;
    for (index, chunk) in chunks.enumerate() {
        hasher.feed(chunk.as_bytes());
        read += chunk.len() as u64;
        if index % 64 == 0 {
            progress.report(read);
        }
    }
    hasher.finish()
}

/// A streaming hash: eight bytes at a time, with the leftover carried to the next `feed`.
///
/// The byte-at-a-time loop this replaced cost 826 ms on a 500 MB file — more than reading it.
/// Mixing a whole word per step is the same answer as long as the *stream* is the same, so the
/// partial word has to survive a chunk boundary: `chunks_exact` alone would make the hash depend
/// on where the rope splits the text, and a rope and a string would disagree about the same file.
pub(crate) struct Hasher {
    hash: u64,
    partial: [u8; 8],
    filled: usize,
}

impl Hasher {
    pub(crate) fn new() -> Self {
        Self { hash: 0xcbf2_9ce4_8422_2325, partial: [0; 8], filled: 0 }
    }

    pub(crate) fn feed(&mut self, mut bytes: &[u8]) {
        const PRIME: u64 = 0x0000_0100_0000_01b3;
        if self.filled > 0 {
            let want = 8 - self.filled;
            let take = want.min(bytes.len());
            self.partial[self.filled..self.filled + take].copy_from_slice(&bytes[..take]);
            self.filled += take;
            bytes = &bytes[take..];
            if self.filled < 8 {
                // Still a partial word: nothing more to mix until the next feed.
                return;
            }
            self.mix(u64::from_le_bytes(self.partial), PRIME);
            self.filled = 0;
        }
        let (words, tail) = bytes.as_chunks::<8>();
        for word in words {
            self.mix(u64::from_le_bytes(*word), PRIME);
        }
        if !tail.is_empty() {
            self.partial[..tail.len()].copy_from_slice(tail);
            self.filled = tail.len();
        }
    }

    fn mix(&mut self, word: u64, prime: u64) {
        self.hash ^= word;
        self.hash = self.hash.wrapping_mul(prime);
    }

    pub(crate) fn finish(self) -> u64 {
        const PRIME: u64 = 0x0000_0100_0000_01b3;
        if self.filled == 0 {
            return self.hash;
        }
        let mut hash = self.hash;
        for byte in &self.partial[..self.filled] {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(PRIME);
        }
        hash
    }
}

impl Default for Hasher {
    fn default() -> Self {
        Self::new()
    }
}

/// The colour a file's extension adds to its tab.
pub(crate) fn type_colour(extension: &str) -> egui::Color32 {
    match extension {
        "rs" => egui::Color32::from_rgb(0xDE, 0x78, 0x3D),
        "md" | "markdown" => egui::Color32::from_rgb(0x51, 0x9A, 0xB8),
        "html" | "htm" => egui::Color32::from_rgb(0xE4, 0x4D, 0x26),
        "json" => egui::Color32::from_rgb(0xC8, 0xA5, 0x2B),
        "csv" | "tsv" => egui::Color32::from_rgb(0x3E, 0x9C, 0x5A),
        "pdf" => egui::Color32::from_rgb(0xC4, 0x3B, 0x3B),
        "svg" | "png" => egui::Color32::from_rgb(0x9A, 0x6C, 0xB8),
        "toml" | "conf" | "ini" => egui::Color32::from_rgb(0x8A, 0x8A, 0x8A),
        _ => egui::Color32::from_rgb(0x9C, 0xA3, 0xAF),
    }
}

/// Height of one row at this font size. The editor and the rope viewer both use
/// this, so a page holds the same number of lines in both modes.
pub(crate) fn row_height(font_size: f32) -> f32 {
    (font_size * 1.5).max(1.0)
}

/// Width of the line-number gutter at this font size for a file of `bytes` bytes.
/// Shared for the same reason as [`row_height`]: the text must start at one x.
pub(crate) fn gutter_width(font_size: f32, lines: usize) -> f32 {
    6.0 + font_size * 0.62 * gutter_digits(lines)
}

/// How many characters of a row to shape, given the width the text may occupy.
///
/// The caller passes the viewport width *plus* the horizontal scroll, because text scrolled
/// into view has to be shaped too; measuring by the viewport alone left the right part of a
/// long row as blank paper.
pub(crate) fn row_char_budget(usable_width: f32, font_size: f32) -> usize {
    let advance = (font_size * 0.6).max(1.0);
    ((usable_width / advance).ceil() as usize + 8).max(64)
}

// The one geometry lives in its own file; these names stay here so callers keep one import.
pub(crate) use super::geometry::{Place, row_y, visible_rows};
