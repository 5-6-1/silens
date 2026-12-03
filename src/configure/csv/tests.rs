use super::parse::{fingerprint, parse};
use super::{HEADER_HEIGHT, column_min_width};

#[test]
fn the_first_column_is_wider_and_the_header_keeps_its_height() {
    assert!(column_min_width(0) > column_min_width(1), "a label column needs more room");
    assert!((column_min_width(1) - column_min_width(9)).abs() < 1e-6);
    assert!((HEADER_HEIGHT - 24.0).abs() < 1e-6);
}

#[test]
fn the_fingerprint_moves_when_the_text_does() {
    // The cache is keyed on this: a stale key would show the previous file's table.
    assert_eq!(fingerprint("a,b\n1,2"), fingerprint("a,b\n1,2"));
    assert_ne!(fingerprint("a,b\n1,2"), fingerprint("a,b\n1,3"));
    assert_ne!(fingerprint("ab"), fingerprint("ba"), "order must matter");
}

#[test]
fn a_quoted_field_keeps_its_delimiter() {
    let rows = parse("name,note\n\"a,b\",\"say \"\"hi\"\"\"", b',');
    assert_eq!(rows[1], vec!["a,b", "say \"hi\""]);
}

#[test]
fn a_ragged_row_is_kept_longer_than_it_is_wide() {
    let rows = parse("a,b,c\n1\n", b',');
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[1], vec!["1"]);
}
