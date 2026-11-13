//! The streaming reader against the one-shot decoder: same text, same hash, whatever the chunks.

// The test module hangs off `app::load_stream`, not off `app`, so its parent is the stream itself.
use super::Stream;
use crate::app::text_util::Hasher;

/// What the one-shot path ends with: the text the model would hold.
fn one_shot(bytes: &[u8], label: &str) -> String {
    crate::encoding::normalise_endings(crate::encoding::decode_owned(bytes.to_vec(), label))
}

/// What the stream ends with, fed `piece` bytes at a time.
fn streamed(bytes: &[u8], label: &str, piece: usize) -> (String, u64, usize) {
    let mut stream = Stream::new(label);
    for chunk in bytes.chunks(piece) {
        stream.feed(chunk);
    }
    let (rope, hash, len) = stream.finish();
    let text = rope.to_string();
    (text, hash, len)
}

fn hash_of(text: &str) -> u64 {
    let mut hasher = Hasher::new();
    hasher.feed(text.as_bytes());
    hasher.finish()
}

/// Every split of `text` must agree with the whole-file read: the corpus below cuts every
/// multi-byte character and every `\r\n` in a different place for each piece size.
#[test]
fn a_streamed_file_reads_the_same_as_a_whole_one() {
    let mut bytes = Vec::new();
    for index in 0..40 {
        bytes.extend_from_slice(format!("line {index} 中文😊 tail\r\n").as_bytes());
    }
    bytes.extend_from_slice("no ending at all".as_bytes());
    for piece in [1, 2, 3, 5, 7, 8, 16, 64, 4096] {
        let (text, hash, len) = streamed(&bytes, "UTF-8", piece);
        let expected = one_shot(&bytes, "UTF-8");
        assert_eq!(text, expected, "piece {piece}");
        assert_eq!(hash, hash_of(&expected), "piece {piece}");
        assert_eq!(len, expected.len(), "piece {piece}");
    }
}

#[test]
fn a_byte_order_mark_goes_away_the_way_the_one_shot_path_removes_it() {
    let mut bytes = vec![0xEF, 0xBB, 0xBF];
    bytes.extend_from_slice("中文\r\nsecond\r\n".as_bytes());
    for piece in [1, 2, 3, 6, 1024] {
        let (text, hash, len) = streamed(&bytes, "UTF-8 BOM", piece);
        let expected = one_shot(&bytes, "UTF-8 BOM");
        assert_eq!(text, expected, "piece {piece}");
        assert_eq!(hash, hash_of(&expected));
        assert_eq!(len, expected.len());
    }
}

#[test]
fn the_other_encodings_stream_the_same_text() {
    let text = "第一行\r\nsecond 中文\r\n";
    let (gbk, _, _) = encoding_rs::GB18030.encode(text);
    let (utf16le, _, _) = encoding_rs::UTF_16LE.encode(text);
    let (utf16be, _, _) = encoding_rs::UTF_16BE.encode(text);
    for (bytes, label) in
        [(gbk.as_ref(), "GBK"), (utf16le.as_ref(), "UTF-16 LE"), (utf16be.as_ref(), "UTF-16 BE")]
    {
        for piece in [1, 2, 3, 5, 1024] {
            let (streamed_text, hash, len) = streamed(bytes, label, piece);
            let expected = one_shot(bytes, label);
            assert_eq!(streamed_text, expected, "{label} piece {piece}");
            assert_eq!(hash, hash_of(&expected), "{label} piece {piece}");
            assert_eq!(len, expected.len(), "{label} piece {piece}");
        }
    }
}

#[test]
fn a_chunk_boundary_inside_a_crlf_still_makes_one_ending() {
    let mut stream = Stream::new("UTF-8");
    // Cut between the `\r` and the `\n` on purpose.
    stream.feed(b"one\r");
    stream.feed(b"\ntwo\r");
    stream.feed(b"\n");
    let (rope, _, len) = stream.finish();
    assert_eq!(rope.to_string(), "one\ntwo\n");
    assert_eq!(len, 8);
}
