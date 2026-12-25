use super::blink;

#[test]
fn the_caret_is_lit_right_after_a_keystroke() {
    assert!(blink(0.0).0, "a caret dark at the moment of a keystroke looks lost");
    assert!(blink(0.4).0);
}

#[test]
fn the_caret_goes_dark_for_half_a_second_and_comes_back() {
    assert!(!blink(0.6).0, "the dark half starts after the lit half");
    assert!(blink(1.1).0, "and the next lit half follows it");
}

#[test]
fn the_wait_ends_exactly_when_the_light_changes() {
    let (_, left) = blink(0.2);
    assert!((left - 0.33).abs() < 1e-6, "the frame is asked for when the light flips");
    let (_, left) = blink(0.8);
    assert!((left - 0.26).abs() < 1e-6);
}
