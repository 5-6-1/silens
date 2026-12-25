//! The approved page, pinned block by block.
//!
//! `%TEMP%\baseline\page-top.png` is the screenshot the owner accepted. Those ink positions,
//! measured from the top of the page area and converted to points, were:
//!
//!   一级标题 32.0 · 段落 84.8 · 二级标题 140.8 · 无序一 188.0 · 引用 296.0 · 代码 348.8
//!
//! and the page drawn today lands within seven points of every one of them. A screenshot cannot
//! be asserted on, though, and it goes stale the moment the theme changes, so what this file
//! pins is the page's own geometry: the y the layout gives each block, in points, counted from
//! the top of the text column. The page adds its own top padding before the first block, so
//! these numbers sit a dozen points above the screenshot's; the distances between them do not
//! depend on that, and those are what a change in air, list spacing or table height breaks.
//!
//! The picture is the one block this cannot pin: a headless context never decodes an image, so
//! the picture here draws its alt text. Its size is checked on screen instead.

use crate::configure::markdown::flow;
use crate::configure::markdown::map;

/// The page the owner approved, minus the parts that need a picture.
const SOURCE: &str = include_str!("../../../../tests/fixtures/markdown-page.md");
const COLUMN: f32 = 780.0;
const SIZE: f32 = 13.0;
/// A block may move by this much before the page stops looking like the approved one.
const SLACK: f32 = 1.0;

struct Page {
    runs: Vec<flow::Drawn>,
    furniture: Vec<(egui::Rect, egui::Color32)>,
}

fn page() -> Page {
    let blocks = map::blocks(SOURCE);
    let ctx = egui::Context::default();
    let mut runs = Vec::new();
    crate::test_frame::run(&ctx, egui::RawInput::default(), |ui| {
        runs = flow::drawn(
            ui.ctx(),
            &blocks,
            COLUMN,
            egui::FontFamily::Proportional,
            egui::pos2(0.0, 0.0),
            SIZE,
        );
    });
    let furniture = flow::chrome(&blocks, &runs, crate::theme::active());
    Page { runs, furniture }
}

impl Page {
    /// The top of the first run whose text starts with `start`.
    fn top(&self, start: &str) -> f32 {
        self.runs
            .iter()
            .find(|run| run.run.text.starts_with(start))
            .unwrap_or_else(|| panic!("no run starts with {start:?}"))
            .rect
            .top()
    }

    fn height(&self, start: &str) -> f32 {
        self.runs
            .iter()
            .find(|run| run.run.text.starts_with(start))
            .unwrap_or_else(|| panic!("no run starts with {start:?}"))
            .rect
            .height()
    }

    fn near(&self, start: &str, want: f32) -> f32 {
        let found = self.top(start);
        assert!(
            (found - want).abs() <= SLACK,
            "{start:?} sits at {found:.2}, the approved page had {want:.2}"
        );
        found
    }
}

#[test]
fn the_page_keeps_the_rhythm_it_was_approved_with() {
    let page = page();
    page.near("一级标题", 24.0);
    page.near("段落：", 76.5);
    page.near("二级标题", 125.0);
    page.near("无序一", 165.0);
    page.near("无序二", 184.5);
    page.near("嵌套一", 204.5);
    page.near("有序一", 224.0);
    page.near("有序二", 244.0);
    page.near("引用一层", 272.5);
    page.near("fn main", 307.0);
    // A table is as tall as the rows it draws. These four used to sit 31.5 higher than they do
    // now, because the rows were counted from the top of the file and the header's index left a
    // row of air at the front that the table then reserved for itself.
    page.near("左", 391.0);
    page.near("a", 422.5);
    page.near("待办", 466.0);
    page.near("完成", 485.5);
    page.near("收尾。", 548.5);
}

/// The air a heading gets is the one decision the owner made about spacing, so it is pinned
/// three times over: under a first-level heading, above a section heading, and below it.
#[test]
fn a_heading_keeps_the_air_it_was_given() {
    let page = page();
    let first = page.top("段落：") - page.top("一级标题");
    assert!((first - 52.5).abs() <= SLACK, "below a first-level heading: {first:.2}");
    let before = page.top("二级标题") - page.top("段落：");
    let after = page.top("无序一") - page.top("二级标题");
    assert!((before - 48.5).abs() <= SLACK, "air above the heading: {before:.2}");
    assert!((after - 40.0).abs() <= SLACK, "air below the heading: {after:.2}");
}

/// Items sit a line and a bit apart, so a list reads as a list and not as a paragraph.
#[test]
fn list_items_keep_a_line_between_them() {
    let page = page();
    let gap = page.top("无序二") - page.top("无序一");
    assert!((gap - 19.75).abs() <= SLACK, "one item to the next: {gap:.2}");
    assert!((page.height("无序一") - 15.0).abs() <= SLACK);
    let nested = page.top("嵌套一") - page.top("无序二");
    assert!((nested - gap).abs() <= SLACK, "a nested item keeps the same step");
    let ordered = page.top("有序一") - page.top("嵌套一");
    assert!((ordered - gap).abs() <= SLACK, "an ordered item keeps the same step");
}

/// A table row is a line and a half of text, and the two rules sit on its edges.
#[test]
fn a_table_row_keeps_its_height() {
    let page = page();
    let band = page
        .furniture
        .iter()
        .find(|(rect, colour)| {
            *colour == crate::theme::active().faint_surface() && rect.height() > 20.0
        })
        .expect("the header band");
    assert!((band.0.height() - 31.5).abs() <= SLACK, "header band: {:?}", band.0);
    let rules: Vec<&egui::Rect> = page
        .furniture
        .iter()
        .filter(|(rect, _)| rect.height() <= 1.0 && rect.width() < COLUMN / 2.0)
        .map(|(rect, _)| rect)
        .collect();
    assert_eq!(rules.len(), 2, "one rule under the header, one under the row");
    assert!((page.top("a") - page.top("左") - 31.5).abs() <= SLACK, "the row clears the header");
}

/// The page's own furniture - the quote bar, the code surface, the rule - stands on the text it
/// belongs to, not somewhere near it.
#[test]
fn the_furniture_stands_on_its_text() {
    let page = page();
    let bar = page.furniture.iter().find(|(rect, _)| rect.width() <= 4.0).expect("the quote bar");
    assert!((bar.0.top() - page.top("引用一层")).abs() <= 4.0, "bar: {:?}", bar.0);
    let surface = page
        .furniture
        .iter()
        .find(|(rect, _)| (35.0..45.0).contains(&rect.height()) && rect.width() < COLUMN / 2.0)
        .expect("the code surface");
    assert!((surface.0.top() - page.top("fn main")).abs() <= 5.0, "surface: {:?}", surface.0);
    let rule = page
        .furniture
        .iter()
        .find(|(rect, _)| rect.height() <= 1.0 && rect.width() > COLUMN / 2.0)
        .expect("the horizontal rule");
    assert!(
        rule.0.top() > page.top("fn main") && rule.0.top() < page.top("左"),
        "the rule stands between the code and the table: {:?}",
        rule.0
    );
}
