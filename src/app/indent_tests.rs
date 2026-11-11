//! Indentation is a pure function of the line, so it is tested as one.

use super::indented;

#[test]
fn a_tab_adds_one_level_and_back_tab_removes_the_one_it_finds() {
    assert_eq!(indented("fn main() {}", 1).as_deref(), Some("    fn main() {}"));
    assert_eq!(indented("    fn main() {}", -1).as_deref(), Some("fn main() {}"));
    assert_eq!(indented("\tfn main() {}", -1).as_deref(), Some("fn main() {}"));
    // Nothing to remove: no edit at all, rather than a no-op that still marks the tab.
    assert_eq!(indented("fn main() {}", -1), None);
}
