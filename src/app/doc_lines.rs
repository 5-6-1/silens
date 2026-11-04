//! Line and search arithmetic over a plain string.
//!
//! Both text backends share this: a `Whole` document calls it directly, a `Roped` one uses
//! ropey's own index instead. Everything counts **characters**, never bytes, because an
//! earlier version mixed the two and panicked on the first Chinese character.

/// Line and column of a character index, both zero based.
pub(crate) fn line_col(text: &str, index: usize) -> (usize, usize) {
    let mut line = 0;
    let mut line_start = 0;
    for (count, character) in text.chars().enumerate() {
        if count >= index {
            break;
        }
        if character == '\n' {
            line += 1;
            line_start = count + 1;
        }
    }
    (line, index.saturating_sub(line_start))
}

/// Character index of a line start plus `column`, clamped to the line.
pub(crate) fn index_of(text: &str, line: usize, column: usize) -> usize {
    let total = text.chars().count();
    let mut current = 0;
    let mut line_start = 0;
    for (count, character) in text.chars().enumerate() {
        if current == line {
            break;
        }
        if character == '\n' {
            current += 1;
            line_start = count + 1;
        }
    }
    if current != line {
        return total;
    }
    let line_end = text
        .chars()
        .skip(line_start)
        .position(|character| character == '\n')
        .map_or(total, |offset| line_start + offset);
    (line_start + column).min(line_end)
}

/// The run of word characters around `index`, as a character range.
///
/// Double-clicking selects this: an identifier for code, a phrase for CJK. Punctuation and
/// spaces split, which is what every editor does.
pub(crate) fn word_at(text: &str, index: usize) -> Option<(usize, usize)> {
    let chars: Vec<char> = text.chars().collect();
    if chars.is_empty() {
        return None;
    }
    let index = index.min(chars.len() - 1);
    let is_word = |character: char| character.is_alphanumeric() || character == '_';
    if !is_word(chars[index]) {
        return None;
    }
    let mut from = index;
    while from > 0 && is_word(chars[from - 1]) {
        from -= 1;
    }
    let mut to = index;
    while to < chars.len() && is_word(chars[to]) {
        to += 1;
    }
    (to > from).then_some((from, to))
}

/// Byte ranges of every occurrence of `needle`, honouring the case flag.
pub(crate) fn find_all(text: &str, needle: &str, case: bool, limit: usize) -> Vec<(usize, usize)> {
    if needle.is_empty() {
        return Vec::new();
    }
    let haystack = if case { text.to_owned() } else { text.to_lowercase() };
    let needle = if case { needle.to_owned() } else { needle.to_lowercase() };
    find_iter(&haystack, &needle, limit)
}

/// Byte ranges of `needle` in a haystack that is already normalised.
pub(crate) fn find_iter(haystack: &str, needle: &str, limit: usize) -> Vec<(usize, usize)> {
    let mut hits = Vec::new();
    if needle.is_empty() {
        return hits;
    }
    let mut from = 0;
    while let Some(offset) = haystack[from..].find(needle) {
        let start = from + offset;
        hits.push((start, start + needle.len()));
        if hits.len() >= limit {
            break;
        }
        // Step one character, not one byte: `+ 1` lands inside a multi-byte character.
        from = start + haystack[start..].chars().next().map_or(1, char::len_utf8);
    }
    hits
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_is_the_run_around_the_index() {
        let text = "let value = 42;";
        assert_eq!(word_at(text, 5), Some((4, 9)), "the identifier");
        assert_eq!(word_at(text, 0), Some((0, 3)));
        assert_eq!(word_at(text, 12), Some((12, 14)), "the digits");
        assert_eq!(word_at(text, 11), None, "a space selects nothing");
    }

    #[test]
    fn spaces_select_nothing_but_punctuation_splits() {
        assert_eq!(word_at("a b", 1), None);
        assert_eq!(word_at("", 0), None);
        assert_eq!(word_at("42;", 2), None, "punctuation is not a word");
    }

    #[test]
    fn a_chinese_phrase_is_one_word() {
        let text = "前面 中文词组 后面";
        let index = text.chars().position(|character| character == '文').expect("found");
        let (from, to) = word_at(text, index).expect("a word");
        assert_eq!((from, to), (3, 7), "the run between the spaces");
    }

    #[test]
    fn line_geometry_is_character_based_over_chinese_text() {
        let text = "第 1 行：中文内容\n第 2 行：更多中文\n第三行";
        for line in 0..3 {
            let index = index_of(text, line, 0);
            assert_eq!(line_col(text, index), (line, 0), "line {line}");
        }
        let second = index_of(text, 1, 99);
        assert_eq!(line_col(text, second), (1, 10), "clamped to the end of the second line");
        let last = text.chars().count();
        assert_eq!(index_of(text, 99, 0), last, "a line past the end lands on the last character");
    }

    #[test]
    fn appending_a_line_keeps_the_caret_inside_the_text() {
        let mut text = String::from("第 1 行 line 1\n");
        let caret = index_of(&text, 1, 0);
        assert_eq!(caret, text.chars().count());
        text.push_str("    \nindented");
        assert!(index_of(&text, 1, 4) <= text.chars().count());
    }

    #[test]
    fn find_all_respects_case_and_finds_every_hit() {
        let text = "Alpha alpha ALPHA";
        assert_eq!(find_all(text, "alpha", true, 100).len(), 1);
        assert_eq!(find_all(text, "alpha", false, 100).len(), 3);
        assert_eq!(find_all(text, "", false, 100).len(), 0);
    }

    #[test]
    fn searching_chinese_text_never_splits_a_character() {
        let text = "中文中文中文";
        let hits = find_all(text, "中文", false, 100);
        assert_eq!(hits.len(), 3, "overlapping starts are found");
        assert_eq!(hits[0], (0, 6));
        assert_eq!(hits[1], (6, 12));
    }

    #[test]
    fn the_result_set_stops_at_the_limit() {
        let text = "a a a a a a a a";
        assert_eq!(find_all(text, "a", true, 3).len(), 3);
    }
}
