//! The rendered page's focus and IME field: the fallback input path behind its event-driven typing.

/// What the keyboard asked for this frame.
pub(crate) enum Action {
    Nothing,
    Insert(String),
    Backspace,
    Delete,
}

/// A zero-size, borderless field that can hold focus and the IME for the rendered page.
///
/// Ordinary typing, paste, deletion and IME commits are read first from the page's event stream
/// (see `page::page_keys`). This field remains the focus and IME fallback and can return an
/// [`Action`] when it observes an edit.
pub(crate) struct Typing {
    id: egui::Id,
    text: String,
    pub(crate) focused: bool,
    wanted: bool,
}

impl Typing {
    pub(crate) fn new() -> Self {
        Self {
            id: egui::Id::unique("silens/markdown-typing"),
            text: String::new(),
            focused: false,
            wanted: false,
        }
    }

    /// Ask for the focus on the next frame, e.g. after a click on the page.
    pub(crate) fn focus(&mut self) {
        self.wanted = true;
    }

    /// The field's id, so the page can tell whether some other widget has taken the keyboard.
    pub(crate) fn id(&self) -> egui::Id {
        self.id
    }

    /// Draw the field and answer what the keyboard asked for.
    pub(crate) fn frame(&mut self, ui: &mut egui::Ui) -> Action {
        self.text.clear();
        let (rect, _) = ui.allocate_exact_size(egui::Vec2::ZERO, egui::Sense::click());
        let field = egui::TextEdit::singleline(&mut self.text)
            .align(egui::Align2::LEFT_TOP)
            .id(self.id)
            .frame(egui::Frame::NONE)
            .desired_width(0.0)
            .font(egui::FontId::proportional(1.0));
        let response = ui.put(rect, field);
        if self.wanted {
            response.request_focus();
            self.wanted = false;
        }
        self.focused = response.has_focus();
        if !self.focused {
            return Action::Nothing;
        }
        if !self.text.is_empty() {
            return Action::Insert(std::mem::take(&mut self.text));
        }
        if crate::configure::input_facts::InputFacts::capture(ui.ctx()).pressed(egui::Key::Backspace)
        {
            return Action::Backspace;
        }
        if crate::configure::input_facts::InputFacts::capture(ui.ctx()).pressed(egui::Key::Delete) {
            return Action::Delete;
        }
        Action::Nothing
    }
}
