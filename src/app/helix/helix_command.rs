//! hx's `:` line: the command prompt that takes over the bottom row while it is open.
//!
//! hx answers `:` with a completion list and a card that documents the command the line names
//! (`helix-term`'s `ui::completions`). This port keeps the same three pieces — the typed line, the
//! matches, and the help for the command the line names — and leaves *running* a command to
//! `viewer_body`, which is the only place holding the App: a prompt cannot save a file.
//!
//! Only the commands this editor can honestly answer are listed. `:lsp-*`, `:theme` and the rest of
//! hx's table would be cards that do nothing, so they stay out until there is something behind them.

use egui::{Align2, Id, Order, Stroke, vec2};

use crate::theme;

/// What a line asked for, once `parse` recognised it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Command {
    Write,
    WriteQuit,
    Quit,
    ForceQuit,
    QuitAll,
    WriteAll,
    New,
    BufferNext,
    BufferPrevious,
    BufferClose,
    Open,
    OpenPath(String),
}

/// One row of hx's command table: the name, the aliases hx also accepts, and the help line.
struct Spec {
    name: &'static str,
    aliases: &'static [&'static str],
    doc: &'static str,
    command: Command,
}

const fn spec(
    name: &'static str, aliases: &'static [&'static str], doc: &'static str, command: Command,
) -> Spec {
    Spec { name, aliases, doc, command }
}

static TABLE: &[Spec] = &[
    spec("write", &["w"], "Write changes to disk.", Command::Write),
    spec("write-quit", &["wq"], "Write changes to disk and close the tab.", Command::WriteQuit),
    spec("quit", &["q"], "Close the current tab.", Command::Quit),
    spec("quit!", &["q!"], "Close the current tab without saving.", Command::ForceQuit),
    spec("quit-all", &["qa"], "Close the window.", Command::QuitAll),
    spec("write-all", &["wa"], "Write every changed tab.", Command::WriteAll),
    spec("new", &["n"], "Open an empty tab.", Command::New),
    spec("buffer-next", &["bn"], "Switch to the next tab.", Command::BufferNext),
    spec("buffer-previous", &["bp"], "Switch to the previous tab.", Command::BufferPrevious),
    spec("buffer-close", &["bc"], "Close the current tab.", Command::BufferClose),
    spec("open", &["o", "e", "edit"], "Open a file in a new tab.", Command::Open),
];

/// The prompt's own state: the text typed after the `:`.
#[derive(Default, Clone)]
pub(crate) struct Prompt {
    pub(crate) text: String,
}

fn prompt_id() -> Id {
    Id::unique("just-open/helix-command")
}

fn pending_id() -> Id {
    Id::unique("just-open/helix-command-run")
}

/// The line as the prompt row draws it, or `None` while the prompt is shut.
pub(crate) fn line(ctx: &egui::Context) -> Option<String> {
    ctx.data(|data| data.get_temp::<Prompt>(prompt_id())).map(|prompt| format!(":{}", prompt.text))
}

pub(crate) fn is_open(ctx: &egui::Context) -> bool {
    ctx.data(|data| data.get_temp::<Prompt>(prompt_id())).is_some()
}

fn write(ctx: &egui::Context, prompt: Option<Prompt>) {
    ctx.data_mut(|data| match prompt {
        Some(prompt) => {
            data.insert_temp(prompt_id(), prompt);
        }
        None => data.remove::<Prompt>(prompt_id()),
    });
}

/// The text the prompt is being typed into, for the card and the tests.
pub(crate) fn text(ctx: &egui::Context) -> String {
    ctx.data(|data| data.get_temp::<Prompt>(prompt_id()))
        .map_or_else(String::new, |prompt| prompt.text)
}

/// Split a line into its command word and the rest, the way hx's parser does at the first blank.
fn split(line: &str) -> (&str, &str) {
    let line = line.trim_start();
    match line.find(char::is_whitespace) {
        Some(at) => (&line[..at], line[at..].trim()),
        None => (line, ""),
    }
}

/// What a typed line means, or `None` when no command of the table matches its first word.
pub(crate) fn parse(line: &str) -> Option<Command> {
    let (word, rest) = split(line);
    let spec = TABLE.iter().find(|spec| spec.name == word || spec.aliases.contains(&word))?;
    // `:open <path>` is the one command here that carries an argument; hx opens its picker for a
    // bare `:open`, which is the same thing this port's file dialog does.
    if spec.command == Command::Open && !rest.is_empty() {
        return Some(Command::OpenPath(rest.to_owned()));
    }
    Some(spec.command.clone())
}

/// The commands whose name or alias starts with what has been typed, in table order. An empty line
/// lists the whole table, which is what hx shows the moment `:` is pressed.
pub(crate) fn matches(text: &str) -> Vec<(&'static str, &'static str)> {
    let word = split(text).0;
    TABLE
        .iter()
        .filter(|spec| {
            word.is_empty()
                || spec.name.starts_with(word)
                || spec.aliases.iter().any(|alias| alias.starts_with(word))
        })
        .map(|spec| (spec.name, spec.doc))
        .collect()
}

/// Handle the keys the prompt owns. `Some(true)` means the prompt consumed them.
pub(crate) fn keys(
    ctx: &egui::Context, chars: &[char], enter: bool, backspace: bool, escape: bool,
) -> Option<bool> {
    let mut prompt = ctx.data(|data| data.get_temp::<Prompt>(prompt_id()));
    let opened = matches!(chars, [':']);
    if prompt.is_none() && !opened {
        return None;
    }
    if opened {
        prompt = Some(Prompt::default());
    }
    let mut prompt = prompt?;
    if escape {
        write(ctx, None);
        return Some(false);
    }
    if backspace {
        prompt.text.pop();
        write(ctx, Some(prompt));
        return Some(false);
    }
    if enter {
        let line = prompt.text.clone();
        write(ctx, None);
        // hx answers a line it does not know on the prompt row instead of closing on silence.
        match parse(&line) {
            Some(command) => {
                ctx.data_mut(|data| data.insert_temp(pending_id(), command));
            }
            None => {
                crate::app::helix_run::set_message(
                    ctx,
                    format!("unknown command: {}", split(&line).0),
                );
            }
        }
        return Some(false);
    }
    for ch in chars {
        if *ch != ':' || !prompt.text.is_empty() {
            prompt.text.push(*ch);
        }
    }
    write(ctx, Some(prompt));
    Some(false)
}

/// Take what Enter asked for, once, so the App can run it.
pub(crate) fn take(ctx: &egui::Context) -> Option<Command> {
    let command = ctx.data(|data| data.get_temp::<Command>(pending_id()));
    if command.is_some() {
        ctx.data_mut(|data| data.remove::<Command>(pending_id()));
    }
    command
}

/// The card hx shows while the prompt is open: the matching commands and the help of the one the
/// line names, so a reader can find a command without guessing its name.
pub(crate) fn show(ctx: &egui::Context) {
    if !is_open(ctx) {
        return;
    }
    let text = text(ctx);
    let rows = matches(&text);
    let palette = theme::active();
    let screen = ctx.content_rect();
    let row_h = 19.0;
    let height = 12.0 + rows.len().max(1) as f32 * row_h;
    let width = 252.0;
    let anchor = super::helix_menu::card_anchor(screen, width, height);
    let name_font = egui::FontId::monospace(12.0);
    let doc_font = egui::FontId::proportional(11.0);

    egui::Area::new(Id::unique("helix-command-card"))
        .order(Order::Foreground)
        .fixed_pos(anchor)
        .interactable(false)
        .show(ctx, |ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(width, height), egui::Sense::hover());
            let painter = super::helix_menu::card_painter(ui, rect);
            painter.rect_filled(rect, theme::radius_md(), palette.card);
            painter.rect_stroke(
                rect,
                theme::radius_md(),
                Stroke::new(1.0, palette.border),
                egui::StrokeKind::Inside,
            );
            super::helix_menu::frame_label(
                ui,
                &painter,
                "Commands",
                egui::pos2(rect.left() + 10.0, rect.top()),
                palette.card,
                palette.text2,
                &doc_font,
                Align2::LEFT_CENTER,
            );
            if rows.is_empty() {
                painter.text(
                    egui::pos2(rect.left() + 12.0, rect.top() + 9.0),
                    Align2::LEFT_TOP,
                    "no matching command",
                    doc_font.clone(),
                    palette.text3,
                );
                return;
            }
            for (index, (name, doc)) in rows.iter().enumerate() {
                let top = rect.top() + 7.0 + index as f32 * row_h;
                painter.text(
                    egui::pos2(rect.left() + 12.0, top + 2.0),
                    Align2::LEFT_TOP,
                    *name,
                    name_font.clone(),
                    palette.text,
                );
                let galley =
                    ui.painter().layout_no_wrap((*doc).to_owned(), doc_font.clone(), palette.text2);
                painter.galley(egui::pos2(rect.left() + 96.0, top + 3.0), galley, palette.text2);
            }
        });
}

#[cfg(test)]
#[path = "helix_command_tests.rs"]
mod tests;
