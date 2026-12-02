//! What the rendered page says, and where each word of it came from.
//!
//! The parser gives no link back to the source, so this module builds one: every visible run
//! carries the byte range it was written from, and a position in the drawn text resolves to a
//! byte offset. **A run's range covers only the characters the reader sees**: `**bold**` is drawn
//! as `bold`, so its range is those four letters; a code span loses its backticks the same way.

// The consumer is the editable rendered page; drop this the moment a non-test caller exists.
#![allow(dead_code)]

use std::ops::Range;

use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};

#[path = "map_list.rs"]
mod list;

/// What a block of the page is, in the terms editing cares about.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Kind {
    Heading(u8),
    Paragraph,
    Item,
    TableCell,
    Code,
    Quote,
    Rule,
}

/// One run of visible characters and the source bytes behind them.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Run {
    pub(crate) text: String,
    pub(crate) source: Range<usize>,
    pub(crate) style: Style,
    /// The address the run points at, when it is the word of a link or the text of an image.
    pub(crate) url: Option<String>,
    /// For an image the bytes of the whole `![alt](src)`: the alt is what is read and edited,
    /// but the path and the brackets belong to the same picture.
    pub(crate) picture: Option<Range<usize>>,
}

/// How a run is drawn; it travels with the range so styling and mapping share one list.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum Style {
    #[default]
    Plain,
    Bold,
    Italic,
    BoldItalic,
    Strike,
    Code,
}

/// A block of the page: what it is, where it sits in the source, and its text run by run.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Block {
    pub(crate) kind: Kind,
    pub(crate) source: Range<usize>,
    pub(crate) runs: Vec<Run>,
    /// Whether this block starts at the top level of the document.
    ///
    /// Recorded only for blocks no list or quote wraps: `top_blocks` pairs a click with a range.
    pub(crate) top: bool,
    /// `Some(checked)` for a task list item: the page draws a box, the source wrote `[x]` or `[ ]`.
    pub(crate) task: Option<bool>,
    /// The source's own list marker and indentation, when this block is an item.
    pub(crate) list: Option<list::List>,
    /// Which row of a table the cell is in; `0` for everything that is not a cell.
    pub(crate) row: usize,
    /// Which column of its row a cell is in, and how that column lines up.
    pub(crate) column: usize,
    pub(crate) align: crate::configure::Align,
    /// The language a fence names (```` ```rust ````), which the page colours the block with.
    pub(crate) lang: Option<String>,
}

impl Block {
    /// The source byte behind the `offset`-th visible character of this block.
    ///
    /// A position past the last character clamps to the end of the last run, which is where a click
    /// past a line's words belongs.
    pub(crate) fn source_at(&self, offset: usize) -> usize {
        let mut seen = 0;
        for run in &self.runs {
            let chars = run.text.chars().count();
            if offset < seen + chars {
                let within: usize = run.text.chars().take(offset - seen).map(char::len_utf8).sum();
                return run.source.start + within;
            }
            seen += chars;
        }
        self.runs.last().map_or(self.source.start, |run| run.source.end)
    }

    /// Every character the block draws, run together — what a hit test measures against.
    pub(crate) fn text(&self) -> String {
        self.runs.iter().map(|run| run.text.as_str()).collect()
    }
}

/// Parse `text` into the blocks the page draws, with their source ranges.
pub(crate) fn blocks(text: &str) -> Vec<Block> {
    let mut blocks: Vec<Block> = Vec::new();
    // The block collecting runs and the kinds still open around it; emphasis still open
    // (`**a *b* c**` needs both); addresses open around the text (a link's word, an image's
    // description); and the span of the picture whose description is being read.
    let mut open: Vec<Kind> = Vec::new();
    let mut inline: Vec<Style> = Vec::new();
    let mut urls: Vec<String> = Vec::new();
    let mut pictures: Vec<Range<usize>> = Vec::new();
    // Table rows count up as they open, so the page can break a table back into lines.
    let mut row = 0;
    // And each cell counts across, so the page can lay a table out as a grid.
    let mut column = 0usize;
    // The alignments the table's own tag carries (`| ---: |` is right), one per column.
    let mut aligns: Vec<crate::configure::Align> = Vec::new();
    for (event, range) in Parser::new_ext(text, Options::all()).into_offset_iter() {
        match event {
            Event::Start(tag) => {
                let style = match tag {
                    Tag::Strong => Some(Style::Bold),
                    Tag::Emphasis => Some(Style::Italic),
                    Tag::Strikethrough => Some(Style::Strike),
                    _ => None,
                };
                if let Some(style) = style {
                    inline.push(style);
                }
                if let Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. } = &tag {
                    urls.push(dest_url.to_string());
                }
                if matches!(tag, Tag::Image { .. }) {
                    pictures.push(range.clone());
                }
                if matches!(tag, Tag::TableHead | Tag::TableRow) {
                    row += 1;
                    column = 0;
                }
                if let Tag::Table(cols) = &tag {
                    aligns = cols.iter().map(|side| alignment(*side)).collect();
                }
                if let Tag::TableCell = tag {
                    column += 1;
                }
                let kind = match tag {
                    Tag::Heading { level, .. } => Some(Kind::Heading(heading_level(level))),
                    // A paragraph inside a quote is the quote's text: plain would lose the bar.
                    Tag::Paragraph if open.contains(&Kind::Quote) => Some(Kind::Quote),
                    Tag::Paragraph => Some(Kind::Paragraph),
                    Tag::Item => Some(Kind::Item),
                    Tag::TableCell => Some(Kind::TableCell),
                    Tag::CodeBlock(_) => Some(Kind::Code),
                    Tag::BlockQuote(_) => Some(Kind::Quote),
                    _ => None,
                };
                if let Some(kind) = kind
                    && kind == Kind::Paragraph
                    && blocks
                        .last()
                        .is_some_and(|block| block.kind == Kind::Item && block.runs.is_empty())
                {
                    // A loose item wraps its text in a paragraph: the marker belongs to that text.
                    open.push(kind);
                } else if let Some(kind) = kind {
                    // Only a fence carries a language word; an indented block has none.
                    let lang = match &tag {
                        Tag::CodeBlock(CodeBlockKind::Fenced(info)) => {
                            info.split_whitespace().next().map(str::to_owned)
                        }
                        _ => None,
                    };
                    open.push(kind);
                    blocks.push(Block {
                        kind,
                        source: range.clone(),
                        runs: Vec::new(),
                        top: open.len() == 1,
                        task: None,
                        list: None,
                        row,
                        // `column` was already advanced for this cell, so the cell's own index is
                        // the one before it.
                        column: column.saturating_sub(1),
                        align: aligns
                            .get(column.saturating_sub(1))
                            .copied()
                            .unwrap_or(crate::configure::Align::Left),
                        lang,
                    });
                }
            }
            Event::End(tag) => {
                if matches!(tag, TagEnd::Strong | TagEnd::Emphasis | TagEnd::Strikethrough) {
                    inline.pop();
                }
                if matches!(tag, TagEnd::Link | TagEnd::Image) {
                    urls.pop();
                }
                if matches!(tag, TagEnd::Image) {
                    pictures.pop();
                }
                let closes = matches!(
                    tag,
                    TagEnd::Heading(_)
                        | TagEnd::Paragraph
                        | TagEnd::Item
                        | TagEnd::TableCell
                        | TagEnd::CodeBlock
                        | TagEnd::BlockQuote(_)
                );
                if closes {
                    open.pop();
                }
            }
            Event::Text(text) => {
                if !open.is_empty() {
                    let style = style_of(&inline);
                    let url = urls.last().cloned();
                    let picture = pictures.last().cloned();
                    push(
                        &mut blocks,
                        Run {
                            source: range.clone(),
                            text: text.into_string(),
                            style,
                            url,
                            picture,
                        },
                    );
                }
            }
            Event::Code(code) => {
                // A code span's event covers the backticks; the reader sees only what is between.
                let source = trim_ticks(text, range.clone());
                if !open.is_empty() {
                    let url = urls.last().cloned();
                    let picture = pictures.last().cloned();
                    push(
                        &mut blocks,
                        Run { source, text: code.into_string(), style: Style::Code, url, picture },
                    );
                }
            }
            Event::TaskListMarker(checked) => {
                if let Some(block) = blocks.last_mut() {
                    block.task = Some(checked);
                }
            }
            // A trailing backslash, two spaces, `<br>` and a bare newline all end the line here;
            // the parser reports the first three as events, and `<br>` as inline HTML.
            Event::HardBreak | Event::SoftBreak => super::breaks::add(&mut blocks, &open, range),
            Event::InlineHtml(html) if super::breaks::tagged(&html) => {
                super::breaks::add(&mut blocks, &open, range);
            }
            // A rule is an event with no tag around it: the page draws the line the source wrote.
            Event::Rule => blocks.push(rule(range.clone(), open.is_empty())),
            _ => {}
        }
    }
    // A block with nothing visible has no place to click; a rule draws, so it survives the prune.
    super::breaks::trailing(&mut blocks, text);
    // An item whose text is gone keeps its line: the marker is what says the file holds a list
    // there, and the page draws it rather than the characters it was written with.
    blocks.retain(|block| !block.runs.is_empty() || matches!(block.kind, Kind::Rule | Kind::Item));
    list::metadata(text, &mut blocks);
    blocks
}

/// The blocks a click on the page can land in, in document order — the same set the viewer records
/// boundaries for, so the two can be paired by index.
pub(crate) fn top_blocks(text: &str) -> Vec<Block> {
    blocks(text)
        .into_iter()
        .filter(|block| {
            let nested = matches!(block.kind, Kind::Item | Kind::TableCell);
            nested
                || (block.top
                    && matches!(block.kind, Kind::Heading(_) | Kind::Paragraph | Kind::Code))
        })
        .collect()
}

/// `| ---: |` and friends; a column with no colons is left-aligned.
fn alignment(side: pulldown_cmark::Alignment) -> crate::configure::Align {
    use pulldown_cmark::Alignment as Side;
    match side {
        Side::Center => crate::configure::Align::Center,
        Side::Right => crate::configure::Align::Right,
        Side::Left | Side::None => crate::configure::Align::Left,
    }
}

/// Hand a run to the innermost open block.
fn push(blocks: &mut [Block], run: Run) {
    if let Some(block) = blocks.last_mut() {
        block.runs.push(run);
    }
}

/// A horizontal rule: no runs, but a line the page draws where the source wrote it.
fn rule(source: std::ops::Range<usize>, top: bool) -> Block {
    Block {
        kind: Kind::Rule,
        source,
        runs: Vec::new(),
        top,
        task: None,
        list: None,
        row: 0,
        column: 0,
        align: crate::configure::Align::Left,
        lang: None,
    }
}

/// The emphasis a run is drawn in: a code span overrides both markers, and a word written bold and
/// italic gets the face for both — one marker alone would drop half of what the source asks for.
fn style_of(inline: &[Style]) -> Style {
    let bold = inline.contains(&Style::Bold);
    let italic = inline.contains(&Style::Italic);
    match (bold, italic) {
        (true, true) => Style::BoldItalic,
        _ => inline.last().copied().unwrap_or(Style::Plain),
    }
}

/// Drop the backticks a code span's range includes.
fn trim_ticks(text: &str, range: Range<usize>) -> Range<usize> {
    let slice = &text[range.clone()];
    let lead = slice.len() - slice.trim_start_matches('`').len();
    let tail = slice.len() - slice.trim_end_matches('`').len();
    let start = range.start + lead;
    let end = (range.end - tail).max(start);
    start..end
}

fn heading_level(level: pulldown_cmark::HeadingLevel) -> u8 {
    level as u8
}

/// The source byte behind a click that landed on `offset` characters into `block`.
pub(crate) fn caret_at(blocks: &[Block], block: usize, offset: usize) -> Option<usize> {
    blocks.get(block).map(|block| block.source_at(offset))
}

#[cfg(test)]
#[path = "map_tests.rs"]
mod tests;
