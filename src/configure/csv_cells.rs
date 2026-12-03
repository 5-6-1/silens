//! Finding and writing one CSV field in the source text.
//!
//! The table is drawn from a parsed copy, so a commit has to travel back to the bytes the cell
//! came from. `field_span` walks the source with the same quoting rules as the parser, and
//! `encode_field` quotes a value only when the delimiter, a quote or a line break demands it —
//! so a plain cell is written back as the same plain text it was read from.

/// The byte range of one field, quotes included, or `None` when the table has no such cell.
///
/// `row` and `column` are the table's, where row 0 is the header. A quoted field may hold the
/// delimiter and line breaks, which is why this walks the bytes instead of splitting lines.
pub(crate) fn field_span(
    input: &str, row: usize, column: usize, delimiter: u8,
) -> Option<std::ops::Range<usize>> {
    let bytes = input.as_bytes();
    let mut index = 0usize;
    let mut at_row = 0usize;
    let mut at_column = 0usize;
    let mut start = 0usize;
    let mut quoted = false;
    while index < bytes.len() {
        let byte = bytes[index];
        if quoted {
            if byte == b'"' {
                if bytes.get(index + 1) == Some(&b'"') {
                    index += 2;
                    continue;
                }
                quoted = false;
            }
            index += 1;
            continue;
        }
        if byte == b'"' && index == start {
            quoted = true;
            index += 1;
            continue;
        }
        if byte == delimiter {
            if at_row == row && at_column == column {
                return Some(start..index);
            }
            at_column += 1;
            index += 1;
            start = index;
            continue;
        }
        if byte == b'\n' || byte == b'\r' {
            if at_row == row && at_column == column {
                return Some(start..index);
            }
            if at_row == row {
                // The cell asked for is past the end of its own line.
                return None;
            }
            at_row += 1;
            at_column = 0;
            if byte == b'\r' && bytes.get(index + 1) == Some(&b'\n') {
                index += 2;
            } else {
                index += 1;
            }
            start = index;
            continue;
        }
        index += 1;
    }
    (at_row == row && at_column == column).then_some(start..bytes.len())
}

/// A field's bytes, quoted exactly when the value would otherwise not read back unchanged.
pub(crate) fn encode_field(value: &str, delimiter: u8) -> String {
    let needs_quotes = value
        .bytes()
        .any(|byte| byte == delimiter || byte == b'"' || byte == b'\n' || byte == b'\r');
    if !needs_quotes {
        return value.to_owned();
    }
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for character in value.chars() {
        if character == '"' {
            out.push('"');
        }
        out.push(character);
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_cell_is_its_own_bytes() {
        let text = "name,note\nalice,hi\n";
        let span = field_span(text, 1, 1, b',').expect("the second cell of the first data row");
        assert_eq!(&text[span], "hi");
    }

    #[test]
    fn a_quoted_cell_includes_its_quotes() {
        let text = "a,\"b,c\"\n1,2\n";
        let span = field_span(text, 0, 1, b',').expect("the header's second cell");
        assert_eq!(&text[span], "\"b,c\"");
        assert_eq!(encode_field("b,c", b','), "\"b,c\"");
    }

    #[test]
    fn a_quoted_cell_may_hold_a_line_break() {
        let text = "a,\"two\nlines\"\nx,y\n";
        let span = field_span(text, 0, 1, b',').expect("the cell spans a line break");
        assert_eq!(&text[span], "\"two\nlines\"");
        // The row after it is still row 1, not row 2.
        let next = field_span(text, 1, 0, b',').expect("the row below the quoted one");
        assert_eq!(&text[next], "x");
    }

    #[test]
    fn the_last_cell_of_the_last_line_needs_no_newline() {
        let text = "a,b\n1,2";
        let span = field_span(text, 1, 1, b',').expect("a last cell with no trailing newline");
        assert_eq!(&text[span], "2");
        assert!(field_span(text, 2, 0, b',').is_none(), "there is no third row");
        assert!(field_span(text, 1, 2, b',').is_none(), "nor a third column");
    }

    #[test]
    fn a_value_is_quoted_only_when_it_has_to_be() {
        assert_eq!(encode_field("plain", b','), "plain");
        assert_eq!(encode_field("a,b", b','), "\"a,b\"");
        assert_eq!(encode_field("say \"hi\"", b','), "\"say \"\"hi\"\"\"");
        assert_eq!(encode_field("tab\there", b','), "tab\there");
        assert_eq!(encode_field("a,b", b'\t'), "a,b");
    }

    #[test]
    fn a_written_value_reads_back_the_same() {
        let mut line = String::from("a,b\n1,2\n");
        let span = field_span(&line, 1, 1, b',').expect("the last cell");
        line.replace_range(span, &encode_field("x,\"y\"", b','));
        assert_eq!(line, "a,b\n1,\"x,\"\"y\"\"\"\n");
        let mut reader = csv::ReaderBuilder::new()
            .has_headers(false)
            .delimiter(b',')
            .from_reader(line.as_bytes());
        let rows: Vec<Vec<String>> = reader
            .records()
            .filter_map(Result::ok)
            .map(|record| record.iter().map(str::to_owned).collect())
            .collect();
        assert_eq!(rows[1][1], "x,\"y\"", "the value comes back unchanged");
    }
}
