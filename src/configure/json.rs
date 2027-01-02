//! JSON renderer: a collapsible tree with typed leaves.
//!
//! Parsing is `serde_json`; this file only draws the tree. The `CollapsingHeader`s
//! take their ids from the value path, so expanding state survives frames without
//! extra bookkeeping.

#[cfg(feature = "cpui")]
mod cpui;
mod tree;

use crate::i18n::{self, Val};
use egui::{FontId, RichText, Ui};

use super::{Identity, Render, RenderConfigure, View};
use silens::types::document::{Data, Document};

/// How many children of one node are drawn before the rest are announced.
///
/// A 100k-element array would otherwise build 100k widgets in one frame.
const MAX_CHILDREN: usize = 500;

pub struct JsonRender {
    /// The tree, with the fingerprint of the text it came from: parsing a large file on
    /// every frame is the one thing that makes the JSON side feel slow.
    parsed: Option<(u64, Result<serde_json::Value, String>)>,
    /// The offset a drag on this view's rail asked for.
    rail: super::scroll_rail::Pending,
}

impl Render for JsonRender {
    fn draw(&mut self, ui: &mut Ui, view: &mut View<'_>) {
        let offset = view.scroll_offset;
        let pending = view.scroll_pending;
        // The tree is drawn at 13 pt and scaled from there; both numbers are the shared default,
        // so a page cannot be scaled against a size the reader never set.
        let size = view.params.number("size").unwrap_or(super::typography::SIZE_DEFAULT);
        let scale = size / super::typography::SIZE_DEFAULT;
        let palette = *view.palette;
        // The text the tree is built from: the loaned source when the page came from an editor,
        // the document's own bytes otherwise.
        let text = match view.source {
            Some(source) => source.to_owned(),
            None => match view.doc.data() {
                Data::Text(text) => text.text.clone(),
                _ => {
                    ui.label("not a text document");
                    return;
                }
            },
        };
        // A `Doc` rewrites `\r\n` as `\n` on the way in. A scan run over the raw bytes would
        // count one column and two bytes too many per line, so the same rewriting happens here.
        let text = crate::encoding::normalise_endings(text);

        let version = fingerprint(&text);
        if self.parsed.as_ref().is_none_or(|(seen, _)| *seen != version) {
            self.parsed = Some((version, parse(&text)));
        }

        let parsed = self.parsed.as_ref().map(|(_, value)| value);
        let mut area = super::scroll_rail::area(
            egui::ScrollArea::vertical().id_salt("json-view"),
            &mut self.rail,
        );
        if pending {
            area = area.vertical_scroll_offset(offset);
        }
        let scroll = area.auto_shrink([false, false]).show(ui, |ui| match parsed {
            Some(Ok(value)) => {
                let mut rows = tree::Seen::new();
                let look = tree::Look { palette: &palette, scale };
                tree::draw_value(ui, &look, None, value, "$", 0, &mut rows);
            }
            Some(Err(error)) => {
                ui.add_space(12.0);
                ui.label(
                    RichText::new(crate::i18n::tf(
                        "json-parse-failed",
                        &[("error", crate::i18n::Val::Str(error.to_string()))],
                    ))
                    .size(13.0)
                    .color(palette.error),
                );
            }
            None => {}
        });
        super::scroll_rail::show(
            ui,
            ui.clip_rect(),
            scroll.state.clamped_offset().y,
            scroll.content_size.y,
            &mut self.rail,
        );
        let scrolled = scroll.state.clamped_offset().y;

        view.scroll_offset = scrolled;
        view.reached_end = true;
    }

    fn switch_mode(&mut self, _doc: &Document) -> bool {
        false
    }
}

// ---------------------------------------------------------------------------
// Pieces the tree borrows

/// A container starts expanded when it is near the top and not enormous.
pub(crate) fn opens_by_default(depth: usize, children: usize) -> bool {
    depth < 2 && children <= MAX_CHILDREN
}

/// A node with too many children says how many it did not draw.
pub(crate) fn more_label(ui: &mut Ui, hidden: usize, scale: f32, palette: &crate::theme::Palette) {
    ui.label(
        RichText::new(i18n::tf("json-more-hidden", &[("hidden", Val::Num(hidden as f64))]))
            .size(12.0 * scale)
            .color(palette.text2),
    );
}

/// Right-clicking a leaf offers its path and its value.
pub(crate) fn copy_menu(
    response: egui::Response, path: &str, value: &str, palette: &crate::theme::Palette,
) {
    response.context_menu(|ui| {
        ui.label(RichText::new(path).size(12.0).color(palette.text2));
        if ui.button(i18n::t("json-copy-path")).clicked() {
            ui.ctx().copy_text(path.to_owned());
            ui.close();
        }
        if ui.button(i18n::t("json-copy-value")).clicked() {
            ui.ctx().copy_text(value.to_owned());
            ui.close();
        }
    });
}

// ---------------------------------------------------------------------------
// Parsing (serde_json does the work; this file only draws)

fn parse(input: &str) -> Result<serde_json::Value, String> {
    serde_json::from_str(input).map_err(|error| {
        // serde repeats the position in English at the end; the Chinese prefix says it.
        let reason = error.to_string();
        let reason = reason.split(" at line").next().unwrap_or(&reason);
        i18n::tf(
            "json-bad-at",
            &[
                ("line", Val::Num(error.line() as f64)),
                ("column", Val::Num(error.column() as f64)),
                ("reason", Val::Str(reason.to_string())),
            ],
        )
    })
}

// ---------------------------------------------------------------------------
// Drawing

/// A cheap version stamp, so the parse runs once per edit rather than once per frame.
fn fingerprint(text: &str) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in text.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// Header row of a collapsible node: `name:` in the key colour, summary dimmed.
pub(crate) fn header_job(
    name: Option<&str>, summary: &str, font: &FontId, palette: &crate::theme::Palette,
) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    if let Some(name) = name {
        let format =
            egui::TextFormat { font_id: font.clone(), color: palette.accent, ..Default::default() };
        job.append(name, 0.0, format.clone());
        job.append(": ", 0.0, format);
    }
    job.append(
        summary,
        0.0,
        egui::TextFormat { font_id: font.clone(), color: palette.text2, ..Default::default() },
    );
    job
}

pub(crate) fn leaf_text(
    value: &serde_json::Value, font: &FontId, palette: &crate::theme::Palette,
) -> RichText {
    match value {
        serde_json::Value::Null => RichText::new("null").font(font.clone()).color(palette.text2),
        serde_json::Value::Bool(flag) => {
            RichText::new(flag.to_string()).font(font.clone()).color(palette.accent)
        }
        serde_json::Value::Number(number) => {
            RichText::new(number.to_string()).font(font.clone()).color(palette.text)
        }
        serde_json::Value::String(text) => {
            RichText::new(format!("\"{text}\"")).font(font.clone()).color(palette.text2)
        }
        other => RichText::new(other.to_string()).font(font.clone()).color(palette.text),
    }
}

/// Claims the JSON suffixes. Editing stays available (it is text), so the tree
/// is what you switch to with Ctrl+E.
#[derive(Clone, Copy, Debug, Default)]
pub struct JsonConfigure;

impl Identity for JsonConfigure {
    fn name(&self) -> &'static str {
        "JSON"
    }

    fn suit(&self) -> &'static [&'static str] {
        &["json", "jsonc", "json5"]
    }
}

// One trait implementation per configuration: everything else is the default, so this
// configuration renders and does not edit.
impl crate::configure::Configure for JsonConfigure {}
impl RenderConfigure for JsonConfigure {
    fn render(&self, _doc: &Document) -> Option<Box<dyn Render>> {
        Some(Box::new(JsonRender { parsed: None, rail: Default::default() }))
    }

    /// The tree is built from `View::source`, so the shell has to hand it over.
    fn reads_source(&self) -> bool {
        true
    }

    #[cfg(feature = "cpui")]
    fn cpui_render(&self, _doc: &Document) -> Option<Box<dyn crate::configure::CpuiRender>> {
        Some(Box::new(cpui::JsonCpuiRender::new()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_small_top_level_containers_start_expanded() {
        assert!(opens_by_default(0, 3));
        assert!(opens_by_default(1, MAX_CHILDREN));
        assert!(!opens_by_default(2, 3), "third level stays collapsed");
        assert!(!opens_by_default(0, MAX_CHILDREN + 1), "a huge array stays collapsed");
    }

    #[test]
    fn a_parse_error_names_the_line_and_the_column() {
        // A line alone leaves the reader hunting for the character.
        let error = parse("{\n  \"a\": 1,\n  \"b\" 2\n}").expect_err("invalid JSON");
        assert!(error.starts_with("第 3 行第 7 列"), "{error}");
        assert!(!error.contains(" at line"), "the position must not appear twice: {error}");
        assert!(error.contains("列"), "{error}");
    }

    #[test]
    fn valid_json_parses() {
        assert!(parse("{\"a\": [1, 2, 3]}").is_ok());
    }

    #[test]
    fn the_fingerprint_moves_when_the_text_does() {
        assert_eq!(fingerprint("{\"a\":1}"), fingerprint("{\"a\":1}"));
        assert_ne!(fingerprint("{\"a\":1}"), fingerprint("{\"a\":2}"));
    }
}
