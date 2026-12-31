//! The plain text configuration's own body pieces.
//!
//! The text configuration is the one that shows a file byte for byte, so its input gate and its
//! per-frame application live here rather than in the shell: the pointer, the keyboard, the
//! clipboard and the IME are the plain body's business, and a configuration that draws a page of
//! its own answers those questions in its own module.
//!
//! Text *drawing* stays in `crate::app::view` as a shared library for the plain body. The rendered
//! Markdown page owns its run layout and painting in `configure::markdown::flow`; the two share
//! caret-blink state, not the whole drawing path.

mod apply;
mod document_node;
mod frame;
mod input;
mod key_route;
pub(crate) mod keys;
mod model;
#[path = "overlay/overlays.rs"]
pub(crate) mod overlays;
mod pointer;
mod pointer_gesture;
pub(crate) mod render;
pub(crate) mod session;
pub(crate) mod strip;
mod text_gate;
mod wrap_tail;

// The body was written against `app::view` and still says `super::…`; one alias block keeps the
// move a move. These names are what the body reads, and Phase 2.3 rewrites it into plain names.
pub(crate) use crate::app::find::mapping::Mapping;
pub(crate) use crate::app::ui::context_menu;
pub(crate) use crate::app::view::viewer;
pub(crate) use crate::app::view::viewer_hit;
pub(crate) use crate::app::{viewer_cache, viewer_cues, viewer_settings};
pub(crate) use crate::doc_model::auto_indent;
pub(crate) use crate::doc_model::auto_pair;
pub(crate) use crate::doc_model::doc;
pub(crate) use crate::doc_model::doc::Doc;
pub(crate) use crate::doc_model::doc::multi;
pub(crate) use crate::doc_model::range::Range;
pub(crate) use crate::geometry::coords;
pub(crate) use crate::job;
pub(crate) use crate::text_edit::TextEdit;
pub(crate) use crate::view::{text_util, viewer_metrics, visual_width, wrap_map};

pub(crate) use self::apply::{Applied, Frame, apply};
pub(crate) use self::frame::{FrameStart, Settled, show};
pub(crate) use self::input::{Canvas, dragging_text};
pub(crate) use self::render::PlainRender;
pub(crate) use crate::app::view::viewer_ime::ime;

#[cfg(test)]
mod tests {
    /// The gate is the plain body's, not the shell's: a page configuration answers the pointer
    /// and the keyboard in its own module, so these two files must not come back to `app/view`.
    #[test]
    fn the_input_gate_lives_with_the_plain_configuration() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        assert!(root.join("src/configure/plain/input.rs").is_file());
        assert!(root.join("src/configure/plain/apply.rs").is_file());
        assert!(!root.join("src/app/view/viewer_input.rs").exists(), "the gate moved out");
        assert!(!root.join("src/app/view/viewer_apply.rs").exists(), "and so did its apply");
    }

    /// The plain body is offered by the configuration, not chosen by the shell. Before this hook
    /// existed `DefaultConfigure::render` answered `None` and the shell fell through to a branch of
    /// its own; the renderer being `Some` here is what lets that branch go.
    #[test]
    fn the_plain_configuration_offers_its_own_body() {
        let plain = crate::CONFIGURES
            .iter()
            .position(|configure| configure.name() == "默认")
            .expect("the registry names the plain configuration");
        let text = crate::Document::untitled();
        assert!(
            crate::CONFIGURES[plain].render(&text).is_some(),
            "a text file is drawn by a renderer the configuration hands out"
        );
    }

    /// The bottom strip and prompt row are chrome: the shell owns their widgets even though the
    /// facts they show come from the plain body and the Helix session.
    #[test]
    fn the_strip_and_prompt_are_drawn_by_the_shell() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let strip = std::fs::read_to_string(root.join("src/app/ui/chrome/strip.rs"))
            .expect("the shell draws the status strip");
        assert!(strip.contains("fn status_strip"));
        let hints = std::fs::read_to_string(root.join("src/app/ui/chrome/hints.rs"))
            .expect("the shell draws the prompt row");
        assert!(hints.contains("fn hints_strip"));
        let paint = std::fs::read_to_string(root.join("src/configure/plain/strip.rs"))
            .expect("the plain configuration still paints the two bars");
        assert!(paint.contains("fn paint_bars"));
        assert!(!paint.contains("impl App"), "the strip body belongs to the shell");
    }
}
