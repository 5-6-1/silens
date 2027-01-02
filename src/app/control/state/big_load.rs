//! Loading a big file whole, in the background, with the progress shown.
//!
//! A large file opens read-only so the window appears at once. Its own configuration needs the whole
//! text, so this module reads it on a worker, reports progress, and hands the text back. The tab
//! stays read-only until then — the switch happens when there is something to switch to.

use crate::app::shell_port::ShellPort;
use crate::configure::input::InputEvent;
use crate::configure::input_facts::InputFacts;
use crate::{CONFIGURES, Data, ForcedReadOnly, Mode};

/// One load in flight, for one tab.
pub(crate) struct BigLoad {
    /// The tab it belongs to.
    pub(crate) tab: usize,
    /// The configuration to switch to once the text is here.
    pub(crate) target: usize,
    /// Bytes on disk, for the fraction and the label.
    megabytes: f64,
    /// Whether the reader asked for this read, or it is the automatic one.
    ///
    /// Both are worth a progress line in the status bar; only the reader's own request is worth a
    /// card in the middle of the text. A file that loads itself while being opened must not put
    /// anything over the words it is showing.
    pub(crate) manual: bool,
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
    /// Start at most one pending read, and let the tab in front take the disk from any other.
    ///
    /// One at a time on purpose: opening three big files should fill them in turn, not make three
    /// workers fight for the disk while the reader is trying to scroll one of them.
    pub(crate) fn start_a_pending_load(&mut self, shell: &dyn ShellPort, input: &InputFacts<'_>) {
        // Nothing but the tab in front gets to hold the disk. A read of a file nobody is looking at
        // must not keep the reader waiting for the one they are: drop it, and let that tab ask
        // again the next time it is looked at (every switch asks).
        let front_asks =
            self.state.get(self.active).is_some_and(|state| state.view.pending_load.is_some());
        if self.abandons_the_background_load(front_asks) {
            self.loads.clear();
            shell.request_repaint();
        }
        if !self.loads.is_empty() {
            return;
        }
        self.start_the_oldest_ask(shell, input);
    }

    /// Whether a read that is running has to give way to the tab in front.
    fn abandons_the_background_load(&self, front_asks: bool) -> bool {
        front_asks && self.loads.iter().any(|load| load.tab != self.active)
    }

    /// The reader picked an editing configuration on a file that is still a mapping: read it now.
    ///
    /// The automatic path can afford to wait for the window to settle; a click on 默认 cannot — the
    /// reader asked, so the answer starts in the same frame and may show its progress.
    pub(crate) fn start_the_reader_load(&mut self, tab: usize) {
        let Some(size) = self.tabs.get(tab).map(crate::Document::size) else {
            return;
        };
        let guarded = self
            .state
            .get(tab)
            .is_some_and(|state| state.file.forced_read_only == ForcedReadOnly::Large);
        if size < crate::READ_ONLY_BYTES || !guarded {
            return;
        }
        let (in_memory, busy) = match self.state.get(tab) {
            Some(state) => (
                state.edit.editor.as_ref().is_some_and(|doc| doc.mapped_arc().is_none()),
                state.view.pending_load.is_some(),
            ),
            None => return,
        };
        if in_memory || busy || self.loads.iter().any(|load| load.tab == tab) {
            return;
        }
        if let Some(state) = self.state.get_mut(tab) {
            state.view.pending_load = None;
        }
        self.start_big_load(tab, true);
    }

    /// Start at most one pending read, the tab in front first and the rest oldest ask first.
    fn start_the_oldest_ask(&mut self, shell: &dyn ShellPort, input: &InputFacts<'_>) {
        // A key, not any event: the window being focused is an event too, and treating that as
        // "the reader is editing" made every huge file load itself the moment it opened.
        let typed = input.any_event(|event| {
            matches!(event, InputEvent::Key { pressed: true, .. } | InputEvent::Text(_))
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
                shell.request_repaint_after(SETTLE);
            }
            return;
        };
        if let Some(state) = self.state.get_mut(tab) {
            state.view.pending_load = None;
        }
        self.start_big_load(tab, false);
    }
}

impl BigLoad {
    /// A load that has already finished, for tests that only care about which tab it names.
    #[cfg(test)]
    pub(crate) fn idle_for_test(tab: usize) -> Self {
        let job = super::job::Job::ready("big load", Err(String::from("not read")));
        Self { tab, target: 0, megabytes: 0.0, manual: false, job }
    }

    /// Start reading `path` for `tab`; the worker decodes with `encoding`.
    pub(crate) fn start(
        tab: usize, path: std::path::PathBuf, target: usize, encoding: &'static str, crlf: bool,
    ) -> Self {
        let total = std::fs::metadata(&path).map(|meta| meta.len()).unwrap_or(0);
        let job = super::job::Job::spawn("big load", total, move |progress| {
            read_into_rope(&path, encoding, progress, crlf)
        });
        Self { tab, target, megabytes: total as f64 / 1_048_576.0, manual: false, job }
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

/// Read the file in chunks, decoding and appending each one: the text is never held twice.
fn read_into_rope(
    path: &std::path::Path, encoding: &'static str, progress: &super::job::Progress, crlf: bool,
) -> Result<(crate::app::doc::Doc, crate::Snapshot), String> {
    use std::io::Read;
    let mut file = std::fs::File::open(path).map_err(|error| error.to_string())?;
    let reading = std::time::Instant::now();
    let mut buffer = vec![0u8; CHUNK];
    let mut stream = super::load_stream::Stream::new(encoding);
    let mut read_so_far = 0u64;
    loop {
        if progress.cancelled() {
            return Err(String::from("cancelled"));
        }
        let read = file.read(&mut buffer).map_err(|error| error.to_string())?;
        if read == 0 {
            break;
        }
        stream.feed(&buffer[..read]);
        read_so_far += read as u64;
        progress.report(read_so_far);
        // `SILENS_LOAD_DELAY_MS` slows the read so the progress bar can be photographed on a
        // disk that would otherwise finish before the first repaint.
        if let Some(ms) =
            std::env::var("SILENS_LOAD_DELAY_MS").ok().and_then(|value| value.parse::<u64>().ok())
        {
            std::thread::sleep(std::time::Duration::from_millis(ms));
        }
    }
    let read_ms = reading.elapsed().as_secs_f64() * 1000.0;
    let (rope, hash, len) = stream.finish();
    crate::timing(&format!("big load read {read_ms:.0} ms"));
    let doc = crate::app::doc::Doc::from_rope(rope, encoding);
    Ok((doc, crate::Snapshot { hash, len, crlf }))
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
        let time = crate::configure::input_facts::InputFacts::capture(ui.ctx()).time();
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
        if !super::load_guard::automatic(size) {
            return;
        }
        let Some(state) = self.state.get_mut(tab) else {
            return;
        };
        // A model means the file is already in memory; a pending ask or a running load means
        // there is nothing to add. Only a tab still under the large-file guard asks, and never
        // when the file's own `readonly` parameter is on.
        // A read-only tab still has a document: it paints from the mapping. That stand-in must
        // not be mistaken for "already in memory" — only a rope means the whole text is here.
        let in_memory = state.edit.editor.as_ref().is_some_and(|doc| doc.mapped_arc().is_none());
        if in_memory
            || state.view.pending_load.is_some()
            || state.file.forced_read_only != ForcedReadOnly::Large
            || state.file.readonly == Some(true)
        {
            return;
        }
        state.view.pending_load = Some(std::time::Instant::now());
    }

    pub(crate) fn start_big_load(&mut self, tab: usize, manual: bool) {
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
        if !CONFIGURES[own].aspect().edits() {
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
        let mut load = super::big_load::BigLoad::start(tab, path, own, encoding, crlf);
        load.manual = manual;
        self.loads.push(load);
    }

    pub(crate) fn poll_big_loads(&mut self) -> bool {
        let mut pending = Vec::new();
        for mut load in std::mem::take(&mut self.loads) {
            match load.poll() {
                Some(Ok((doc, saved))) => {
                    let started = std::time::Instant::now();
                    self.finish_big_load(load.tab, load.target, doc, saved);
                    let ms = started.elapsed().as_millis();
                    crate::timing(&format!("install big load: {ms} ms"));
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
            state.file.forced_read_only = ForcedReadOnly::None;
            state.file.readonly = None;
            state.view.pending_load = None;
        }
        if !on_screen {
            return;
        }
        self.mode = Mode::Edit;
        self.focus_editor = true;
        self.release_instance(self.active);
        self.notice_info(format!("已载入整篇 · {}", CONFIGURES[target].name()));
    }
}

#[cfg(test)]
#[path = "big_load_tests.rs"]
mod big_load_tests;
