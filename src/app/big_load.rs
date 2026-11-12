//! Loading a big file whole, in the background, with the progress shown.
//!
//! A large file opens read-only so the window appears at once. Its own configuration needs the whole
//! text, and reading 150 MB on the UI thread freezes the window; this module reads it on a worker,
//! reports how far it got, and hands the text back when it is done. The tab stays read-only until
//! then — the switch happens when there is something to switch to.

use crate::configure::Aspect;
use crate::{CONFIGURES, Data, Mode};

/// One load in flight, for one tab.
pub(crate) struct BigLoad {
    /// The tab it belongs to.
    pub(crate) tab: usize,
    /// The configuration to switch to once the text is here.
    pub(crate) target: usize,
    /// Bytes on disk, for the fraction and the label.
    megabytes: f64,
    /// The finished document and its snapshot, or the error.
    job: super::job::Job<Result<(crate::app::doc::Doc, crate::Snapshot), String>>,
}

/// How much one read asks for: large enough to be fast, small enough to report progress.
const CHUNK: usize = 4 * 1024 * 1024;

/// How long a tab must have been on screen before its read starts.
///
/// The first screen of a big file is a mapping and costs almost nothing; the read that follows is
/// what competes with painting it, so it waits until the reader has seen something.
pub(crate) const SETTLE: std::time::Duration = std::time::Duration::from_millis(350);

impl crate::App {
    /// Start at most one pending read, the oldest ask first.
    ///
    /// One at a time on purpose: opening three big files should fill them in turn, not make three
    /// workers fight for the disk while the reader is trying to scroll one of them.
    pub(crate) fn start_a_pending_load(&mut self, ctx: &egui::Context) {
        if !self.loads.is_empty() {
            return;
        }
        // A key, not any event: the window being focused is an event too, and treating that as
        // "the reader is editing" made every huge file load itself the moment it opened.
        let typed = ctx.input(|input| {
            input.events.iter().any(|event| {
                matches!(event, egui::Event::Key { pressed: true, .. } | egui::Event::Text(_))
            })
        });
        let now = std::time::Instant::now();
        let mut asked = (0..self.tabs.len())
            .filter_map(|tab| Some((tab, self.state.get(tab)?.view.pending_load?)))
            .collect::<Vec<_>>();
        // The tab in front goes first, whatever its age: the reader is waiting on that one, and
        // the rest are being read so that they will be ready when they are looked at.
        asked.sort_by_key(|(tab, opened)| (u8::from(*tab != self.active), *opened));
        let Some((tab, _)) = asked
            .iter()
            .find(|(_, opened)| typed || now.duration_since(*opened) >= SETTLE)
            .copied()
        else {
            if !asked.is_empty() {
                ctx.request_repaint_after(SETTLE);
            }
            return;
        };
        if let Some(state) = self.state.get_mut(tab) {
            state.view.pending_load = None;
        }
        self.start_big_load(tab);
    }
}

impl BigLoad {
    /// Start reading `path` for `tab`; the worker decodes with `encoding`.
    pub(crate) fn start(
        tab: usize, path: std::path::PathBuf, target: usize, encoding: &'static str, crlf: bool,
    ) -> Self {
        let total = std::fs::metadata(&path).map(|meta| meta.len()).unwrap_or(0);
        let job = super::job::Job::spawn("big load", total, move |progress| {
            read_and_decode(&path, encoding, progress).map(|text| {
                // Building the rope and hashing it belong here: on the UI thread a 150 MB file made
                // the window stop for about half a second at the end of the load.
                let hashing = std::time::Instant::now();
                let saved = crate::Snapshot::of(&text, crlf);
                let hash_ms = hashing.elapsed().as_secs_f64() * 1000.0;
                let roping = std::time::Instant::now();
                let doc = crate::app::doc::Doc::new(text);
                let rope_ms = roping.elapsed().as_secs_f64() * 1000.0;
                crate::timing(&format!("big load hash {hash_ms:.0} ms rope {rope_ms:.0} ms"));
                (doc, saved)
            })
        });
        Self { tab, target, megabytes: total as f64 / 1_048_576.0, job }
    }

    /// 0.0 to 1.0; a file of unknown size stays at zero rather than jumping.
    pub(crate) fn fraction(&self) -> f32 {
        self.job.fraction().unwrap_or(0.0)
    }

    pub(crate) fn megabytes(&self) -> f64 {
        self.megabytes
    }

    /// The text, once it is all here.
    pub(crate) fn poll(
        &mut self,
    ) -> Option<Result<(crate::app::doc::Doc, crate::Snapshot), String>> {
        match self.job.poll() {
            super::job::Polled::Done(answer) => Some(answer),
            super::job::Polled::Running => None,
            // A worker that died without answering must end the tab's wait, not hang forever.
            super::job::Polled::Lost => Some(Err("读线程没有返回".to_owned())),
        }
    }
}

/// Read the file in chunks (so progress moves) and decode it with the label the mapping reported.
fn read_and_decode(
    path: &std::path::Path, encoding: &'static str, progress: &super::job::Progress,
) -> Result<String, String> {
    use std::io::Read;
    let mut file = std::fs::File::open(path).map_err(|error| error.to_string())?;
    let reading = std::time::Instant::now();
    let mut bytes = Vec::new();
    let mut buffer = vec![0u8; CHUNK];
    let mut read_so_far = 0u64;
    loop {
        let read = file.read(&mut buffer).map_err(|error| error.to_string())?;
        if read == 0 {
            break;
        }
        bytes.extend_from_slice(&buffer[..read]);
        read_so_far += read as u64;
        progress.report(read_so_far);
        // `JUST_OPEN_LOAD_DELAY_MS` slows the read so the progress bar can be photographed on a
        // disk that would otherwise finish before the first repaint.
        if let Some(ms) = std::env::var("JUST_OPEN_LOAD_DELAY_MS")
            .ok()
            .and_then(|value| value.parse::<u64>().ok())
        {
            std::thread::sleep(std::time::Duration::from_millis(ms));
        }
    }
    // The mapping already answered which encoding this file is; decoding it again with the same
    // label keeps the editable text identical to what the reader was looking at.
    let read_ms = reading.elapsed().as_secs_f64() * 1000.0;
    let decoding = std::time::Instant::now();
    let text = crate::encoding::decode_owned(bytes, encoding);
    crate::timing(&format!(
        "big load read {read_ms:.0} ms decode {:.0} ms",
        decoding.elapsed().as_secs_f64() * 1000.0
    ));
    Ok(text)
}
impl crate::App {
    /// The load running for the active tab: fraction and size, for the status line.
    pub(crate) fn active_load(&self) -> Option<(f32, f64)> {
        let load = self.loads.iter().find(|load| load.tab == self.active)?;
        Some((load.fraction(), load.megabytes()))
    }

    /// A small turning arc, drawn in the status line's left slot while a load runs.
    ///
    /// Painted rather than written: a spinner glyph would depend on the reader's font having it.
    pub(crate) fn load_spinner(&self, ui: &mut egui::Ui) {
        let size = egui::vec2(11.0, 11.0);
        let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        let time = ui.ctx().input(|input| input.time);
        let start = time as f32 * 4.0;
        let centre = rect.center();
        let radius = 4.5;
        let points: Vec<egui::Pos2> = (0..=10)
            .map(|step| {
                let angle = start + step as f32 * 0.16;
                centre + egui::vec2(angle.cos() * radius, angle.sin() * radius)
            })
            .collect();
        ui.painter().add(egui::Shape::line(points, egui::Stroke::new(1.4, crate::theme::accent())));
    }
}

impl crate::App {
    /// Every tab carries its own clock: opening three big files used to leave only the last one
    /// loaded, because a single `pending_load` on the app was overwritten each time, and coming
    /// back to an older tab never set it again. Now the ask lives with the tab.
    pub(crate) fn want_load(&mut self, tab: usize) {
        if !self.settings.auto_load_large {
            return;
        }
        let Some(size) = self.tabs.get(tab).map(crate::Document::size) else {
            return;
        };
        if size < crate::READ_ONLY_BYTES {
            return;
        }
        let Some(state) = self.state.get_mut(tab) else {
            return;
        };
        // A model means the file is already in memory; a pending ask or a running load means
        // there is nothing to add. A tab the reader put on 只读 keeps their choice.
        if state.edit.editor.is_some()
            || state.view.pending_load.is_some()
            || state.file.edit_config == Some(crate::configure::READ_ONLY_CONFIG)
        {
            return;
        }
        state.view.pending_load = Some(std::time::Instant::now());
    }

    pub(crate) fn start_big_load(&mut self, tab: usize) {
        let Some(path) = self.tabs.get(tab).and_then(|doc| match doc.source() {
            crate::Source::Direct(path) => Some(path.clone()),
            _ => None,
        }) else {
            return;
        };
        let own = crate::app::startup::resolve_config(
            self.suffix_of(tab).as_deref(),
            0,
            &self.settings.config_for,
        );
        if CONFIGURES[own].aspect() != Aspect::Edit || CONFIGURES[own].read_only() {
            return;
        }
        let encoding = self
            .state
            .get(tab)
            .and_then(|state| state.edit.editor.as_ref())
            .map_or("UTF-8", |doc| doc.encoding());
        self.loads.retain(|load| load.tab != tab);
        let crlf = self.tabs.get(tab).is_some_and(|doc| match doc.data() {
            Data::Text(text) => text.crlf,
            _ => false,
        });
        self.loads.push(super::big_load::BigLoad::start(tab, path, own, encoding, crlf));
    }

    pub(crate) fn poll_big_loads(&mut self) -> bool {
        let mut pending = Vec::new();
        for mut load in std::mem::take(&mut self.loads) {
            match load.poll() {
                Some(Ok((doc, saved))) => {
                    let started = std::time::Instant::now();
                    self.finish_big_load(load.tab, load.target, doc, saved);
                    crate::timing(&format!(
                        "install big load: {} ms",
                        started.elapsed().as_millis()
                    ));
                }
                Some(Err(error)) => self.notice_error(format!("载入整篇失败：{error}")),
                None => pending.push(load),
            }
        }
        self.loads = pending;
        !self.loads.is_empty()
    }

    fn finish_big_load(
        &mut self, tab: usize, target: usize, doc: super::doc::Doc, saved: crate::Snapshot,
    ) {
        if tab >= self.tabs.len() {
            return;
        }
        // The tab that was read may not be the one on screen: a background load belongs to its
        // own tab, and dropping it here was why only the last of several big files ever loaded.
        let on_screen = tab == self.active;
        let keep = self
            .state
            .get(tab)
            .and_then(|state| state.edit.editor.as_ref())
            .map(|doc| doc.line_col(doc.caret()));
        if let Some(state) = self.state.get_mut(tab) {
            state.edit.editor = Some(doc);
            state.edit.saved = saved;
            state.view.keep_caret = keep;
            state.edit.dirty = false;
            state.edit.hash_job = None;
            state.view.edit_pending = true;
            state.file.mode = Mode::Edit;
            state.file.edit_config = Some(target);
        }
        if !on_screen {
            return;
        }
        self.mode = Mode::Edit;
        self.focus_editor = true;
        self.render = None;
        self.notice_info(format!("已载入整篇 · {}", CONFIGURES[target].name()));
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    /// Two big files opened one after the other: the second must not cancel the first's ask.
    #[test]
    fn one_tabs_ask_does_not_cancel_anothers() {
        let mut app = crate::App::new();
        for _ in 0..2 {
            app.tabs.push(crate::Document::untitled());
            app.state.push(Default::default());
        }
        let long_ago = Instant::now().checked_sub(Duration::from_secs(1)).expect("a past instant");
        app.state[0].view.pending_load = Some(long_ago);
        app.state[1].view.pending_load = Some(long_ago);
        app.active = 0;
        app.start_a_pending_load(&egui::Context::default());
        assert!(app.state[0].view.pending_load.is_none(), "the oldest ask was taken up");
        assert!(
            app.state[1].view.pending_load.is_some(),
            "the second tab kept its own ask for the next frame"
        );
    }

    /// The tab on screen is read before tabs that are only waiting their turn.
    #[test]
    fn the_tab_in_front_is_read_before_older_ones() {
        let mut app = crate::App::new();
        for _ in 0..2 {
            app.tabs.push(crate::Document::untitled());
            app.state.push(Default::default());
        }
        let long_ago = Instant::now().checked_sub(Duration::from_secs(5)).expect("a past instant");
        app.state[0].view.pending_load = Some(long_ago);
        app.state[1].view.pending_load =
            Some(Instant::now().checked_sub(Duration::from_secs(1)).unwrap());
        app.active = 1;
        app.start_a_pending_load(&egui::Context::default());
        assert!(app.state[1].view.pending_load.is_none(), "the visible tab went first");
        assert!(app.state[0].view.pending_load.is_some(), "the older tab waits its turn");
    }
}
