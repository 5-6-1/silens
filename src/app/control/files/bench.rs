//! Stage 0: the measurement harness.
//!
//! `SILENS_BENCH=1 silens` runs without a window and prints how long opening and
//! laying out a file costs. Numbers first: every later decision (window size, rope,
//! virtualised viewport) is guesswork without them.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use egui::FontId;
use silens::types::document::Document;

use crate::highlight;

/// How big the samples are, and what they look like.
/// Added when `SILENS_BENCH_HUGE` is set: the sizes a read-only mode has to cover, and
/// the ones where laying the whole file out is no longer a fair per-frame comparison.
const HUGE_SIZES: [(usize, Shape, &str); 4] = [
    (32, Shape::LongLine, "32 MB long line"),
    (64, Shape::LongLine, "64 MB long line"),
    (128, Shape::LongLine, "128 MB long line"),
    (256, Shape::LongLine, "256 MB long line"),
];

const SIZES: [(usize, Shape, &str); 3] = [
    (1, Shape::Cjk, "1 MB CJK line"),
    (4, Shape::Code, "4 MB code lines"),
    (16, Shape::LongLine, "16 MB long line"),
];

/// The three text shapes that matter: dense CJK, ordinary code, and very long lines.
#[derive(Clone, Copy)]
enum Shape {
    Cjk,
    Code,
    LongLine,
}

/// Runs the benchmark when the environment asks for it. Returns whether it ran, so the
/// caller can skip the window.
pub(crate) fn run_if_requested() -> bool {
    if std::env::var_os("SILENS_BENCH").is_none() {
        return false;
    }
    run();
    true
}

fn run() {
    // A headless context is enough to lay text out: fonts and shaping do not need a
    // window, which is exactly what makes this a cheap, repeatable measurement.
    let ctx = egui::Context::default();
    crate::app::fonts::install_fonts(&ctx, None);
    // egui builds its font atlas at the first pass; laying text out needs one
    // open pass, and no window is involved.
    ctx.begin_pass(Default::default());
    ctx.fonts_mut(|_| ());
    println!(
        "{:<16} {:>9} {:>10} {:>14} {:>14} {:>10} {:>16}",
        "sample", "lines", "open ms", "64 KB ms", "32 KB ms", "rows/s", "whole file ms"
    );
    println!();
    println!(
        "{:<16} {:>12} {:>12} {:>14} {:>12}",
        "sample", "read ms", "decode ms", "line index ms", "bytes"
    );
    let mut sizes: Vec<(usize, Shape, &str)> = SIZES.to_vec();
    if std::env::var_os("SILENS_BENCH_HUGE").is_some() {
        sizes.extend(HUGE_SIZES);
    }
    for (megabytes, shape, label) in sizes {
        let bytes = megabytes * 1024 * 1024;
        let text = sample(bytes, shape);
        let path = temp_path(megabytes);
        let _ = std::fs::write(&path, text.as_bytes());

        // What opening costs: read + decode + build the line index.
        // Reading once first separates our cost from the OS inspecting a brand
        // new file (Defender does this on first access).
        let _ = std::fs::read(&path);
        let started = Instant::now();
        let mut doc = Document::open(&path).expect("open sample");
        let _ = doc.load_text_window(0, crate::WINDOW_BYTES);
        let opened = started.elapsed();
        let lines = match doc.data() {
            silens::types::document::Data::Text(text) => text.line_count(),
            _ => 0,
        };

        // What one keystroke costs, for both window sizes under consideration.
        let small = window_slice(&text, crate::WINDOW_BYTES / 2);
        let large = window_slice(&text, crate::WINDOW_BYTES);
        let (small_time, _) = layout_window(&ctx, small);
        let (window_time, rows) = layout_window(&ctx, large);
        let rows_per_second = if window_time.as_secs_f64() > 0.0 {
            (rows as f64 / window_time.as_secs_f64()) as u64
        } else {
            0
        };

        // What the old design cost: lay out the whole buffer. Past 32 MB that is minutes of
        // work, so the huge samples report the window cost only.
        let whole = if megabytes <= 16 { layout_window(&ctx, &text).0 } else { Duration::ZERO };

        println!(
            "{label:<16} {lines:>9} {:>10.1} {:>14.1} {:>10.1} {rows_per_second:>10} {:>16.1}",
            millis(opened),
            millis(window_time),
            millis(small_time),
            millis(whole),
        );
        phases(&path);
        if megabytes <= 128 {
            document_phase(&ctx, &path);
        }
        let _ = std::fs::remove_file(&path);
    }
}

/// Where the time goes on open: reading the bytes, decoding them, indexing lines.
fn phases(path: &std::path::Path) {
    let started = Instant::now();
    let bytes = std::fs::read(path).unwrap_or_default();
    let read = started.elapsed();

    let started = Instant::now();
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let decode = started.elapsed();

    let started = Instant::now();
    let mut starts = Vec::with_capacity(text.len() / 40);
    starts.push(0usize);
    for (index, byte) in text.bytes().enumerate() {
        if byte == b'\n' {
            starts.push(index + 1);
        }
    }
    let index_time = started.elapsed();

    println!(
        "{:<16} {:>12.1} {:>12.1} {:>14.1} {:>12}",
        path.file_stem().map_or_else(String::new, |name| name.to_string_lossy().into_owned()),
        millis(read),
        millis(decode),
        millis(index_time),
        bytes.len(),
    );
}

/// Lay a slice of text out exactly the way the editor does, and report how long it took
/// together with the number of rows produced.
fn layout_window(ctx: &egui::Context, text: &str) -> (Duration, usize) {
    let font = FontId::monospace(13.0);
    let line_height = crate::app::view::viewer_metrics::row_metrics_at(ctx, &font).height;
    let job = highlight::highlighter().job(text, Some("txt"), font, line_height);
    let started = Instant::now();
    let galley = ctx.fonts_mut(|fonts| fonts.layout_job(job));
    (started.elapsed(), galley.rows.len())
}

/// The bytes the editor would hold for one window: the start of the buffer.
fn window_slice(text: &str, bytes: usize) -> &str {
    let end = bytes.min(text.len());
    let mut end = end.min(text.len());
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

/// The document the viewer now uses: load, one keystroke, and the caret maths.
fn document_phase(ctx: &egui::Context, path: &std::path::Path) {
    let started = Instant::now();
    let mut doc = match crate::app::doc::Doc::load(path) {
        Ok(doc) => doc,
        Err(error) => {
            println!("  document load failed: {error}");
            return;
        }
    };
    let loaded = started.elapsed();
    let lines = doc.line_count();

    // One keystroke at the end of the document: the worst case for a rope.
    let started = Instant::now();
    for _ in 0..20 {
        let end = doc.line_count().saturating_sub(1);
        let column = doc.line_text(end).chars().count();
        doc.move_caret(doc.index_of(end, column), false);
        let end = doc.caret();
        let _ = doc.commit_typing(crate::app::doc::TextEdit::new(end, end, "x"));
    }
    let typing = started.elapsed() / 20;

    // A frame: the visible rows, laid out one by one.
    let font = FontId::monospace(13.0);
    let started = Instant::now();
    for line in 0..40.min(lines) {
        // What the viewer draws: only the characters that fit the window.
        let text = doc.line_prefix(line, 240);
        let _ = ctx.fonts_mut(|fonts| fonts.layout_job(plain_job(&text, &font)));
    }
    let frame = started.elapsed();

    println!(
        "  document: load {:.1} ms, keystroke {:.3} ms, 40 rows {:.2} ms, {} lines",
        millis(loaded),
        millis(typing),
        millis(frame),
        lines
    );
}
fn plain_job(text: &str, font: &egui::FontId) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    job.append(text, 0.0, egui::TextFormat { font_id: font.clone(), ..Default::default() });
    job
}
fn millis(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1000.0
}

fn temp_path(megabytes: usize) -> PathBuf {
    std::env::temp_dir().join(format!("silens-bench-{megabytes}.txt"))
}

/// Deterministic sample text, about `bytes` long.
fn sample(bytes: usize, shape: Shape) -> String {
    let mut out = String::with_capacity(bytes + 128);
    let mut counter = 0usize;
    while out.len() < bytes {
        counter += 1;
        match shape {
            Shape::Cjk => {
                out.push_str(&format!("Line {counter}: a CJK paragraph for measuring layout cost, with punctuation, digits 123 and ascii abc.\n"));
            }
            Shape::Code => {
                out.push_str(&format!(
                    "    let value_{counter}: usize = compute({counter}, &context)?; // note\n"
                ));
            }
            Shape::LongLine => {
                out.push_str(&format!("line {counter}: "));
                for _ in 0..200 {
                    out.push_str("averylongtokenwithoutanyspaces");
                }
                out.push('\n');
            }
        }
    }
    // Trim to a character boundary: the samples hold multi-byte characters.
    let mut end = (bytes + 64).min(out.len());
    while end > 0 && !out.is_char_boundary(end) {
        end -= 1;
    }
    out.truncate(end);
    out
}
