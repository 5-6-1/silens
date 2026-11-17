//! The jumplist, checked against what hx's `push_jump` and `JumpList` do.
//!
//! The keys are easy to get subtly wrong: only `gg`, `ge` and a counted `G` push, an entry
//! identical to the newest is dropped, and a backward step past the end remembers where it stood
//! so a forward step can return to it.

use super::{CAPACITY, Jumps, push};
use crate::app::helix::Range;

fn view(entries: &[(usize, (usize, usize))], current: usize) -> Jumps {
    Jumps {
        entries: entries.iter().map(|(tab, (from, to))| (*tab, Range::new(*from, *to))).collect(),
        current,
    }
}

#[test]
fn a_new_jump_lands_at_the_end_and_becomes_the_current_entry() {
    let mut jumps = view(&[(0, (0, 0)), (0, (8, 8))], 2);
    push(&mut jumps, (0, Range::new(0, 0)));
    assert_eq!(
        jumps.entries,
        vec![(0, Range::new(0, 0)), (0, Range::new(8, 8)), (0, Range::new(0, 0))]
    );
    assert_eq!(jumps.current, 3, "the new entry is the current one");
}

#[test]
fn a_new_jump_drops_the_entries_ahead_of_the_current_one() {
    // Standing on the first of three entries, a jump forward throws the other two away.
    let mut jumps = view(&[(0, (0, 0)), (0, (4, 4)), (0, (8, 8))], 1);
    push(&mut jumps, (0, Range::new(2, 2)));
    assert_eq!(jumps.entries, vec![(0, Range::new(0, 0)), (0, Range::new(2, 2))]);
    assert_eq!(jumps.current, 2);
}

#[test]
fn an_entry_identical_to_the_newest_is_dropped() {
    let mut jumps = view(&[(0, (4, 4))], 1);
    push(&mut jumps, (0, Range::new(4, 4)));
    assert_eq!(jumps.entries.len(), 1, "hx does not push the same place twice");
}

#[test]
fn the_oldest_entry_falls_out_once_the_list_is_full() {
    let mut jumps = Jumps::default();
    for at in 0..CAPACITY + 2 {
        push(&mut jumps, (0, Range::new(at, at)));
    }
    assert_eq!(jumps.entries.len(), CAPACITY);
    assert_eq!(jumps.entries[0], (0, Range::new(2, 2)), "the first two fell out");
}
