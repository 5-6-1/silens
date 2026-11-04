//! PDF renderer: extracts the text layer with the external `pdftotext`
//! (poppler) and shows it page by page.
//!
//! This is the reference case for "heavy work in a subprocess": no crate is
//! linked for PDF, the extraction runs once per file version, its output goes
//! into the shared byte-budgeted cache, and a missing tool degrades to a clear
//! message instead of failing.

use std::process::Command;

use egui::{FontId, Label, RichText, Stroke, Ui};

use super::{Artifact, Identity, Parameter, Render, RenderConfigure, View};
use just_open::types::document::Document;

pub struct PdfRender;

impl Render for PdfRender {
    fn draw(&mut self, ui: &mut Ui, view: &mut View<'_>) {
        let offset = view.scroll_offset;
        let pending = view.scroll_pending;
        let scale = view.params.get("size").copied().unwrap_or(13.0) / 13.0;
        let Some((path, size)) = view.source() else {
            ui.label(
                RichText::new("归档内的 PDF 暂不支持渲染").size(13.0).color(view.palette.text2),
            );
            return;
        };
        let path = path.to_path_buf();

        let modified = std::fs::metadata(&path).and_then(|meta| meta.modified()).ok();
        let key = format!("pdf-text:{}:{:?}:{}", path.display(), modified, size);

        let cached = view.cache.entry(&key).and_then(|artifact| artifact.text.clone());

        let text = match cached {
            Some(text) => text,
            None => match extract(&path) {
                Ok(text) => {
                    let bytes = text.len();
                    view.cache
                        .put(key, Artifact { texture: None, text: Some(text.clone()), bytes });
                    text
                }
                Err(error) => {
                    ui.add_space(12.0);
                    ui.label(
                        RichText::new(format!("PDF 文本抽取失败：{error}"))
                            .size(13.0)
                            .color(view.palette.error),
                    );
                    return;
                }
            },
        };

        let pages: Vec<&str> = text.split('\u{c}').collect();
        let mut area = egui::ScrollArea::vertical().id_salt("pdf-view");
        if pending {
            area = area.vertical_scroll_offset(offset);
        }
        let scroll = area.auto_shrink([false, false]).show(ui, |ui| {
            ui.label(
                RichText::new(format!("{} 页 · 文本层（pdftotext 抽取）", pages.len().max(1)))
                    .size(11.5)
                    .color(view.palette.text2),
            );
            ui.add_space(6.0);

            for (index, page) in pages.iter().enumerate() {
                if page.trim().is_empty() {
                    continue;
                }
                egui::Frame::new()
                    .fill(view.palette.border_soft)
                    .stroke(Stroke::new(1.0, view.palette.border))
                    .inner_margin(egui::Margin::symmetric(14, 12))
                    .corner_radius(egui::CornerRadius::same(6))
                    .show(ui, |ui| {
                        for line in page.lines() {
                            ui.add(
                                Label::new(
                                    RichText::new(line)
                                        .font(FontId::monospace(12.5 * scale))
                                        .color(view.palette.text),
                                )
                                .selectable(true),
                            );
                        }
                    });
                ui.add_space(4.0);
                ui.label(
                    RichText::new(format!("— 第 {} 页 —", index + 1))
                        .size(10.5)
                        .color(view.palette.text2),
                );
                ui.add_space(10.0);
            }
        });

        view.scroll_offset = scroll.state.clamped_offset().y;
        view.reached_end = true;
    }

    fn switch_mode(&mut self, _doc: &Document) -> bool {
        false
    }
}

/// Run `pdftotext -layout <path> -` and return stdout.
fn extract(path: &std::path::Path) -> Result<String, String> {
    let output = Command::new("pdftotext")
        .arg("-enc")
        .arg("UTF-8")
        .arg("-layout")
        .arg(path)
        .arg("-")
        .output()
        .map_err(|error| format!("未找到 pdftotext（poppler），或无法启动：{error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("pdftotext 退出码 {:?}：{}", output.status.code(), stderr.trim()));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Claims the PDF suffix.
#[derive(Clone, Copy, Debug, Default)]
pub struct PdfConfigure;

impl Identity for PdfConfigure {
    fn name(&self) -> &'static str {
        "PDF"
    }

    fn suit(&self) -> &'static [&'static str] {
        &["pdf"]
    }
}

impl RenderConfigure for PdfConfigure {
    fn editable(&self) -> bool {
        false
    }

    /// A PDF is binary: only the text layer is read, never the file as text.
    fn loads_text(&self) -> bool {
        false
    }

    fn render(&self, _doc: &Document) -> Option<Box<dyn Render>> {
        Some(Box::new(PdfRender))
    }

    fn opens_rendered(&self) -> bool {
        true
    }

    fn parameters(&self) -> Vec<Parameter> {
        vec![Parameter { key: "size", label: "正文字号", min: 10.0, max: 20.0, default: 13.0 }]
    }
}
