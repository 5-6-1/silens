//! The Markdown headings column is a declared option of the configuration.

use super::*;
use crate::configure::ParameterValues;

fn markdown() -> MarkdownRender {
    MarkdownRender {
        pending_jump: None,
        last_find_nonce: 0,
        nav: navigation::Navigation::default(),
        outline_width: None,
        page: page::Page::new(),
        blocks: blocks_cache::Blocks::new(),
    }
}

#[test]
fn markdown_declares_a_default_on_outline_switch() {
    let index = crate::configure::by_name("Markdown").expect("the Markdown configuration");
    let parameters = crate::configure::CONFIGURES[index].parameters();
    let outline = parameters
        .iter()
        .find(|parameter| parameter.key == "outline")
        .expect("Markdown declares its outline");
    assert_eq!((outline.min, outline.max, outline.default), (0.0, 1.0, 1.0));
    let mut values = crate::app::control::startup::config_defaults()[index].clone();
    assert_eq!(values.get("outline"), Some(&1.0), "default on: {values:?}");
    values.insert("outline", 0.0);
    let line = crate::configure::typography::saved_line(&values, &parameters)
        .expect("an explicit off value is saved");
    assert!(line.contains("outline=0"), "saved {line}");
    let mut back = ParameterValues::new();
    crate::configure::typography::apply_saved(&line, &mut back, &parameters);
    assert_eq!(back.get("outline"), Some(&0.0), "read back {back:?}");
}

#[test]
fn turning_the_outline_off_gives_its_width_to_the_page() {
    let render = markdown();
    let headings = outline("# Heading\n\nText\n");
    let (on, column_on, _) = render.widths(900.0, &headings, true);
    let (off, column_off, _) = render.widths(900.0, &headings, false);
    assert!(on > 0.0, "the column is on by default: {on}");
    assert_eq!(off, 0.0, "no column when off");
    assert!(column_off > column_on, "the page takes the space: {column_on} vs {column_off}");
}

#[test]
fn dragging_the_divider_to_the_left_edge_closes_the_outline() {
    use crate::configure::markdown_outline_panel::{OutlineDrag, dragged_width};
    assert_eq!(dragged_width(150.0, 900.0, -100.0), OutlineDrag::Close);
    assert_eq!(dragged_width(150.0, 900.0, -10.0), OutlineDrag::Width(140.0));
    assert_eq!(dragged_width(150.0, 900.0, 1000.0), OutlineDrag::Width(450.0));
    assert_eq!(dragged_width(80.0, 900.0, -5.0), OutlineDrag::Width(75.0));
}
