//! Pointer hover: a short rest over a word asks the server, and leaving the word closes the
//! card. Hovering is opportunistic, so answers for a word the pointer has left are ignored
//! instead of surfacing as errors.

use super::transport::{HoverOrigin, Pending};
use super::{LspHost, PopupKind, documents, edit, query};
use crate::App;
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// How long the pointer rests on a word before a hover request is sent.
pub(crate) const POINTER_DELAY: Duration = Duration::from_millis(400);
/// How long a card lingers after the pointer leaves its word. The gap between the pointer and
/// the card is tiny, so this is only enough time to cross it without making a departed card
/// feel sticky.
pub(crate) const HOVER_GRACE: Duration = Duration::from_millis(220);

fn lingering(left: Instant, now: Instant) -> bool {
    now.saturating_duration_since(left) < HOVER_GRACE
}

/// What the viewer publishes while the pointer is over a word.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PointerHover {
    /// Byte offset of the word character under the pointer.
    pub(crate) byte: usize,
    /// Screen position to hang the card next to.
    pub(crate) screen: egui::Pos2,
}

/// Pointer facts that decide whether the reader is still working inside a hover card.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct HoverPointer {
    /// Latest pointer position, even while a button is held.
    pub(crate) at: Option<egui::Pos2>,
    /// Where the primary button went down, while a press is in flight.
    pub(crate) press_origin: Option<egui::Pos2>,
}

impl HoverPointer {
    /// True while the pointer rests on the card or drags a selection that started on it.
    pub(crate) fn holds(self, card: Option<egui::Rect>) -> bool {
        let Some(card) = card else { return false };
        self.at.is_some_and(|at| card.contains(at))
            || self.press_origin.is_some_and(|at| card.contains(at))
    }
}

/// One word in one revision of one file. Moving inside the same word keeps this key, so the
/// card does not flicker or ask again for each character.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HoverKey {
    pub(crate) path: PathBuf,
    pub(crate) hash: u64,
    pub(crate) start: usize,
    pub(crate) end: usize,
}

#[derive(Debug)]
pub(crate) struct HoverTrack {
    key: HoverKey,
    screen: egui::Pos2,
    since: Instant,
    requested: bool,
}

/// Word characters for pointer hover. Punctuation stays inert, so `::`, braces and whitespace
/// do not ask the server at every stop of the mouse.
pub(crate) fn is_word_char(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_'
}

/// The byte offset of a word character covering a boundary returned by hit testing.
///
/// The boundary may sit before a word character (left half of its cell) or after one (right
/// half). Whitespace and punctuation return `None`.
pub(crate) fn word_char_at(text: &str, boundary: usize) -> Option<usize> {
    if !text.is_char_boundary(boundary) {
        return None;
    }
    if let Some(ch) = text.get(boundary..).and_then(|rest| rest.chars().next())
        && is_word_char(ch)
    {
        return Some(boundary);
    }
    text.get(..boundary)
        .and_then(|left| left.char_indices().next_back())
        .filter(|(_, ch)| is_word_char(*ch))
        .map(|(at, _)| at)
}

/// The whole word (identifier-like run) containing `byte`.
pub(crate) fn word_at(text: &str, byte: usize) -> Option<(usize, usize)> {
    let start = word_char_at(text, byte)?;
    let mut begin = start;
    for (at, ch) in text[..start].char_indices().rev() {
        if is_word_char(ch) {
            begin = at;
        } else {
            break;
        }
    }
    let mut end = start;
    for (offset, ch) in text[start..].char_indices() {
        if is_word_char(ch) {
            end = start + offset + ch.len_utf8();
        } else {
            break;
        }
    }
    Some((begin, end))
}

impl super::LspSession {
    /// True while a pointer hover is waiting out its rest delay, its answer, or the short
    /// grace period after the pointer left it.
    pub(crate) fn hover_waiting(&self) -> bool {
        self.hover_track.as_ref().is_some_and(|track| !track.requested) || self.hover_left.is_some()
    }

    fn drop_auto_hover(&mut self) {
        if self.hover_active.is_some()
            && matches!(self.popup.as_ref(), Some(popup) if matches!(popup.kind, PopupKind::Hover))
        {
            self.popup = None;
        }
        self.hover_active = None;
        self.hover_anchor = None;
        self.hover_card = None;
        self.hover_left = None;
        self.hover_scroll_fresh = false;
    }

    /// Forget the pointer gesture because a keyboard request now owns the hover card.
    pub(crate) fn forget_pointer_hover(&mut self) {
        self.hover_track = None;
        self.drop_auto_hover();
    }

    /// Close a pointer hover card whose answer was empty (or no longer wanted).
    pub(crate) fn hide_pointer_hover(&mut self) {
        self.drop_auto_hover();
    }

    fn detach_changed_popup(&mut self) {
        let still_hover =
            matches!(self.popup.as_ref(), Some(popup) if matches!(popup.kind, PopupKind::Hover));
        if !still_hover {
            self.hover_active = None;
            self.hover_anchor = None;
            self.hover_card = None;
            self.hover_left = None;
        }
    }
}

impl LspHost {
    /// Advance the pointer hover for one frame. Input comes from the previous frame's paint;
    /// `tick` asks egui to wake again while the rest timer is running.
    pub(crate) fn pointer_hover(
        &mut self, app: &mut App, session: &mut super::LspSession, pointer: HoverPointer,
        now: Instant,
    ) {
        session.detach_changed_popup();
        let blocked = !self.config.enabled || session.rename.is_some();
        if blocked {
            session.drop_auto_hover();
            session.hover_track = None;
            return;
        }
        let own_hover = session.hover_active.is_some()
            && matches!(session.popup.as_ref(), Some(popup) if matches!(popup.kind, PopupKind::Hover));
        // The viewer stops publishing the word once the card takes the pointer. The card is
        // still the reader's target while the pointer is inside its painted rectangle, or while
        // a drag selection that started on the card reaches past its edge.
        if own_hover && pointer.holds(session.hover_card) {
            session.hover_left = None;
            return;
        }
        if !(session.popup.is_none() || own_hover) {
            session.hover_track = None;
            session.hover_left = None;
            return;
        }
        let candidate = self.pointer_hover.and_then(|hover| {
            let ctx = edit::context_with(app, &self.clients)?;
            let (start, end) = word_at(&ctx.text, hover.byte)?;
            let key =
                HoverKey { path: ctx.path.clone(), hash: query::hash_text(&ctx.text), start, end };
            Some((key, hover.screen))
        });
        if own_hover {
            let same_word = candidate.as_ref().is_some_and(|(key, _)| {
                session.hover_track.as_ref().is_some_and(|track| track.key == *key)
            });
            if same_word {
                session.hover_left = None;
                if let Some((_, screen)) = candidate.as_ref() {
                    if let Some(track) = session.hover_track.as_mut() {
                        track.screen = *screen;
                    }
                    session.hover_anchor = Some(*screen);
                }
                return;
            }
            // Moving across a neighbouring word on the way to the card also arrives here.
            // Keep the card briefly; only a pointer that stays outside both word and card
            // closes it.
            let left = *session.hover_left.get_or_insert(now);
            if lingering(left, now) {
                return;
            }
            session.drop_auto_hover();
            session.hover_track = None;
        }
        let Some((key, screen)) = candidate else {
            session.drop_auto_hover();
            session.hover_track = None;
            return;
        };
        if session.hover_track.as_ref().is_none_or(|track| track.key != key) {
            session.drop_auto_hover();
            session.hover_track =
                Some(HoverTrack { key: key.clone(), screen, since: now, requested: false });
        } else {
            if let Some(track) = session.hover_track.as_mut() {
                track.screen = screen;
            }
            if session.hover_active.as_ref() == Some(&key) {
                session.hover_anchor = Some(screen);
            }
        }
        let due = session.hover_track.as_ref().is_some_and(|track| {
            !track.requested && now.saturating_duration_since(track.since) >= POINTER_DELAY
        });
        if !due {
            return;
        }
        let Some(start) = session.hover_track.as_ref().map(|track| track.key.start) else { return };
        let Some(ctx) = edit::context_with(app, &self.clients) else {
            session.drop_auto_hover();
            session.hover_track = None;
            return;
        };
        let (line, character) = documents::position_of(&ctx.text, start);
        let params = serde_json::json!({
            "textDocument": {"uri": super::client::uri(&ctx.path)},
            "position": {"line": line, "character": character},
        });
        let client = &mut self.clients[ctx.client];
        let id = client.request_for("textDocument/hover", params, &ctx.path, session.id);
        if let Some(pending) = client.pending.get_mut(&id) {
            pending.hover = Some(HoverOrigin::Pointer { start });
        }
        if let Some(track) = session.hover_track.as_mut() {
            track.requested = true;
        }
    }
}

impl super::LspSession {
    /// Whether this answer still belongs to the word currently under the pointer.
    pub(crate) fn pointer_hover_wanted(&self, pending: &Pending) -> Option<HoverKey> {
        let HoverOrigin::Pointer { start } = pending.hover? else { return None };
        let track = self.hover_track.as_ref()?;
        (track.requested
            && track.key.start == start
            && track.key.path == pending.path
            && pending.hash == Some(track.key.hash))
        .then(|| track.key.clone())
    }

    /// Mark a pointer answer as the visible hover card. Returns `false` when another popup now
    /// owns the screen, so the opportunistic answer is dropped.
    pub(crate) fn show_pointer_hover(&mut self, pending: &Pending) -> bool {
        let Some(key) = self.pointer_hover_wanted(pending) else { return false };
        if self.popup.as_ref().is_some_and(|popup| !matches!(popup.kind, PopupKind::Hover)) {
            return false;
        }
        let screen = self.hover_track.as_ref().map(|track| track.screen);
        if self.hover_active.as_ref() != Some(&key) {
            self.hover_scroll_fresh = true;
        }
        self.hover_active = Some(key);
        self.hover_anchor = screen;
        self.hover_left = None;
        true
    }
}

#[cfg(test)]
#[path = "hover_tests.rs"]
mod tests;
