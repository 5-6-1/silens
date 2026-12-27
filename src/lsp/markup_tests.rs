use super::hover_view::{Block, blocks};
use super::*;

#[test]
fn inline_spans_cover_emphasis_code_and_links() {
    let spans = inline("Use **bold**, *soft* and `code` [docs](http://x)");
    assert!(spans.iter().any(|s| matches!(s, Span::Strong(t) if t == "bold")));
    assert!(spans.iter().any(|s| matches!(s, Span::Emphasis(t) if t == "soft")));
    assert!(spans.iter().any(|s| matches!(s, Span::Code(t) if t == "code")));
    assert!(
        spans
            .iter()
            .any(|s| matches!(s, Span::Link(t) if t.contains("docs") && t.contains("http://x")))
    );
}

#[test]
fn hover_markdown_keeps_the_path_signature_and_documentation_as_separate_blocks() {
    let raw = "```rust\nhover_basic\n```\n\n```rust\nstruct FormattingOptions {\n    fill: char,\n}\n```\n\n---\n\nA `FormattingOptions` value\nwraps as one paragraph.\n\n- first\n- second\n";
    let parsed = blocks(raw);
    assert_eq!(
        parsed,
        vec![
            Block::Code { lang: "rust".into(), text: "hover_basic".into() },
            Block::Code {
                lang: "rust".into(),
                text: "struct FormattingOptions {\n    fill: char,\n}".into(),
            },
            Block::Rule,
            Block::Paragraph("A `FormattingOptions` value wraps as one paragraph.".into()),
            Block::List { ordered: false, items: vec!["first".into(), "second".into()] },
        ]
    );
    assert!(natural_width(raw, 12.5) > natural_width("`i32`", 12.5));
}

#[test]
fn hover_width_follows_the_longest_code_line_not_the_fence_markers() {
    let short = "```rust\nfn f()\n```";
    let long = "```rust\nfn a_very_long_function_name(with: Arguments, and: More) -> Result\n```";
    let short_width = hover_width(short);
    let long_width = hover_width(long);
    assert!(long_width > short_width);
    assert!(short_width >= 260.0);
    assert!(long_width <= 380.0);
}

fn hover_width(text: &str) -> f32 {
    (natural_width(text, 12.5) + 24.0).clamp(260.0, 380.0)
}
