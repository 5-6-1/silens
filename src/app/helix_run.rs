//! Where the mode meets the frame: the app publishes the setting, the input path asks for it.
//!
//! Keeping this apart from the translator means the rules stay testable without egui, and the
//! one piece of shared state (which mode the current view is in) has a single owner: the app.

use super::doc::Doc;
use super::helix::{Helix, Key, Mode};
use super::helix_apply::sync;
use super::helix_menu::Menu;
use super::helix_multi::apply;
use super::helix_search::{self, Prompt};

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

pub(crate) fn set_search_state(ctx: &egui::Context, state: helix_search::State) {
    ctx.data_mut(|data| data.insert_temp(search_id(), state));
}

pub(crate) use super::helix_search::set_message;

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

// The selection count and the extra selections live in `helix_multi`, beside the state they read.
pub(crate) use super::helix_multi::{others, selection_count};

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
pub(crate) fn keys(ui: &egui::Ui, doc: &mut Doc) -> bool {
    let ctx = ui.ctx();
    if !enabled(ctx) {
        return false;
    }
    // While inserting, the editor owns the keys; only Escape comes through.
    let inserting = current_mode(ctx) == Mode::Insert;
    let (chars, escape, enter, backspace) = ui.input(|input| {
        let mut chars = Vec::new();
        let mut escape = false;
        let mut enter = false;
        let mut backspace = false;
        for event in &input.events {
            match event {
                egui::Event::Text(text) if !inserting => chars.extend(text.chars()),
                // Escape is read while inserting too: it is the one key that leaves insert mode,
                // and gating it on `!inserting` is why Escape used to do nothing there.
                egui::Event::Key { key, pressed: true, modifiers, .. } => match key {
                    egui::Key::Escape if !modifiers.command => escape = true,
                    // The prompt takes these two; a command never starts with them, so reading
                    // them here cannot steal a key from the translator.
                    egui::Key::Enter if !inserting => enter = true,
                    egui::Key::Backspace if !inserting => backspace = true,
                    _ => {}
                },
                _ => {}
            }
        }
        (chars, escape, enter, backspace)
    });
    // `Ctrl-` and `Alt-` chords carry no text, so the translator's table cannot reach them.
    let chords = super::helix_chords::read(ui, inserting);
    if chars.is_empty() && !escape && !enter && !backspace && chords.is_empty() {
        return false;
    }

    let mut changed = false;
    let mut state = ctx.data_mut(|data| data.get_temp::<Helix>(state_id()).unwrap_or_default());
    // A click moves the caret behind the translator's back; adopt it so the next key starts there.
    // The document keeps only the sorted ends of a selection, so compare those: a range the
    // translator flipped still matches, and its direction survives the next key.
    let doc_says = match doc.selection() {
        Some((from, to)) => (from, to),
        None => (doc.caret(), doc.caret()),
    };
    if (state.range.from(), state.range.to()) != doc_says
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
    // A prompt or a pending key owns the space first: `s a b` and `f ` type it, they do not open
    // the card, and a query may start with one.
    let typing_into_a_prompt = search_state(ctx).prompt.is_some()
        || super::helix_select::line(ctx).is_some()
        || super::helix_picker::prompt(ctx).is_some()
        || super::helix_command::is_open(ctx);
    if state.mode == Mode::Normal
        && chars == [char::from(b' ')]
        && !typing_into_a_prompt
        && state.pending_text().is_none()
    {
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
        helix_search::run(ctx, doc, &mut state, &mut search, &prompt.text, prompt.forward);
        set_search_state(ctx, search);
        ctx.data_mut(|data| data.insert_temp(state_id(), state));
        return false;
    }

    // `"` and `:` are prompts: whichever is up owns the keys until it closes.
    if let Some(done) = super::helix_gate::keys(ctx, &chars, enter, backspace, escape) {
        ctx.data_mut(|data| data.insert_temp(state_id(), state));
        return done;
    }
    let mut registers = super::helix_register::read_state(ctx);

    // The prompts that finish on the document: `m`, `>` / `<`, and `s` / `K` / `A-K`. They cannot
    // complete in the translator on their own, so they are read here.
    let keys = super::helix_select::Keys {
        chars: &chars,
        enter,
        backspace,
        escape,
        split_newline: chords.split_newline,
    };
    if let Some(done) =
        super::helix_gate::document_keys(ctx, doc, &mut state, &keys, chords.drop_matching)
    {
        return done;
    }

    // Nothing owns the row now, so the search keys apply. This has to come after the prompts:
    // `n`, `/` and `?` are ordinary characters to a prompt that is typing (`s ...know` needs its
    // `n`, and `:new` its `n`), and stealing them first lost one match of every such pattern.
    //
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
                let prompt = Prompt { forward, text: previous.query.clone() };
                let (text, forward) = (prompt.text.clone(), prompt.forward);
                // In Select mode `n` adds the match to the selection set instead of moving the
                // primary, which is hx's `extend_search_next`.
                if state.mode == Mode::Select {
                    helix_search::extend(ctx, doc, &mut state, &mut search, &text, forward);
                } else {
                    helix_search::run(ctx, doc, &mut state, &mut search, &text, forward);
                }
                // `N` searches the other way once; it must not rewrite the direction `/` or `?`
                // set, or the next `n` would go the wrong way.
                search.search = Some(previous);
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

    if let Some(delta) = chords.bump {
        changed |= super::helix_number::keys(doc, &mut state, delta);
    }
    if let Some(forward) = chords.jump {
        changed |= super::helix_jump::keys(ctx, doc, &mut state, forward);
    }
    if chords.comment {
        changed |= super::helix_comment::keys(ctx, doc, &mut state);
    }
    // The Alt- verbs: some reshape the selection, some touch text, `Alt-*` fills the search register.
    if let Some(step) = chords.step
        && !super::helix_search::chord(ctx, doc, &state, step)
    {
        let done = apply(doc, step, &mut state, &[]);
        if let Some(note) = done.note {
            set_message(ctx, note.to_owned());
        }
        changed |= done.changed;
    }

    // `Alt-.` runs the last motion again; `f` / `t` are the only motions hx stores.
    if chords.repeat {
        let count = state.count.take().unwrap_or(1);
        if let Some(moved) = super::helix_repeat::replay(ctx, doc, state.range, count) {
            state.range = moved;
            sync(doc, state.range);
        }
    }

    // `p` reads the translator's own yank; a register picked with `"` replaces it for one command.
    let picked = registers.selected.take();
    // One paste value per selection, which is what hx's `paste_impl` walks.
    let mut paste: Vec<String> = match picked {
        Some(name) => registers.values(name, doc, &state),
        None => vec![state.paste.clone()],
    };
    for ch in chars {
        // `Q` / `q` and the keys of a recording belong to the macro layer.
        if super::helix_macro::consume(ctx, doc, &mut state, ch) {
            continue;
        }
        // `.` types the last insert again; it is not a transition the translator knows.
        if ch == '.' && state.mode == Mode::Normal && state.last_insert.is_some() {
            changed |= super::helix_insert::repeat(ctx, doc);
            state = ctx.data_mut(|data| data.get_temp::<Helix>(state_id()).unwrap_or_default());
            continue;
        }
        if let Some(step) = state.feed(Key::Char(ch)) {
            super::helix_repeat::remember_step(ctx, &step);
            super::helix_jump::remember(ctx, &state, &step);
            let done = apply(doc, step, &mut state, &paste);
            super::helix_register::record(
                ctx,
                &mut registers,
                picked,
                &done.yanked,
                &mut paste,
                &mut state,
            );
            if let Some(forward) = done.tab {
                // `gn` / `gp` name a buffer, and buffers belong to the window, not the document.
                super::helix_tabs::request(ctx, forward);
            }
            if let Some(note) = done.note {
                set_message(ctx, note.to_owned());
            }
            changed |= done.changed;
        }
    }
    if escape {
        // A recording keeps the Escape that ends an insert; the replay needs it to leave insert
        // mode where the recording did.
        super::helix_macro::record_escape(ctx);
    }
    if escape && let Some(step) = state.feed(Key::Escape) {
        changed |= apply(doc, step, &mut state, &paste).changed;
    }
    super::helix_register::write_state(ctx, registers);
    ctx.data_mut(|data| data.insert_temp(state_id(), state));
    changed
}
