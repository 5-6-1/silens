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

#[path = "map_emit.rs"]
mod emit;
#[path = "map_list.rs"]
mod list;
#[path = "map_raw.rs"]
mod raw;

use emit::{alignment, push, rule, style_of, trim_ticks};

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
    // What collects runs: open kinds, emphasis (`**a *b* c**` needs both), addresses around the
    // text (a link's word, an image's description), and the picture being read.
    let mut open: Vec<Kind> = Vec::new();
    let mut inline: Vec<Style> = Vec::new();
    let mut urls: Vec<String> = Vec::new();
    let mut pictures: Vec<Range<usize>> = Vec::new();
    // Rows count up as they open (a table breaks back into lines) and cells count across a grid.
    let (mut row, mut column) = (0usize, 0usize);
    // The alignments the table's tag carries (`| ---: |` is right), one per column.
    let mut aligns: Vec<crate::configure::Align> = Vec::new();
    // The byte drawn literally; events that start before it are already on the page.
    let mut literal_until = 0usize;
    for (event, range) in Parser::new_ext(text, options()).into_offset_iter() {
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
                    // A cell's row means its row in its own table, so each table counts from zero:
                    // one counter for the whole file laid a table out with every table under it.
                    (row, column) = (0, 0);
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
                    // Front matter is a block of literal text; a footnote's body and a definition
                    // list are paragraphs the page can show without a shape of their own.
                    Tag::MetadataBlock(_) => Some(Kind::Code),
                    Tag::FootnoteDefinition(_) | Tag::DefinitionListTitle => Some(Kind::Paragraph),
                    Tag::DefinitionListDefinition => Some(Kind::Paragraph),
                    Tag::HtmlBlock => Some(Kind::Paragraph),
                    _ => None,
                };
                // A paragraph inside a footnote is the footnote's text, not a block of its own:
                // the definition already made the block that its body joins.
                let nested_paragraph = kind == Some(Kind::Paragraph)
                    && matches!(tag, Tag::Paragraph)
                    && open.contains(&Kind::Paragraph);
                if let Some(kind) = kind
                    && kind == Kind::Paragraph
                    && blocks
                        .last()
                        .is_some_and(|block| block.kind == Kind::Item && block.runs.is_empty())
                {
                    // A loose item wraps its text in a paragraph: the marker belongs to that text.
                    open.push(kind);
                } else if nested_paragraph {
                    open.push(Kind::Paragraph);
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
                // What has no shape of its own is drawn as the source wrote it, markers and all.
                literal_until = match &tag {
                    Tag::MetadataBlock(_) => raw::literal(&mut blocks, text, range.clone()),
                    Tag::FootnoteDefinition(_) => {
                        raw::literal(&mut blocks, text, raw::footnote_prefix(text, range.clone()))
                    }
                    Tag::DefinitionListDefinition => {
                        raw::literal(&mut blocks, text, raw::definition_prefix(text, range.clone()))
                    }
                    Tag::Link { link_type: pulldown_cmark::LinkType::WikiLink { .. }, .. } => {
                        raw::literal(&mut blocks, text, range.clone())
                    }
                    _ => literal_until,
                };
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
                        | TagEnd::FootnoteDefinition
                        | TagEnd::DefinitionListTitle
                        | TagEnd::DefinitionListDefinition
                        | TagEnd::MetadataBlock(_)
                        | TagEnd::HtmlBlock
                );
                if closes {
                    open.pop();
                }
            }
            Event::Text(part) => {
                if range.start >= literal_until && !open.is_empty() {
                    let style = style_of(&inline);
                    let url = urls.last().cloned();
                    let picture = pictures.last().cloned();
                    push(
                        &mut blocks,
                        Run {
                            source: range.clone(),
                            text: part.into_string(),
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
                if range.start >= literal_until && !open.is_empty() {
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
            // Everything else the parser names is still the file's own text, so it is drawn.
            Event::InlineMath(_) | Event::DisplayMath(_) => {
                literal_until = raw::literal(&mut blocks, text, range.clone());
            }
            Event::FootnoteReference(_) | Event::InlineHtml(_) | Event::Html(_) => {
                literal_until = raw::literal(&mut blocks, text, range.clone());
            }
            // A rule is an event with no tag around it: the page draws the line the source wrote.
            Event::Rule => blocks.push(rule(range.clone(), open.is_empty())),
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

/// The parser's switches: every extension, except the one that rewrites the reader's characters.
///
/// Smart punctuation turns `"` into `“` and `--` into `—` on the page, so the page stops showing
/// what the file holds — and a page that shows something else cannot be trusted when the reader
/// edits it.
fn options() -> Options {
    Options::all() & !Options::ENABLE_SMART_PUNCTUATION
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
