//! The keys a helix card owns, kept apart so the drawing file stays readable.

/// Static rows become owned ones so a card can also list names the reader owns (tabs).
pub(super) fn pair_rows(rows: &[(&str, &str)]) -> Vec<(String, String)> {
    rows.iter().map(|(key, what)| ((*key).to_owned(), (*what).to_owned())).collect()
}

/// Removes the keys `pick` claims from this frame and folds them into one number.
pub(super) fn take_keys(ctx: &egui::Context, pick: impl Fn(egui::Key) -> Option<i32>) -> i32 {
    let facts = crate::configure::input_facts::InputFacts::capture(ctx);
    let mut sum = 0;
    {
        let events = facts.events();
        for event in events.iter() {
            match event {
                crate::configure::input::InputEvent::Key { key, pressed: true, modifiers }
                    if !modifiers.command =>
                {
                    if let Some(value) = pick((*key).into()) {
                        sum += value;
                    }
                }
                _ => {}
            }
        }
    }
    facts.retain(|event| match event {
        crate::configure::input::InputEvent::Key { key, pressed: true, modifiers }
            if !modifiers.command =>
        {
            pick((*key).into()).is_none()
        }
        _ => true,
    });
    sum
}
