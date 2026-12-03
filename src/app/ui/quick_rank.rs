//! Ranking for the quick-open palette.
//!
//! A name is what the reader is looking for, so a hit inside the file name always wins; the
//! folder above it only counts when the query was typed as a path.

/// Cheap subsequence score for the quick-open palette: 0 is a perfect match,
/// higher is worse. `None` means the query does not fit the path at all.
pub(super) fn rank(query: &str, path: &std::path::Path) -> Option<u32> {
    if query.is_empty() {
        return Some(0);
    }
    let name = path
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().to_ascii_lowercase());
    let needle = query.to_ascii_lowercase();
    // A name hit always beats a directory-only hit.
    let mut position = 0usize;
    let mut score = 0u32;
    let mut previous_hit = None;
    for character in name.chars() {
        if let Some(next) = needle[position..].chars().next()
            && next == character
        {
            score += match previous_hit {
                Some(last) if last + 1 == position => 0,
                _ => 4,
            };
            previous_hit = Some(position);
            position += character.len_utf8();
            if position >= needle.len() {
                return Some(score + name.len() as u32);
            }
        }
    }
    // The directory is a weaker hit, and only for something typed as a path. Matching the whole
    // path let a query like 「rs」 list every file under `C:\Users` even when its name held
    // neither letter, which buried the real hits.
    if !query.contains(['/', '\\']) {
        return None;
    }
    let haystack = path.to_string_lossy().to_ascii_lowercase();
    haystack.contains(&needle).then_some(score + 1000 + haystack.len() as u32)
}
