//! The keys that carry no text: hx's Ctrl- chords and Alt- verbs.
//!
//! `Event::Text` never describes them, so the translator's character table cannot see them; they
//! are read straight off the key events and handed to the piece that acts on them.

use super::helix::Step;

/// What this frame's key events asked for.
#[derive(Default)]
pub(crate) struct Chords {
    /// `Ctrl-a` / `Ctrl-x`: what to add to the digit under the cursor.
    pub(crate) bump: Option<i64>,
    /// `Alt-.`: run the last motion again.
    pub(crate) repeat: bool,
    /// `Alt-K`: the `K` prompt the other way, dropping the selections that match.
    pub(crate) drop_matching: bool,
    /// `Alt-s`: split every selection on the line endings, with no prompt.
    pub(crate) split_newline: bool,
    /// A verb a chord named: the shape verbs, and the ones hx spells with `Alt-`.
    pub(crate) step: Option<Step>,
    /// `Ctrl-o` / `Ctrl-i`: walk the jumplist backward (`Some(false)`) or forward (`Some(true)`).
    pub(crate) jump: Option<bool>,
    /// `Ctrl-s`: hx's `save_selection`, which pushes the current selection onto the jumplist.
    pub(crate) save_selection: bool,
    /// `Ctrl-c` / `Alt-c`: comment out the lines the selections cover, or take the comments back.
    pub(crate) comment: bool,
}

impl Chords {
    pub(crate) fn is_empty(&self) -> bool {
        self.bump.is_none()
            && !self.repeat
            && !self.drop_matching
            && !self.split_newline
            && self.step.is_none()
            && self.jump.is_none()
            && !self.save_selection
            && !self.comment
    }
}

/// Whether hx's chord table binds this Ctrl key, whatever the frame ends up doing with it.
///
/// `Ctrl-c` is comments, `Ctrl-o`/`Ctrl-i` the jumplist, `Ctrl-a`/`Ctrl-x` the number step. The
/// classic table asks before it acts, so one press never means two things here.
///
/// `Ctrl-s` is not in this set even though `read` binds it: hx spells `save_selection` on that
/// chord and it keeps running, but the window's save runs as well (`helix_owns` says why).
pub(crate) fn owns(key: egui::Key) -> bool {
    matches!(key, egui::Key::A | egui::Key::X | egui::Key::C | egui::Key::O | egui::Key::I)
}

/// Read this frame's chords. While inserting, the editor owns the keys and none of these run.
pub(crate) fn read(ui: &egui::Ui, inserting: bool) -> Chords {
    let mut chords = Chords::default();
    if inserting {
        return chords;
    }
    ui.input(|input| {
        for event in &input.events {
            // The platform turns `Ctrl-x` and `Ctrl-c` into clipboard events before any code sees
            // a key: egui-winit's `is_cut_command` wants Ctrl with *no* shift, so a plain `Ctrl-x`
            // arrives as `Event::Cut` and never as `Key::X`. That is why the chord looked dead
            // while `Ctrl-Shift-X` worked, and what hx means by the two chords is what runs here.
            match event {
                egui::Event::Cut => {
                    chords.bump = Some(-1);
                    continue;
                }
                egui::Event::Copy => {
                    chords.comment = true;
                    continue;
                }
                _ => {}
            }
            let egui::Event::Key { key, pressed: true, modifiers, .. } = event else {
                continue;
            };
            match key {
                egui::Key::A if modifiers.ctrl => chords.bump = Some(1),
                egui::Key::X if modifiers.ctrl => chords.bump = Some(-1),
                // hx's jumplist: `C-o` is `jump_backward`, `C-i` (and `tab`) `jump_forward`.
                egui::Key::O if modifiers.ctrl => chords.jump = Some(false),
                egui::Key::I if modifiers.ctrl => chords.jump = Some(true),
                // `C-s` in normal mode is `save_selection` (`Ctrl-s` is not a save-file in hx):
                // it pushes where the selection is, so `C-o` can come back to it.
                egui::Key::S if modifiers.ctrl => chords.save_selection = true,
                // hx's `C-c` is `toggle_comments`. (`A-c` is `change_selection_noyank` in normal
                // mode; hx only spells `toggle_line_comments` on `A-c` inside select mode.)
                egui::Key::C if modifiers.ctrl => chords.comment = true,
                // `Alt-.` is hx's `repeat_last_motion`.
                egui::Key::Period if modifiers.alt => chords.repeat = true,
                // `Alt-K` is hx's `remove_selections`, the `K` prompt the other way.
                egui::Key::K if modifiers.alt => chords.drop_matching = true,
                // `Alt-s` is hx's `split_selection_on_newline`: one selection per line.
                egui::Key::S if modifiers.alt => chords.split_newline = true,
                egui::Key::Semicolon if modifiers.alt => chords.step = Some(Step::FlipSelections),
                egui::Key::Colon if modifiers.alt => chords.step = Some(Step::ForwardSelections),
                egui::Key::Comma if modifiers.alt => chords.step = Some(Step::RemovePrimary),
                // `Alt-_` is `Alt-Shift-Minus` on a US layout, and egui keeps the shift apart.
                egui::Key::Minus if modifiers.alt && modifiers.shift => {
                    chords.step = Some(Step::MergeConsecutive);
                }
                egui::Key::Minus if modifiers.alt => chords.step = Some(Step::MergeSelections),
                // `Alt-x` is `shrink_to_line_bounds`; `Alt-J` joins the lines of a selection.
                egui::Key::X if modifiers.alt => chords.step = Some(Step::ShrinkToLineBounds),
                egui::Key::J if modifiers.alt => chords.step = Some(Step::JoinSelections),
                // `Alt-u` / `Alt-U` are hx's `earlier` / `later`: the history walk, which keeps
                // the change the undo stack would have dropped reachable on the way back.
                egui::Key::U if modifiers.alt && modifiers.shift => {
                    chords.step = Some(Step::Later);
                }
                egui::Key::U if modifiers.alt => chords.step = Some(Step::Earlier),
                // `` Alt-` `` is `switch_to_uppercase`.
                egui::Key::Backtick if modifiers.alt => chords.step = Some(Step::UpperCase),
                // `Alt-d` / `Alt-c` are the no-yank pair; `Alt-C` copies onto the line above.
                egui::Key::D if modifiers.alt => chords.step = Some(Step::DeleteNoyank),
                egui::Key::C if modifiers.alt && modifiers.shift => {
                    chords.step = Some(Step::CopyOnPrevLine { count: 1 });
                }
                egui::Key::C if modifiers.alt => chords.step = Some(Step::ChangeNoyank),
                // `Alt-*` is `Alt-Shift-8` on a US layout, and egui has no `Asterisk` key.
                egui::Key::Num8 if modifiers.alt && modifiers.shift => {
                    chords.step = Some(Step::SearchSelection);
                }
                // `Alt-(` and `Alt-)` are `Alt-Shift-9` and `Alt-Shift-0` on a US layout; egui
                // has no paren key of its own, and hx spells the pair backward and forward.
                egui::Key::Num9 if modifiers.alt && modifiers.shift => {
                    chords.step = Some(Step::RotateForward);
                }
                egui::Key::Num0 if modifiers.alt && modifiers.shift => {
                    chords.step = Some(Step::RotateBackward);
                }
                _ => {}
            }
        }
    });
    chords
}

#[cfg(test)]
#[path = "helix_chords_tests.rs"]
mod tests;
