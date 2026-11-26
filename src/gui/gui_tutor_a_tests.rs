//! Tutor chapters 1–6 (1.1–6.3), one case per exercise the tutor asks the reader to perform.

use crate::gui::gui_tutor_tests::{Case, app_on, frame, frame_with, run_lists};

pub(crate) const CASES: &[Case] = &[
    Case {
        name: "1.1 basic cursor movement",
        text: "one\ntwo\n",
        keys: "h j k l",
        want: "one\ntwo\n",
    },
    Case {
        name: "1.3 delete",
        text: "Thhiss senttencee haass exxtra charracterss.\n",
        keys: "2l d l d 6l d 4l d 3l d d 3l d 9l d 6l d",
        want: "This sentence has extra characters.\n",
    },
    Case {
        name: "1.4 insert mode",
        text: "Th stce misg so.\n",
        keys: "g h l a is Esc g h 5l a en Esc g h 8l a en Esc g h 14l i is Space Esc g h 19l a sin Esc g h 26l a me Space text Esc",
        want: "This sentence is missing some text.\n",
    },
    Case {
        name: "2.1 more insert commands",
        text: "This sentence is miss\n",
        keys: "A ing Space some Space text. Esc",
        want: "This sentence is missing some text.\n",
    },
    Case {
        name: "2.2 open a new line",
        text: "What is the best editor?\n",
        keys: "o It Space is Space Helix. Esc",
        want: "What is the best editor?\nIt is Helix.\n",
    },
    Case {
        name: "3.1 move and select",
        text: "This sentence pencil has vacuum extra words in the it.\n",
        keys: "w w w d w w d w w w w d",
        want: "This sentence has extra words in it.\n",
    },
    Case {
        name: "3.2 more motions",
        text: "The Middle Kingdom.\n",
        keys: "w e b",
        want: "The Middle Kingdom.\n",
    },
    Case {
        name: "3.3 WORDS and words",
        text: "Helix is a one-of-a-kind \"modal\" text editor\n",
        keys: "w w w w w w w W",
        want: "Helix is a one-of-a-kind \"modal\" text editor\n",
    },
    Case {
        name: "3.4 change",
        text: "This paper has heavy words behind it.\n",
        keys: "g h 5l e c sentence Esc g h 18l e c incorrect Esc g h 34l e c in Esc",
        want: "This sentence has incorrect words in it.\n",
    },
    Case {
        name: "3.5 move with counts",
        text: "This is just a line with words you can move around in.\n",
        keys: "2w 3e 2b",
        want: "This is just a line with words you can move around in.\n",
    },
    Case {
        name: "3.6 extend mode",
        text: "Remove the FOO BAR distracting words BAZ BIZ from this line.\n",
        keys: "w w w d w d w w w d w d",
        want: "Remove the distracting words from this line.\n",
    },
    Case {
        name: "3.7 select lines",
        text: " --> 1) Roses are red,\n --> 2) Mud is fun,\n --> 3) Violets are blue,\n --> 4) I have a car,\n --> 5) Clocks tell time,\n --> 6) Sugar is sweet,\n --> 7) And so are you.\n",
        keys: "j x d j 2x d",
        want: " --> 1) Roses are red,\n --> 3) Violets are blue,\n --> 6) Sugar is sweet,\n --> 7) And so are you.\n",
    },
    Case {
        name: "3.8 collapse the selection",
        text: "This is an error-free line with words to move around in.\n",
        keys: "w w ;",
        want: "This is an error-free line with words to move around in.\n",
    },
    Case {
        name: "4.1 undo",
        text: "Fiix the errors on thhis line and reeplace them witth undo.\n",
        keys: "g h 2l d g h 20l d g h 34l d g h 48l d u U",
        want: "Fix the errors on this line and replace them with undo.\n",
    },
    Case {
        name: "4.2 copy and paste",
        text: "1 banana 2 3 4\n",
        keys: "g h 2l w y g h 11l P g h 20l P",
        want: "1 banana 2 banana 3 banana 4\n",
    },
    Case {
        name: "4.3 search in the file",
        text: "This is a line with some words.\nAnother line with words.\n",
        keys: "/ words Enter n N",
        want: "This is a line with some words.\nAnother line with words.\n",
    },
    // `:q` on a changed buffer must not throw the change away; the plain quit closes the tab, so
    // there is nothing left for the harness to compare.
    Case { name: "1.2 quit helix", text: "abc\n", keys: "d : q Enter", want: "bc\n" },
];

pub(crate) const CASES2: &[Case] = &[
    Case {
        name: "5.1 multiple cursors",
        text: " --> Fix th two nes at same ime.\n -->\n --> Fix th two nes at same ime.\n",
        keys: "5l C g h 28l i t Esc g h 23l i the Space Esc g h 16l i li Esc g h 11l i ese Esc ,",
        want: " --> Fix these two lines at the same time.\n -->\n --> Fix these two lines at the same time.\n",
    },
    Case {
        name: "5.2 select command",
        text: " --> I like to eat apples since my favorite fruit is apples.\n",
        keys: "x s apples Enter c oranges Esc ,",
        want: " --> I like to eat oranges since my favorite fruit is oranges.\n",
    },
    Case {
        name: "5.3 select with a regex",
        text: " --> This  sentence has   some      extra spaces.\n",
        keys: "x s Space Space + Enter c Space Esc ,",
        want: " --> This sentence has some extra spaces.\n",
    },
    Case {
        name: "5.4 align selections",
        text: " --> 97) lorem\n --> 98) ipsum\n --> 99) dolor\n --> 100) sit\n --> 101) amet\n",
        keys: "g h 4l 4C W &",
        want: " -->  97) lorem\n -->  98) ipsum\n -->  99) dolor\n --> 100) sit\n --> 101) amet\n",
    },
    Case {
        name: "5.5 split selections on lines",
        text: "    | FRUIT   | AMOUNT |\n    |---------|--------|\n | Apples  | 8      |\n    | Bananas | 6      |\n  | Oranges | 3      |\n     | Donuts  | 4      |\n",
        keys: "6x A-s &",
        want: "     | FRUIT   | AMOUNT |\n     |---------|--------|\n     | Apples  | 8      |\n     | Bananas | 6      |\n     | Oranges | 3      |\n     | Donuts  | 4      |\n",
    },
    Case {
        name: "6.1 select to a character",
        text: " --> -----[Free this sentence of its brackets!]-----\n --> ------Free this sentence of its dashes!------\n",
        keys: "g h 5l f [ d g l F ] d j g h 5l t F d g l T ! d",
        want: " --> Free this sentence of its brackets!\n --> Free this sentence of its dashes!\n",
    },
    Case {
        name: "6.2 replace",
        text: " | Month | Days |\n |=======|------|\n | Jan   | 31   |\n | Feb   | 28   |\n | Mar   | 31   |\n | ...   | ...  |\n",
        keys: "j 2l t | r -",
        want: " | Month | Days |\n |-------|------|\n | Jan   | 31   |\n | Feb   | 28   |\n | Mar   | 31   |\n | ...   | ...  |\n",
    },
    Case {
        name: "6.3 repeat",
        text: " --> This is some text for you to repeat things. You can repeat\n     insertions like changing words, or repeat selections like\n     f / t.\n",
        keys: "A ! Esc j .",
        want: " --> This is some text for you to repeat things. You can repeat!\n     insertions like changing words, or repeat selections like!\n     f / t.\n",
    },
];

#[test]
fn the_tutor_chapters_one_to_six_pass() {
    run_lists(&[CASES, CASES2]);
}

/// 1.5 save the file: `:w` writes the buffer where the tab came from.
///
/// This one is not in the table. `:w` on a tab with no file behind it asks the reader where to put
/// the file, and there is nobody to ask in a test; the harness's untitled tab therefore wrote a
/// stray `未命名` into whatever folder the tests ran in. A real file says the same thing — and
/// says it about the disk, which the table cannot check.
#[test]
fn chapter_one_saves_the_file_it_came_from() {
    let path = std::env::temp_dir().join(format!("just-open-tutor-1.5-{}.txt", std::process::id()));
    std::fs::write(&path, "abc\n").expect("the case's starting file");
    let ctx = egui::Context::default();
    let mut app = app_on(&path);
    frame(&ctx, &mut app);
    // One event per frame, like the table: the `:` prompt needs a frame of its own.
    for event in crate::app::control_keys::parse("i Z Esc : w Enter").expect("the keys parse") {
        frame_with(&ctx, &mut app, vec![event]);
    }
    let written = std::fs::read_to_string(&path).expect("the file is still there");
    std::fs::remove_file(&path).ok();
    assert_eq!(written, "Zabc\n", "`:w` must write the buffer to the tab's file");
}
