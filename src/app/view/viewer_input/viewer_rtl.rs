use egui::text::Galley;
use std::sync::Arc;
pub(crate) const EDGE_MARGIN: f32 = 8.0;
pub(crate) fn pure(text: &str) -> bool {
    if !crate::text::bidi::may_be_rtl(text) {
        return false;
    }
    let runs = crate::text::bidi::visual_runs(text);
    runs.len() == 1 && runs[0].rtl()
}
pub(crate) fn shown(galley: Arc<Galley>) -> Arc<Galley> {
    let mut mirrored = (*galley).clone();
    mirrored.mirror_rows();
    Arc::new(mirrored)
}
