//! The plain text configuration's own body pieces.
//!
//! The text configuration is the one that shows a file byte for byte, so its input gate and its
//! per-frame application live here rather than in the shell: the pointer, the keyboard, the
//! clipboard and the IME are the plain body's business, and a configuration that draws a page of
//! its own answers those questions in its own module.
//!
//! Text *drawing* stays in `crate::app::view` as a library: a row, a caret and a selection band are
//! geometry, and both bodies share them.

mod apply;
mod input;

pub(crate) use self::apply::{Applied, Frame, apply};
pub(crate) use self::input::{Canvas, dragging_text};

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
}
