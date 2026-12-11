//! Painting brackets by the depth they sit at: the job is recoloured, not over-painted.
//!
//! A bracket is one glyph inside a run of syntax-coloured text, so the only way to give it its
//! own colour is to split the layout job around it. Splitting keeps the style of the run (weight,
//! italics, background) and only changes the foreground, which is what a bracket should be.

use egui::text::{ByteIndex, LayoutJob, LayoutSection};

use super::brackets::Mark;

/// Recolour every bracket in `job`, whose text is `text`.
///
/// `marks` are byte offsets into that same text, so the two must come from one scan of one row.
pub(crate) fn apply(job: &mut LayoutJob, text: &str, marks: &[Mark]) {
    if marks.is_empty() {
        return;
    }
    let limit = text.len();
    let mut sections: Vec<LayoutSection> = Vec::with_capacity(job.sections.len() + marks.len());
    for section in &job.sections {
        let start = section.byte_range.start.0;
        let end = section.byte_range.end.0.min(limit);
        let mut at = start;
        while at < end {
            let next = marks.iter().find(|mark| mark.at >= at);
            match next {
                Some(mark) if mark.at + mark.len <= end => {
                    if mark.at > at {
                        sections.push(plain(section, at, mark.at));
                    }
                    let mut format = section.format.clone();
                    format.color = crate::theme::bracket(mark.depth.max(0) as usize);
                    sections.push(LayoutSection {
                        leading_space: 0.0,
                        wrap_indent: 0.0,
                        byte_range: ByteIndex(mark.at)..ByteIndex(mark.at + mark.len),
                        format,
                    });
                    at = mark.at + mark.len;
                }
                _ => {
                    sections.push(plain(section, at, end));
                    at = end;
                }
            }
        }
    }
    job.sections = sections;
}

/// A copy of `section` limited to `from..to`, with no leading space.
fn plain(section: &LayoutSection, from: usize, to: usize) -> LayoutSection {
    LayoutSection {
        leading_space: 0.0,
        wrap_indent: 0.0,
        byte_range: ByteIndex(from)..ByteIndex(to),
        format: section.format.clone(),
    }
}
