//! Reading a whole file into the model without ever holding it twice.
//!
//! The old path read every byte into a `Vec`, decoded all of it into one `String`, and only then
//! had the buffer copy that string into its rope — on a gigabyte file three copies of the text
//! lived at once, and the copy into the rope alone measured 1552 ms. This streams instead: 4 MB
//! in, decoded, normalised, pushed into the rope, hashed, dropped.

use super::text_util::Hasher;

/// One file's worth of streaming: bytes in, rope and hash out.
pub(crate) struct Stream {
    decoder: encoding_rs::Decoder,
    /// Bytes the decoder has not consumed yet: it stops at an incomplete character.
    pending: Vec<u8>,
    /// Decoded text and its normalised form, kept between chunks: allocating a few megabytes per
    /// chunk was most of what a gigabyte cost.
    decoded: String,
    normalised: String,
    /// A `\r` that ended the last chunk; the `\n` that may pair with it is still to come.
    held_cr: bool,
    rope: text::Rope,
    hasher: Hasher,
    len: usize,
}

impl Stream {
    /// A stream for a file whose encoding the mapping already named.
    pub(crate) fn new(encoding: &str) -> Self {
        Self {
            decoder: decoder_for(encoding).new_decoder(),
            pending: Vec::new(),
            decoded: String::new(),
            normalised: String::new(),
            held_cr: false,
            rope: text::Rope::new(),
            hasher: Hasher::new(),
            len: 0,
        }
    }

    /// Take one chunk of the file.
    pub(crate) fn feed(&mut self, bytes: &[u8]) {
        self.pending.extend_from_slice(bytes);
        // `decode_to_string` writes into spare capacity: an empty `String` answers `OutputFull`
        // having read nothing, so the buffer is reserved up front (a UTF-16 pair becomes a
        // three-byte character, so the worst case is one and a half times the input).
        let mut decoded = std::mem::take(&mut self.decoded);
        decoded.clear();
        decoded.reserve(self.pending.len() * 2 + 16);
        let (_, read, _) = self.decoder.decode_to_string(&self.pending, &mut decoded, false);
        self.decoded = decoded;
        self.pending.drain(..read);
        let text = std::mem::take(&mut self.decoded);
        self.write(&text, false);
        self.decoded = text;
    }

    /// Everything is in: flush the decoder and the held `\r`, then answer rope, hash and length.
    pub(crate) fn finish(mut self) -> (text::Rope, u64, usize) {
        let mut decoded = std::mem::take(&mut self.decoded);
        decoded.clear();
        decoded.reserve(self.pending.len() * 2 + 16);
        let (_, read, _) = self.decoder.decode_to_string(&self.pending, &mut decoded, true);
        if read != self.pending.len() {
            // A file that ends mid-character can only be decoded lossily, and the one-shot path
            // would have replaced it too; `decode_to_string` already did that with `last = true`.
            crate::timing("load stream: the file ends mid-character");
        }
        self.pending.clear();
        self.write(&decoded, true);
        (self.rope, self.hasher.finish(), self.len)
    }

    /// Normalise the endings, then push and hash. `last` says no more text follows, so a trailing
    /// `\r` is a line ending of its own.
    fn write(&mut self, text: &str, last: bool) {
        if text.is_empty() && !(last && self.held_cr) {
            return;
        }
        let mut body = std::mem::take(&mut self.normalised);
        body.clear();
        body.reserve(text.len() + 1);
        if self.held_cr {
            body.push('\r');
            self.held_cr = false;
        }
        body.push_str(text);
        // Hold a trailing `\r` back: the next chunk may start with the `\n` that pairs with it.
        if !last && body.ends_with('\r') {
            body.pop();
            self.held_cr = true;
        }
        if body.contains('\r') {
            body = crate::encoding::normalise_endings(body);
        }
        if !body.is_empty() {
            self.hasher.feed(body.as_bytes());
            self.len += body.len();
            self.rope.push(&body);
        }
        self.normalised = body;
    }
}

/// The encoder the one-shot path would have used, as a streaming decoder.
fn decoder_for(label: &str) -> &'static encoding_rs::Encoding {
    match label {
        "UTF-16 LE" => encoding_rs::UTF_16LE,
        "UTF-16 BE" => encoding_rs::UTF_16BE,
        // `decode` reads GBK with the GB18030 table because it maps every byte pair.
        "GBK" => encoding_rs::GB18030,
        // "UTF-8", "UTF-8 BOM" and the lossy label all ask the same decoder; it removes a BOM
        // because that is what `decode` did with the label it reported.
        _ => encoding_rs::UTF_8,
    }
}

#[cfg(test)]
#[path = "load_stream_tests.rs"]
mod load_stream_tests;
