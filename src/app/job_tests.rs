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
