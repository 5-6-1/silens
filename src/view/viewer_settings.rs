//! What a view needs to know, and what one frame did.
//!
//! They live apart from the drawing code so the viewer stays readable, and because both the
//! edit side and the render side construct the same settings — that is the mechanism behind
//! "the render side is a restricted edit side".

use egui::FontId;

use super::mapping::Mapping;
use super::syntax_rows::SyntaxRows;
use crate::folds::Folds;
use crate::theme;

/// What the view needs to know that is not in the document.
pub(crate) struct ViewSettings<'a> {
    pub(crate) font_size: f32,
    /// The body font (family and size) of the active configuration.
    pub(crate) font: FontId,
    pub(crate) palette: &'a theme::Palette,
    /// Where the view is scrolled, in pixels, as stored for this tab.
    pub(crate) offset: f32,
    /// Horizontal scroll of the text, in points.
    pub(crate) x_offset: f32,
    /// The eased thickness of this tab's scrollbars.
    pub(crate) look: &'a mut crate::configure::scroll_look::Look,
    pub(crate) editable: bool,
    /// Whether this frame draws the caret and its row band.
    ///
    /// Not the same question as `editable`: a read-only configuration refuses the change but
    /// still says where the reader is, so the caret is drawn on a page that cannot be typed on.
    pub(crate) caret: bool,
    /// Whether this frame draws the line numbers. A column too narrow for them spends the width
    /// on the code instead: the number is a convenience, the code is the thing being compared.
    pub(crate) gutter: bool,
    /// Whether to colour the rows by syntax, and which syntax.
    pub(crate) highlight: Option<String>,
    /// Search hits as byte ranges, and which one is current.
    pub(crate) matches: &'a [(usize, usize)],
    pub(crate) current_match: usize,
    /// Shaped rows, so a keystroke re-shapes only the row that changed.
    pub(crate) rows: &'a mut super::viewer_cache::RowCache,
    /// Enter and Tab belong to the find bar while it is open.
    pub(crate) block_enter: bool,
    /// The indentation one Enter step carries, when this file is code. None for prose: a
    /// newline is then just a newline.
    pub(crate) indent: Option<&'a str>,
    /// Whether soft wrap is on for this tab.
    pub(crate) wrap_enabled: bool,
    /// The visual-line map, built here because only this frame knows the text width.
    pub(crate) wrap_cache: &'a mut Option<super::wrap_map::WrapMap>,
    /// The width the map was last offered. A map is only built once the width holds still.
    pub(crate) wrap_width: &'a mut f32,
    /// The document row that must stay at the top while a fresh index is measured.
    pub(crate) wrap_pin: Option<&'a mut Option<usize>>,
    /// A background thread is filling the wrap index: the frame must not step it too.
    pub(crate) wrap_measured_elsewhere: bool,
    /// The blocks this tab has folded away; a view built for a test has none.
    pub(crate) folds: Option<&'a mut Folds>,
    /// The parser state that carries a comment or a string across rows; a test view has none
    /// and colours each row on its own.
    pub(crate) syntax: Option<&'a mut SyntaxRows>,
    /// The caret this tab last scrolled into view. A different caret is followed; the
    /// same caret is left alone, so the wheel and the scrollbar can move the view freely.
    pub(crate) followed: &'a mut usize,
    /// When this tab's caret was last woken, so it blinks like every other editor's. `None` in a
    /// test view, which draws a caret but has no frames to blink across.
    pub(crate) woken: Option<&'a super::caret_blink::Woken>,
    /// The width table of a row too long to measure at once. `None` in a test view, and for
    /// every file whose rows are short enough to measure as they are drawn.
    pub(crate) row_width: Option<&'a mut Option<super::row_width::RowWidth>>,
    /// The bracket depth of every row walked so far, for rainbow brackets. `None` in a test view
    /// and when the reader has turned them off.
    pub(crate) brackets: Option<&'a mut super::brackets::Depths>,
    /// The completion list, when this tab can be typed into. A test view has none, which is
    /// also why a test never opens a popup it cannot see.
    pub(crate) complete: Option<&'a mut super::complete::Popup>,
    /// The symbols the outline found, as the popup's most specific tier.
    pub(crate) symbols: &'a [String],
    /// The language's reserved words, by the syntax this tab is coloured with.
    pub(crate) keywords: &'static str,
    /// Language-server diagnostics for this file, in byte offsets over the current text.
    pub(crate) diagnostics: &'a [crate::lsp::Diagnostic],
    /// Language-server inlay hints, rendered as quiet labels beside the code they describe.
    pub(crate) inlays: &'a [crate::lsp::LspInlayHint],
    /// This page's plain key-layer state, owned by the tab's configuration instance and lent
    /// to the frame that draws and types into the page.
    pub(crate) session: Option<&'a mut crate::configure::plain::session::PlainSession>,
}

impl ViewSettings<'_> {
    /// The visual-line map, when wrap is on for this tab.
    pub(crate) fn wrap(&self) -> Option<&super::wrap_map::WrapMap> {
        // An index that stopped at a row longer than it can cover is not a wrap: the rest of
        // that row has nowhere to be drawn, so the page goes back to horizontal scrolling and
        // the caller names the row that forced it.
        self.wrap_enabled
            .then(|| self.wrap_cache.as_ref().filter(|map| map.long_row().is_none()))
            .flatten()
    }

    /// How rows and visual lines meet this frame: wrapped, folded, or one to one.
    pub(crate) fn mapping(&self) -> Mapping<'_> {
        Mapping::new(self.wrap(), self.folds.as_deref())
    }
}

impl crate::view::canvas_settings::CanvasSettings for ViewSettings<'_> {
    fn font_size(&self) -> f32 {
        self.font_size
    }

    fn font(&self) -> FontId {
        self.font.clone()
    }

    fn offset(&self) -> f32 {
        self.offset
    }

    fn x_offset(&self) -> f32 {
        self.x_offset
    }
}

/// What the shell copies or reads before it builds a frame's [`ViewSettings`].
///
/// The borrows the settings need live in the tab's view (rows, wrap, folds, syntax, completion),
/// so assembly takes that one field instead of the whole tab state and leaves the editor model
/// free to be borrowed for the paint call.
pub(crate) struct ViewInputs<'a> {
    pub(crate) font_size: f32,
    pub(crate) font: FontId,
    pub(crate) editable: bool,
    pub(crate) read_only: bool,
    pub(crate) highlight: Option<String>,
    pub(crate) matches: &'a [(usize, usize)],
    pub(crate) current_match: usize,
    pub(crate) block_enter: bool,
    pub(crate) indent: Option<&'a str>,
    pub(crate) wrap_on: bool,
    pub(crate) symbols: &'a [String],
    pub(crate) keywords: &'static str,
    pub(crate) diagnostics: &'a [crate::lsp::Diagnostic],
    pub(crate) inlays: &'a [crate::lsp::LspInlayHint],
    /// Whether a configured language service owns completion for this document.
    pub(crate) lsp_completion: bool,
}

/// The copied inputs for one text frame, owned by the shell's text-view assembly until it draws.
pub(crate) struct TextPaint {
    pub(crate) font_size: f32,
    pub(crate) font: FontId,
    pub(crate) read_only: bool,
    pub(crate) highlight: Option<String>,
    pub(crate) matches: Vec<(usize, usize)>,
    pub(crate) current_match: usize,
    pub(crate) block_enter: bool,
    pub(crate) indent_unit: String,
    pub(crate) wrap_on: bool,
    pub(crate) symbols: Vec<String>,
    pub(crate) keywords: &'static str,
    pub(crate) diagnostics: Vec<crate::lsp::Diagnostic>,
    pub(crate) inlays: Vec<crate::lsp::LspInlayHint>,
    pub(crate) lsp_completion: bool,
}

impl TextPaint {
    /// Lend the copied inputs to one frame as the borrows the view settings need.
    pub(crate) fn inputs(&self, editable: bool) -> ViewInputs<'_> {
        ViewInputs {
            font_size: self.font_size,
            font: self.font.clone(),
            editable,
            read_only: self.read_only,
            highlight: self.highlight.clone(),
            matches: &self.matches,
            current_match: self.current_match,
            block_enter: self.block_enter,
            indent: self.highlight.as_ref().map(|_| self.indent_unit.as_str()),
            wrap_on: self.wrap_on,
            symbols: &self.symbols,
            keywords: self.keywords,
            diagnostics: &self.diagnostics,
            inlays: &self.inlays,
            lsp_completion: self.lsp_completion,
        }
    }
}

/// What one frame did, so the caller can persist the result.
pub(crate) struct ViewOutcome {
    pub(crate) changed: bool,
    pub(crate) offset: f32,
    pub(crate) x_offset: f32,
    /// A click on a fold arrow: the row whose block should open or close.
    pub(crate) fold_toggle: Option<usize>,
    /// An action picked from the right-click menu; the caller applies it like a menu bar item.
    pub(crate) menu: Option<crate::Action>,
    /// What the wrap index is doing, for the spinner in the middle of the view.
    pub(crate) wrap: super::wrap_hold::Phase,
    /// The row that stopped the wrap index for being longer than it can cover. The caller turns
    /// wrap off for the tab and says so, because the alternative is a page that silently drops
    /// everything past the index's cut.
    pub(crate) long_row: Option<usize>,
    /// Bottom edge of the caret cell on screen. Language popups use the same geometry as the
    /// caret, so they follow scrolling, horizontal travel, wrapping and folds together.
    pub(crate) caret_anchor: Option<egui::Pos2>,
    /// The word character under a resting pointer, when the editor may show language hovers.
    pub(crate) pointer_hover: Option<crate::lsp::hover::PointerHover>,
    /// What this frame painted on the text view, for `--cmd view` to read back.
    pub(crate) snapshot: crate::app::view::view_snapshot::Snapshot,
}

impl ViewOutcome {
    /// Gather what one frame did into the record the caller persists.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        changed: bool, offset: f32, x_offset: f32, fold_toggle: Option<usize>,
        menu: Option<crate::Action>, wrap: super::wrap_hold::Phase, long_row: Option<usize>,
        caret_anchor: Option<egui::Pos2>, pointer_hover: Option<crate::lsp::hover::PointerHover>,
        snapshot: crate::app::view::view_snapshot::Snapshot,
    ) -> Self {
        Self {
            changed,
            offset,
            x_offset,
            fold_toggle,
            menu,
            wrap,
            long_row,
            caret_anchor,
            pointer_hover,
            snapshot,
        }
    }
}
