//! A compact Markdown card for language-server documentation.
//!
//! Servers send Markdown, not HTML. This keeps the common structures readable (headings,
//! paragraphs, lists, quotes, fenced code, inline code, emphasis and links) without a parser
//! crate or a browser.

#[derive(Clone, Debug, PartialEq, Eq)]
enum Span {
    Text(String),
    Strong(String),
    Emphasis(String),
    Code(String),
    Link(String),
}

fn inline(text: &str) -> Vec<Span> {
    let mut out = Vec::new();
    let mut plain = String::new();
    let flush = |out: &mut Vec<Span>, plain: &mut String| {
        if !plain.is_empty() {
            out.push(Span::Text(std::mem::take(plain)));
        }
    };
    let mut rest = text;
    while !rest.is_empty() {
        let pairs: [(&str, &str, u8); 4] =
            [("**", "**", 1), ("__", "__", 1), ("`", "`", 2), ("*", "*", 3)];
        let mut found: Option<(usize, &str, &str, u8)> = None;
        for (open, close, kind) in pairs {
            if let Some(start) = rest.find(open) {
                if rest[..start].ends_with('\\') {
                    continue;
                }
                if found.is_none_or(|(best, ..)| start < best) {
                    found = Some((start, open, close, kind));
                }
            }
        }
        let Some((at, open, close, kind)) = found else {
            plain.push_str(rest);
            break;
        };
        plain.push_str(&rest[..at]);
        let after = &rest[at + open.len()..];
        let Some(end) = after.find(close).filter(|end| *end > 0) else {
            plain.push_str(open);
            rest = after;
            continue;
        };
        flush(&mut out, &mut plain);
        let inside = &after[..end];
        out.push(match kind {
            1 => Span::Strong(inside.to_owned()),
            2 => Span::Code(inside.to_owned()),
            _ => Span::Emphasis(inside.to_owned()),
        });
        rest = &after[end + close.len()..];
    }
    flush(&mut out, &mut plain);
    // `[label](url)` is shown as a link label; the URL is kept as hover text.
    let mut with_links = Vec::new();
    for span in out {
        let Span::Text(text) = span else {
            with_links.push(span);
            continue;
        };
        let mut rest = text.as_str();
        while let Some(start) = rest.find('[') {
            let Some(end) = rest[start..].find("](").map(|n| start + n) else { break };
            let after = &rest[end + 2..];
            let Some(close) = after.find(')') else { break };
            if start > 0 {
                with_links.push(Span::Text(rest[..start].to_owned()));
            }
            let label = &rest[start + 1..end];
            let url = after[..close].trim();
            with_links.push(Span::Link(format!("{label}  ({url})")));
            rest = &after[close + 1..];
        }
        if !rest.is_empty() {
            with_links.push(Span::Text(rest.to_owned()));
        }
    }
    with_links
}

fn inline_row(ui: &mut egui::Ui, text: &str, size: f32, strong: bool) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 1.0;
        for span in inline(text) {
            match span {
                Span::Text(text) => {
                    let mut rich = egui::RichText::new(text).size(size);
                    if strong {
                        rich = rich.strong();
                    }
                    ui.add(egui::Label::new(rich).wrap());
                }
                Span::Strong(text) => {
                    ui.add(egui::Label::new(egui::RichText::new(text).size(size).strong()).wrap());
                }
                Span::Emphasis(text) => {
                    ui.add(egui::Label::new(egui::RichText::new(text).size(size).italics()).wrap());
                }
                Span::Code(text) => {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(text)
                                .monospace()
                                .size((size - 0.5).max(10.0))
                                .color(crate::theme::accent()),
                        )
                        .wrap(),
                    );
                }
                Span::Link(text) => {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(text)
                                .size(size)
                                .color(crate::theme::accent())
                                .underline(),
                        )
                        .wrap(),
                    );
                }
            }
        }
    });
}

/// Draw Markdown into the current layout. `size` is the body text size in points.
pub(crate) fn rich(ui: &mut egui::Ui, markdown: &str, size: f32) {
    let text = bounded(markdown);
    let mut lines = text.lines().peekable();
    let mut first = true;
    while let Some(line) = lines.next() {
        let trimmed = line.trim_start();
        if let Some(fence) = trimmed.strip_prefix("```") {
            let lang = fence.trim();
            let mut code = String::new();
            for line in lines.by_ref() {
                if line.trim_start().starts_with("```") {
                    break;
                }
                code.push_str(line);
                code.push('\n');
            }
            if !first {
                ui.add_space(3.0);
            }
            first = false;
            egui::Frame::new()
                .fill(crate::theme::surface(crate::theme::Surface::Low))
                .corner_radius(crate::theme::radius_sm())
                .inner_margin(6.0)
                .show(ui, |ui| {
                    ui.set_max_width(ui.available_width());
                    if !lang.is_empty() && lang != "text" && lang != "plaintext" {
                        ui.label(egui::RichText::new(lang).size(10.0).color(crate::theme::text3()));
                    }
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(code.trim_end()).monospace().size(size - 0.5),
                        )
                        .wrap(),
                    );
                });
            continue;
        }
        if trimmed.is_empty() {
            ui.add_space(3.0);
            continue;
        }
        if matches!(trimmed, "---" | "***" | "___") {
            ui.separator();
            continue;
        }
        let heading = trimmed.chars().take_while(|ch| *ch == '#').count();
        if heading > 0 && trimmed[heading..].starts_with(' ') {
            let scale = match heading {
                1 => 1.35,
                2 => 1.22,
                _ => 1.1,
            };
            inline_row(ui, trimmed[heading..].trim(), size * scale, true);
        } else if let Some(quote) = trimmed.strip_prefix('>') {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(
                    egui::vec2(2.0, ui.text_style_height(&egui::TextStyle::Body)),
                    egui::Sense::hover(),
                );
                ui.painter().rect_filled(rect, 1.0, crate::theme::border());
                ui.add_space(4.0);
                ui.vertical(|ui| {
                    inline_row(ui, quote.trim(), size, false);
                });
            });
        } else if let Some(item) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
            .or_else(|| trimmed.strip_prefix("+ "))
        {
            ui.horizontal(|ui| {
                ui.add_space(4.0);
                ui.label(egui::RichText::new("•").size(size).color(crate::theme::text2()));
                ui.add_space(3.0);
                ui.vertical(|ui| inline_row(ui, item, size, false));
            });
        } else if let Some((number, item)) = numbered(trimmed) {
            ui.horizontal(|ui| {
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new(format!("{number}."))
                        .size(size)
                        .color(crate::theme::text2()),
                );
                ui.add_space(3.0);
                ui.vertical(|ui| inline_row(ui, item, size, false));
            });
        } else if trimmed.starts_with('|')
            && lines.peek().is_some_and(|next| {
                next.trim_start().starts_with("|-")
                    || next.trim_start().starts_with("| -")
                    || next.trim_start().starts_with("|:")
                    || next.trim_start().starts_with("| :")
            })
        {
            // Header row of a Markdown table; the divider is dropped and rows stay aligned.
            ui.label(
                egui::RichText::new(trimmed.trim_matches('|').replace('|', "  │  "))
                    .monospace()
                    .size(size - 1.0)
                    .strong(),
            );
            let _ = lines.next();
        } else if trimmed.starts_with('|') {
            ui.label(
                egui::RichText::new(trimmed.trim_matches('|').replace('|', "  │  "))
                    .monospace()
                    .size(size - 1.0),
            );
        } else {
            inline_row(ui, trimmed, size, false);
        }
        first = false;
    }
}

#[path = "markup_hover.rs"]
mod hover_view;
use hover_view::{bounded, numbered};
pub(crate) use hover_view::{hover, natural_width};

#[cfg(test)]
#[path = "markup_tests.rs"]
mod tests;
