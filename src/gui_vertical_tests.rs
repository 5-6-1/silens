//! Vertical movement aims by display cells, so mixed-script lines keep the same screen column.
//!
//! Every case types a marker where `j`/`k` left the cursor and asserts the whole buffer, because
//! the interesting part is WHICH character the aim landed on: six cells into `中文测试` is its
//! fourth character and six cells into `abcdefgh` is its seventh, and the hx expects below are the
//! measured output of the same keys on hx 25.07.1.

use crate::gui_tests_all::gui_tutor_tests::{Case, run_all};

const CASES: &[Case] = &[
    Case {
        name: "a wide line hands its cells to the ascii line below",
        text: "中文测试\nabcdefgh\n",
        keys: "l l l j i Z Esc",
        want: "中文测试\nabcdefZgh\n",
    },
    Case {
        name: "the aim survives a line too short to hold it",
        text: "中文测试长长的句子\nab\nabcdefgh\n",
        keys: "l l l j j i Z Esc",
        want: "中文测试长长的句子\nab\nabcdefZgh\n",
    },
    Case {
        name: "coming back up lands inside the wide glyph that holds the column",
        text: "中文测试\nabcdefgh\n",
        keys: "j 6 l k i Z Esc",
        want: "中文测Z试\nabcdefgh\n",
    },
    Case {
        name: "a last row with no break still takes the aim",
        text: "中文测试\nabcdefgh",
        keys: "l l l j i Z Esc",
        want: "中文测试\nabcdefZgh",
    },
];

#[test]
fn the_vertical_motion_aims_by_display_cells() {
    run_all(CASES);
}
