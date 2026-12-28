//! Free inspection and weapon settings, shared by the window and the tactical HUD.

use winit::{event::MouseScrollDelta, keyboard::NamedKey};

use super::{Bounds, Game, Point};
use crate::{Result, play::battle::Status};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::play) enum FloorButton {
    Down,
    Up,
}

impl FloorButton {
    pub const BOTH: [Self; 2] = [Self::Down, Self::Up];

    /// Keep the whole button live, e.g. both the chevron and the word UP.
    pub const fn bounds(self) -> Bounds {
        let left = match self {
            Self::Down => 743,
            Self::Up => 835,
        };
        Bounds(left, 11, 84, 54)
    }

    /// Ignore the gap between the two buttons.
    pub fn at(point: Point) -> Option<Self> {
        Self::BOTH
            .into_iter()
            .find(|button| button.bounds().contains(point))
    }

    /// Preview a legal change of storey, e.g. no descent from the street.
    pub fn enabled(self, game: &Game) -> bool {
        let in_range = match self {
            Self::Down => game.level > 0,
            Self::Up => game.level < 2,
        };
        game.battle.map.expanded && in_range && game.accepts_navigation()
    }
}

/// Each event yields at most one selection, even on an accelerated trackpad.
#[derive(Default)]
pub(in crate::play) struct Wheel {
    travel: f64,
}

impl Wheel {
    /// Fractional lines and short touchpad movements accumulate until a detent.
    fn detent(&mut self, delta: &MouseScrollDelta) -> Option<Direction> {
        // Forty device pixels correspond to one wheel detent. Reverse travel
        // starts afresh so a partial detent cannot resist a direction change.
        let (travel, scale) = match delta {
            MouseScrollDelta::LineDelta(_, y) => (f64::from(*y), 1.0),
            MouseScrollDelta::PixelDelta(point) => (point.y, 0.025),
        };
        if !travel.is_finite() || travel == 0.0 {
            return None;
        }
        if self.travel.signum() != travel.signum() {
            self.travel = 0.0;
        }
        self.travel = travel.mul_add(scale, self.travel);
        if self.travel.abs() < 1.0 {
            return None;
        }
        self.travel = self.travel.fract();
        Some(if travel < 0.0 {
            Direction::Next
        } else {
            Direction::Previous
        })
    }
}

#[derive(Clone, Copy)]
pub(in crate::play) enum Direction {
    Next,
    Previous,
}

impl Game {
    /// Only playable cutaways have visible controls. Trials show the patrol power here.
    pub(in crate::play) fn has_floor_buttons(&self) -> bool {
        self.battle.map.expanded && self.battle.patrol == crate::play::battle::Patrol::Live
    }

    /// Inspect the requested storey without ever issuing a move.
    pub(in crate::play) fn browse(&mut self, button: FloorButton) -> Result<()> {
        if button.enabled(self) {
            let change = match button {
                FloorButton::Down => -1,
                FloorButton::Up => 1,
            };
            self.look(super::Pos(self.pan, self.row, self.level + change))?;
        }
        Ok(())
    }

    fn accepts_navigation(&self) -> bool {
        !self.capturing()
            && !self.playback.playing()
            && self.battle.status == Status::Live
            && self.battle.defender.is_none()
    }

    /// Map the two native thumb buttons onto the same control as the page keys.
    pub(crate) fn page(&mut self, key: NamedKey) -> Result<()> {
        match key {
            NamedKey::PageUp => self.browse(FloorButton::Up),
            NamedKey::PageDown => self.browse(FloorButton::Down),
            _ => Ok(()),
        }
    }

    /// Cancel residual touchpad input, e.g. when leaving the window.
    pub(crate) fn reset_wheel(&mut self) { self.wheel = Wheel::default(); }

    /// A full detent changes output while retaining an observed shot target.
    pub(crate) fn wheel(&mut self, delta: &MouseScrollDelta) {
        if !self.accepts_navigation() {
            self.reset_wheel();
        } else if let Some(direction) = self.wheel.detent(delta) {
            self.cycle_weapon(direction);
        }
    }

    /// Keep the same pinned shot when comparing two weapons with P or the wheel.
    pub(in crate::play) fn cycle_weapon(&mut self, direction: Direction) {
        self.battle.notice = crate::play::battle::Notice::Quiet;
        let old = self.battle.output;
        self.battle.output = match direction {
            Direction::Next => old.next(),
            Direction::Previous => old.previous(),
        };
        self.reprice_shot();
    }
}
