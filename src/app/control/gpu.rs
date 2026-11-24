//! What the GPU backend says when it cannot do something.
//!
//! wgpu delivers device errors to a handler installed on the device, and its default handler
//! panics: "Failed to wait for GPU to come idle before reconfiguring the Surface" took the whole
//! window down mid-drag, which is a known upstream behaviour (downstream projects fixed it by
//! capturing surface errors and retrying on the next frame — see `Surface::configure`). A resize
//! that cannot reconfigure the swap chain in one frame is worth a log line, not the reader's
//! unsaved work, so this handler records the error and the next frame tries again.

use std::sync::atomic::{AtomicUsize, Ordering};

/// How many errors are kept: a storm can report the same failure every frame.
const LIMIT: usize = 32;

static SEEN: AtomicUsize = AtomicUsize::new(0);

/// The file the errors are appended to, beside the panic log.
pub(crate) fn path() -> std::path::PathBuf {
    std::env::temp_dir().join("just-open-gpu.log")
}

/// The stall log, so a freeze and a rejected surface land on one timeline.
fn stall_path() -> std::path::PathBuf {
    std::env::temp_dir().join("just-open-stalls.log")
}

/// The line one error is written as, or nothing once the limit is reached.
pub(crate) fn line(seen: usize, report: &str) -> Option<String> {
    (seen < LIMIT).then(|| format!("[gpu] #{seen}: {report}"))
}

/// Record one error the backend reported, and how many were seen before it.
pub(crate) fn record(report: &str) {
    let seen = SEEN.fetch_add(1, Ordering::Relaxed);
    if let Some(text) = line(seen, report) {
        append(&text);
        // Beside the stall log as well: "the window froze for two seconds" and "the surface could
        // not be reconfigured" are the same event, and they are only provable in one file.
        let first = report.lines().find(|line| !line.trim().is_empty()).unwrap_or(report);
        if let Ok(mut file) =
            std::fs::OpenOptions::new().create(true).append(true).open(stall_path())
        {
            use std::io::Write;
            let _ = writeln!(file, "gpu-reject {} {first}", seen);
        }
    }
    if seen + 1 == LIMIT {
        append("[gpu] further errors of this launch are not written");
    }
}

/// Append one line to the file, ignoring a disk that will not take it: a log is not worth a panic.
fn append(line: &str) {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path()) {
        use std::io::Write;
        let _ = writeln!(file, "{stamp} {line}");
    }
}

#[cfg(test)]
#[path = "gpu_tests.rs"]
mod tests;
