//! One truth: the tests that keep the drawing and the report reading the same selection.
//!
//! The bytes of the source are asserted here on purpose. A pixel test proves the frame it ran; it
//! says nothing about the next file someone writes. These four small checks fail the moment a
//! display path goes back to the buffer's own caret, which is the exact mistake that cost a day.

/// The files that turn the selection into pixels or into a report.
const DISPLAY: &[(&str, &str)] = &[
    ("viewer.rs", include_str!("../../../../app/view/glide/viewer.rs")),
    ("viewer_cues.rs", include_str!("../../../../app/view/render/viewer_cues.rs")),
    ("viewer_input_frame.rs", include_str!("../../../../app/view/glide/viewer_input_frame.rs")),
    ("viewer_debug.rs", include_str!("../../../../app/view/glide/viewer_debug.rs")),
    ("viewer_selection.rs", include_str!("../../../../app/view/viewer_input/viewer_selection.rs")),
    ("viewer_caret.rs", include_str!("../../../../app/view/glide/viewer_caret.rs")),
    ("view_snapshot.rs", include_str!("../../../../app/view/layout/view_snapshot.rs")),
];

#[test]
fn no_display_path_reads_the_buffer_caret() {
    for (name, source) in DISPLAY {
        assert!(
            !source.contains("doc.caret()"),
            "{name} reads the buffer's caret; a reversed range's two ends are different cells, so \
             ask `helix_state::caret` instead"
        );
    }
}

#[test]
fn the_band_the_block_and_the_report_share_one_reader() {
    for (name, source, needle) in [
        ("viewer_selection.rs", DISPLAY[4].1, "helix_state::selection"),
        ("viewer_caret.rs", DISPLAY[5].1, "helix_state::caret"),
        ("view_snapshot.rs", DISPLAY[6].1, "helix_state::selection"),
    ] {
        assert!(source.contains(needle), "{name} must read {needle}");
    }
}
