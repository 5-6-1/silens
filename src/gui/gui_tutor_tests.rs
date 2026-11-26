//! The hx tutor as a test: every exercise is text + keys + the text it must leave behind.
//!
//! The reader's rule: if `hx --tutor` asks for it, this suite asks for it. A case is three lines,
//! so a chapter fits in a file, and a failure names the exercise the reader was told to practise.
//! Sections that need splits, LSP or treesitter are left out on purpose; `docs/helix-parity.md`
//! is where those absences are argued.

use egui::{Event, Pos2, Rect, vec2};

/// One tutor exercise.
pub(crate) struct Case {
    /// The section it comes from, e.g. `"3.1 move and select"`.
    pub(crate) name: &'static str,
    /// The buffer it starts from, `\n` for line breaks.
    pub(crate) text: &'static str,
    /// Keys in the control channel's spelling: `w`, `C-a`, `A-;`, `Esc`, `Enter`.
    pub(crate) keys: &'static str,
    /// The whole buffer afterwards.
    pub(crate) want: &'static str,
}

pub(crate) fn app_with(text: &str) -> crate::App {
    let mut app = crate::App::new();
    app.tabs.push(crate::Document::untitled());
    app.state.push(crate::TabState {
        edit: crate::TabEdit {
            editor: Some(crate::app::doc::Doc::new(text.to_owned())),
            saved: crate::Snapshot::of(text, false),
            ..Default::default()
        },
        ..Default::default()
    });
    app.settings.key_mode = crate::settings::KeyMode::Helix;
    app
}

/// The same app, with `path` behind the tab: a save has somewhere to go.
pub(crate) fn app_on(path: &std::path::Path) -> crate::App {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    let mut app = app_with(&text);
    app.tabs[0] = crate::Document::open(path).expect("the case file");
    app
}

pub(crate) fn frame(ctx: &egui::Context, app: &mut crate::App) {
    frame_with(ctx, app, Vec::new());
}

pub(crate) fn frame_with(ctx: &egui::Context, app: &mut crate::App, events: Vec<Event>) {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 600.0))),
        events,
        ..Default::default()
    };
    let _ = crate::test_frame::run(ctx, input, |ui| app.viewer_body(ui, true));
}

/// Run one exercise and compare the whole buffer.
pub(crate) fn run(case: &Case) -> Result<(), String> {
    let ctx = egui::Context::default();
    let mut app = app_with(case.text);
    frame(&ctx, &mut app);
    // One event per frame, like the control channel's `keys`: a key that opens a prompt must not
    // swallow the key that answers it.
    let events = crate::app::control_keys::parse(case.keys)
        .unwrap_or_else(|why| panic!("{}: {why}", case.name));
    for event in events {
        frame_with(&ctx, &mut app, vec![event.clone()]);
    }
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    let got = doc.text();
    if got == case.want {
        return Ok(());
    }
    Err(format!("{}: keys `{}`\n  got:  {:?}\n  want: {:?}", case.name, case.keys, got, case.want))
}

/// Run every case in a list and report them together, so one run names every exercise that fails.
pub(crate) fn run_all(cases: &[Case]) {
    run_lists(&[cases]);
}

/// Run several lists as one report: a chapter file that spilled into two constants still names
/// every exercise that fails in a single run.
pub(crate) fn run_lists(lists: &[&[Case]]) {
    let mut failed = Vec::new();
    let mut total = 0;
    for cases in lists {
        total += cases.len();
        for case in *cases {
            if let Err(why) = run(case) {
                failed.push(why);
            }
        }
    }
    assert!(
        failed.is_empty(),
        "{} of {} tutor exercises fail:\n\n{}",
        failed.len(),
        total,
        failed.join("\n\n")
    );
}

/// The shape a case list takes; the chapter files beside this one hold the exercises.
const SAMPLE: &[Case] = &[
    Case { name: "3.7 select lines", text: "a\nb\nc\n", keys: "xd", want: "b\nc\n" },
    Case { name: "1.3 delete a character", text: "abc\n", keys: "ld", want: "ac\n" },
];

#[test]
fn the_harness_runs_a_case() {
    run_all(SAMPLE);
}
