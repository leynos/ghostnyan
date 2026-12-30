//! Gate repeated pointer presses before handing a phase to the shared battle command.

use std::time::{Duration, Instant};

use winit::keyboard::{Key, NamedKey};

use super::{Game, Result};
use crate::play::battle::Status;

impl Game {
    /// Keep the button and its hit region unavailable during an order or debrief.
    /// For example, opening the halo makes this predicate false.
    pub(in crate::play) fn can_end_turn(&self) -> bool {
        self.menu().is_none() && self.battle.status == Status::Live && !self.playback.playing()
    }

    /// Debounce the pointer before handing its command to the shared phase path.
    pub(in crate::play) fn end_phase_click(&mut self) -> Result<()> {
        self.end_phase_click_at(Instant::now())
    }

    /// Inject a clock, e.g. tests can verify that a second click after 301 ms works.
    pub(in crate::play) fn end_phase_click_at(&mut self, now: Instant) -> Result<()> {
        if self
            .last_end_click
            .is_some_and(|then| now.saturating_duration_since(then) < Duration::from_millis(300))
        {
            return Ok(());
        }
        self.key(&Key::Named(NamedKey::Space))?;
        self.last_end_click = Some(now);
        Ok(())
    }

    /// Spend a phase, e.g. Space and End Turn produce the same battle result.
    pub(in crate::play) fn end_phase(&mut self) -> Result<()> {
        self.battle.watch();
        self.battle.end()?;
        self.present();
        Ok(())
    }
}
