//! CPUI's per-frame input as the toolkit-neutral [`InputSnapshot`].
//!
//! CPUI hands a frame one [`Input`]: pointer state, the editing keys it derived, the key
//! shortcuts the host reported, typed text and the wheel. This bridge turns that into the
//! snapshot the input layers already consume, and keeps the few facts a single frame cannot
//! carry (pointer travel, the press origin, the click streak) between frames.
//!
//! The frontend-specific facts the snapshot also names (viewport, focus, keyboard ownership)
//! are not part of [`Input`]; the CPUI shell fills those in after capturing.
//!
//! [`Input`]: cpui::Input

#![allow(
    dead_code,
    reason = "the CPUI window shell lands next and captures its frames through this bridge"
)]

use std::time::Instant;

use cpui::{Input, Key as CpuiKey, KeyCode, Mods};

use super::{
    InputEvent, InputSnapshot, Key, Modifiers, MouseWheelUnit, Point, PointerButton, Vector,
};

/// Two clicks within this many seconds and this many points make a double click.
const MULTI_CLICK_SECS: f64 = 0.3;
/// Two presses farther apart than this are separate clicks.
const CLICK_SLOP: f32 = 6.0;

/// Captures CPUI frames into neutral snapshots, carrying pointer state across frames.
#[cfg(test)]
#[path = "cpui_bridge_tests.rs"]
mod tests;

#[derive(Default)]
pub(crate) struct CpuiInputCapture {
    epoch: Option<Instant>,
    last_frame: Option<Instant>,
    last_pointer: Option<Point>,
    press_origin: Option<Point>,
    last_press: Option<(Instant, Point)>,
    streak: u8,
    secondary_down: bool,
}

impl CpuiInputCapture {
    /// Capture one CPUI frame as the neutral input facts the layers read.
    pub(crate) fn capture(&mut self, input: &Input) -> InputSnapshot {
        let now = input.time.unwrap_or_else(Instant::now);
        let epoch = *self.epoch.get_or_insert(now);
        let time = now.duration_since(epoch).as_secs_f64();
        let stable_dt = self.last_frame.map_or(0.0, |last| now.duration_since(last).as_secs_f32());
        self.last_frame = Some(now);

        let pointer = input.pointer.map(|(x, y)| Point { x, y });
        let latest = pointer.or(self.last_pointer);
        let pointer_delta = match (latest, self.last_pointer) {
            (Some(now), Some(last)) => Vector { x: now.x - last.x, y: now.y - last.y },
            _ => Vector::ZERO,
        };
        self.last_pointer = latest;

        let modifiers = held_modifiers(input.command, input.shift);
        let previous_origin = self.press_origin;
        let secondary_released = self.secondary_down && !input.secondary;
        self.secondary_down = input.secondary;

        let any_pressed =
            input.pressed || input.secondary || input.middle_pressed || input.back || input.forward;
        let any_released = input.released || input.middle_released || secondary_released;
        if any_pressed {
            self.press_origin = pointer;
        }
        if input.cancel || !(input.down || input.middle_down || input.secondary) {
            self.press_origin = None;
        }
        let press_origin = if input.down || input.middle_down || input.secondary {
            self.press_origin
        } else {
            None
        };

        let any_click = any_released
            && !input.cancel
            && matches!(
                (previous_origin, pointer),
                (Some(from), Some(to)) if close(from, to)
            );

        let mut double_click = false;
        let mut triple_click = false;
        if input.pressed {
            match pointer {
                Some(at) => {
                    let close_to_last = self.last_press.is_some_and(|(then, from)| {
                        now.duration_since(then).as_secs_f64() <= MULTI_CLICK_SECS
                            && close(from, at)
                    });
                    self.streak =
                        if close_to_last && self.streak < 3 { self.streak + 1 } else { 1 };
                    double_click = self.streak == 2;
                    triple_click = self.streak == 3;
                    self.last_press = Some((now, at));
                }
                None => {
                    self.streak = 1;
                    self.last_press = None;
                }
            }
        }

        let mut events = Vec::new();
        let mut pasted = false;
        if input.shortcuts.is_empty() {
            // A host that fills `keys` directly (accessibility, tests) reports no shortcuts.
            // Normal hosts report every key press in `shortcuts` and repeat its editing action
            // in `keys`, so reading both would emit the same key twice.
            for key in &input.keys {
                push_key(*key, modifiers, &mut events);
            }
        } else {
            for shortcut in &input.shortcuts {
                let modifiers = shortcut_modifiers(shortcut.mods);
                match shortcut.key {
                    KeyCode::Char(c) if is_clipboard(modifiers, c) => {
                        match c.to_ascii_lowercase() {
                            'c' => events.push(InputEvent::Copy),
                            'x' => events.push(InputEvent::Cut),
                            'v' => {
                                events.push(InputEvent::Paste(input.text.clone()));
                                pasted = true;
                            }
                            _ => {}
                        }
                    }
                    KeyCode::Char(c) => {
                        if let Some(key) = char_key(c) {
                            events.push(InputEvent::Key { key, pressed: true, modifiers });
                        }
                    }
                    KeyCode::Named(key) => push_key(key, modifiers, &mut events),
                }
            }
        }
        if !pasted && !input.text.is_empty() {
            events.push(InputEvent::Text(input.text.clone()));
        }
        if !input.preedit.is_empty() {
            events.push(InputEvent::ImePreedit(input.preedit.clone()));
        }

        if input.pressed {
            events.push(button(PointerButton::Primary, true, modifiers));
        }
        if input.released {
            events.push(button(PointerButton::Primary, false, modifiers));
        }
        if input.secondary {
            events.push(button(PointerButton::Secondary, true, modifiers));
        }
        if secondary_released {
            events.push(button(PointerButton::Secondary, false, modifiers));
        }
        if input.middle_pressed {
            events.push(button(PointerButton::Middle, true, modifiers));
        }
        if input.middle_released {
            events.push(button(PointerButton::Middle, false, modifiers));
        }
        if input.back {
            events.push(button(PointerButton::Extra1, true, modifiers));
        }
        if input.forward {
            events.push(button(PointerButton::Extra2, true, modifiers));
        }
        if input.scroll != 0.0 || input.scroll_x != 0.0 {
            events.push(InputEvent::MouseWheel {
                unit: MouseWheelUnit::Point,
                // CPUI measures wheel travel as a positive downward offset; the neutral event
                // keeps a positive delta for scrolling up (and right), as the layers expect.
                delta_x: -input.scroll_x,
                delta_y: -input.scroll,
            });
        }

        let interacting =
            any_pressed || any_released || input.scroll != 0.0 || input.scroll_x != 0.0;

        InputSnapshot {
            events,
            modifiers,
            pointer_pressed: any_pressed,
            pointer_hover: pointer,
            pointer_any_click: any_click,
            pointer_primary_pressed: input.pressed,
            pointer_primary_down: input.down,
            pointer_primary_released: input.released,
            pointer_double_click: double_click,
            pointer_triple_click: triple_click,
            pointer_press_origin: press_origin,
            pointer_any_released: any_released,
            pointer_interact: pointer.filter(|_| interacting),
            pointer_latest: latest,
            pointer_delta,
            pointer_any_down: input.down || input.middle_down || input.secondary,
            scroll_delta: Vector { x: -input.scroll_x, y: -input.scroll },
            time,
            stable_dt,
            // Filled from the CPUI shell: these are not part of `cpui::Input`.
            focused: false,
            max_texture_side: 0.0,
            viewport_size: Vector::ZERO,
            text_edit_focused: false,
            wants_keyboard: false,
        }
    }
}

/// Hand clipboard text that input claims collected to CPUI's own clipboard.
///
/// Call after the frame's key layers have run; returns whether anything was copied.
pub(crate) fn forward_copied_text(
    ui: &mut cpui::Ui<'_>, facts: &crate::configure::input_facts::InputFacts<'_>,
) -> bool {
    let copied = facts.take_copied_text();
    let any = !copied.is_empty();
    for text in copied {
        ui.copy_text(text);
    }
    any
}

fn button(button: PointerButton, pressed: bool, modifiers: Modifiers) -> InputEvent {
    InputEvent::PointerButton { button, pressed, modifiers }
}

fn close(a: Point, b: Point) -> bool {
    (a.x - b.x).abs() <= CLICK_SLOP && (a.y - b.y).abs() <= CLICK_SLOP
}

fn held_modifiers(command: bool, shift: bool) -> Modifiers {
    let mac = cfg!(target_os = "macos");
    Modifiers { alt: false, ctrl: command && !mac, shift, mac_cmd: command && mac, command }
}

fn shortcut_modifiers(mods: Mods) -> Modifiers {
    let mac = cfg!(target_os = "macos");
    Modifiers {
        alt: mods.alt,
        ctrl: mods.ctrl,
        shift: mods.shift,
        mac_cmd: mods.cmd,
        command: if mac { mods.cmd } else { mods.ctrl },
    }
}

fn is_clipboard(modifiers: Modifiers, c: char) -> bool {
    modifiers.command
        && !modifiers.alt
        && !modifiers.shift
        && matches!(c.to_ascii_lowercase(), 'c' | 'x' | 'v')
}

fn char_key(c: char) -> Option<Key> {
    if c.is_ascii_alphanumeric() {
        Key::from_name(&c.to_ascii_uppercase().to_string())
    } else {
        Key::from_name(&c.to_string())
    }
}

/// Map a CPUI editing key or named key to the neutral key events a layer expects.
fn push_key(key: CpuiKey, modifiers: Modifiers, events: &mut Vec<InputEvent>) {
    let key_event =
        |key: Key, modifiers: Modifiers| InputEvent::Key { key, pressed: true, modifiers };
    match key {
        CpuiKey::Copy => events.push(InputEvent::Copy),
        CpuiKey::Cut => events.push(InputEvent::Cut),
        CpuiKey::SelectAll => {
            events.push(key_event(Key::A, modifiers | Modifiers::COMMAND));
        }
        CpuiKey::Undo => {
            events.push(key_event(Key::Z, modifiers | Modifiers::COMMAND));
        }
        CpuiKey::Redo => {
            events.push(key_event(Key::Z, modifiers | Modifiers::COMMAND | Modifiers::SHIFT));
        }
        CpuiKey::WordLeft => {
            events.push(key_event(Key::ArrowLeft, modifiers | Modifiers::CTRL));
        }
        CpuiKey::WordRight => {
            events.push(key_event(Key::ArrowRight, modifiers | Modifiers::CTRL));
        }
        _ => {
            if let Some(key) = named_key(key) {
                events.push(key_event(key, modifiers));
            }
        }
    }
}

fn named_key(key: CpuiKey) -> Option<Key> {
    Some(match key {
        CpuiKey::Backspace => Key::Backspace,
        CpuiKey::Delete => Key::Delete,
        CpuiKey::Insert => Key::Insert,
        CpuiKey::Left => Key::ArrowLeft,
        CpuiKey::Right => Key::ArrowRight,
        CpuiKey::Up => Key::ArrowUp,
        CpuiKey::Down => Key::ArrowDown,
        CpuiKey::Home => Key::Home,
        CpuiKey::End => Key::End,
        CpuiKey::Enter => Key::Enter,
        CpuiKey::Tab => Key::Tab,
        CpuiKey::Space => Key::Space,
        CpuiKey::Escape => Key::Escape,
        CpuiKey::PageUp => Key::PageUp,
        CpuiKey::PageDown => Key::PageDown,
        CpuiKey::F1 => Key::F1,
        CpuiKey::F2 => Key::F2,
        CpuiKey::F3 => Key::F3,
        CpuiKey::F4 => Key::F4,
        CpuiKey::F5 => Key::F5,
        CpuiKey::F6 => Key::F6,
        CpuiKey::F7 => Key::F7,
        CpuiKey::F8 => Key::F8,
        CpuiKey::F9 => Key::F9,
        CpuiKey::F10 => Key::F10,
        CpuiKey::F11 => Key::F11,
        CpuiKey::F12 => Key::F12,
        _ => return None,
    })
}
