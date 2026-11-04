//! Line geometry over a plain string: line count, a line's text, and the mapping
//! between a character index and a (line, column) pair.

/// How many lines the buffer has; a trailing newline ends a line.
pub(crate) fn line_count(text: &str) -> usize {
    text.bytes().filter(|byte| *byte == b'\n').count() + 1
}

/// Line `index` without its break, for drawing.
pub(crate) fn line_text(text: &str, index: usize) -> &str {
    let mut line = 0;
    let mut start = 0;
    for (offset, character) in text.char_indices() {
        if character == '\n' {
            if line == index {
                return text[start..offset].trim_end_matches('\r');
            }
            line += 1;
            start = offset + 1;
        }
    }
    if line == index { &text[start..] } else { "" }
}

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

/// Character index of a line start, plus `column`, clamped to the line.
///
/// Everything here counts characters: an earlier version mixed a character index into byte
/// slicing and panicked on the first Chinese character after pressing Enter.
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

/// The run of non-space characters around `index`, as a character range.
///
/// Double-clicking selects this: a word for code, a phrase without spaces for CJK.
pub(crate) fn word_at(text: &str, index: usize) -> Option<(usize, usize)> {
    let chars: Vec<char> = text.chars().collect();
    if chars.is_empty() {
        return None;
    }
    let index = index.min(chars.len() - 1);
    // Letters, digits, underscore and CJK group together; punctuation and spaces split.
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
    fn spaces_select_nothing() {
        assert_eq!(word_at("a b", 1), None);
        assert_eq!(word_at("", 0), None);
    }

    #[test]
    fn a_chinese_phrase_is_one_word() {
        let text = "前面 中文词组 后面";
        let index = text.chars().position(|c| c == '文').expect("found");
        let (from, to) = word_at(text, index).expect("a word");
        assert_eq!((from, to), (3, 7), "the run between the spaces");
    }

    #[test]
    fn line_geometry_is_character_based_over_chinese_text() {
        let text = "第 1 行：中文内容\n第 2 行：更多中文\n第三行";
        // Round trip: every line start maps to column 0 of that line.
        for line in 0..3 {
            let index = index_of(text, line, 0);
            assert_eq!(line_col(text, index), (line, 0), "line {line}");
        }
        // A column past the line end clamps to the line end, never panics.
        let second = index_of(text, 1, 99);
        assert_eq!(line_col(text, second), (1, 10), "clamped to the end of the second line");
        // A line past the end lands on the last character.
        let last = text.chars().count();
        assert_eq!(index_of(text, 99, 0), last);
    }

    #[test]
    fn appending_a_line_keeps_the_caret_inside_the_text() {
        let mut text = String::from("第 1 行 line 1\n");
        let caret = index_of(&text, 1, 0);
        assert_eq!(caret, text.chars().count());
        text.push_str("    \nindented");
        assert!(index_of(&text, 1, 4) <= text.chars().count());
    }
}
