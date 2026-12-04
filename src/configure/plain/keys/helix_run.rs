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
use super::helix_step::Step;

// The slots, the mode and the cards are looked up in `helix_state`; re-exported here so the rest
// of the app keeps one path per lookup.
pub(crate) use super::helix_search::set_message;
pub(crate) use super::helix_state::{
    block_caret, close_menu, current_mode, enabled, leave_insert, menu, menu_wants_a_key, modal,
    pending_text, publish, publish_caret, search_state, set_menu, set_search_state, state_id,
};
// The selection count and the extra selections live in `helix_multi`, beside the state they read.
#[cfg(test)]
pub(crate) use super::helix_multi::selection_count;
pub(crate) use super::helix_multi::selection_positions;

/// The cell the block cursor covers, or `None` when helix is off.
///
/// It comes from the one selection (`super::helix_state::selection`), which the document's own
/// caret is only a mirror of — so the block cannot disagree with the band it sits in.
pub(crate) fn cursor_at(ctx: &egui::Context, doc: &Doc) -> Option<usize> {
    super::helix_state::selection(ctx).map(|sel| sel.cursor(doc))
}

/// The extra selections, from the same place the primary comes from.
pub(crate) fn others(ctx: &egui::Context) -> Vec<super::helix::Range> {
    let mut all = super::helix_state::selection(ctx).map(|sel| sel.others).unwrap_or_default();
    all.extend(super::multi::extras(ctx)); // the ordinary table's cursors are drawn the same way
    all
}

/// Feed this frame's keys to the translator. Returns whether the document changed.
///
/// Text events carry the characters (`h`, `d`, `3`); named keys only matter for Escape. Chords
/// such as Ctrl+S never reach here — the action layer runs earlier and consumes them.
pub(crate) fn keys(ui: &egui::Ui, doc: &mut Doc) -> bool {
    let mut changed = false;
    // One key press at a time: a frame can carry several when keys arrive faster than a repaint,
    // and a prefix has to own the key that follows it. Resolving them in one pass let the second
    // keystroke of `mi` or `gw` reach the translator as a command of its own.
    for pass in 0..64 {
        changed |= keys_once(ui, doc, pass == 0);
        if !super::helix_burst::pending(ui.ctx()) {
            break;
        }
    }
    changed
}

fn keys_once(ui: &egui::Ui, doc: &mut Doc, first_pass: bool) -> bool {
    let ctx = ui.ctx();
    if !enabled(ctx) {
        return false;
    }
    // While inserting, the editor owns the keys; only Escape comes through.
    let inserting = current_mode(ctx) == Mode::Insert;
    let (chars, escape, enter, backspace) = if first_pass {
        super::helix_burst::read_events(ui, inserting)
    } else {
        // The later passes work the bur: `burst` hands them one key press at a time.
        (Vec::new(), false, false, false)
    };

    // One key press at a time, even when the frame brought several.
    let (chars, escape, enter, backspace) =
        super::helix_burst::next(ctx, chars, escape, enter, backspace);
    // `Ctrl-` and `Alt-` chords carry no text, so the translator's table cannot reach them.
    // They belong to the frame, not to a key press: a second pass must not fire them again.
    let chords = if first_pass {
        super::helix_chords::read(ui, inserting)
    } else {
        super::helix_chords::Chords::default()
    };
    if chars.is_empty() && !escape && !enter && !backspace && chords.is_empty() {
        return false;
    }
    read_rest(ui, doc, chars, escape, enter, backspace, chords)
}

/// Everything one key press can do, once the frame's events and chords are known.
fn read_rest(
    ui: &egui::Ui, doc: &mut Doc, chars: Vec<char>, escape: bool, enter: bool, backspace: bool,
    chords: super::helix_chords::Chords,
) -> bool {
    let ctx = ui.ctx();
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
    // `m` begins a match verb: the card names the six that may follow, and the translator still
    // sees the `m` so match mode can wait for one of them.
    if state.mode == Mode::Normal && chars == ['m'] && !card_was_up {
        set_menu(ctx, Menu::match_hint());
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

    // `"` and `:` are prompts: whichever is up owns the keys until it closes. A `gw` jump owns them
    // too — its labels are two letters, and `s` / `m` / `K` must not open their own prompts while the
    // pair is being typed (`gw as` would otherwise open the select prompt on the `s`).
    let jumping = super::helix_label::is_open(ctx);
    if !jumping && let Some(done) = super::helix_gate::keys(ctx, &chars, enter, backspace, escape) {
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
    if !jumping {
        // A prompt that writes — `ms(`, `>`, `s…Enter` — must be ONE history entry, the way hx
        // wraps a command in one transaction. `ms(` inserts the two brackets separately, so
        // without this it took two `u` presses to get back, which reads as "undo is random".
        doc.session(true);
        let done =
            super::helix_gate::document_keys(ctx, doc, &mut state, &keys, chords.drop_matching);
        doc.session(false);
        if let Some(done) = done {
            return done;
        }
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

    changed |= super::helix_run_chords::run(ctx, doc, &mut state, &chords);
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
        // `gw` owns every key until its label is complete or the jump is dropped.
        if super::helix_label::is_open(ctx) {
            changed |= super::helix_label::keys(ctx, doc, &mut state, ch);
            continue;
        }
        // `Q` / `q` and the keys of a recording belong to the macro layer.
        if super::helix_macro::consume(ctx, doc, &mut state, &mut registers, ch, picked) {
            continue;
        }
        // `.` types the last insert again; it is not a transition the translator knows.
        if ch == '.'
            && state.mode == Mode::Normal
            && state.last_insert.is_some()
            && state.pending_text().is_none()
        {
            changed |= super::helix_insert::repeat(ctx, doc);
            state = ctx.data_mut(|data| data.get_temp::<Helix>(state_id()).unwrap_or_default());
            continue;
        }
        if let Some(step) = state.feed(Key::Char(ch)) {
            super::helix_repeat::remember_step(ctx, &step);
            super::helix_jump::remember(ctx, &state, &step);
            // `*` and `Alt-*` are typed as characters but they fill the search register instead of
            // editing: the same shortcut the Alt- path takes has to run here, or `*` reaches
            // `apply` and lands in its no-op arm — which is how a green tutor case hid a dead key.
            let done = if let Step::ScrollView(rows) = step {
                // `z j` / `z k`: hx's view mode moves the window, never the selection.
                if rows != 0 {
                    crate::app::view::viewer_scroll::ask(ctx, rows as f32);
                    ctx.request_repaint();
                }
                super::helix_apply::Done::default()
            } else if super::helix_search::chord(ctx, doc, &state, step) {
                super::helix_apply::Done::default()
            } else {
                apply(doc, step, &mut state, &paste)
            };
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
            if done.label {
                super::helix_label::open(ctx);
            }
            changed |= done.changed;
        }
    }
    if escape {
        // A recording keeps the Escape that ends an insert; the replay needs it to leave insert
        // mode where the recording did.
        super::helix_macro::record_escape(ctx);
    }
    if escape
        && !super::helix_label::close(ctx)
        && let Some(step) = state.feed(Key::Escape)
    {
        changed |= apply(doc, step, &mut state, &paste).changed;
    }
    super::helix_register::write_state(ctx, registers);
    ctx.data_mut(|data| data.insert_temp(state_id(), state));
    changed
}
