//! Where the reader is, and what the file is: the two halves of the status strip.
//!
//! They live apart from the messages on purpose. A passing note used to replace the whole left
//! slot, so the line and column vanished while it was up — the reader watching a position lost it
//! to a message that was not about the position.

use crate::i18n::{self, Val};
use crate::{App, Data, Mode, configure};

/// The middle dot the strip uses between facts. Punctuation, not words: it stays in the code.
const SEP: &str = "  ·  ";

impl App {
    /// `line:column · N 行`, plus how far the background indexes and searches have got.
    pub(crate) fn position_text(&self) -> String {
        let Some(doc) = self.tabs.get(self.active) else {
            return i18n::t("status-ready");
        };
        let Some(state) = self.state.get(self.active) else {
            return String::new();
        };
        // There is no caret in a binary file, and "1:1 · 0 行" would read as an empty document.
        if state.file.binary == Some(true) {
            return String::new();
        }
        // A page of its own says which page it is: a table has no line and column on the screen,
        // only a cell, and "1:1 · 4 行" claimed a text cursor that was not there.
        let config = configure(self.resolved_config());
        if config.is_page() {
            return self.page_name().to_owned();
        }
        // A configuration that cannot edit has no caret at all.
        if !config.aspect().edits() {
            return String::new();
        }
        let (mut line, mut column) = state.edit.caret;
        if let Some(doc_state) = state.edit.editor.as_ref() {
            // Helix's cursor is a one-character selection; hx reports where that character is,
            // not where the selection ends.
            let helix = self.active_key_mode() == crate::settings::KeyMode::Helix;
            let at = match doc_state.selection() {
                Some((from, to)) if helix => from.min(to),
                _ => doc_state.caret(),
            };
            (line, column) = doc_state.line_col(at);
        }
        if self.mode == Mode::View
            && let Some(current) = self.render.as_ref().and_then(|render| render.current_line())
        {
            line = current;
        }
        let Data::Text(text) = doc.data() else {
            return match doc.data() {
                Data::Container(container) => {
                    i18n::tf("status-items", &[("count", Val::Num(container.members.len() as f64))])
                }
                _ => String::new(),
            };
        };
        // The model may hold the whole file; the window's count is only the loaded part, which
        // the reader would read as the file's length.
        let total_lines = self
            .state
            .get(self.active)
            .and_then(|state| state.edit.editor.as_ref())
            .map_or_else(|| text.line_count(), |doc| doc.line_count());
        // A wrapped view builds its index a slice at a time; saying so is the difference
        // between "wrap does not work" and "wrap is measuring".
        let indexing = state
            .view
            .wrap_cache
            .as_ref()
            .filter(|map| !map.is_complete())
            .map(|map| {
                let done = map.measured() * 100 / map.rows().max(1);
                format!(
                    "  ·  {}",
                    i18n::tf("status-wrap-index", &[("percent", Val::Num(done as f64))])
                )
            })
            .unwrap_or_default();
        // A search over a mapping streams its hits; the count grows and the status line says how
        // far the scan got, so "0 results" is never the last word.
        let finding = match self.find.scan.as_ref() {
            Some(scan) if !scan.is_done() => {
                let (scanned, total) = scan.progress();
                let percent = (scanned * 100).checked_div(total).unwrap_or(100);
                format!(
                    "  ·  {}",
                    i18n::tf("status-search", &[("percent", Val::Num(percent as f64))])
                )
            }
            _ => String::new(),
        };
        // A mapped file's index is still being built for the first second; saying so explains
        // why the line count and the scroll bar keep growing.
        let scanning = self
            .state
            .get(self.active)
            .and_then(|state| state.edit.editor.as_ref())
            .and_then(|doc| doc.mapped_progress())
            .map(|percent| {
                format!(
                    "  ·  {}",
                    i18n::tf("status-index", &[("percent", Val::Num(percent as f64))])
                )
            })
            .unwrap_or_default();
        // 1-based, like the row a search reports and like every editor's status line.
        let rows = i18n::tf("status-rows", &[("total", Val::Num(total_lines as f64))]);
        format!("{}:{}  ·  {rows}{indexing}{scanning}{finding}", line + 1, column + 1)
    }

    /// What this tab is showing, in the words the picker uses.
    ///
    /// A rendered page has no line and column, so `--cmd status` used to answer with a bare byte
    /// count: a caller could not tell a table from a picture from a directory listing.
    pub(crate) fn page_name(&self) -> String {
        if self.tabs.get(self.active).is_some_and(|doc| matches!(doc.data(), Data::Container(_))) {
            return i18n::t("page-archive");
        }
        let config = configure(self.resolved_config());
        let bytes_only =
            self.state.get(self.active).is_some_and(|state| state.file.binary == Some(true));
        // Bytes nothing draws are just bytes, and saying so is the whole answer.
        if bytes_only && !config.renders_binary() {
            return i18n::t("page-binary");
        }
        // A configuration that draws a page of its own names that page; plain text is not a page
        // of its own, so it keeps the old word.
        let on_the_page = self.mode == Mode::View || config.renders_binary() || config.is_page();
        if config.aspect().renders() && on_the_page && config.name() != "默认" {
            return crate::configure::display_name(config.name());
        }
        i18n::t("page-text")
    }

    /// The facts about the file: size, encoding, line endings, and the two flags.
    pub(crate) fn facts_text(&self) -> String {
        let Some(doc) = self.tabs.get(self.active) else {
            return String::new();
        };
        let Some(state) = self.state.get(self.active) else {
            return String::new();
        };
        let dirty = if state.edit.dirty {
            format!("{}{SEP}", i18n::t("status-unsaved"))
        } else {
            String::new()
        };
        // A binary file has no text: it is here to be looked at and named, not edited. Saying so
        // in the facts keeps the reader from pressing a key and wondering why nothing happens.
        let binary = if state.file.binary == Some(true)
            && !configure(self.resolved_config()).renders_binary()
        {
            format!("{} · {}{SEP}", i18n::t("page-binary"), i18n::t("status-read-only"))
        } else {
            String::new()
        };
        // A read-only configuration shows the text but refuses input, so say why: the reader
        // otherwise presses a key and concludes the viewer is broken.
        let read_only = if configure(self.resolved_config()).read_only() && binary.is_empty() {
            // Only a file over the threshold is read-only *for its size*; a 24-byte file on the
            // 只读 configuration used to be called 「大文件（0 MB）」.
            if doc.size() >= crate::READ_ONLY_BYTES {
                let megabytes = doc.size() as f64 / 1_048_576.0;
                format!(
                    "{SEP}{}",
                    i18n::tf(
                        "status-read-only-size",
                        &[
                            ("readonly", Val::Str(i18n::t("status-read-only"))),
                            ("large", Val::Str(i18n::t("status-large-file"))),
                            ("mb", Val::Num(megabytes)),
                        ]
                    )
                )
            } else {
                format!("{}{SEP}", i18n::t("status-read-only"))
            }
        } else {
            String::new()
        };
        // More than one tab is worth showing: it answers "how many".
        let tabs = if self.tabs.len() > 1 {
            format!(
                "{}{SEP}",
                i18n::tf("status-tabs", &[("count", Val::Num(self.tabs.len() as f64))])
            )
        } else {
            String::new()
        };
        let Data::Text(_) = doc.data() else {
            let page = self.page_name();
            let shape = self.picture_size(doc);
            return match doc.data() {
                Data::Container(container) => {
                    format!(
                        "{page} · {}  ·  {tabs}{} B",
                        i18n::tf(
                            "status-items",
                            &[("count", Val::Num(container.members.len() as f64))]
                        ),
                        doc.size()
                    )
                }
                _ => format!("{dirty}{page}  ·  {shape}{tabs}{} B", doc.size()),
            };
        };
        // The model knows how long the document is now; the file on disk still has the length it
        // was loaded at. Typing one letter made those two disagree, and the strip kept quoting the
        // old number as if the edit had not happened.
        let bytes = state.edit.editor.as_ref().map_or(doc.size(), |doc| doc.len() as u64);
        // A big file is worth naming: the reader needs to know the number is proportionate.
        let partial = if bytes >= 1_048_576 {
            format!("{:.1} MB{SEP}", bytes as f64 / 1_048_576.0)
        } else {
            String::new()
        };
        // A binary file has no encoding and no line endings: naming them would be a lie about
        // what the numbers mean.
        if state.file.binary == Some(true) {
            // A picture is bytes whose "text" is the PNG itself; its own size still belongs here.
            let page = self.page_name();
            let shape = self.picture_size(doc);
            return format!("{dirty}{page}  ·  {shape}{tabs}{} B", doc.size(), page = page);
        }
        // The paragraph's base direction (UAX #9 P2/P3), so a reader in Arabic or Hebrew can see the
        // viewer noticed. Only the line's first window is read: the direction is decided by the
        // first strong character, which is never far in.
        let rtl = state.edit.editor.as_ref().is_some_and(|editor| {
            let (line, _) = editor.line_col(editor.caret());
            crate::text::bidi::direction_of(&editor.line_prefix(line, 512))
                == crate::text::bidi::Direction::Rtl
        });
        let direction = if rtl { format!("{}{SEP}", i18n::t("status-rtl")) } else { String::new() };
        let characters = self.characters(bytes as usize).map_or(String::new(), |count| {
            format!("{SEP}{}", i18n::tf("status-chars", &[("count", Val::Num(count as f64))]))
        });
        // Neither the line ending nor the encoding here: both are clickable pills on the strip,
        // and printing them in both places read as two different facts about one file.
        // Every flag above carries its own trailing separator, so a clean file left a bare `·`
        // hanging before the size: assemble the head, trim its dot, and lead only when it has one.
        let head = format!("{dirty}{binary}{read_only}{partial}{tabs}{direction}");
        let head = head.trim_end_matches(SEP);
        let lead = if head.is_empty() { "" } else { SEP };
        format!("{head}{lead}{bytes} B{characters}")
    }

    /// Characters in the active document, when counting them is worth the walk it costs.
    ///
    /// Counting is linear in the buffer, so the answer is cached against the tab and the byte
    /// length it was taken at, and a file too large to walk for a status number says nothing at
    /// all: the byte count beside it is already the number that matters there.
    fn characters(&self, bytes: usize) -> Option<usize> {
        const LIMIT: usize = 4 * 1024 * 1024;
        if bytes > LIMIT {
            return None;
        }
        let editor = self.state.get(self.active)?.edit.editor.as_ref()?;
        let (tab, counted, value) = self.chars.get();
        if tab == self.active && counted == bytes {
            return Some(value);
        }
        let count = editor.text().chars().count();
        self.chars.set((self.active, bytes, count));
        Some(count)
    }

    /// `--cmd status`, as fields a script can split on tabs.
    ///
    /// The strip mixes its separators — a middle dot inside the facts, a tab between its columns
    /// — so a caller could not tell where a field ended, and it never names the line ending
    /// because the strip has a clickable pill for that (#C1). These are the strip's own words,
    /// every separator a tab, the line ending added and the file's size named when the model's
    /// byte count is not the file's (#C12).
    pub(crate) fn status_row(&self) -> String {
        // Fixed English: a script parses this, so it must not change when the reader switches
        // the interface language. The words are the strip's own, pinned to English here.
        // The notice is deliberately left out: it is prose, raised in whatever language the
        // reader had at the time, and a script cannot use a sentence. What a script needs is
        // the state — where the caret is, what the file's size and line ending are.
        let (left, _notice, right) =
            i18n::with_locale(crate::i18n::Locale::En, || self.status_text());
        let mut fields = vec!["status".to_owned()];
        push_parts(&mut fields, &left);
        if self.active_has_text() {
            // A script has no pill to click, so the line ending has to be a field here.
            fields.push(if self.active_uses_crlf() { "CRLF" } else { "LF" }.to_owned());
        }
        push_parts(&mut fields, &right);
        // A file read through an encoding has a different length on disk than its text has in
        // memory; quoting only one number claimed the file was a size it is not (#C12).
        if let Some(disk) = self.disk_bytes_differ() {
            fields.push(i18n::tf("status-disk", &[("disk", Val::Num(disk as f64))]));
        }
        fields.join("\t") + "\n"
    }

    /// The file's own size, when the model's byte count has stopped matching it.
    fn disk_bytes_differ(&self) -> Option<u64> {
        let doc = self.tabs.get(self.active)?;
        let state = self.state.get(self.active)?;
        if state.file.binary == Some(true) {
            return None;
        }
        let Data::Text(_) = doc.data() else {
            return None;
        };
        let model = state.edit.editor.as_ref().map_or(doc.size(), |doc| doc.len() as u64);
        (model != state.file.disk_len).then_some(state.file.disk_len)
    }

    /// `200 × 120 · `, when the configuration shows a picture and its header says how big it is.
    ///
    /// `736 B` alone does not tell a 200×120 icon from a page scanned at 600 dpi, and decoding
    /// the whole image to measure it would cost more than the answer is worth (`image_size`).
    fn picture_size(&self, doc: &silens::types::document::Document) -> String {
        let source = doc.source();
        let silens::types::document::Source::Direct(path) = source else {
            return String::new();
        };
        configure(self.resolved_config())
            .pixel_size(path)
            .map(|(width, height)| format!("{width} × {height}  ·  "))
            .unwrap_or_default()
    }
}

/// Split the strip's text into fields: `  ·  ` separates columns, ` · ` separates the flags
/// inside one column, and neither belongs in what a script splits on.
fn push_parts(fields: &mut Vec<String>, text: &str) {
    for part in text.split("  ·  ").flat_map(|part| part.split(" · ")) {
        let part = part.trim();
        if !part.is_empty() {
            fields.push(part.to_owned());
        }
    }
}

/// The label a window shows for a decoded file. The label the decoder stores is a *codec* name
/// (`UTF-8`, `GBK`) or one of two states (`二进制`, `UTF-8 有损`); only the states are words a
/// reader sees, so only they are translated, and the codec names pass through.
pub(crate) fn label_of(label: &str) -> String {
    match label {
        "二进制" => i18n::t("enc-binary"),
        "UTF-8 有损" => i18n::t("enc-lossy"),
        other => other.to_owned(),
    }
}
