use std::time::{Duration, Instant};

/// A tab with a clock set `ago` seconds in the past.
fn ask(app: &mut crate::App, tab: usize, ago: u64) {
    let when = Instant::now().checked_sub(Duration::from_secs(ago)).expect("a past instant");
    app.state[tab].view.pending_load = Some(when);
}

fn two_tabs() -> crate::App {
    let mut app = crate::App::new();
    for _ in 0..2 {
        app.tabs.push(crate::Document::untitled());
        app.state.push(Default::default());
    }
    app
}

fn start_pending_load(app: &mut crate::App) {
    let ctx = egui::Context::default();
    let mut output = ctx.run_ui(egui::RawInput::default(), |_| {
        let input = crate::configure::input_facts::InputFacts::capture(&ctx);
        app.start_a_pending_load(&ctx, &input);
    });
    output.textures_delta.clear();
}

/// Two big files opened one after the other: the second must not cancel the first's ask.
#[test]
fn one_tabs_ask_does_not_cancel_anothers() {
    let mut app = two_tabs();
    ask(&mut app, 0, 1);
    ask(&mut app, 1, 1);
    app.active = 0;
    start_pending_load(&mut app);
    assert!(app.state[0].view.pending_load.is_none(), "the oldest ask was taken up");
    assert!(
        app.state[1].view.pending_load.is_some(),
        "the second tab kept its own ask for the next frame"
    );
}

/// The tab on screen is read before tabs that are only waiting their turn.
#[test]
fn the_tab_in_front_is_read_before_older_ones() {
    let mut app = two_tabs();
    ask(&mut app, 0, 5);
    ask(&mut app, 1, 1);
    app.active = 1;
    start_pending_load(&mut app);
    assert!(app.state[1].view.pending_load.is_none(), "the visible tab went first");
    assert!(app.state[0].view.pending_load.is_some(), "the older tab waits its turn");
}

/// A read of a file nobody is looking at gives the disk back to the tab in front.
#[test]
fn the_tab_in_front_takes_the_disk_from_a_background_read() {
    let mut app = two_tabs();
    // Nothing in flight: there is nothing to abandon.
    assert!(!app.abandons_the_background_load(true));
    // A read of tab 0 is running; the reader now looks at tab 1 and that tab is still waiting.
    app.loads.push(crate::app::big_load::BigLoad::idle_for_test(0));
    app.active = 1;
    assert!(app.abandons_the_background_load(true), "the front tab takes the disk");
    // A switch that asks for nothing leaves the read alone.
    assert!(!app.abandons_the_background_load(false), "nobody waits, nobody preempts");
    // A tab never preempts its own read.
    app.active = 0;
    assert!(!app.abandons_the_background_load(true), "a tab does not preempt itself");
}
