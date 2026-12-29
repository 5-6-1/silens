use super::*;
use std::time::{Duration, Instant};

/// Poll like a frame would, until the job stops being in flight.
fn wait<T>(job: &mut Job<T>) -> Polled<T> {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        match job.poll() {
            Polled::Running if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(1));
            }
            other => return other,
        }
    }
}

#[test]
fn a_job_hands_over_the_answer_the_worker_produced() {
    let mut job = Job::spawn("answer", 0, |_| 7u64);
    assert_eq!(wait(&mut job), Polled::Done(7));
}

#[test]
fn a_job_that_is_still_working_says_so_instead_of_blocking_the_frame() {
    let (gate, held) = channel::<()>();
    let mut job = Job::spawn("held", 0, move |_| {
        let _ = held.recv();
        1u64
    });
    assert_eq!(job.poll(), Polled::Running);
    drop(gate);
    assert_eq!(wait(&mut job), Polled::Done(1));
}

#[test]
fn a_worker_that_dies_without_answering_is_reported_lost() {
    let mut job = Job::spawn("lost", 0, |_| -> u64 { panic!("worker died") });
    assert_eq!(wait(&mut job), Polled::Lost);
}

#[test]
fn an_answer_known_up_front_still_comes_out_of_a_job() {
    let mut job = Job::ready("ready", 42u64);
    assert_eq!(job.poll(), Polled::Done(42));
}

#[test]
fn progress_is_a_fraction_of_the_total_it_was_given() {
    let progress = Progress::new(200);
    assert_eq!(progress.fraction(), Some(0.0));
    progress.report(50);
    assert_eq!(progress.fraction(), Some(0.25));
    progress.finish();
    assert_eq!(progress.fraction(), Some(1.0));
}

#[test]
fn progress_is_unknown_while_nobody_has_said_a_total() {
    let progress = Progress::new(0);
    progress.report(9);
    assert_eq!(progress.fraction(), None);
    assert_eq!(progress.done(), 9);
}

#[test]
fn a_worker_that_finishes_leaves_a_full_bar_behind() {
    let mut job = Job::spawn("full", 100, |_| ());
    assert_eq!(wait(&mut job), Polled::Done(()));
    assert_eq!(job.fraction(), Some(1.0));
}

#[test]
fn a_batch_hands_over_every_piece_and_then_says_it_is_done() {
    let mut batch = Batch::spawn("pieces", 0, |sender, _| {
        for piece in 1..=3u64 {
            if !sender.send(piece) {
                return;
            }
        }
    });
    let mut seen = Vec::new();
    while batch.drain(|piece| seen.push(piece)) {}
    assert_eq!(seen, vec![1, 2, 3]);
}

#[test]
fn work_stops_when_nobody_is_listening_any_more() {
    let (report, told) = channel::<usize>();
    let batch = Batch::spawn("abandoned", 0, move |sender, _| {
        let mut sent = 0;
        for piece in 1..=1000usize {
            if !sender.send(piece) {
                break;
            }
            sent += 1;
        }
        let _ = report.send(sent);
    });
    drop(batch);
    let sent = told.recv_timeout(Duration::from_secs(5)).expect("the worker stops");
    assert!(sent < 1000, "stopped after {sent} of 1000");
}

#[test]
fn dropping_a_job_cancels_its_progress_flag_for_the_worker() {
    let (started, running) = channel::<()>();
    let (seen, observed) = channel::<bool>();
    let job = Job::spawn("cancelled", 0, move |progress| {
        let _ = started.send(());
        let deadline = Instant::now() + Duration::from_secs(5);
        while !progress.cancelled() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(1));
        }
        let _ = seen.send(progress.cancelled());
    });
    running.recv_timeout(Duration::from_secs(5)).expect("the worker started");
    drop(job);
    let cancelled =
        observed.recv_timeout(Duration::from_secs(5)).expect("the worker observed the drop");
    assert!(cancelled, "dropping the job tells its worker to stop");
}
