use super::*;

#[test]
fn a_slice_counts_characters_not_bytes() {
    let line = "中文abc";
    assert_eq!(slice(line, 0, 2), "中文");
    assert_eq!(slice(line, 2, 5), "abc");
    assert_eq!(byte_of(line, 2), 6, "two wide characters are six bytes");
}

#[test]
fn past_the_end_is_the_end_and_backwards_is_empty() {
    let line = "abc";
    assert_eq!(slice(line, 0, 99), "abc");
    assert_eq!(slice(line, 9, 99), "");
    assert_eq!(slice(line, 2, 1), "");
}

#[test]
fn an_empty_line_slices_to_nothing() {
    assert_eq!(slice("", 0, 3), "");
    assert_eq!(byte_of("", 4), 0);
}
