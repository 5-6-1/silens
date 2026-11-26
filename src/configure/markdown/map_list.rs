//! The marker and indentation a list item's own source line asks for.

use super::{Block, Kind};

/// What the page draws before an item, and how far that marker is indented.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct List {
    pub(crate) marker: String,
    pub(crate) indent: usize,
}

/// Read the marker from the source instead of reducing every item to the same bullet.
pub(super) fn metadata(text: &str, blocks: &mut [Block]) {
    for block in blocks.iter_mut().filter(|block| block.kind == Kind::Item) {
        let line_start = text[..block.source.start].rfind('\n').map_or(0, |newline| newline + 1);
        let line_end = text[block.source.start..]
            .find('\n')
            .map_or(text.len(), |newline| block.source.start + newline);
        let line = &text[line_start..line_end];
        let body = line.trim_start();
        let indent = line
            .chars()
            .take_while(|character| character.is_whitespace())
            .map(|character| if character == '\t' { 4 } else { 1 })
            .sum::<usize>();
        let token = body.split_whitespace().next().unwrap_or("-");
        let ordered = token
            .strip_suffix('.')
            .or_else(|| token.strip_suffix(')'))
            .is_some_and(|number| number.parse::<u64>().is_ok());
        let marker = match block.task {
            Some(true) => "☑ ".to_owned(),
            Some(false) => "☐ ".to_owned(),
            None if ordered => format!("{token} "),
            None if indent > 0 => "◦ ".to_owned(),
            None => "• ".to_owned(),
        };
        block.list = Some(List { marker, indent });
    }
}
