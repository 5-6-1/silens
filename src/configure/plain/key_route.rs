//! Which owner a key press belongs to before the plain body edits text.
//!
//! The order is deliberate: an insert-mode Helix chord wins over everything, then the non-Helix
//! select-next chord, then platform command chords, and only the remainder reaches editing.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum KeyRoute {
    HelixChord,
    SelectNext,
    Command,
    Edit,
}

pub(crate) const fn key_route(chord_claimed: bool, select_next: bool, command: bool) -> KeyRoute {
    if chord_claimed {
        KeyRoute::HelixChord
    } else if select_next {
        KeyRoute::SelectNext
    } else if command {
        KeyRoute::Command
    } else {
        KeyRoute::Edit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_claimed_helix_chord_wins_even_with_platform_command() {
        assert_eq!(key_route(true, true, true), KeyRoute::HelixChord);
    }

    #[test]
    fn select_next_runs_before_the_generic_command_skip() {
        assert_eq!(key_route(false, true, true), KeyRoute::SelectNext);
    }

    #[test]
    fn unclaimed_command_chords_do_not_reach_editing() {
        assert_eq!(key_route(false, false, true), KeyRoute::Command);
    }

    #[test]
    fn ordinary_keys_are_editing() {
        assert_eq!(key_route(false, false, false), KeyRoute::Edit);
    }
}
