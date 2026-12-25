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
fn next_word_end_matches_hx() {
    let tests = [
        (
            "Basic forward motion from the start of a word to the end of it",
            vec![(1, pair(0, 0), pair(0, 5))],
        ),
        (
            "Basic forward motion from the end of a word to the end of the next",
            vec![(1, pair(0, 5), pair(5, 13))],
        ),
        (
            "Basic forward motion from the middle of a word to the end of it",
            vec![(1, pair(2, 2), pair(2, 5))],
        ),
        ("    Jumping to end of a word preceded by whitespace", vec![(1, pair(0, 0), pair(0, 11))]),
        // // Why do we want this behavior?  The current behavior fails this
        // // test, but seems better and more consistent.
        // (" Starting from a boundary advances the anchor",
        //     vec![(1, pair(0, 0), pair(1, 9))]),
        (
            "Previous anchor is irrelevant for end of word motion",
            vec![(1, pair(12, 2), pair(2, 8))],
        ),
        (
            "Identifiers_with_underscores are considered a single word",
            vec![(1, pair(0, 0), pair(0, 28))],
        ),
        (
            "Jumping\n    into starting whitespace selects up to the end of next word",
            vec![(1, pair(0, 7), pair(8, 16))],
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
            vec![(1, pair(0, 0), pair(0, 3)), (1, pair(0, 3), pair(3, 9))],
        ),
        (
            ".._.._ punctuation is not joined by underscores into a single block",
            vec![(1, pair(0, 0), pair(0, 2))],
        ),
        (
            "Newlines\n\nare bridged seamlessly.",
            vec![(1, pair(0, 0), pair(0, 8)), (1, pair(0, 8), pair(10, 13))],
        ),
        (
            "Jumping\n\n\n\n\n\n   from newlines to whitespace selects to end of next word.",
            vec![(1, pair(0, 8), pair(13, 20))],
        ),
        ("A failed motion does not modify the range", vec![(3, pair(37, 41), pair(37, 41))]),
        ("Multiple motions at once resolve correctly", vec![(3, pair(0, 0), pair(16, 19))]),
        ("Excessive motions are performed partially", vec![(999, pair(0, 0), pair(31, 41))]),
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
            vec![(1, pair(0, 0), pair(0, 5))],
        ),
    ];

    for (sample, scenario) in tests {
        for (count, begin, expected) in scenario {
            case(sample, count, begin, expected, WordMotionTarget::NextWordEnd);
        }
    }
}

#[test]
fn next_long_word_end_matches_hx() {
    let tests = [
        (
            "Basic forward motion from the start of a word to the end of it",
            vec![(1, pair(0, 0), pair(0, 5))],
        ),
        (
            "Basic forward motion from the end of a word to the end of the next",
            vec![(1, pair(0, 5), pair(5, 13))],
        ),
        (
            "Basic forward motion from the middle of a word to the end of it",
            vec![(1, pair(2, 2), pair(2, 5))],
        ),
        ("    Jumping to end of a word preceded by whitespace", vec![(1, pair(0, 0), pair(0, 11))]),
        // // Why do we want this behavior?  The current behavior fails this
        // // test, but seems better and more consistent.
        // (" Starting from a boundary advances the anchor",
        //     vec![(1, pair(0, 0), pair(1, 9))]),
        (
            "Previous anchor is irrelevant for end of word motion",
            vec![(1, pair(12, 2), pair(2, 8))],
        ),
        (
            "Identifiers_with_underscores are considered a single word",
            vec![(1, pair(0, 0), pair(0, 28))],
        ),
        (
            "Jumping\n    into starting whitespace selects up to the end of next word",
            vec![(1, pair(0, 7), pair(8, 16))],
        ),
        (
            "alphanumeric.!,and.?=punctuation are treated the same way",
            vec![(1, pair(0, 0), pair(0, 32))],
        ),
        (
            "...   ... punctuation and spaces behave as expected",
            vec![(1, pair(0, 0), pair(0, 3)), (1, pair(0, 3), pair(3, 9))],
        ),
        (
            ".._.._ punctuation is joined by underscores into a single block",
            vec![(1, pair(0, 0), pair(0, 6))],
        ),
        (
            "Newlines\n\nare bridged seamlessly.",
            vec![(1, pair(0, 0), pair(0, 8)), (1, pair(0, 8), pair(10, 13))],
        ),
        (
            "Jumping\n\n\n\n\n\n   from newlines to whitespace selects to end of next word.",
            vec![(1, pair(0, 9), pair(13, 20))],
        ),
        ("A failed motion does not modify the range", vec![(3, pair(37, 41), pair(37, 41))]),
        ("Multiple motions at once resolve correctly", vec![(3, pair(0, 0), pair(16, 19))]),
        ("Excessive motions are performed partially", vec![(999, pair(0, 0), pair(31, 41))]),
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
            "ヒーリ..クス multibyte characters behave as normal characters, including  when they interact with punctuation",
            vec![(1, pair(0, 0), pair(0, 7))],
        ),
    ];

    for (sample, scenario) in tests {
        for (count, begin, expected) in scenario {
            case(sample, count, begin, expected, WordMotionTarget::NextLongWordEnd);
        }
    }
}
