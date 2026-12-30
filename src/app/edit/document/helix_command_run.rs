//! Running a command the `:` prompt parsed. The prompt only names the verb; the work belongs to the
//! App, and these are the same entry points the menu and the key map already use.

use crate::App;
use crate::configure::plain::keys::helix_command::{self, Command};

/// Take the command the prompt parked this frame and run it, if there is one.
pub(crate) fn run(app: &mut App, ctx: &egui::Context) {
    match helix_command::take(ctx) {
        Some(Command::Write) => app.save(),
        Some(Command::WriteQuit) => {
            app.save();
            app.request_close(app.active);
        }
        Some(Command::Quit) => app.request_close(app.active),
        Some(Command::ForceQuit) => app.close(app.active),
        Some(Command::QuitAll) => {
            // The window asks before it drops unsaved work; going through it keeps one answer for
            // "close with changes".
            let pending = crate::Pending::Quit;
            if app.any_dirty() {
                app.pending = Some(pending);
            } else {
                app.finish_pending(pending, ctx);
            }
        }
        Some(Command::WriteAll) => {
            let active = app.active;
            for index in 0..app.tabs.len() {
                let dirty = app
                    .state
                    .get(index)
                    .is_some_and(|state| state.edit.dirty && !state.file.untitled);
                if dirty {
                    app.active = index;
                    app.save();
                }
            }
            app.active = active;
        }
        Some(Command::New) => app.new_untitled(),
        Some(Command::BufferNext) => app.next_tab(),
        Some(Command::BufferPrevious) => app.previous_tab(),
        Some(Command::BufferClose) => app.request_close(app.active),
        Some(Command::Open) => app.apply(crate::Action::OpenFile, ctx),
        Some(Command::OpenPath(path)) => app.open(std::path::PathBuf::from(path)),
        None => {}
    }
}
