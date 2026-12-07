//! The write half of a configuration: what an *editing* configuration adds to its rendering.
//!
//! Editing is not the renderer's business — a `.md` renders as CommonMark and is edited as
//! text, a `.csv` renders as a table and is edited as text — so an editing configuration is a
//! rendering one that says `editable()` and then asks the shell for what only the shell can
//! give it: a place in the menu bar, the words in the bottom strip, the key mode it wants, and
//! its own floating layers. Everything else it draws and edits itself.
//!
//! No caller yet: Phase 2 moves the editors onto this trait, so it is declared empty on purpose.

#![allow(dead_code)]

use super::{Command, RenderConfigure};
use crate::app::view::companion::Companion;

/// One tool a configuration puts in the menu-bar strip.
#[derive(Clone, Copy)]
pub struct Tool {
    pub label: &'static str,
    pub hint: &'static str,
    pub action: crate::Action,
}

/// One piece of the bottom strip, in the order the configuration wants them.
#[derive(Clone)]
pub struct StripPiece {
    pub text: String,
    /// Drawn quieter: a hint rather than a fact.
    pub dim: bool,
}

impl StripPiece {
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into(), dim: false }
    }
    pub fn dim(text: impl Into<String>) -> Self {
        Self { text: text.into(), dim: true }
    }
}

/// What a configuration asks the shell for, beyond drawing its own body.
///
/// A configuration is one trait implementation: it renders, and — when it says `editable()` —
/// it edits too. Rendering configurations leave every hook below at its default, which is what
/// "a rendering configuration is not editable" means in practice. The shell reads these and
/// never asks a configuration for its name.
pub trait Configure: RenderConfigure {
    /// Whether this configuration edits the document rather than only showing it.
    fn editable(&self) -> bool {
        false
    }

    /// Whether this configuration shows the text but refuses every change: an editing
    /// configuration without the write half.
    ///
    /// Derived, never declared. It used to be a third flag beside `aspect()` and `editable()`,
    /// and the read-only configuration answered "editing" to one and "not editable" to the
    /// other — a contradiction no test caught, because a configuration could state all three
    /// independently. Now the answer is computed from those two, so it cannot disagree with
    /// them: a configuration that presents an editing side and does not edit is read-only, and
    /// nothing else is.
    fn read_only(&self) -> bool {
        self.aspect().edits() && !self.editable()
    }
    /// Which side a tab of this configuration opens on when the switch lands on it.
    ///
    /// A configuration that edits opens on its editing side, because that is what the reader
    /// came to do. One that is written *through* its rendered face — a page that has to be
    /// turned over before it can be typed on — says `false` and shows the page first.
    fn opens_editing(&self) -> bool {
        true
    }
    /// Tools this editing configuration puts in the menu bar. The shell draws them after its
    /// own; a configuration that wants none leaves this empty and the bar is unchanged.
    fn tools(&self) -> Vec<Tool> {
        Vec::new()
    }
    /// What this configuration wants said in the bottom strip, left to right.
    fn strip(&self) -> Vec<StripPiece> {
        Vec::new()
    }
    /// What this configuration puts beside its body when the reader asks for the comparison.
    ///
    /// The answer is the configuration's, because only it knows whether its bytes are worth
    /// mirroring. Most have nothing to put there, which is the default and also the truth.
    fn companion(&self) -> Companion {
        Companion::Outline
    }

    /// The key mode this configuration is edited in. `None` means "whatever the reader chose".
    ///
    /// Only the plain text view answers `None`: the mode's normal-state keys are a way of editing
    /// *bytes*, and every other configuration paints something that is not a row of characters —
    /// a page, a grid, a tree, a picture, a hex dump — where `d` deleting a character it cannot
    /// show is a lie. Those edit the way every editor does, so the default is [`KeyMode::Normal`]
    /// and only [`DefaultConfigure`](crate::configure::DefaultConfigure) and the read-only
    /// text view hand the keyboard back to the reader's setting.
    fn key_mode(&self) -> Option<crate::settings::KeyMode> {
        Some(crate::settings::KeyMode::Normal)
    }
    /// Whether this configuration's popup offers the syntax hint box.
    ///
    /// Highlighting is the plain text view's own business: it is the one body drawn as rows of
    /// characters, so it is the one that can be told "read this file as rust". A page, a grid or a
    /// tree paints its own shapes from its own parser, so a hint there would name a language
    /// nothing reads. Asked as its own question rather than derived from `editable()`, because
    /// Markdown and the table editor are editable and still have no use for it.
    fn syntax_field(&self) -> bool {
        false
    }

    /// Draw this configuration's own floating layers for this frame, and answer whether one of
    /// them is a modal that must keep the body out of the way.
    ///
    /// The host is handed over because a layer may *answer* something — a dialog that writes a link
    /// needs a way to write it — and only the host can reach the document.
    fn overlays(&self, _ctx: &egui::Context, _host: &mut dyn super::Host) -> bool {
        false
    }

    /// The document commands this configuration puts in the menu bar's middle slot.
    ///
    /// A configuration with nothing to say there draws nothing and the slot stays as it was. The
    /// buttons are its own business; the shell only runs the command that comes back, so it never
    /// needs to know what a "bold" is.
    fn document_tools(&self, _ui: &mut egui::Ui) -> Option<Command> {
        None
    }
}
