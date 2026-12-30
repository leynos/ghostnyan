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
        let travel = match delta {
            MouseScrollDelta::LineDelta(_, y) => f64::from(*y).mul_add(40.0, 0.0),
            MouseScrollDelta::PixelDelta(point) => point.y,
        };
        if !travel.is_finite() || travel == 0.0 {
            return None;
        }
        if self.travel.signum() != travel.signum() {
            self.travel = 0.0;
        }
        self.travel = travel.mul_add(1.0, self.travel);
        if self.travel.abs() < 40.0 {
            return None;
        }
        self.travel = self.travel.abs().rem_euclid(40.0).copysign(travel);
        Some(if travel < 0.0 {
            Direction::Next
        } else {
            Direction::Previous
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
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

#[cfg(test)]
mod tests {
    //! Exercise the wheel's state across reversals and accelerated events.
    use proptest::prelude::*;
    use winit::{dpi::PhysicalPosition, event::MouseScrollDelta};

    use super::{Direction, Wheel};

    #[rstest::rstest]
    #[case(4.0, Direction::Previous)]
    #[case(-4.0, Direction::Next)]
    fn ten_small_scrolls_reach_one_detent(#[case] pixels: f64, #[case] expected: Direction) {
        let mut wheel = Wheel::default();
        let delta = MouseScrollDelta::PixelDelta(PhysicalPosition::new(0.0, pixels));
        for _ in 0..9 {
            assert_eq!(wheel.detent(&delta), None, "partial gesture changed weapon");
        }
        assert_eq!(
            wheel.detent(&delta),
            Some(expected),
            "missed the fortieth pixel"
        );
    }

    proptest! {
        #[test]
        fn one_choice_per_event_and_reversal_starts_fresh(
            events in prop::collection::vec((any::<bool>(), -200_i16..=200_i16), 1..128)
        ) {
            let mut wheel = Wheel::default();
            let mut remainder = 0_i16;
            for (pixels, amount) in events {
                let distance = if pixels { amount } else { amount * 5 };
                let delta = if pixels {
                    MouseScrollDelta::PixelDelta(PhysicalPosition::new(0.0, f64::from(distance)))
                } else {
                    MouseScrollDelta::LineDelta(0.0, f32::from(amount).mul_add(0.125, 0.0))
                };
                let actual = wheel.detent(&delta);
                if distance == 0 {
                    prop_assert_eq!(actual, None, "zero travel cannot change output");
                    continue;
                }
                if remainder.signum() != distance.signum() {
                    remainder = 0;
                }
                remainder += distance;
                let expected = if remainder.abs() >= 40 {
                    remainder = remainder.signum() * remainder.abs().rem_euclid(40);
                    Some(if distance < 0 { Direction::Next } else { Direction::Previous })
                } else {
                    None
                };
                prop_assert_eq!(actual, expected, "one event of {} pixels", distance);
                prop_assert!(wheel.travel.abs() < 40.0, "remainder must stay below one detent");
            }
        }
    }
}
