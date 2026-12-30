//! Adding and removing rows and columns of a GFM table from where the caret is.
//!
//! Everything works on the source text, one line at a time: a table is the run of lines around the
//! caret that carry pipes and contain an alignment row (`| --- |`), which is the only part of a
//! table Markdown requires to exist. Rewriting the whole run keeps every row the same width, so the
//! file stays readable and a later edit does not have to guess where a cell ended.
//!
//! Each command commits its one replacement through the document tool.

use crate::configure::markdown::{Doc, TextEdit};

/// A table the caret is in: the rows it spans and its cells, trimmed.
struct Table {
    first: usize,
    rows: Vec<Vec<String>>,
}

impl Table {
    fn last(&self) -> usize {
        self.first + self.rows.len() - 1
    }

    fn columns(&self) -> usize {
        self.rows.iter().map(Vec::len).max().unwrap_or(0)
    }
}

/// The table around `row`, when there is one there.
fn table_at(doc: &Doc, row: usize) -> Option<Table> {
    if row >= doc.line_count() || !is_row(&doc.line_text(row)) {
        return None;
    }
    let mut first = row;
    while first > 0 && is_row(&doc.line_text(first - 1)) {
        first -= 1;
    }
    let mut last = row;
    while last + 1 < doc.line_count() && is_row(&doc.line_text(last + 1)) {
        last += 1;
    }
    let rows: Vec<Vec<String>> = (first..=last).map(|index| cells(&doc.line_text(index))).collect();
    // A run of pipe-carrying lines without an alignment row is prose that happens to be aligned,
    // not a table; editing it would rewrite the reader's paragraphs.
    let aligned = rows.iter().any(|row| !row.is_empty() && row.iter().all(|cell| is_align(cell)));
    aligned.then_some(Table { first, rows })
}

/// A line that looks like part of a table.
fn is_row(line: &str) -> bool {
    let trimmed = line.trim();
    trimmed.starts_with('|') && trimmed.ends_with('|') && trimmed.len() >= 2
}

/// The cells of a row, without the outer pipes and with their padding removed.
fn cells(line: &str) -> Vec<String> {
    let trimmed = line.trim();
    let inner = trimmed.strip_prefix('|').unwrap_or(trimmed);
    let inner = inner.strip_suffix('|').unwrap_or(inner);
    inner.split('|').map(|cell| cell.trim().to_owned()).collect()
}

/// `---`, `:---`, `---:` or `:---:` — the alignment row's cell.
///
/// GFM asks for one dash or more (`:?-+:?`), not three: a table written `| :-- | :-: |` is a table,
/// and demanding three made those tables invisible to every command here.
fn is_align(cell: &str) -> bool {
    let cell = cell.trim();
    let cell = cell.strip_prefix(':').unwrap_or(cell);
    let cell = cell.strip_suffix(':').unwrap_or(cell);
    !cell.is_empty() && cell.chars().all(|ch| ch == '-')
}

/// One row as source text, padded so every column lines up with the widest cell in it.
fn render(rows: &[Vec<String>], widths: &[usize]) -> Vec<String> {
    rows.iter()
        .map(|row| {
            let mut line = String::from("|");
            for (index, width) in widths.iter().enumerate() {
                let cell = row.get(index).map(String::as_str).unwrap_or("");
                line.push(' ');
                line.push_str(cell);
                line.push_str(&" ".repeat(width.saturating_sub(cell.chars().count())));
                line.push_str(" |");
            }
            line
        })
        .collect()
}

/// The widest cell of each column.
fn widths(rows: &[Vec<String>]) -> Vec<usize> {
    let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
    (0..columns)
        .map(|index| {
            rows.iter()
                .filter_map(|row| row.get(index))
                .map(|cell| cell.chars().count())
                .max()
                .unwrap_or(0)
                .max(3)
        })
        .collect()
}

/// Replace the table's lines with `rows`, keeping the caret on the row it was on.
fn rewrite(doc: &mut Doc, table: &Table, rows: &[Vec<String>], keep: usize) -> bool {
    let start = doc.row_start(table.first);
    let end = doc.row_start(table.last()) + doc.line_bytes(table.last());
    // Whether the run ended with a break of its own: only then does the replacement need one.
    let had_break = end > start && doc.slice(end - 1, end) == "\n";
    let lines = render(rows, &widths(rows));
    let mut text = lines.join("\n");
    if had_break {
        text.push('\n');
    }
    if doc.commit_current(&[TextEdit::new(start, end, text)]).is_err() {
        return false;
    }
    let landed = table.first + keep.min(rows.len().saturating_sub(1));
    doc.move_caret(doc.index_of(landed, 0), false);
    true
}

/// Add a row (below the caret's) or remove the caret's row.
pub(crate) fn row(doc: &mut Doc, add: bool) -> bool {
    let caret = doc.caret();
    let (line, _) = doc.line_col(caret);
    let Some(table) = table_at(doc, line) else {
        return false;
    };
    let index = line - table.first;
    let mut rows = table.rows.clone();
    if add {
        let blank = vec![String::new(); table.columns()];
        rows.insert(index + 1, blank);
        rewrite(doc, &table, &rows, index + 1)
    } else {
        // The header and the alignment row are what make it a table; neither can go.
        let alignment = rows[index].iter().all(|cell| is_align(cell));
        if index == 0 || alignment || rows.len() <= 2 {
            return false;
        }
        rows.remove(index);
        rewrite(doc, &table, &rows, index.saturating_sub(1))
    }
}

/// Add a column (left of the caret's) or remove the caret's column.
pub(crate) fn column(doc: &mut Doc, add: bool) -> bool {
    let caret = doc.caret();
    let (line, column) = doc.line_col(caret);
    let Some(table) = table_at(doc, line) else {
        return false;
    };
    let index = line - table.first;
    let text = doc.line_text(line);
    let bars = text.chars().take(column.min(text.chars().count())).filter(|ch| *ch == '|').count();
    let at = bars.saturating_sub(1).min(table.columns().saturating_sub(1));
    let mut rows = table.rows.clone();
    if add {
        for row in &mut rows {
            let cell = at.min(row.len());
            row.insert(cell, String::new());
        }
        rewrite(doc, &table, &rows, index)
    } else {
        if table.columns() <= 1 {
            return false;
        }
        for row in &mut rows {
            if at < row.len() {
                row.remove(at);
            }
        }
        rewrite(doc, &table, &rows, index)
    }
}

/// Set the alignment of the caret's column: `:---`, `:---:` or `---:`.
///
/// GFM keeps alignment in the row after the header, so only that cell changes and every other
/// byte of the table is written back exactly as the padding rule would have written it.
pub(crate) fn align(doc: &mut Doc, to: crate::configure::Align) -> bool {
    let caret = doc.caret();
    let (line, column) = doc.line_col(caret);
    let Some(table) = table_at(doc, line) else {
        return false;
    };
    let index = line - table.first;
    let text = doc.line_text(line);
    let bars = text.chars().take(column.min(text.chars().count())).filter(|ch| *ch == '|').count();
    let at = bars.saturating_sub(1).min(table.columns().saturating_sub(1));
    let Some(header) =
        table.rows.iter().position(|row| !row.is_empty() && row.iter().all(|cell| is_align(cell)))
    else {
        return false;
    };
    let mut rows = table.rows.clone();
    if at >= rows[header].len() {
        return false;
    }
    rows[header][at] = match to {
        crate::configure::Align::Left => ":---",
        crate::configure::Align::Center => ":---:",
        crate::configure::Align::Right => "---:",
    }
    .to_owned();
    rewrite(doc, &table, &rows, index)
}

#[cfg(test)]
#[path = "table_tests.rs"]
mod tests;
