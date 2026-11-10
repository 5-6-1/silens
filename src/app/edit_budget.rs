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

/// Measured cost of loading: ~49 ms for 32 MB, and linear in size.
const MS_PER_MB: f64 = 49.0 / 32.0;

/// What switching to an editing configuration would do.
#[derive(Debug, PartialEq)]
pub(crate) enum Plan {
    /// The whole file is already in memory; nothing to do.
    Ready,
    /// Load it whole: this is the pause the reader is choosing.
    Load { megabytes: f64, estimate_ms: f64 },
    /// Refuse: the file is past the memory guard, so editing it would edit a fragment.
    Refuse { megabytes: f64, limit_mb: u64 },
}

/// Decide what an editing configuration means for a file of `size` bytes.
pub(crate) fn plan(size: u64, whole: bool) -> Plan {
    if whole {
        return Plan::Ready;
    }
    if size > crate::MAX_LOADED_BYTES {
        return Plan::Refuse {
            megabytes: size as f64 / 1_048_576.0,
            limit_mb: crate::MAX_LOADED_BYTES / 1_048_576,
        };
    }
    let megabytes = size as f64 / 1_048_576.0;
    Plan::Load { megabytes, estimate_ms: megabytes * MS_PER_MB }
}

/// The sentence shown in the status bar for a plan.
pub(crate) fn message(plan: &Plan) -> Option<String> {
    match plan {
        Plan::Ready => None,
        Plan::Load { megabytes, estimate_ms } => Some(format!(
            "已可编辑：整篇载入 {megabytes:.0} MB（约 {estimate_ms:.0} ms）；超过 {} MB 的文件只提供只读",
            crate::READ_ONLY_BYTES / 1_048_576
        )),
        Plan::Refuse { megabytes, limit_mb } => Some(format!(
            "保持只读：文件 {megabytes:.0} MB 超过可编辑上限 {limit_mb} MB —— 编辑需要整篇装入内存，\
             否则保存会把未载入的部分覆盖掉。可以先把文件切分，或用其它编辑器"
        )),
    }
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
        // 40 MB: past the read-only threshold, inside the guard.
        let Plan::Load { megabytes, estimate_ms } = plan(40 * MB, false) else {
            panic!("40 MB should be loadable");
        };
        assert!((megabytes - 40.0).abs() < 0.01);
        assert!(
            (50.0..=70.0).contains(&estimate_ms),
            "~1.5 ms per MB puts 40 MB near 61 ms, not {estimate_ms}"
        );
    }

    #[test]
    fn a_file_past_the_guard_is_refused_with_the_limit_in_the_sentence() {
        let plan = plan(150 * MB, false);
        assert_eq!(plan, Plan::Refuse { megabytes: 150.0, limit_mb: 128 });
        let text = message(&plan).expect("a refusal says why");
        assert!(text.contains("128 MB"), "{text}");
        assert!(text.contains("保持只读"), "{text}");
    }

    #[test]
    fn the_load_message_names_the_threshold_too() {
        let text = message(&plan(40 * MB, false)).expect("a load says what it costs");
        assert!(text.contains("40 MB"), "{text}");
        assert!(text.contains("32"), "the read-only threshold is worth repeating: {text}");
    }
}
