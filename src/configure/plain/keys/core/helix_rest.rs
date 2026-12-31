//! What one key press does once the frame's text, named keys and chords are read.

use super::doc::Doc;
use super::helix::{Key, Mode};
use super::helix_apply::sync;
use super::helix_menu::Menu;
use super::helix_multi::apply;
use super::helix_run::menu_wants_a_key;
use super::helix_search::{self, Prompt, set_message};
use super::helix_state::{close_menu, menu, set_menu, store_state};
use crate::configure::plain::session::PlainSession;

/// One key press as the translator reads it: its text, the named keys and the frame's chords.
pub(super) struct Press {
    pub(super) chars: Vec<char>,
    pub(super) escape: bool,
    pub(super) enter: bool,
    pub(super) backspace: bool,
    pub(super) chords: super::helix_chords::Chords,
}

/// Everything one key press can do, once the frame's events and chords are known.
pub(super) fn read_rest(
    ctx: &egui::Context, session: &mut PlainSession, doc: &mut Doc, press: Press,
) -> bool {
    let Press { chars, escape, enter, backspace, chords } = press;
    let mut changed = false;
    let mut state = super::helix_state::state(session);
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
    let card_was_up = menu_wants_a_key(session);
    if card_was_up && !chars.is_empty() {
        close_menu(session);
    }
    let eligible = state.mode == Mode::Normal && state.pending_text().is_none();
    if crate::configure::plain::session::modal_history(session, eligible, &chars) {
        return false;
    }
    // `Space` opens the card of what can be done to the file; the space itself is not a command.
    // A prompt or a pending key owns the space first: `s a b` and `f ` type it, they do not open
    // the card, and a query may start with one.
    let typing_into_a_prompt = session.search.prompt.is_some()
        || super::helix_select::line(session).is_some()
        || super::helix_picker::prompt(session).is_some()
        || super::helix_command::is_open(session);
    if state.mode == Mode::Normal
        && chars == [char::from(b' ')]
        && !typing_into_a_prompt
        && state.pending_text().is_none()
    {
        // The same key twice closes the card it opened.
        if menu(session).is_some() {
            close_menu(session);
        } else {
            set_menu(session, Menu::space());
        }
        return false;
    }
    // `g` begins a jump: show the keys that may follow it, then let the translator have the `g`.
    if state.mode == Mode::Normal && chars == ['g'] && !card_was_up {
        set_menu(session, Menu::goto());
    }
    // `m` begins a match verb: the card names the six that may follow, and the translator still
    // sees the `m` so match mode can wait for one of them.
    if state.mode == Mode::Normal && chars == ['m'] && !card_was_up {
        set_menu(session, Menu::match_hint());
    }

    // The prompt owns the keys while it is up: a `d` typed into a query is a letter, not a
    // command, so the translator never sees these.
    if let Some(mut prompt) = session.search.prompt.take() {
        session.search.message = None;
        if escape {
            return false;
        }
        for ch in chars {
            prompt.text.push(ch);
        }
        if backspace {
            prompt.text.pop();
        }
        if !enter {
            session.search.prompt = Some(prompt);
            return false;
        }
        helix_search::run(session, doc, &mut state, &prompt.text, prompt.forward);
        store_state(session, state);
        return false;
    }

    // `"` and `:` are prompts: whichever is up owns the keys until it closes. A `gw` jump owns them
    // too — its labels are two letters, and `s` / `m` / `K` must not open their own prompts while the
    // pair is being typed (`gw as` would otherwise open the select prompt on the `s`).
    let jumping = super::helix_label::is_open(session);
    if !jumping
        && let Some(done) = super::helix_gate::keys(session, &chars, enter, backspace, escape)
    {
        store_state(session, state);
        return done;
    }
    let mut registers = super::helix_register::read_state(session);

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
        let done = doc.command(|doc| {
            super::helix_gate::document_keys(session, doc, &mut state, &keys, chords.drop_matching)
        });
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
        session.search.message = None;
        session.search.prompt = Some(Prompt { forward: chars[0] == '/', text: String::new() });
        return false;
    }

    // `n` repeats the last search, `N` runs it the other way round.
    if state.pending_text().is_none() && matches!(chars.as_slice(), ['n'] | ['N']) {
        session.search.message = None;
        match session.search.search.clone() {
            Some(previous) => {
                let forward = if chars[0] == 'n' { previous.forward } else { !previous.forward };
                let text = previous.query.clone();
                // In Select mode `n` adds the match to the selection set instead of moving the
                // primary, which is hx's `extend_search_next`.
                if state.mode == Mode::Select {
                    helix_search::extend(session, doc, &mut state, &text, forward);
                } else {
                    helix_search::run(session, doc, &mut state, &text, forward);
                }
                // `N` searches the other way once; it must not rewrite the direction `/` or `?`
                // set, or the next `n` would go the wrong way.
                session.search.search = Some(previous);
            }
            // hx answers a repeat with nothing to repeat on the prompt row.
            None => session.search.message = Some("No more matches".to_owned()),
        }
        store_state(session, state);
        return false;
    }
    // Any other key clears the message a search left, the way hx's prompt row clears.
    if session.search.message.is_some() {
        session.search.message = None;
    }

    changed |= super::helix_run_chords::run(session, doc, &mut state, &chords);
    // The Alt- verbs: some reshape the selection, some touch text, `Alt-*` fills the search register.
    if let Some(step) = chords.step
        && !super::helix_search::chord(session, doc, &state, step)
    {
        let done = apply(doc, step, &mut state, &[]);
        if let Some(note) = done.note {
            set_message(session, note.to_owned());
        }
        changed |= done.changed;
    }

    // `Alt-.` runs the last motion again; `f` / `t` are the only motions hx stores.
    if chords.repeat {
        let count = state.count.take().unwrap_or(1);
        if let Some(moved) = super::helix_repeat::replay(session, doc, state.range, count) {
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
        if super::helix_label::is_open(session) {
            changed |= super::helix_label::keys(session, doc, &mut state, ch);
            continue;
        }
        // `Q` / `q` and the keys of a recording belong to the macro layer.
        if super::helix_macro::consume(session, doc, &mut state, &mut registers, ch, picked) {
            continue;
        }
        // `.` types the last insert again; it is not a transition the translator knows.
        if ch == '.'
            && state.mode == Mode::Normal
            && state.last_insert.is_some()
            && state.pending_text().is_none()
        {
            changed |= super::helix_insert::repeat(session, doc);
            state = super::helix_state::state(session);
            continue;
        }
        if let Some(step) = state.feed(Key::Char(ch)) {
            super::helix_repeat::remember_step(session, &step);
            super::helix_jump::remember(session, &state, &step);
            // `*` and `Alt-*` are typed as characters but they fill the search register instead of
            // editing: the same shortcut the Alt- path takes has to run here, or `*` reaches
            // `apply` and lands in its no-op arm — which is how a green tutor case hid a dead key.
            let done = if let Some(done) = super::helix_fold::window_step(ctx, session, step) {
                // `z j` / `z k` / `z c`…: the window's own steps, spent before the document.
                done
            } else if super::helix_search::chord(session, doc, &state, step) {
                super::helix_apply::Done::default()
            } else {
                apply(doc, step, &mut state, &paste)
            };
            super::helix_register::record(
                ctx,
                session,
                &mut registers,
                picked,
                &done.yanked,
                &mut paste,
                &mut state,
            );
            if let Some(forward) = done.tab {
                // `gn` / `gp` name a buffer, and buffers belong to the window, not the document.
                super::helix_tabs::request(session, forward);
            }
            if let Some(note) = done.note {
                set_message(session, note.to_owned());
            }
            if done.label {
                super::helix_label::open(session);
            }
            changed |= done.changed;
        }
    }
    if escape {
        // A recording keeps the Escape that ends an insert; the replay needs it to leave insert
        // mode where the recording did.
        super::helix_macro::record_escape(session);
    }
    if escape
        && !super::helix_label::close(session)
        && let Some(step) = state.feed(Key::Escape)
    {
        changed |= apply(doc, step, &mut state, &paste).changed;
    }
    super::helix_register::write_state(session, registers);
    store_state(session, state);
    changed
}
