//! One way to run work off the UI thread.
//!
//! Every background thing in this program used to invent its own thread, its own channel and its
//! own three-state `try_recv` match: hashing, outline, big load, wrap measuring, find scanning.
//! They differed only in the payload, so they share this instead — one spawn, one poll, one
//! progress, one place that can say how long the work took.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::Instant;

/// How far along a worker is. Shared with the worker, read by the frame.
#[derive(Debug, Default)]
pub(crate) struct Progress {
    done: AtomicU64,
    total: AtomicU64,
    cancelled: AtomicBool,
}

impl Progress {
    pub(crate) fn new(total: u64) -> Arc<Self> {
        Arc::new(Self {
            done: AtomicU64::new(0),
            total: AtomicU64::new(total),
            cancelled: AtomicBool::new(false),
        })
    }

    /// Tell the worker to stop. Set by whoever drops the job, and checked by long-running work
    /// between chunks so a tab closed or reconfigured does not keep its worker busy.
    pub(crate) fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
    }

    pub(crate) fn cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Acquire)
    }

    /// Record absolute progress. Work that learns its total late sets that first.
    pub(crate) fn report(&self, done: u64) {
        self.done.store(done, Ordering::Relaxed);
    }

    pub(crate) fn done(&self) -> u64 {
        self.done.load(Ordering::Relaxed)
    }

    pub(crate) fn total(&self) -> u64 {
        self.total.load(Ordering::Relaxed)
    }

    /// `None` while no total is known (a worker that has not said yet).
    pub(crate) fn fraction(&self) -> Option<f32> {
        let total = self.total();
        (total > 0).then(|| (self.done() as f32 / total as f32).min(1.0))
    }

    pub(crate) fn finish(&self) {
        let total = self.total();
        if total > 0 {
            self.report(total);
        }
    }
}

/// What a poll found out. `Lost` is a worker that died without answering: the caller must stop
/// waiting for it rather than keep a job that will never finish.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Polled<T> {
    Done(T),
    Running,
    Lost,
}

/// One piece of work on one worker thread.
#[derive(Debug)]
pub(crate) struct Job<T> {
    rx: Receiver<T>,
    progress: Arc<Progress>,
    name: &'static str,
    started: Instant,
}

impl<T: Send + 'static> Job<T> {
    /// Run `work` on a worker. Everything the work needs moves into the closure; it reports
    /// progress through the `Progress` it is handed.
    pub(crate) fn spawn(
        name: &'static str, total: u64, work: impl FnOnce(&Progress) -> T + Send + 'static,
    ) -> Self {
        let (tx, rx) = channel();
        let progress = Progress::new(total);
        let shared = Arc::clone(&progress);
        std::thread::spawn(move || {
            let answer = work(&shared);
            shared.finish();
            // The receiver is gone only if the tab closed; dropping the answer is right then.
            let _ = tx.send(answer);
        });
        Self { rx, progress, name, started: Instant::now() }
    }

    /// An answer that is already known. Used where a document type can answer without a worker,
    /// so callers do not need two code paths.
    pub(crate) fn ready(name: &'static str, answer: T) -> Self {
        let (tx, rx) = channel();
        let _ = tx.send(answer);
        Self { rx, progress: Progress::new(0), name, started: Instant::now() }
    }
}

impl<T> Job<T> {
    pub(crate) fn poll(&mut self) -> Polled<T> {
        match self.rx.try_recv() {
            Ok(answer) => {
                self.log_elapsed();
                Polled::Done(answer)
            }
            Err(TryRecvError::Empty) => Polled::Running,
            Err(TryRecvError::Disconnected) => {
                self.log_elapsed();
                Polled::Lost
            }
        }
    }

    pub(crate) fn fraction(&self) -> Option<f32> {
        self.progress.fraction()
    }

    fn log_elapsed(&self) {
        log(self.name, self.started);
    }
}

impl<T> Drop for Job<T> {
    fn drop(&mut self) {
        self.progress.cancel();
    }
}

/// One line per finished job, when timing is asked for. The only clock a worker is judged by.
fn log(name: &'static str, started: Instant) {
    if std::env::var_os("SILENS_TIMING").is_some() {
        eprintln!("[job] {name} {:.0} ms", started.elapsed().as_secs_f64() * 1000.0);
    }
}

/// The sending end of a [`Batch`]: work that reports as it goes, and stops when nobody listens.
#[derive(Debug)]
pub(crate) struct Batcher<T> {
    tx: std::sync::mpsc::Sender<T>,
}

impl<T> Batcher<T> {
    /// Hand over one batch. False means the receiver is gone and the work should stop.
    pub(crate) fn send(&self, batch: T) -> bool {
        self.tx.send(batch).is_ok()
    }
}

/// Work that hands back many batches before it finishes — an index being measured, a file being
/// searched. The frame drains what has arrived and asks again next frame.
#[derive(Debug)]
pub(crate) struct Batch<T> {
    rx: Receiver<T>,
    progress: Arc<Progress>,
    name: &'static str,
    started: Instant,
}

impl<T: Send + 'static> Batch<T> {
    /// Run `work` on a worker, handing it the sending end and a progress meter.
    pub(crate) fn spawn(
        name: &'static str, total: u64, work: impl FnOnce(Batcher<T>, &Progress) + Send + 'static,
    ) -> Self {
        let (tx, rx) = channel();
        let progress = Progress::new(total);
        let shared = Arc::clone(&progress);
        std::thread::spawn(move || work(Batcher { tx }, &shared));
        Self { rx, progress, name, started: Instant::now() }
    }

    /// Take everything that has arrived. False means the worker has finished: the caller can drop
    /// this batch.
    pub(crate) fn drain(&mut self, mut on_batch: impl FnMut(T)) -> bool {
        loop {
            match self.rx.try_recv() {
                Ok(batch) => on_batch(batch),
                Err(TryRecvError::Empty) => return true,
                Err(TryRecvError::Disconnected) => {
                    self.log_elapsed();
                    return false;
                }
            }
        }
    }

    pub(crate) fn progress(&self) -> &Arc<Progress> {
        &self.progress
    }

    fn log_elapsed(&self) {
        log(self.name, self.started);
    }
}

impl<T> Drop for Batch<T> {
    fn drop(&mut self) {
        self.progress.cancel();
    }
}

#[cfg(test)]
#[path = "job_tests.rs"]
mod job_tests;
