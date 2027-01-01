//! Block parser and compact card layout for hover responses.

use super::inline_row;

pub(super) fn bounded(markdown: &str) -> &str {
    if markdown.len() <= 24_000 {
        return markdown;
    }
    let mut cut = 24_000;
    while !markdown.is_char_boundary(cut) {
        cut -= 1;
    }
    &markdown[..cut]
}

/// Block structure of a hover response.
///
/// Hover detail is laid out separately from ordinary Markdown pages: it is a compact card, so a
/// paragraph wraps as one piece and fenced code keeps its shape instead of turning every source
/// line into its own paragraph.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Block {
    Code { lang: String, text: String },
    Paragraph(String),
    Heading { level: usize, text: String },
    Rule,
    Quote(String),
    List { ordered: bool, items: Vec<String> },
}

fn starts_block(trimmed: &str) -> bool {
    trimmed.is_empty()
        || trimmed.starts_with("```")
        || matches!(trimmed, "---" | "***" | "___")
        || trimmed.starts_with('#')
        || trimmed.starts_with('>')
        || trimmed.starts_with("| ")
        || trimmed.starts_with("- ")
        || trimmed.starts_with("* ")
        || trimmed.starts_with("+ ")
        || numbered(trimmed).is_some()
}

/// Split hover Markdown into paragraphs, lists, rules and fenced code.
pub(crate) fn blocks(markdown: &str) -> Vec<Block> {
    let text = bounded(markdown);
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    let mut at = 0usize;
    while at < lines.len() {
        let line = lines[at];
        let trimmed = line.trim_start();
        if let Some(fence) = trimmed.strip_prefix("```") {
            let lang = fence.trim().split(',').next().unwrap_or_default().trim().to_owned();
            let mut code = String::new();
            at += 1;
            while at < lines.len() && !lines[at].trim_start().starts_with("```") {
                code.push_str(lines[at]);
                code.push('\n');
                at += 1;
            }
            if at < lines.len() {
                at += 1;
            }
            out.push(Block::Code { lang, text: code.trim_end().to_owned() });
            continue;
        }
        if trimmed.is_empty() {
            at += 1;
            continue;
        }
        if matches!(trimmed, "---" | "***" | "___") {
            out.push(Block::Rule);
            at += 1;
            continue;
        }
        let heading = trimmed.chars().take_while(|ch| *ch == '#').count();
        if heading > 0 && trimmed[heading..].starts_with(' ') {
            out.push(Block::Heading { level: heading, text: trimmed[heading..].trim().to_owned() });
            at += 1;
            continue;
        }
        if trimmed.starts_with('>') {
            let mut quote = String::new();
            while at < lines.len() && lines[at].trim_start().starts_with('>') {
                if !quote.is_empty() {
                    quote.push(' ');
                }
                quote.push_str(lines[at].trim_start().trim_start_matches('>').trim());
                at += 1;
            }
            out.push(Block::Quote(quote));
            continue;
        }
        let bullet =
            trimmed.starts_with("- ") || trimmed.starts_with("* ") || trimmed.starts_with("+ ");
        let numbered_item = numbered(trimmed).is_some();
        if bullet || numbered_item {
            let ordered = numbered_item;
            let mut items = Vec::new();
            while at < lines.len() {
                let item = lines[at].trim_start();
                let body = if ordered {
                    numbered(item).map(|(_, rest)| rest)
                } else if item.starts_with("- ") || item.starts_with("* ") || item.starts_with("+ ")
                {
                    Some(&item[2..])
                } else {
                    None
                };
                let Some(body) = body else { break };
                items.push(body.trim().to_owned());
                at += 1;
            }
            out.push(Block::List { ordered, items });
            continue;
        }
        if trimmed.starts_with('|') {
            let mut rows = Vec::new();
            while at < lines.len() && lines[at].trim_start().starts_with('|') {
                let row = lines[at].trim();
                if !(row.starts_with("|-")
                    || row.starts_with("| -")
                    || row.starts_with("|:")
                    || row.starts_with("| :"))
                {
                    rows.push(row.trim_matches('|').replace('|', "  │  "));
                }
                at += 1;
            }
            out.push(Block::Code { lang: "text".to_owned(), text: rows.join("\n") });
            continue;
        }
        let mut paragraph = String::new();
        while at < lines.len() {
            let piece = lines[at].trim_start();
            if at > 0 && starts_block(piece) {
                break;
            }
            if !paragraph.is_empty() {
                paragraph.push(' ');
            }
            paragraph.push_str(piece.trim_end());
            at += 1;
        }
        if !paragraph.is_empty() {
            out.push(Block::Paragraph(paragraph));
        } else {
            at += 1;
        }
    }
    out
}

fn mono_width(size: f32) -> f32 {
    size * 0.61
}

fn code_width(code: &str, size: f32) -> f32 {
    code.lines()
        .map(|line| {
            let columns: f32 = line
                .chars()
                .map(|ch| match ch {
                    '\t' => 4.0,
                    ch if ch.is_ascii() => 1.0,
                    _ => 1.8,
                })
                .sum();
            columns * mono_width(size)
        })
        .fold(0.0_f32, f32::max)
}

fn plain_width(text: &str, size: f32) -> f32 {
    text.chars().map(|ch| if ch.is_ascii() { size * 0.55 } else { size }).sum()
}

/// Width the hover content would like to occupy, before the card's own padding.
pub(crate) fn natural_width(markdown: &str, size: f32) -> f32 {
    blocks(markdown)
        .into_iter()
        .map(|block| match block {
            Block::Code { text, .. } => code_width(&text, size),
            Block::Paragraph(text) | Block::Quote(text) => plain_width(&text, size),
            Block::Heading { text, .. } => plain_width(&text, size + 1.0),
            Block::List { items, .. } => {
                items.iter().map(|item| plain_width(item, size) + size).fold(0.0_f32, f32::max)
            }
            Block::Rule => 0.0,
        })
        .fold(0.0_f32, f32::max)
}

fn looks_like_path(text: &str) -> bool {
    !text.is_empty()
        && !text.contains('\n')
        && text.chars().all(|ch| ch.is_alphanumeric() || matches!(ch, '_' | ':' | '.'))
}

fn syntax_line(ui: &mut egui::Ui, lang: &str, code: &str, size: f32, width: f32) {
    let font = egui::FontId::monospace(size);
    let mut job = crate::text::highlight::highlighter().job(code, Some(lang), font, size * 1.55);
    job.wrap.max_width = width;
    job.wrap.break_anywhere = true;
    let galley = ui.ctx().fonts_mut(|fonts| fonts.layout_job(job));
    // Code lines in a hover card are selectable like the documentation around them.
    ui.add(egui::Label::new(galley).selectable(true));
}

/// Draw a hover response as a compact IDE card: a muted path or module line, syntax-coloured
/// signatures, then documentation in the card's own typography.
pub(crate) fn hover(ui: &mut egui::Ui, markdown: &str, size: f32, width: f32) {
    let blocks = blocks(markdown);
    let first_code = blocks.iter().position(|b| matches!(b, Block::Code { .. }));
    let path_lead = first_code.is_some_and(|index| {
        blocks.get(index).is_some_and(|block| {
            matches!(block, Block::Code { text, .. } if looks_like_path(text))
                && blocks.get(index + 1).is_some_and(|next| matches!(next, Block::Code { .. }))
        })
    });
    let signature = first_code.map(|index| if path_lead { index + 1 } else { index });
    let mut previous_code = false;
    for (index, block) in blocks.iter().enumerate() {
        match block {
            Block::Code { lang, text } => {
                if path_lead && Some(index) == first_code {
                    ui.label(
                        egui::RichText::new(text.trim())
                            .font(egui::FontId::monospace(size))
                            .strong()
                            .color(crate::theme::text2()),
                    );
                } else if Some(index) == signature {
                    if previous_code {
                        ui.add_space(4.0);
                    }
                    syntax_line(ui, lang, text, size, width);
                } else {
                    if previous_code {
                        ui.add_space(5.0);
                    } else if index > 0 {
                        ui.add_space(7.0);
                    }
                    egui::Frame::new()
                        .fill(crate::theme::surface(crate::theme::Surface::Low))
                        .corner_radius(crate::theme::radius_sm())
                        .inner_margin(egui::Margin::symmetric(9, 7))
                        .show(ui, |ui| {
                            ui.set_max_width(width);
                            syntax_line(ui, lang, text, size - 0.5, width - 18.0);
                        });
                }
                previous_code = true;
            }
            Block::Paragraph(text) => {
                if previous_code {
                    ui.add_space(7.0);
                } else if index > 0 {
                    ui.add_space(6.0);
                }
                inline_row(ui, text, size, false);
                previous_code = false;
            }
            Block::Heading { level, text } => {
                if previous_code {
                    ui.add_space(7.0);
                } else if index > 0 {
                    ui.add_space(6.0);
                }
                let scale = match level {
                    1 => 1.2,
                    2 => 1.1,
                    _ => 1.0,
                };
                inline_row(ui, text, (size * scale).min(size + 1.5), true);
                previous_code = false;
            }
            Block::Rule => {
                ui.add(egui::Separator::default().spacing(7.0));
                previous_code = false;
            }
            Block::Quote(text) => {
                if previous_code {
                    ui.add_space(7.0);
                } else if index > 0 {
                    ui.add_space(6.0);
                }
                ui.horizontal(|ui| {
                    let (rect, _) =
                        ui.allocate_exact_size(egui::vec2(2.0, size + 2.0), egui::Sense::hover());
                    ui.painter().rect_filled(rect, 1.0, crate::theme::border());
                    ui.add_space(4.0);
                    ui.vertical(|ui| inline_row(ui, text, size, false));
                });
                previous_code = false;
            }
            Block::List { ordered, items } => {
                if previous_code {
                    ui.add_space(7.0);
                } else if index > 0 {
                    ui.add_space(6.0);
                }
                for (number, item) in items.iter().enumerate() {
                    ui.horizontal(|ui| {
                        let marker =
                            if *ordered { format!("{}.", number + 1) } else { "•".to_owned() };
                        ui.add_space(3.0);
                        ui.label(
                            egui::RichText::new(marker)
                                .font(egui::FontId::monospace(size - 1.0))
                                .color(crate::theme::text3()),
                        );
                        ui.add_space(2.0);
                        ui.vertical(|ui| inline_row(ui, item, size, false));
                    });
                }
                previous_code = false;
            }
        }
    }
}

pub(super) fn numbered(line: &str) -> Option<(&str, &str)> {
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    if digits == 0 {
        return None;
    }
    let rest = line[digits..].strip_prefix(". ")?;
    Some((&line[..digits], rest))
}
