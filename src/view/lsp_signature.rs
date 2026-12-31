//! The signature card, with the active parameter highlighted inside its declaration.

use super::lsp_windows::place;
use crate::i18n::t;
use crate::lsp::markup;
use crate::lsp::signature::{SignatureHelp, SignatureInfo};
use crate::theme::popup_metrics::{LIST_MAX_H, PAD_X, PAD_Y, SIGNATURE_MIN_W, WIDE_W};
use egui::text::{LayoutJob, TextFormat};

pub(crate) fn signature_window(
    help: &SignatureHelp, ctx: &egui::Context, anchor: Option<egui::Pos2>,
) {
    let Some(signature) = help.signatures.get(help.active_signature) else { return };
    let screen = ctx.content_rect();
    let (position, pivot) = place(screen, anchor, 20.0);
    egui::Area::new(egui::Id::unique("lsp-signature-area"))
        .order(egui::Order::Foreground)
        .pivot(pivot)
        .fixed_pos(position)
        .show(ctx, |ui| {
            crate::theme::floating()
                .inner_margin(egui::Margin::symmetric(PAD_X as i8, PAD_Y as i8))
                .show(ui, |ui| {
                    ui.set_min_width(SIGNATURE_MIN_W);
                    ui.set_max_width(WIDE_W);
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(t("lsp-popup-signature")).strong());
                        if help.signatures.len() > 1 {
                            ui.label(
                                egui::RichText::new(format!(
                                    "{}/{}",
                                    help.active_signature + 1,
                                    help.signatures.len()
                                ))
                                .size(10.5)
                                .color(crate::theme::text3()),
                            );
                        }
                        ui.label(
                            egui::RichText::new(t("lsp-signature-hint"))
                                .size(10.5)
                                .color(crate::theme::text3()),
                        );
                    });
                    ui.separator();
                    egui::ScrollArea::vertical().max_height(LIST_MAX_H).show(ui, |ui| {
                        let job = highlighted_signature(signature, help.active_parameter);
                        ui.add(egui::Label::new(job).wrap());
                        if let Some(parameter) = signature.parameters.get(help.active_parameter)
                            && !parameter.documentation.trim().is_empty()
                        {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(
                                    egui::RichText::new("▸")
                                        .size(11.0)
                                        .color(crate::theme::accent()),
                                );
                                ui.label(
                                    egui::RichText::new(&parameter.label)
                                        .monospace()
                                        .size(12.0)
                                        .color(crate::theme::accent()),
                                );
                            });
                            markup::rich(ui, &parameter.documentation, 12.5);
                        }
                        if !signature.documentation.trim().is_empty() {
                            ui.separator();
                            markup::rich(ui, &signature.documentation, 12.5);
                        }
                    });
                });
        });
}

fn highlighted_signature(signature: &SignatureInfo, active: usize) -> LayoutJob {
    let font = egui::FontId::monospace(13.0);
    let base =
        TextFormat { font_id: font.clone(), color: crate::theme::accent(), ..Default::default() };
    let mut job = LayoutJob::default();
    let label = &signature.label;
    let range = signature.parameters.get(active).and_then(|parameter| parameter.range.clone());
    if let Some(range) = range
        && range.start < range.end
        && range.end <= label.len()
        && label.is_char_boundary(range.start)
        && label.is_char_boundary(range.end)
    {
        let current = TextFormat {
            font_id: font,
            color: crate::theme::accent(),
            background: crate::theme::accent_soft(),
            ..Default::default()
        };
        job.append(&label[..range.start], 0.0, base.clone());
        job.append(&label[range.start..range.end], 0.0, current);
        job.append(&label[range.end..], 0.0, base);
    } else {
        job.append(label, 0.0, base);
    }
    job
}
