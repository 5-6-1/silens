//! Feeding the IME composition to the document, and pointing the candidate window at the caret.
//!
//! The composition belongs to the IME, not to the key translator: the preedit *replaces* the range
//! the document tracks for it, so a repeated event cannot double anything.

use egui::Rect;

use crate::doc_model::doc::Doc;

/// Feed the IME composition to the document and point the candidate window at the
/// caret. Returns whether the text changed.
pub(crate) fn ime(ui: &egui::Ui, doc: &mut Doc, caret_rect: Rect) -> bool {
    let trace = std::env::var_os("SILENS_IME_LOG").is_some();
    if trace {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static CALLS: AtomicUsize = AtomicUsize::new(0);
        let call = CALLS.fetch_add(1, Ordering::Relaxed) + 1;
        let events = ui.input(|input| {
            input.events.iter().filter(|event| matches!(event, egui::Event::Ime(_))).count()
        });
        eprintln!(
            "[input] ime() call #{call}: {events} events, pass={} completed={}",
            ui.ctx().current_pass_index(),
            ui.ctx().cumulative_pass_nr()
        );
    }
    let mut changed = false;
    for event in ui.input(|input| input.events.clone()) {
        if let egui::Event::Ime(ime) = event {
            match ime {
                // The composition is text in the document, owned by the IME: every event
                // *replaces* that range, so a repeated event cannot double anything.
                egui::ImeEvent::Preedit { text, .. } => {
                    if trace {
                        eprintln!("[input] preedit {text:?}");
                    }
                    doc.ime_preedit(&text);
                    changed = true;
                }
                egui::ImeEvent::Commit(text) => {
                    if trace {
                        eprintln!("[input] commit {text:?}");
                    }
                    doc.ime_commit(&text);
                    changed = true;
                }
                _ => {}
            }
        }
    }
    ui.ctx().output_mut(|output| {
        output.ime = Some(egui::output::IMEOutput {
            purpose: egui::IMEPurpose::Normal,
            rect: caret_rect,
            cursor_rect: caret_rect,
            should_interrupt_composition: false,
        });
    });
    changed
}
