//! Match `XInput` wheel releases to their redundant window scroll events.

use winit::event::{
    DeviceEvent,
    DeviceId,
    ElementState,
    MouseScrollDelta,
    TouchPhase,
    WindowEvent,
};

/// On X11 winit maps both edges of legacy wheel buttons to line deltas.
/// Use the raw edge that immediately precedes the window event. A timer
/// would also discard fast, intentional detents on high-resolution mice.
#[derive(Default)]
pub(super) struct WheelRelease(Option<(DeviceId, u32)>);

impl WheelRelease {
    /// Only a release of button 4 (up) or 5 (down) can duplicate a scroll.
    pub(super) const fn observe(&mut self, id: DeviceId, event: &DeviceEvent) {
        self.0 = match event {
            DeviceEvent::Button {
                button: button @ (4 | 5),
                state: ElementState::Released,
            } => Some((id, *button)),
            _ => None,
        };
    }

    /// Consume the edge once, e.g. a button 5 release matches one line down.
    pub(super) fn duplicates(&mut self, event: &WindowEvent) -> bool {
        // The X11 backend brackets each wheel delta with modifier updates.
        if matches!(event, WindowEvent::ModifiersChanged(_)) {
            return false;
        }
        let Some((id, button)) = self.0.take() else {
            return false;
        };
        matches!(
            event,
            WindowEvent::MouseWheel {
                device_id,
                delta: MouseScrollDelta::LineDelta(0.0, y),
                phase: TouchPhase::Moved,
            } if *device_id == id && matches!((button, *y), (4, 1.0) | (5, -1.0))
        )
    }
}

#[cfg(test)]
mod tests {
    //! A release is local to one `XInput` event, with no rate limit.

    use rstest::rstest;
    use winit::event::Modifiers;

    use super::*;

    #[rstest]
    #[case::up(4, 1.0, true)]
    #[case::down(5, -1.0, true)]
    #[case::reversed(5, 1.0, false)]
    #[case::smooth(4, 0.75, false)]
    #[case::thumb(8, -1.0, false)]
    fn wheel_edges(#[case] button: u32, #[case] y: f32, #[case] duplicate: bool) {
        let mut release = WheelRelease::default();
        let id = DeviceId::dummy();
        let wheel = WindowEvent::MouseWheel {
            device_id: id,
            delta: MouseScrollDelta::LineDelta(0.0, y),
            phase: TouchPhase::Moved,
        };
        let edge = |state| DeviceEvent::Button { button, state };
        release.observe(id, &edge(ElementState::Pressed));
        assert!(!release.duplicates(&wheel), "keep the press");
        release.observe(id, &edge(ElementState::Released));
        assert!(
            !release.duplicates(&WindowEvent::ModifiersChanged(Modifiers::default())),
            "modifiers pass through without consuming the release"
        );
        assert_eq!(
            release.duplicates(&wheel),
            duplicate,
            "button {button} and delta {y}"
        );
        assert!(!release.duplicates(&wheel), "keep the next scroll");
        release.observe(id, &edge(ElementState::Released));
        release.observe(id, &edge(ElementState::Pressed));
        assert!(
            !release.duplicates(&wheel),
            "a new press supersedes a release"
        );
    }
}
