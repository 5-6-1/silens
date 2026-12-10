//! Cutting a line by character columns.
//!
//! Four places did this by hand: the row painter built its window with
//! `chars().skip(from).take(to - from).collect()`, the job slicer did it with two
//! `char_indices().nth` walks, and the column arithmetic in the page's own handler measured with
//! a third. All three turn a character column into a byte offset, and all three were on the frame
//! path for every row that is drawn.
//!
//! One caveat is worth stating because it is where the copies drifted: a tab counts as one
//! character here. Columns that count *cells* are `app::view::visual_width`'s business.

/// The byte offset of the character at `column`, or the text's length past its last character.
pub(crate) fn byte_of(text: &str, column: usize) -> usize {
    if column == 0 {
        return 0;
    }
    text.char_indices().nth(column).map_or(text.len(), |(offset, _)| offset)
}

/// `text[from..to]`, counted in characters. A `to` past the end is the end of the text, and a
/// `from` past `to` is an empty slice.
pub(crate) fn slice(text: &str, from: usize, to: usize) -> &str {
    let (start, end) = (byte_of(text, from), byte_of(text, to));
    &text[start.min(end)..end]
}

#[cfg(test)]
#[path = "columns_tests.rs"]
mod tests;
