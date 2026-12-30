//! Translate native mouse buttons and scrolling for live play and the mission list.

use winit::event::{ElementState, MouseButton, MouseScrollDelta, TouchPhase};

use super::{NamedKey, Presentation, Result, play};

impl Presentation {
    /// Only the deployed game receives tactical mouse input.
    fn battlefield(&mut self) -> Option<&mut play::Game> {
        match self {
            Self::Game(game) => Some(game.as_mut()),
            Self::Campaign(app) => app.live_mut(),
            _ => None,
        }
    }

    /// Route battlefield gestures only to a live map.
    pub(super) fn gestures(
        &mut self,
        button: MouseButton,
        state: ElementState,
        at: Option<(i32, i32)>,
    ) -> Result<()> {
        let Some(game) = self.battlefield() else {
            return Ok(());
        };
        match (button, state) {
            (MouseButton::Back, ElementState::Pressed) => game.page(NamedKey::PageDown)?,
            (MouseButton::Forward, ElementState::Pressed) => game.page(NamedKey::PageUp)?,
            (MouseButton::Middle, ElementState::Pressed) => game.middle(at),
            (MouseButton::Middle, ElementState::Released) => game.middle(None),
            (MouseButton::Right, ElementState::Pressed) if matches!(at, Some((_, 76..748))) => {
                game.right_click();
            }
            _ => (),
        }
        Ok(())
    }

    /// Read vertical wheel travel once, ignoring sideways trackpad gestures.
    pub(super) fn wheel(&mut self, delta: &MouseScrollDelta) -> Result<()> {
        if let Some(game) = self.battlefield() {
            game.wheel(delta);
            return Ok(());
        }
        let vertical = match delta {
            MouseScrollDelta::LineDelta(_, v) => v.partial_cmp(&0.0),
            MouseScrollDelta::PixelDelta(p) => p.y.partial_cmp(&0.0),
        };
        if let Self::Campaign(app) = self
            && let Some(direction) = vertical.filter(|order| !order.is_eq())
        {
            app.scroll(direction.is_lt())?;
        }
        Ok(())
    }

    /// A cancelled touchpad gesture cannot leak into another screen.
    pub(super) fn scroll(&mut self, delta: &MouseScrollDelta, phase: TouchPhase) -> Result<()> {
        if phase == TouchPhase::Started
            && let Some(game) = self.battlefield()
        {
            game.reset_wheel();
        }
        if phase != TouchPhase::Cancelled {
            self.wheel(delta)?;
        }
        if matches!(phase, TouchPhase::Ended | TouchPhase::Cancelled)
            && let Some(game) = self.battlefield()
        {
            game.reset_wheel();
        }
        Ok(())
    }
}
