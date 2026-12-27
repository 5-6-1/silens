//! `--cmd keys <spec>` and the MCP `keys` tool: let a caller type for the window.
//!
//! The editor's key path reads egui's events, so a caller that can name keys can drive the same
//! path a reader's fingers use — including the chords the desktop tools cannot inject (upper
//! case, `(`, `)`, `Alt-…`). A bare token is typed character by character (`4C` is two keys,
//! which is how the count prefix is typed); a chord is `C-x`, `A-x`, `S-x` or a combination.

use egui::{Event, Key, Modifiers};

/// The events a spec names, in the order they should arrive.
pub(crate) fn parse(spec: &str) -> Result<Vec<Event>, String> {
    let mut events = Vec::new();
    for token in spec.split_whitespace() {
        events.extend(one(token)?);
    }
    if events.is_empty() {
        return Err("keys: nothing to type".to_owned());
    }
    Ok(events)
}

fn one(token: &str) -> Result<Vec<Event>, String> {
    match token {
        "Enter" => return Ok(vec![chord(Key::Enter, Modifiers::NONE)]),
        "Esc" => return Ok(vec![chord(Key::Escape, Modifiers::NONE)]),
        "Tab" => return Ok(vec![chord(Key::Tab, Modifiers::NONE)]),
        "Backspace" => return Ok(vec![chord(Key::Backspace, Modifiers::NONE)]),
        "Delete" => return Ok(vec![chord(Key::Delete, Modifiers::NONE)]),
        "Space" => return Ok(vec![text(' ')]),
        // The platform rewrites Ctrl-x and Ctrl-c into clipboard events before the editor sees a
        // key (egui-winit's `is_cut_command`), so the only way to drive those two chords through
        // the control channel is to name the event they arrive as.
        "Cut" => return Ok(vec![Event::Cut]),
        "Copy" => return Ok(vec![Event::Copy]),
        // Multi-character names that have no single-character spelling: the arrows and the line
        // ends. A bare `a` must stay text, so only these spelled-out names take this path.
        "Left" | "ArrowLeft" | "Right" | "ArrowRight" | "Up" | "ArrowUp" | "Down" | "ArrowDown"
        | "Home" | "End" | "PageUp" | "PageDown" => {
            let key = named(token).expect("every arm above names a key");
            return Ok(vec![chord(key, Modifiers::NONE)]);
        }
        // Function keys reach the language-service shortcuts (F2 rename, F12 definition,
        // Shift+F12 references), which have no text spelling.
        "F1" | "F2" | "F3" | "F4" | "F5" | "F6" | "F7" | "F8" | "F9" | "F10" | "F11" | "F12" => {
            let key = named(token).expect("every function key above names a key");
            return Ok(vec![chord(key, Modifiers::NONE)]);
        }
        _ => {}
    }
    // `C-a`, `A-;`, `S-C-A-x`: every part but the last names a modifier.
    if token.contains('-')
        && token.len() > 2
        && token.chars().next().is_some_and(|c| c.is_ascii_uppercase())
    {
        let mut parts: Vec<&str> = token.split('-').collect();
        let last = parts.pop().unwrap_or_default();
        let mut modifiers = Modifiers::NONE;
        for part in parts {
            modifiers |= match part {
                // `C--` leaves an empty part between the two dashes; it names no modifier.
                "" => Modifiers::NONE,
                // The platform reports a real Ctrl chord with `command` set as well (egui-winit does on
                // Windows), and the classic shortcut table asks for `command`. A probe without it typed
                // into the editor and then wondered why Ctrl-Z did nothing.
                "C" => Modifiers { command: true, ..Modifiers::CTRL },
                "A" | "M" => Modifiers::ALT,
                "S" => Modifiers::SHIFT,
                other => return Err(format!("keys: unknown modifier `{other}`")),
            };
        }
        // `C--` leaves nothing between the two dashes, and the minus key has no
        // single-character spelling in `named`: both mean `Key::Minus`.
        let key = if last.is_empty() {
            Key::Minus
        } else {
            named(last).ok_or_else(|| format!("keys: unknown key `{last}`"))?
        };
        return Ok(vec![chord(key, modifiers)]);
    }
    // Anything else is text: one event per character, exactly what typing it sends.
    let mut events: Vec<Event> = token.chars().map(text).collect();
    if events.is_empty() {
        return Err(format!("keys: `{token}` names nothing"));
    }
    events.shrink_to_fit();
    Ok(events)
}

fn named(part: &str) -> Option<Key> {
    match part {
        "Enter" => return Some(Key::Enter),
        "Esc" | "Escape" => return Some(Key::Escape),
        "Tab" => return Some(Key::Tab),
        "Backspace" => return Some(Key::Backspace),
        "Delete" => return Some(Key::Delete),
        "Space" => return Some(Key::Space),
        // The arrows and the line ends have no single-character spelling, and a caret that cannot
        // be walked from the control channel cannot be tested from it either.
        "Left" | "ArrowLeft" => return Some(Key::ArrowLeft),
        "Right" | "ArrowRight" => return Some(Key::ArrowRight),
        "Up" | "ArrowUp" => return Some(Key::ArrowUp),
        "Down" | "ArrowDown" => return Some(Key::ArrowDown),
        "Home" => return Some(Key::Home),
        "End" => return Some(Key::End),
        "PageUp" => return Some(Key::PageUp),
        "PageDown" => return Some(Key::PageDown),
        "F1" => return Some(Key::F1),
        "F2" => return Some(Key::F2),
        "F3" => return Some(Key::F3),
        "F4" => return Some(Key::F4),
        "F5" => return Some(Key::F5),
        "F6" => return Some(Key::F6),
        "F7" => return Some(Key::F7),
        "F8" => return Some(Key::F8),
        "F9" => return Some(Key::F9),
        "F10" => return Some(Key::F10),
        "F11" => return Some(Key::F11),
        "F12" => return Some(Key::F12),
        // The minus has a single character, but a single `-` token is text (`keys -` types a
        // dash), so the chord form needs the spelled-out name.
        "Minus" => return Some(Key::Minus),
        _ => {}
    }
    let mut chars = part.chars();
    let first = chars.next()?;
    if chars.next().is_some() {
        return None;
    }
    if first.is_ascii_alphabetic() {
        return Key::from_name(&first.to_ascii_lowercase().to_string());
    }
    Key::from_name(&first.to_string())
}

fn text(ch: char) -> Event {
    Event::Text(ch.to_string())
}

fn chord(key: Key, modifiers: Modifiers) -> Event {
    Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }
}

/// Hand one queued key to this frame's input, and say whether one moved.
///
/// One key per frame on purpose: a key that opens a prompt has to be seen on its own, so the
/// next key arrives in the next frame — the way a reader's fingers do.
pub(crate) fn feed(app: &mut crate::App, ctx: &egui::Context) -> bool {
    let Some(event) = app.pending_keys.first().cloned() else {
        return false;
    };
    app.pending_keys.remove(0);
    // `InputState::modifiers` only moves on `ModifiersChanged`, and the classic shortcut table
    // asks it, not the per-event copy. A real keyboard sends that event first; a probe that
    // skipped it typed into the document and then found Ctrl-Z dead.
    let modifiers = match &event {
        Event::Key { modifiers, .. } => Some(*modifiers),
        _ => None,
    };
    ctx.input_mut(|input| {
        if let Some(modifiers) = modifiers {
            // Pushing the event is not enough: `InputState::modifiers` is computed when the pass
            // begins, before this runs, so the field itself has to be told as well or every
            // chord looks unmodified to the shortcut table.
            input.modifiers = modifiers;
            input.events.push(Event::ModifiersChanged(modifiers));
        }
        input.events.push(event);
    });
    true
}

#[cfg(test)]
#[path = "control_keys_tests.rs"]
mod tests;
