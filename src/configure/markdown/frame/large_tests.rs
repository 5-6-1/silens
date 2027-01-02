//! A large Markdown source is shown as text rather than laid out as a page.

use super::{MarkdownRender, PAGE_BUDGET_BYTES};
use crate::configure::Render;

#[test]
fn a_large_markdown_source_switches_to_the_text_view() {
    let render = MarkdownRender::new();
    assert!(!render.wants_text_body(false, PAGE_BUDGET_BYTES), "at the budget the page is kept");
    assert!(render.wants_text_body(false, PAGE_BUDGET_BYTES + 1), "above it the text view draws");
    assert!(render.wants_text_body(true, 16), "editing always draws the source text");
    assert!(!render.wants_text_body(false, 16), "a small source keeps the rich page");
}
