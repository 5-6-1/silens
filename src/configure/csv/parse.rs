//! The parse: delimiter-separated text to rows of cells, plus the fingerprint that says whether
//! the rows already held are still the ones this text describes.

/// A cheap version stamp for the parsed text.
///
/// FNV-1a over the bytes: one pass, no allocation, and any edit moves it — so the parse
/// cache cannot serve a stale table.
pub(super) fn fingerprint(text: &str) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in text.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// Parse with the `csv` crate: it handles quotes, escaped quotes, embedded
/// newlines and CRLF, which is exactly the part that is easy to get wrong.
pub(super) fn parse(input: &str, delimiter: u8) -> Vec<Vec<String>> {
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .delimiter(delimiter)
        .from_reader(input.as_bytes());
    reader
        .records()
        .filter_map(Result::ok)
        .map(|record| record.iter().map(str::to_owned).collect())
        .collect()
}
