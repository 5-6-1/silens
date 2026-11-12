//! Loading a big file whole, in the background, with the progress shown.
//!
//! A large file opens read-only so the window appears at once. Its own configuration needs the whole
//! text, and reading 150 MB on the UI thread freezes the window; this module reads it on a worker,
//! reports how far it got, and hands the text back when it is done. The tab stays read-only until
//! then — the switch happens when there is something to switch to.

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
