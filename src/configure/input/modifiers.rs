//! Modifier state without a toolkit's input type.

use std::ops::BitOr;

/// Which modifier keys are held, in the same logical form the shortcut grammar speaks.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub(crate) struct Modifiers {
    /// Either Alt key (Option on macOS).
    pub alt: bool,
    /// Either Control key.
    pub ctrl: bool,
    /// Either Shift key.
    pub shift: bool,
    /// The macOS Command key; always false elsewhere.
    pub mac_cmd: bool,
    /// Command on macOS, Control on Windows and Linux.
    pub command: bool,
}

#[allow(
    dead_code,
    reason = "the input-facts port consumes this modifier algebra next; chord matching reads fields directly"
)]
impl Modifiers {
    pub(crate) const NONE: Self = Self::new(false, false, false, false, false);
    pub(crate) const ALT: Self = Self::new(true, false, false, false, false);
    pub(crate) const CTRL: Self = Self::new(false, true, false, false, false);
    pub(crate) const SHIFT: Self = Self::new(false, false, true, false, false);
    pub(crate) const MAC_CMD: Self = Self::new(false, false, false, true, false);
    pub(crate) const COMMAND: Self = Self::new(false, false, false, false, true);

    const fn new(alt: bool, ctrl: bool, shift: bool, mac_cmd: bool, command: bool) -> Self {
        Self { alt, ctrl, shift, mac_cmd, command }
    }

    pub(crate) fn is_none(&self) -> bool {
        *self == Self::NONE
    }

    /// Whether `self` holds the modifiers `pattern` asks for.
    ///
    /// `command` and `ctrl` are interchangeable where the platform makes them one key; an
    /// explicit `mac_cmd` pattern only matches on a Mac Command press.
    pub(crate) fn matches_logically(&self, pattern: Self) -> bool {
        if pattern.alt && !self.alt {
            return false;
        }
        if pattern.shift && !self.shift {
            return false;
        }
        self.cmd_ctrl_matches(pattern)
    }

    /// Whether the command/control part of `self` satisfies `pattern`.
    pub(crate) fn cmd_ctrl_matches(&self, pattern: Self) -> bool {
        if pattern.mac_cmd {
            return self.mac_cmd && pattern.ctrl == self.ctrl;
        }
        if !pattern.ctrl && !pattern.command {
            return !self.ctrl && !self.command;
        }
        if pattern.ctrl && !self.ctrl {
            return false;
        }
        if pattern.command && !self.command {
            return false;
        }
        true
    }
}

impl BitOr for Modifiers {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self {
        Self {
            alt: self.alt || rhs.alt,
            ctrl: self.ctrl || rhs.ctrl,
            shift: self.shift || rhs.shift,
            mac_cmd: self.mac_cmd || rhs.mac_cmd,
            command: self.command || rhs.command,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Modifiers;

    #[test]
    fn command_and_control_are_interchangeable_unless_mac_cmd_is_named() {
        let ctrl_or_command = Modifiers::CTRL | Modifiers::COMMAND;
        assert!(ctrl_or_command.matches_logically(Modifiers::CTRL));
        assert!(ctrl_or_command.matches_logically(Modifiers::COMMAND));
        assert!(Modifiers::CTRL.matches_logically(Modifiers::CTRL));
        assert!(Modifiers::COMMAND.matches_logically(Modifiers::COMMAND));
        assert!(!Modifiers::CTRL.matches_logically(Modifiers::COMMAND));
        assert!(!Modifiers::COMMAND.matches_logically(Modifiers::CTRL));
        assert!(!Modifiers::COMMAND.matches_logically(Modifiers::MAC_CMD));
        assert!(Modifiers::CTRL.matches_logically(Modifiers::CTRL));
        assert!(!Modifiers::NONE.matches_logically(Modifiers::COMMAND));
        assert!(Modifiers::SHIFT.matches_logically(Modifiers::NONE));
    }

    #[test]
    fn a_pattern_does_not_require_unlisted_shift_or_alt() {
        let both = Modifiers::CTRL | Modifiers::SHIFT;
        assert!(both.matches_logically(Modifiers::CTRL), "shift is extra here");
        assert!(!Modifiers::CTRL.matches_logically(both), "shift is asked for");
        assert!(!Modifiers::CTRL.matches_logically(Modifiers::ALT | Modifiers::CTRL));
    }
}
