//! Where the mode meets the frame: the app publishes the setting, the input path asks for it.
//!
//! Keeping this apart from the translator means the rules stay testable without egui, and the
//! one piece of shared state (which mode the current view is in) has a single owner: the app.

use super::doc::Doc;
use super::helix::{Helix, Key, Mode};
use super::helix_apply::sync;
use super::helix_menu::Menu;
use super::helix_multi::apply;
use super::helix_search::{self, Prompt, Search};

fn mode_id() -> egui::Id {
    egui::Id::unique("just-open/helix")
}

pub(crate) fn state_id() -> egui::Id {
    egui::Id::unique("just-open/helix-state")
}

fn menu_id() -> egui::Id {
    egui::Id::unique("just-open/helix-menu")
}

fn search_id() -> egui::Id {
    egui::Id::unique("just-open/helix-search")
}

/// The prompt, the last search and the message for the prompt row.
pub(crate) fn search_state(ctx: &egui::Context) -> helix_search::State {
    ctx.data(|data| data.get_temp::<helix_search::State>(search_id()).unwrap_or_default())
}

fn set_search_state(ctx: &egui::Context, state: helix_search::State) {
    ctx.data_mut(|data| data.insert_temp(search_id(), state));
}

/// Put a line on the prompt row without a search behind it, the way hx answers a line it cannot
/// run.
pub(crate) fn set_message(ctx: &egui::Context, message: String) {
    let mut state = search_state(ctx);
    // An empty message clears the row: the prompts report their own outcomes there, and a stale
    // "nothing selected" over the next prompt would be a lie.
    state.message = (!message.is_empty()).then_some(message);
    set_search_state(ctx, state);
}

/// The prefix card that is open this frame, if any.
pub(crate) fn menu(ctx: &egui::Context) -> Option<Menu> {
    ctx.data(|data| data.get_temp::<Menu>(menu_id()))
}

pub(crate) fn set_menu(ctx: &egui::Context, menu: Menu) {
    ctx.data_mut(|data| data.insert_temp(menu_id(), menu));
}

pub(crate) fn close_menu(ctx: &egui::Context) {
    ctx.data_mut(|data| data.remove::<Menu>(menu_id()));
}

/// Called by the app each frame, beside everything else it configures.
pub(crate) fn publish(ctx: &egui::Context, enabled: bool) {
    ctx.data_mut(|data| data.insert_temp(mode_id(), enabled));
}

pub(crate) fn enabled(ctx: &egui::Context) -> bool {
    ctx.data(|data| data.get_temp::<bool>(mode_id()).unwrap_or(false))
}

pub(crate) fn current_mode(ctx: &egui::Context) -> Mode {
    ctx.data(|data| data.get_temp::<Helix>(state_id()).map_or(Mode::Normal, |state| state.mode))
}

/// The keys waiting for the rest of their command, for the prompt line under the status strip.
pub(crate) fn pending_text(ctx: &egui::Context) -> Option<String> {
    ctx.data(|data| data.get_temp::<Helix>(state_id())).and_then(|state| state.pending_text())
}

/// How many selections `C` has left on the page, for hx's `N sel` on the status line.
pub(crate) fn selection_count(ctx: &egui::Context) -> usize {
    ctx.data(|data| data.get_temp::<Helix>(state_id())).map_or(1, |state| 1 + state.others.len())
}

/// Whether a prefix card is waiting for the reader's next key.
pub(crate) fn menu_wants_a_key(ctx: &egui::Context) -> bool {
    menu(ctx).is_some_and(|menu| menu.is_goto())
}

/// Whether plain keys belong to the translator this frame (as opposed to being typed).
/// Normal and select modes show the cursor as a block over one character, so the thin line the
/// editor draws for insert mode would double it up.
pub(crate) fn block_caret(ctx: &egui::Context) -> bool {
    enabled(ctx) && current_mode(ctx) != Mode::Insert
}

pub(crate) fn modal(ctx: &egui::Context) -> bool {
    enabled(ctx) && current_mode(ctx) != Mode::Insert
}

/// Leave inserting mode, as Escape does.
///
/// The completion list takes Escape before the translator gets it (the list runs earlier in the
/// frame), so it asks for this instead: one Escape always ends the same way.
pub(crate) fn leave_insert(ctx: &egui::Context) {
    let mut state: Helix =
        ctx.data_mut(|data| data.get_temp::<Helix>(state_id()).unwrap_or_default());
    state.set_mode(Mode::Normal);
    ctx.data_mut(|data| data.insert_temp(state_id(), state));
}

/// Feed this frame's keys to the translator. Returns whether the document changed.
///
/// Text events carry the characters (`h`, `d`, `3`); named keys only matter for Escape. Chords
/// such as Ctrl+S never reach here — the action layer runs earlier and consumes them.
///
/// `unit` is one indentation level as the reader configured it, for `>` and `<`.
pub(crate) fn keys(ui: &egui::Ui, doc: &mut Doc, unit: &str) -> bool {
    let ctx = ui.ctx();
    if !enabled(ctx) {
        return false;
    }
    // While inserting, the editor owns the keys; only Escape comes through.
    let inserting = current_mode(ctx) == Mode::Insert;
    let (chars, escape, enter, backspace, bump, repeat, drop_matching, split_newline) =
        ui.input(|input| {
            let mut chars = Vec::new();
            let mut escape = false;
            let mut enter = false;
            let mut backspace = false;
            let mut bump: Option<i64> = None;
            let mut repeat = false;
            let mut drop_matching = false;
            let mut split_newline = false;
            for event in &input.events {
                match event {
                    egui::Event::Text(text) if !inserting => chars.extend(text.chars()),
                    egui::Event::Key { key, pressed: true, modifiers, .. } if !inserting => {
                        match key {
                            // `Ctrl-a` / `Ctrl-x` number the character under the cursor; they carry no
                            // text, so the translator never sees them.
                            egui::Key::A if modifiers.ctrl => bump = Some(1),
                            egui::Key::X if modifiers.ctrl => bump = Some(-1),
                            // `Alt-.` runs the last motion again — hx's `repeat_last_motion`.
                            egui::Key::Period if modifiers.alt => repeat = true,
                            // `Alt-K` is hx's `remove_selections`, the `K` prompt the other way.
                            egui::Key::K if modifiers.alt => drop_matching = true,
                            // `Alt-s` is hx's `split_selection_on_newline`: one selection per line.
                            egui::Key::S if modifiers.alt => split_newline = true,
                            egui::Key::Escape if !modifiers.command => escape = true,
                            // The prompt takes these two; a command never starts with them, so
                            // reading them here cannot steal a key from the translator.
                            egui::Key::Enter => enter = true,
                            egui::Key::Backspace => backspace = true,
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
            (chars, escape, enter, backspace, bump, repeat, drop_matching, split_newline)
        });
    if chars.is_empty()
        && !escape
        && !enter
        && !backspace
        && bump.is_none()
        && !repeat
        && !drop_matching
        && !split_newline
    {
        return false;
    }

    let mut changed = false;
    let mut state = ctx.data_mut(|data| data.get_temp::<Helix>(state_id()).unwrap_or_default());
    // A click moves the caret behind the translator's back; adopt it so the next key starts there.
    let doc_says = match doc.selection() {
        Some((from, to)) => (from, to),
        None => (doc.caret(), doc.caret()),
    };
    if (state.range.anchor, state.range.head) != doc_says
        && doc_says.0 <= doc.len()
        && doc_says.1 <= doc.len()
    {
        state.range = super::helix::Range::new(doc_says.0, doc_says.1);
        state.range.linewise = false;
    }

    // A card left over from a prefix closes on the next key; remember it was up before closing.
    let card_was_up = menu_wants_a_key(ctx);
    if card_was_up && !chars.is_empty() {
        close_menu(ctx);
    }
    // `Space` opens the card of what can be done to the file; the space itself is not a command.
    if state.mode == Mode::Normal && chars == [char::from(b' ')] {
        // The same key twice closes the card it opened.
        if menu(ctx).is_some() {
            close_menu(ctx);
        } else {
            set_menu(ctx, Menu::space());
        }
        return false;
    }
    // `g` begins a jump: show the keys that may follow it, then let the translator have the `g`.
    if state.mode == Mode::Normal && chars == ['g'] && !card_was_up {
        set_menu(ctx, Menu::goto());
    }

    // The prompt owns the keys while it is up: a `d` typed into a query is a letter, not a
    // command, so the translator never sees these.
    let mut search = search_state(ctx);
    if let Some(mut prompt) = search.prompt.take() {
        search.message = None;
        if escape {
            set_search_state(ctx, search);
            return false;
        }
        for ch in chars {
            prompt.text.push(ch);
        }
        if backspace {
            prompt.text.pop();
        }
        if !enter {
            search.prompt = Some(prompt);
            set_search_state(ctx, search);
            return false;
        }
        run_search(doc, &mut state, &mut search, &prompt);
        set_search_state(ctx, search);
        ctx.data_mut(|data| data.insert_temp(state_id(), state));
        return false;
    }

    // `/` and `?` open the prompt on the row the hints already use, rather than running a command.
    if state.pending_text().is_none() && matches!(chars.as_slice(), ['/'] | ['?']) {
        search.message = None;
        search.prompt = Some(Prompt { forward: chars[0] == '/', text: String::new() });
        set_search_state(ctx, search);
        return false;
    }

    // `n` repeats the last search, `N` runs it the other way round.
    if state.pending_text().is_none() && matches!(chars.as_slice(), ['n'] | ['N']) {
        search.message = None;
        match search.search.clone() {
            Some(previous) => {
                let forward = if chars[0] == 'n' { previous.forward } else { !previous.forward };
                let prompt = Prompt { forward, text: previous.query };
                run_search(doc, &mut state, &mut search, &prompt);
            }
            // hx answers a repeat with nothing to repeat on the prompt row.
            None => search.message = Some("No more matches".to_owned()),
        }
        set_search_state(ctx, search);
        ctx.data_mut(|data| data.insert_temp(state_id(), state));
        return false;
    }
    // Any other key clears the message a search left, the way hx's prompt row clears.
    if search.message.is_some() {
        search.message = None;
        set_search_state(ctx, search);
    }

    // `"` and `:` are prompts: whichever is up owns the keys until it closes.
    if let Some(done) = super::helix_gate::keys(ctx, &chars, enter, backspace, escape) {
        ctx.data_mut(|data| data.insert_temp(state_id(), state));
        return done;
    }
    let mut registers = super::helix_register::read_state(ctx);

    // The prompts that finish on the document: `m`, `>` / `<`, and `s` / `K` / `A-K`. They cannot
    // complete in the translator on their own, so they are read here.
    let keys = super::helix_select::Keys { chars: &chars, enter, backspace, escape, split_newline };
    if let Some(done) =
        super::helix_gate::document_keys(ctx, doc, &mut state, &keys, unit, drop_matching)
    {
        return done;
    }

    if let Some(delta) = bump {
        changed |= super::helix_number::keys(doc, &mut state, delta);
    }

    // `Alt-.` runs the last motion again; `f` / `t` are the only motions hx stores.
    if repeat {
        let count = state.count.take().unwrap_or(1);
        if let Some(moved) = super::helix_repeat::replay(ctx, doc, state.range, count) {
            state.range = moved;
            sync(doc, state.range);
        }
    }

    // The paste buffer is the document's own yank, kept in the translator so `p` works without
    // the system clipboard. A register picked with `"` replaces it for this command only.
    let picked = registers.selected.take();
    let mut paste = match picked {
        Some(name) => registers.read(name, doc, &state).unwrap_or_default(),
        None => state.paste.clone(),
    };
    for ch in chars {
        if let Some(step) = state.feed(Key::Char(ch)) {
            super::helix_repeat::remember_step(ctx, &step);
            let done = apply(doc, step, &mut state, Some(&paste));
            if let Some(text) = done.yanked {
                match picked {
                    // A named register takes the yank and leaves the unnamed one alone, which is
                    // what hx does: `"ayw` then `yw` keeps "one " in `a` and "two " in `"`.
                    Some(name) => match registers.write(name, text.clone()) {
                        // `+` and `*` also go to the system clipboard, as hx's `write` does.
                        Ok(()) if name == '+' || name == '*' => ctx.copy_text(text),
                        Ok(()) => {}
                        Err(error) => set_message(ctx, error),
                    },
                    None => {
                        paste = text.clone();
                        state.paste = text.clone();
                        ctx.copy_text(text);
                    }
                }
            }
            if let Some(forward) = done.tab {
                // `gn` / `gp` name a buffer, and buffers belong to the window, not the document.
                super::helix_tabs::request(ctx, forward);
            }
            changed |= done.changed;
        }
    }
    if escape && let Some(step) = state.feed(Key::Escape) {
        changed |= apply(doc, step, &mut state, Some(&paste)).changed;
    }
    super::helix_register::write_state(ctx, registers);
    ctx.data_mut(|data| data.insert_temp(state_id(), state));
    changed
}

/// Run one search and put its match on the document.
///
/// The match becomes the selection and the document's caret follows it, so the viewer draws the
/// block on the match's last character — where hx's status column reports it. A search is not an
/// edit, so this never marks the document dirty.
fn run_search(doc: &mut Doc, helix: &mut Helix, search: &mut helix_search::State, prompt: &Prompt) {
    let Some(landed) = helix_search::submit(doc, helix.range, prompt) else {
        return;
    };
    helix.range = landed.range;
    sync(doc, landed.range);
    search.search = Some(Search { query: prompt.text.clone(), forward: prompt.forward });
    search.message = landed.message;
}
