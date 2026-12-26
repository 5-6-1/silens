//! Whether a file can move from the read-only view to being edited, and what it costs.
//!
//! The read-only configuration exists because loading a large file whole is what makes the window
//! stop feeling instant; the threshold is measured (`docs/bench-baseline.md`), not guessed. Two
//! things were wrong when a reader switched to editing from the configuration menu:
//!
//! - a file larger than the memory guard silently switched anyway, with only a 64 KB window loaded,
//!   so "editable" meant "editing a fragment that saving would write back over the whole file";
//! - a file between the thresholds switched with a sentence that did not say what it was about to
//!   do, so the pause it caused looked like a hang.
//!
//! This module is the decision, in one place, so both can be tested without a window.

use crate::i18n::{self, Val};

/// Measured cost of loading: ~49 ms for 32 MB, and linear in size.
const MS_PER_MB: f64 = 49.0 / 32.0;

/// What switching to an editing configuration means, said before it happens.
#[derive(Debug, PartialEq)]
pub(crate) enum Plan {
    /// The whole file is already in memory; nothing to do.
    Ready,
    /// Load it whole: this is the pause and the memory the reader is agreeing to.
    Load { megabytes: f64, estimate_ms: f64, memory_mb: f64 },
}

/// Decide what an editing configuration means for a file of `size` bytes.
///
/// There is no refusal: opening a file for editing is a legitimate thing to ask for, and
/// refusing it — which is what this used to do above the memory guard — took the decision away
/// from the only person who knows how much memory the machine has. What the caller gets
/// instead is the cost, up front.
///
/// A rope holds the text plus its chunks and its undo trail; 2.5x the file is the measured
/// order of magnitude for an editing session, so that is what the warning says.
pub(crate) fn plan(size: u64, whole: bool) -> Plan {
    if whole {
        return Plan::Ready;
    }
    let megabytes = size as f64 / 1_048_576.0;
    Plan::Load { megabytes, estimate_ms: megabytes * MS_PER_MB, memory_mb: megabytes * 2.5 }
}

/// The sentence shown in the status bar for a plan.
pub(crate) fn message(plan: &Plan) -> Option<String> {
    match plan {
        Plan::Ready => None,
        Plan::Load { megabytes, estimate_ms, memory_mb } => Some(i18n::tf(
            "editable-now",
            &[
                ("mb", Val::Str(rounded(*megabytes))),
                ("ms", Val::Str(rounded(*estimate_ms))),
                ("mem", Val::Str(rounded(*memory_mb))),
            ],
        )),
    }
}

/// Format a measured cost for a sentence: three or four significant digits, no raw float tail.
///
/// These numbers are estimates read at a glance in the status bar; `0.0012063980102539063 MB`
/// buries the useful part and makes a small cost look like a diagnostic dump.
fn rounded(value: f64) -> String {
    let decimals = if value >= 100.0 {
        0
    } else if value >= 10.0 {
        1
    } else if value >= 1.0 {
        2
    } else if value >= 0.01 {
        3
    } else {
        4
    };
    let text = format!("{value:.decimals$}");
    if !text.contains('.') {
        return text;
    }
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const MB: u64 = 1_048_576;

    #[test]
    fn a_file_already_in_memory_needs_no_plan() {
        assert_eq!(plan(40 * MB, true), Plan::Ready);
    }

    #[test]
    fn a_file_between_the_thresholds_is_loaded_with_its_cost_named() {
        let Plan::Load { megabytes, estimate_ms, memory_mb } = plan(40 * MB, false) else {
            panic!("40 MB should be loadable");
        };
        assert!((megabytes - 40.0).abs() < 0.01);
        assert!(
            (50.0..=70.0).contains(&estimate_ms),
            "~1.5 ms per MB puts 40 MB near 61 ms, not {estimate_ms}"
        );
        assert!((90.0..=110.0).contains(&memory_mb), "2.5x of 40 MB is ~100, not {memory_mb}");
    }

    #[test]
    fn a_file_past_the_old_guard_is_now_a_warning_not_a_refusal() {
        // The reader may open anything they own for editing; the message must say what it costs,
        // and it must not claim the file stays read-only.
        let plan = plan(150 * MB, false);
        assert!(matches!(plan, Plan::Load { .. }), "150 MB must be loadable now: {plan:?}");
        let text = message(&plan).expect("a load says what it costs");
        assert!(text.contains("150 MB"), "{text}");
        assert!(text.contains("内存"), "the memory cost belongs in the sentence: {text}");
        assert!(!text.contains("保持只读"), "no refusal any more: {text}");
    }

    #[test]
    fn a_cost_is_rounded_before_it_reaches_the_sentence() {
        let text = message(&plan(150 * MB, false)).expect("a load says what it costs");
        assert!(text.contains("150 MB"), "{text}");
        assert!(text.contains("375 MB"), "{text}");
        assert!(text.contains("230 ms"), "{text}");
        assert!(!text.contains(".0000"), "raw float tail leaked into the status line: {text}");

        let small = message(&plan(1_265, false)).expect("a file below a megabyte still loads");
        assert!(small.contains("0.0012 MB"), "{small}");
        assert!(!small.contains("00000"), "the small cost is rounded too: {small}");
    }
}
