//! Logical keys the configuration grammar and shortcut layer can name.

macro_rules! key_names {
    ($($variant:ident => $name:literal),+ $(,)?) => {
        /// A logical key, independent of the frontend that reported it.
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
        pub(crate) enum Key {
            $($variant),+
        }

        impl Key {
            /// Every logical key, for round-trip tests and shortcut capture.
            #[cfg(test)]
            pub(crate) const ALL: &'static [Self] = &[$(Self::$variant),+];

            /// The key's canonical English name.
            pub(crate) fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => $name),+
                }
            }

            /// Read a canonical name, a symbol (like `?`) or a single letter.
            pub(crate) fn from_name(name: &str) -> Option<Self> {
                if name.len() == 1 {
                    let byte = name.as_bytes()[0];
                    if byte.is_ascii_lowercase() {
                        return Self::from_name(&name.to_ascii_uppercase());
                    }
                }
                if let Some(key) = Self::from_symbol(name) {
                    return Some(key);
                }
                Some(match name {
                    $($name => Self::$variant,)+
                    "ArrowDown" => Self::ArrowDown,
                    "ArrowLeft" => Self::ArrowLeft,
                    "ArrowRight" => Self::ArrowRight,
                    "ArrowUp" => Self::ArrowUp,
                    "Esc" => Self::Escape,
                    "Return" | "NumpadEnter" => Self::Enter,
                    "NumpadComma" => Self::Comma,
                    "NumpadSubtract" => Self::Minus,
                    "NumpadDecimal" => Self::Period,
                    "NumpadAdd" => Self::Plus,
                    "NumpadEqual" | "Equal" => Self::Equals,
                    "NumpadDivide" => Self::Slash,
                    "Backquote" | "Grave" => Self::Backtick,
                    "BracketLeft" => Self::OpenBracket,
                    "BracketRight" => Self::CloseBracket,
                    "MetaLeft" | "OSLeft" => Self::SuperLeft,
                    "MetaRight" | "OSRight" => Self::SuperRight,
                    "ContextMenu" | "Apps" => Self::Menu,
                    "FnLock" | "Globe" => Self::Fn,
                    "Standby" => Self::Sleep,
                    _ => return None,
                })
            }

            /// Whether this key is one of the function keys.
            pub(crate) fn is_function(self) -> bool {
                matches!(
                    self,
                    Self::F1
                        | Self::F2
                        | Self::F3
                        | Self::F4
                        | Self::F5
                        | Self::F6
                        | Self::F7
                        | Self::F8
                        | Self::F9
                        | Self::F10
                        | Self::F11
                        | Self::F12
                        | Self::F13
                        | Self::F14
                        | Self::F15
                        | Self::F16
                        | Self::F17
                        | Self::F18
                        | Self::F19
                        | Self::F20
                        | Self::F21
                        | Self::F22
                        | Self::F23
                        | Self::F24
                        | Self::F25
                        | Self::F26
                        | Self::F27
                        | Self::F28
                        | Self::F29
                        | Self::F30
                        | Self::F31
                        | Self::F32
                        | Self::F33
                        | Self::F34
                        | Self::F35
                )
            }

            fn from_symbol(name: &str) -> Option<Self> {
                Some(match name {
                    " " => Self::Space,
                    ":" => Self::Colon,
                    "," => Self::Comma,
                    "-" | "−" => Self::Minus,
                    "." => Self::Period,
                    "+" => Self::Plus,
                    "=" => Self::Equals,
                    ";" => Self::Semicolon,
                    "\\" => Self::Backslash,
                    "/" => Self::Slash,
                    "|" => Self::Pipe,
                    "?" => Self::Questionmark,
                    "!" => Self::Exclamationmark,
                    "[" => Self::OpenBracket,
                    "]" => Self::CloseBracket,
                    "{" => Self::OpenCurlyBracket,
                    "}" => Self::CloseCurlyBracket,
                    "`" => Self::Backtick,
                    "'" => Self::Quote,
                    _ => return None,
                })
            }
        }
    };
}

key_names! {
    ArrowDown => "Down",
    ArrowLeft => "Left",
    ArrowRight => "Right",
    ArrowUp => "Up",
    Escape => "Escape",
    Tab => "Tab",
    Backspace => "Backspace",
    Enter => "Enter",
    Space => "Space",
    Insert => "Insert",
    Delete => "Delete",
    Home => "Home",
    End => "End",
    PageUp => "PageUp",
    PageDown => "PageDown",
    Copy => "Copy",
    Cut => "Cut",
    Paste => "Paste",
    Colon => "Colon",
    Comma => "Comma",
    Backslash => "Backslash",
    Slash => "Slash",
    Pipe => "Pipe",
    Questionmark => "Questionmark",
    Exclamationmark => "Exclamationmark",
    OpenBracket => "OpenBracket",
    CloseBracket => "CloseBracket",
    OpenCurlyBracket => "OpenCurlyBracket",
    CloseCurlyBracket => "CloseCurlyBracket",
    Backtick => "Backtick",
    Minus => "Minus",
    Period => "Period",
    Plus => "Plus",
    Equals => "Equals",
    Semicolon => "Semicolon",
    Quote => "Quote",
    Num0 => "0",
    Num1 => "1",
    Num2 => "2",
    Num3 => "3",
    Num4 => "4",
    Num5 => "5",
    Num6 => "6",
    Num7 => "7",
    Num8 => "8",
    Num9 => "9",
    A => "A",
    B => "B",
    C => "C",
    D => "D",
    E => "E",
    F => "F",
    G => "G",
    H => "H",
    I => "I",
    J => "J",
    K => "K",
    L => "L",
    M => "M",
    N => "N",
    O => "O",
    P => "P",
    Q => "Q",
    R => "R",
    S => "S",
    T => "T",
    U => "U",
    V => "V",
    W => "W",
    X => "X",
    Y => "Y",
    Z => "Z",
    F1 => "F1",
    F2 => "F2",
    F3 => "F3",
    F4 => "F4",
    F5 => "F5",
    F6 => "F6",
    F7 => "F7",
    F8 => "F8",
    F9 => "F9",
    F10 => "F10",
    F11 => "F11",
    F12 => "F12",
    F13 => "F13",
    F14 => "F14",
    F15 => "F15",
    F16 => "F16",
    F17 => "F17",
    F18 => "F18",
    F19 => "F19",
    F20 => "F20",
    F21 => "F21",
    F22 => "F22",
    F23 => "F23",
    F24 => "F24",
    F25 => "F25",
    F26 => "F26",
    F27 => "F27",
    F28 => "F28",
    F29 => "F29",
    F30 => "F30",
    F31 => "F31",
    F32 => "F32",
    F33 => "F33",
    F34 => "F34",
    F35 => "F35",
    BrowserBack => "BrowserBack",
    BrowserForward => "BrowserForward",
    BrowserRefresh => "BrowserRefresh",
    BrowserSearch => "BrowserSearch",
    BrowserHome => "BrowserHome",
    BrowserFavorites => "BrowserFavorites",
    BrowserStop => "BrowserStop",
    MediaPlayPause => "MediaPlayPause",
    MediaTrackNext => "MediaTrackNext",
    MediaTrackPrevious => "MediaTrackPrevious",
    MediaStop => "MediaStop",
    AudioVolumeMute => "AudioVolumeMute",
    AudioVolumeDown => "AudioVolumeDown",
    AudioVolumeUp => "AudioVolumeUp",
    LaunchMail => "LaunchMail",
    LaunchApp1 => "LaunchApp1",
    LaunchApp2 => "LaunchApp2",
    ShiftLeft => "ShiftLeft",
    ShiftRight => "ShiftRight",
    ControlLeft => "ControlLeft",
    ControlRight => "ControlRight",
    AltLeft => "AltLeft",
    AltRight => "AltRight",
    SuperLeft => "SuperLeft",
    SuperRight => "SuperRight",
    IntlBackslash => "IntlBackslash",
    CapsLock => "CapsLock",
    NumLock => "NumLock",
    ScrollLock => "ScrollLock",
    PrintScreen => "PrintScreen",
    Pause => "Pause",
    Menu => "Menu",
    Fn => "Fn",
    Eject => "Eject",
    Help => "Help",
    Power => "Power",
    Sleep => "Sleep",
    Clear => "Clear",
}

#[cfg(test)]
mod tests {
    use super::Key;

    #[test]
    fn every_name_round_trips_and_letters_accept_their_lowercase_spelling() {
        for &key in Key::ALL {
            assert_eq!(Key::from_name(key.name()), Some(key), "{key:?}");
        }
        assert_eq!(Key::from_name("a"), Some(Key::A));
        assert_eq!(Key::from_name("?"), Some(Key::Questionmark));
        assert_eq!(Key::from_name("ArrowLeft"), Some(Key::ArrowLeft));
        assert_eq!(Key::from_name("nope"), None);
    }

    #[test]
    fn function_keys_are_recognised_by_their_family() {
        assert!(Key::F1.is_function());
        assert!(Key::F35.is_function());
        assert!(!Key::F.is_function());
    }
}
