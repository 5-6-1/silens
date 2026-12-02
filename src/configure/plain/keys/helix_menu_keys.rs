//! The keys a helix card owns, kept apart so the drawing file stays readable.

/// Static rows become owned ones so a card can also list names the reader owns (tabs).
pub(super) fn pair_rows(rows: &[(&'static str, &'static str)]) -> Vec<(String, String)> {
    rows.iter().map(|(key, what)| ((*key).to_owned(), (*what).to_owned())).collect()
}

/// Removes the keys `pick` claims from this frame and folds them into one number.
pub(super) fn take_keys(ctx: &egui::Context, pick: impl Fn(egui::Key) -> Option<i32>) -> i32 {
    ctx.input_mut(|input| {
        let mut sum = 0;
        input.events.retain(|event| match event {
            egui::Event::Key { key, pressed: true, modifiers, .. } if !modifiers.command => {
                match pick(*key) {
                    Some(value) => {
                        sum += value;
                        false
                    }
                    None => true,
                }
            }
            _ => true,
        });
        sum
    })
}
