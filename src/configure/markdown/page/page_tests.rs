use super::{offset_at, picture_at, selection_is_current, task_at};
use crate::configure::markdown::caret;
use crate::configure::markdown::flow;
use crate::configure::markdown::map;

fn page(source: &str) -> Vec<flow::Drawn> {
    let blocks = map::blocks(source);
    let ctx = egui::Context::default();
    let mut drawn = Vec::new();
    crate::test_frame::run(&ctx, egui::RawInput::default(), |ui| {
        drawn = flow::drawn(
            ui.ctx(),
            &blocks,
            600.0,
            egui::FontFamily::Proportional,
            egui::pos2(10.0, 5.0),
            13.0,
        );
    });
    drawn
}

/// A copy takes the selected bytes and changes nothing; a cut takes them and replaces them with
/// nothing, so one undo brings the words back.
#[test]
fn a_copy_takes_the_bytes_and_a_cut_also_removes_them() {
    let source = "alpha beta\n";
    let copied = super::take(source, 0..5, false).expect("a selection copies");
    assert_eq!(copied.0, "alpha");
    assert!(copied.1.is_none(), "a copy edits nothing");
    let cut = super::take(source, 0..5, true).expect("a selection cuts");
    assert_eq!(cut.0, "alpha");
    assert!(matches!(cut.1, Some(crate::configure::Command::Edit { span, ref text, .. })
        if span == (0..5) && text.is_empty()));
    assert!(super::take(source, 3..3, true).is_none(), "nothing selected, nothing taken");
}

/// A click on the page answers with the byte it points at, so the cursor lives in the file.
#[test]
fn a_click_on_the_page_lands_on_a_byte_of_the_file() {
    let source = "plain **bold** tail\n";
    let drawn = page(source);
    let run = drawn.iter().find(|run| run.run.text.contains("bold")).expect("the bold run");
    let point = egui::pos2(run.rect.min.x + 4.0, run.rect.center().y);
    let at = offset_at(source, &drawn, point).expect("a point over text answers");
    let bold = source.find("bold").expect("the word");
    assert!(at >= bold && at <= bold + 4, "{at} is inside the word at {bold}");
}

/// A point past the last line still lands on the last line, the way a text editor does it.
#[test]
fn a_click_below_the_page_lands_on_the_last_line() {
    let source = "one\n\ntwo\n";
    let drawn = page(source);
    let at = caret::near(&drawn, source, egui::pos2(10.0, 10_000.0)).expect("the last line");
    assert!(at >= source.find("two").expect("the word"), "{at} is on the last line");
}

/// A selection paints the runs it covers, and the caret sits at its head.
#[test]
fn a_selection_paints_its_runs_and_its_caret() {
    let source = "plain **bold** tail\n";
    let drawn = page(source);
    let bold = source.find("bold").expect("the word");
    let selection = bold..bold + 4;
    let filled = caret::bands(&drawn, source, selection.clone());
    assert_eq!(filled.len(), 1, "one line, one band: {filled:?}");
    assert!(filled[0].width() > 0.0);
    let head = caret::caret(&drawn, source, selection.end).expect("a caret at the head");
    assert!(head.width() > 0.0 && head.height() > 0.0);
}

/// A caret at the very start of a word still has somewhere to be drawn.
#[test]
fn a_caret_at_the_start_of_a_run_is_placed() {
    let source = "alpha beta\n";
    let drawn = page(source);
    let at = source.find("beta").expect("the word");
    let head = caret::caret(&drawn, source, at).expect("a caret at the start of a run");
    assert!(head.min.x >= 0.0);
}

/// The page paints the editor's selection, whichever way it was dragged.
#[test]
fn the_editor_selection_is_what_the_page_paints() {
    assert_eq!(super::span(4, None), 4..4, "a caret alone covers nothing");
    assert_eq!(super::span(9, Some((2, 9))), 2..9);
    assert_eq!(super::span(2, Some((9, 2))), 2..9, "either direction is the same range");
}

#[test]
fn a_painted_picture_selects_its_whole_markdown_construct() {
    let source = "![alt](pic.png)\n";
    let span = 0..15;
    let run = map::Run {
        text: source[..15].to_owned(),
        source: span.clone(),
        style: map::Style::Plain,
        url: Some("pic.png".into()),
        picture: Some(span.clone()),
    };
    let drawn = flow::Drawn {
        run,
        rect: egui::Rect::from_min_size(egui::pos2(10.0, 10.0), egui::vec2(120.0, 80.0)),
        block: 0,
        galley: None,
        cell: None,
    };
    let point = egui::pos2(50.0, 50.0);
    assert_eq!(offset_at(source, std::slice::from_ref(&drawn), point), Some(0));
    assert_eq!(picture_at(std::slice::from_ref(&drawn), point), Some(span));
}

#[test]
fn a_selection_from_an_older_source_is_not_current() {
    assert!(selection_is_current("same", "same", &(0..4)));
    assert!(!selection_is_current("new!", "same", &(0..4)));
    assert!(!selection_is_current("short", "same", &(0..99)));
    assert!(selection_is_current("new!", "same", &(0..0)));
}

/// A keystroke becomes one edit of the file, and the event is taken so nothing types it twice.
#[test]
fn a_keystroke_lands_in_the_file_once() {
    let ctx = egui::Context::default();
    let run = |events: Vec<egui::Event>| {
        let mut taken = Vec::new();
        crate::test_frame::run(&ctx, egui::RawInput { events, ..Default::default() }, |ui| {
            taken = super::keystrokes(ui, "abc\n", "abc\n", 1, 1..1, 1, None);
        });
        taken
    };
    let typed = run(vec![egui::Event::Text("x".into())]);
    assert_eq!(typed.len(), 1, "text becomes one edit: {typed:?}");
    assert!(matches!(typed[0], crate::configure::Command::Edit { ref span, ref text, .. }
        if *span == (1..1) && text == "x"));
    let deleted = run(vec![egui::Event::Key {
        key: egui::Key::Backspace,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }]);
    assert_eq!(deleted.len(), 1, "backspace becomes one edit");
    assert!(matches!(deleted[0], crate::configure::Command::Edit { ref span, ref text, .. }
        if *span == (0..1) && text.is_empty()));
    assert!(run(Vec::new()).is_empty(), "an idle frame edits nothing");
    // Two letters can share a frame, and both of them are typed, in order.
    let shared = run(vec![egui::Event::Text("x".into()), egui::Event::Text("y".into())]);
    assert_eq!(shared.len(), 2, "each event is answered: {shared:?}");
    assert!(matches!(shared[0], crate::configure::Command::Edit { ref span, ref text, .. }
            if *span == (1..1) && text == "x"));
    assert!(matches!(shared[1], crate::configure::Command::Edit { ref span, ref text, .. }
            if *span == (2..2) && text == "y"));
}

/// A composed word is one insertion. The pre-edit of an input method changes every few keys, and
/// taking each of those as text is what turned `ceshi` into `ccece'sce'sh...测试`.
#[test]
fn a_composed_word_arrives_once() {
    let ctx = egui::Context::default();
    let frame = |events: Vec<egui::Event>| {
        let mut taken = Vec::new();
        crate::test_frame::run(&ctx, egui::RawInput { events, ..Default::default() }, |ui| {
            taken = super::keystrokes(ui, "abc\n", "abc\n", 3, 3..3, 3, None);
        });
        taken
    };
    let preedit = |text: &str| {
        egui::Event::Ime(egui::ImeEvent::Preedit {
            text: text.to_owned(),
            active_range_chars: None,
        })
    };
    assert!(frame(vec![preedit("c")]).is_empty(), "a half-composed word inserts nothing");
    assert!(frame(vec![preedit("ce")]).is_empty(), "nor does a longer one");
    let committed =
        frame(vec![preedit("ceshi"), egui::Event::Ime(egui::ImeEvent::Commit("测试".into()))]);
    assert_eq!(committed.len(), 1, "the commit becomes one edit");
    assert!(
        matches!(committed[0], crate::configure::Command::Edit { ref span, ref text, .. }
            if *span == (3..3) && text == "测试"),
        "{committed:?}"
    );
}

/// A press on the page, then a key: the word that lands is the one the reader clicked, not the
/// start of the file. This is the whole point of the page taking the keys itself — no focus means
/// no "the click did not take".
#[test]
fn a_press_then_a_key_types_where_the_press_landed() {
    let source = "alpha beta\n";
    let drawn = page(source);
    let run = drawn.iter().find(|run| run.run.text.contains("beta")).expect("the word");
    let point = egui::pos2(run.rect.left() + 3.0, run.rect.center().y);
    let palette = *crate::theme::active();
    let ctx = egui::Context::default();
    let mut page = super::Page::new();
    page.place(drawn.clone(), source);
    let frame = |page: &mut super::Page, input: egui::RawInput, caret: usize| {
        let mut out = Vec::new();
        crate::test_frame::run(&ctx, input, |ui| {
            out = page.frame(
                ui,
                source,
                600.0,
                egui::FontFamily::Proportional,
                egui::pos2(10.0, 5.0),
                &palette,
                13.0,
                caret,
                None,
                &crate::configure::markdown::flow_code_row::CodeRows::default(),
            );
        });
        out
    };
    let press = egui::RawInput {
        events: vec![
            egui::Event::PointerMoved(point),
            egui::Event::PointerButton {
                pos: point,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
        ],
        ..Default::default()
    };
    let commands = frame(&mut page, press, 0);
    let caret = commands
        .iter()
        .find_map(|command| match command {
            crate::configure::Command::Caret { at, .. } => Some(*at),
            _ => None,
        })
        .expect("the press moves the caret");
    assert!(run.run.source.contains(&caret), "the press landed in the word: {caret}");
    let typed = frame(
        &mut page,
        egui::RawInput { events: vec![egui::Event::Text("X".into())], ..Default::default() },
        caret,
    );
    let edit = typed.iter().find_map(|command| match command {
        crate::configure::Command::Edit { span, text, .. } => Some((span.clone(), text.clone())),
        _ => None,
    });
    let (span, text) = edit.expect("the key becomes an edit");
    assert_eq!(span, caret..caret, "it types where the press put the caret");
    assert_eq!(text, "X");
}

#[test]
fn a_press_on_a_task_box_asks_for_a_toggle() {
    let source = "- [ ] 待办\n- [x] 完成\n";
    let drawn = page(source);
    let boxed = drawn
        .iter()
        .find(|run| run.run.text.starts_with(['☐', '☑']))
        .expect("the page draws a box for a task line");
    assert_eq!(
        task_at(&drawn, boxed.rect.center()),
        Some(boxed.run.source.start),
        "the box answers with the byte the toggle starts from"
    );
    let words =
        drawn.iter().find(|run| run.run.text.contains("待办")).expect("the words follow the box");
    assert_eq!(task_at(&drawn, words.rect.center()), None, "the words are text, not a box");
}

/// A letter taken out of a word the page already renders leaves the word rendered: the reader
/// deleted something they could see, so no mark appears on screen because of it.
#[test]
fn a_deletion_inside_a_rendered_word_opens_no_window() {
    let source = "**abc**\n";
    let at = source.find('b').expect("the letter") + 1;
    assert_eq!(super::typed_window(None, at..at, 0), None, "nothing was typed");
    let mut page = super::Page::new();
    page.typed(at..at, 0);
    assert_eq!(page.literal(), None, "the bold word stays bold");
}

/// Typing `1` after a bold `a` shows the `1` as written and keeps the bold `a` bold; the window
/// sits on the new byte, not on the word before it.
#[test]
fn typing_after_a_rendered_word_opens_the_window_on_the_new_byte() {
    let source = "**a1**\n";
    let at = source.find('1').expect("the typed byte");
    let lit = super::typed_window(None, at..at, 1).expect("the byte typed");
    assert_eq!(lit, at..at + 1);
}

/// A deletion inside a window closes it: the reader took out a character they could see, and what
/// is left is the file's markup, which the page draws as markup. Keeping the window open would show
/// them `**ac**` where they expect a bold `ac`.
#[test]
fn a_deletion_inside_an_open_window_closes_it() {
    assert_eq!(super::typed_window(Some(0..4), 3..4, 0), None, "the star goes with the window");
    assert_eq!(super::typed_window(Some(0..1), 0..1, 0), None);
    assert_eq!(super::typed_window(Some(4..5), 4..5, 0), None);
}

/// A deletion before the window is not inside it: the window keeps its bytes and moves along.
#[test]
fn a_deletion_before_an_open_window_moves_it_along() {
    assert_eq!(super::typed_window(Some(4..7), 0..2, 0), Some(2..5));
}

/// Typing on after a deletion keeps the same window, so a word written over a deleted one is drawn
/// as written from where the reader began.
#[test]
fn typing_into_an_open_window_extends_it() {
    let lit = super::typed_window(Some(0..3), 2..2, 1).expect("the window stays open");
    assert_eq!(lit, 0..4);
}
