//! hx's own word-motion tables, copied from `helix-core/src/movement.rs` (hx 25.07.1).
//!
//! Every row is upstream data: the sample, the key count, the starting range and the range hx
//! expects, in *character* indices. Only the constructor is renamed (`Range::new` -> `pair`, same
//! arguments), and the runner converts both pairs to the byte offsets a `Range` in this crate
//! carries. The case names hx prints on failure are dropped — the sample is the case.
use crate::app::doc::Doc;
use crate::app::helix_word::{WordMotionTarget, word_move};

fn pair(anchor: usize, head: usize) -> (usize, usize) {
    (anchor, head)
}

/// One hx row, run against the port.
fn case(
    sample: &str, count: i32, begin: (usize, usize), expected: (usize, usize),
    target: WordMotionTarget,
) {
    let doc = Doc::new(sample.to_owned());
    let start = crate::app::helix::Range::new(offset(sample, begin.0), offset(sample, begin.1));
    let moved = word_move(&doc, start, count.max(0) as usize, target);
    assert_eq!(
        (moved.anchor, moved.head),
        (offset(sample, expected.0), offset(sample, expected.1)),
        "sample {sample:?}, count {count}"
    );
}

/// hx counts characters, a `Range` here counts bytes.
fn offset(sample: &str, chars: usize) -> usize {
    sample.char_indices().nth(chars).map_or(sample.len(), |(byte, _)| byte)
}

#[test]
fn next_word_start_matches_hx() {
    let tests = [
        ("Basic forward motion stops at the first space", vec![(1, pair(0, 0), pair(0, 6))]),
        (" Starting from a boundary advances the anchor", vec![(1, pair(0, 0), pair(1, 10))]),
        ("Long       whitespace gap is bridged by the head", vec![(1, pair(0, 0), pair(0, 11))]),
        ("Previous anchor is irrelevant for forward motions", vec![(1, pair(12, 0), pair(0, 9))]),
        (
            "    Starting from whitespace moves to last space in sequence",
            vec![(1, pair(0, 0), pair(0, 4))],
        ),
        (
            "Starting from mid-word leaves anchor at start position and moves head",
            vec![(1, pair(3, 3), pair(3, 9))],
        ),
        (
            "Identifiers_with_underscores are considered a single word",
            vec![(1, pair(0, 0), pair(0, 29))],
        ),
        (
            "Jumping\n    into starting whitespace selects the spaces before 'into'",
            vec![(1, pair(0, 7), pair(8, 12))],
        ),
        (
            "alphanumeric.!,and.?=punctuation are considered 'words' for the purposes of word motion",
            vec![
                (1, pair(0, 0), pair(0, 12)),
                (1, pair(0, 12), pair(12, 15)),
                (1, pair(12, 15), pair(15, 18)),
            ],
        ),
        (
            "...   ... punctuation and spaces behave as expected",
            vec![(1, pair(0, 0), pair(0, 6)), (1, pair(0, 6), pair(6, 10))],
        ),
        (
            ".._.._ punctuation is not joined by underscores into a single block",
            vec![(1, pair(0, 0), pair(0, 2))],
        ),
        (
            "Newlines\n\nare bridged seamlessly.",
            vec![(1, pair(0, 0), pair(0, 8)), (1, pair(0, 8), pair(10, 14))],
        ),
        (
            "Jumping\n\n\n\n\n\n   from newlines to whitespace selects whitespace.",
            vec![(1, pair(0, 9), pair(13, 16))],
        ),
        ("A failed motion does not modify the range", vec![(3, pair(37, 41), pair(37, 41))]),
        (
            "oh oh oh two character words!",
            vec![
                (1, pair(0, 0), pair(0, 3)),
                (1, pair(0, 3), pair(3, 6)),
                (1, pair(0, 2), pair(1, 3)),
            ],
        ),
        ("Multiple motions at once resolve correctly", vec![(3, pair(0, 0), pair(17, 20))]),
        ("Excessive motions are performed partially", vec![(999, pair(0, 0), pair(32, 41))]),
        (
            "", // Edge case of moving forward in empty string
            vec![(1, pair(0, 0), pair(0, 0))],
        ),
        (
            "\n\n\n\n\n", // Edge case of moving forward in all newlines
            vec![(1, pair(0, 0), pair(5, 5))],
        ),
        (
            "\n   \n   \n Jumping through alternated space blocks and newlines selects the space blocks",
            vec![(1, pair(0, 0), pair(1, 4)), (1, pair(1, 4), pair(5, 8))],
        ),
        (
            "ヒーリクス multibyte characters behave as normal characters",
            vec![(1, pair(0, 0), pair(0, 6))],
        ),
    ];

    for (sample, scenario) in tests {
        for (count, begin, expected) in scenario {
            case(sample, count, begin, expected, WordMotionTarget::NextWordStart);
        }
    }
}

#[test]
fn prev_word_start_matches_hx() {
    let tests = [
        ("Basic backward motion from the middle of a word", vec![(1, pair(3, 3), pair(4, 0))]),
        // // Why do we want this behavior?  The current behavior fails this
        // // test, but seems better and more consistent.
        // ("Starting from after boundary retreats the anchor",
        //     vec![(1, pair(0, 9), pair(8, 0))]),
        ("    Jump to start of a word preceded by whitespace", vec![(1, pair(5, 5), pair(6, 4))]),
        (
            "    Jump to start of line from start of word preceded by whitespace",
            vec![(1, pair(4, 4), pair(4, 0))],
        ),
        ("Previous anchor is irrelevant for backward motions", vec![(1, pair(12, 5), pair(6, 0))]),
        (
            "    Starting from whitespace moves to first space in sequence",
            vec![(1, pair(0, 4), pair(4, 0))],
        ),
        (
            "Identifiers_with_underscores are considered a single word",
            vec![(1, pair(0, 20), pair(20, 0))],
        ),
        (
            "Jumping\n    \nback through a newline selects whitespace",
            vec![(1, pair(0, 13), pair(12, 8))],
        ),
        (
            "Jumping to start of word from the end selects the word",
            vec![(1, pair(6, 7), pair(7, 0))],
        ),
        (
            "alphanumeric.!,and.?=punctuation are considered 'words' for the purposes of word motion",
            vec![
                (1, pair(29, 30), pair(30, 21)),
                (1, pair(30, 21), pair(21, 18)),
                (1, pair(21, 18), pair(18, 15)),
            ],
        ),
        (
            "...   ... punctuation and spaces behave as expected",
            vec![(1, pair(0, 10), pair(10, 6)), (1, pair(10, 6), pair(6, 0))],
        ),
        (
            ".._.._ punctuation is not joined by underscores into a single block",
            vec![(1, pair(0, 6), pair(5, 3))],
        ),
        ("Newlines\n\nare bridged seamlessly.", vec![(1, pair(0, 10), pair(8, 0))]),
        (
            "Jumping    \n\n\n\n\nback from within a newline group selects previous block",
            vec![(1, pair(0, 13), pair(11, 0))],
        ),
        ("Failed motions do not modify the range", vec![(0, pair(3, 0), pair(3, 0))]),
        ("Multiple motions at once resolve correctly", vec![(3, pair(18, 18), pair(9, 0))]),
        ("Excessive motions are performed partially", vec![(999, pair(40, 40), pair(10, 0))]),
        (
            "", // Edge case of moving backwards in empty string
            vec![(1, pair(0, 0), pair(0, 0))],
        ),
        (
            "\n\n\n\n\n", // Edge case of moving backwards in all newlines
            vec![(1, pair(5, 5), pair(0, 0))],
        ),
        (
            "   \n   \nJumping back through alternated space blocks and newlines selects the space blocks",
            vec![(1, pair(0, 8), pair(7, 4)), (1, pair(7, 4), pair(3, 0))],
        ),
        (
            "ヒーリクス multibyte characters behave as normal characters",
            vec![(1, pair(0, 6), pair(6, 0))],
        ),
    ];

    for (sample, scenario) in tests {
        for (count, begin, expected) in scenario {
            case(sample, count, begin, expected, WordMotionTarget::PrevWordStart);
        }
    }
}
