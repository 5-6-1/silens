//! One frame of primary-pointer facts reduced to the gesture the text surface should run.

/// The input facts a pointer frame contributes, independent of egui and the document.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct PointerFrame {
    pub(crate) command: bool,
    pub(crate) pressed: bool,
    pub(crate) released: bool,
    pub(crate) primary_down: bool,
    pub(crate) clicked: bool,
    pub(crate) double_clicked: bool,
    pub(crate) secondary_clicked: bool,
    pub(crate) over_text: bool,
    pub(crate) requested: bool,
    pub(crate) dragged: bool,
}

/// The gesture the plain editor runs for this pointer frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PointerGesture {
    None,
    PrimaryPress,
    Drag,
    Click,
    DoubleClick,
    RightClick,
    NavigationProbe,
    Cancel,
    Release,
}

/// Classify a frame without reading any ambient state.
///
/// Precedence is deliberate: right-click and double-click place or select first; a modifier-click
/// probe is claimed on press or click until it has already been requested; a held primary button
/// starts a press or drag; an outstanding probe is cancelled once the button is fully released.
pub(crate) fn classify(frame: PointerFrame) -> PointerGesture {
    if frame.secondary_clicked {
        return PointerGesture::RightClick;
    }
    if frame.double_clicked {
        return PointerGesture::DoubleClick;
    }
    if frame.command && (frame.pressed || frame.clicked) && frame.over_text && !frame.requested {
        return PointerGesture::NavigationProbe;
    }
    if frame.pressed && frame.over_text {
        return PointerGesture::PrimaryPress;
    }
    if frame.dragged {
        return PointerGesture::Drag;
    }
    if frame.clicked {
        return PointerGesture::Click;
    }
    if frame.requested && !frame.primary_down && !frame.pressed {
        return PointerGesture::Cancel;
    }
    if frame.released && !frame.primary_down {
        return PointerGesture::Release;
    }
    if frame.primary_down {
        return PointerGesture::PrimaryPress;
    }
    PointerGesture::None
}

#[cfg(test)]
mod tests {
    use super::{PointerFrame, PointerGesture, classify};

    #[test]
    fn a_command_click_over_text_is_a_navigation_probe() {
        let frame = PointerFrame {
            command: true,
            pressed: true,
            primary_down: true,
            over_text: true,
            ..PointerFrame::default()
        };
        assert_eq!(classify(frame), PointerGesture::NavigationProbe);
    }

    #[test]
    fn a_repeated_command_click_does_not_issue_a_second_probe() {
        let frame = PointerFrame {
            command: true,
            pressed: true,
            primary_down: true,
            over_text: true,
            requested: true,
            ..PointerFrame::default()
        };
        assert_ne!(classify(frame), PointerGesture::NavigationProbe);
    }

    #[test]
    fn a_plain_release_cancels_an_outstanding_probe() {
        let frame = PointerFrame { requested: true, ..PointerFrame::default() };
        assert_eq!(classify(frame), PointerGesture::Cancel);
    }

    #[test]
    fn right_and_double_clicks_win_over_a_held_primary_button() {
        let right =
            PointerFrame { secondary_clicked: true, primary_down: true, ..PointerFrame::default() };
        let double =
            PointerFrame { double_clicked: true, primary_down: true, ..PointerFrame::default() };
        assert_eq!(classify(right), PointerGesture::RightClick);
        assert_eq!(classify(double), PointerGesture::DoubleClick);
    }

    #[test]
    fn a_drag_outranks_a_click_but_not_a_press() {
        let drag = PointerFrame { dragged: true, clicked: true, ..PointerFrame::default() };
        assert_eq!(classify(drag), PointerGesture::Drag);
        let press = PointerFrame {
            pressed: true,
            over_text: true,
            dragged: true,
            ..PointerFrame::default()
        };
        assert_eq!(classify(press), PointerGesture::PrimaryPress);
    }

    #[test]
    fn a_plain_click_without_a_drag_is_a_click() {
        let frame = PointerFrame { clicked: true, ..PointerFrame::default() };
        assert_eq!(classify(frame), PointerGesture::Click);
        assert_eq!(classify(PointerFrame::default()), PointerGesture::None);
    }

    #[test]
    fn a_held_button_keeps_the_probe_alive_until_release() {
        let held = PointerFrame { requested: true, primary_down: true, ..PointerFrame::default() };
        assert_eq!(classify(held), PointerGesture::PrimaryPress);
        let released = PointerFrame { requested: true, ..PointerFrame::default() };
        assert_eq!(classify(released), PointerGesture::Cancel);
    }

    #[test]
    fn a_command_click_in_the_gutter_is_not_a_navigation_probe() {
        let frame = PointerFrame {
            command: true,
            pressed: true,
            primary_down: true,
            over_text: false,
            ..PointerFrame::default()
        };
        assert_eq!(classify(frame), PointerGesture::PrimaryPress);
    }

    #[test]
    fn a_released_button_without_a_probe_is_a_release() {
        let frame = PointerFrame { released: true, ..PointerFrame::default() };
        assert_eq!(classify(frame), PointerGesture::Release);
        let probe = PointerFrame { released: true, requested: true, ..PointerFrame::default() };
        assert_eq!(classify(probe), PointerGesture::Cancel);
    }
}
