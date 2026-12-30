//! The campaign owns the title, menus and a single live operation.
//! The developer viewer never constructs this controller or opens a profile.

mod input;
mod menu;
mod print;
#[cfg(test)]
mod tests;

use std::{cell::OnceCell, time::Duration};

use image::{
    RgbaImage,
    imageops::{self, FilterType},
};
use winit::keyboard::{Key, NamedKey};

use self::{
    menu::{Action, Guide},
    print::Press,
};
use super::{Game, audio::Output, battle::Status};
use crate::{
    Result,
    profile::{Options, Profile, STAGES},
};

/// Menus reached from a battle retain the very same game through resume.
enum Field {
    Briefing(RgbaImage),
    Guide(Guide, RgbaImage),
    Live,
    Paused,
    Options,
    Controls(Origin),
    Confirm(Departure),
    Finishing,
    Report,
}

/// The controls page keeps the original briefing image until deployment.
enum Origin {
    Briefing(RgbaImage),
    Pause,
}

#[derive(Clone, Copy)]
enum Departure {
    Restart,
    Title,
}

enum Screen {
    Warning,
    Title,
    Archive,
    Guide(Guide),
    Options,
    Sortie(Box<Game>, Field),
}

pub(crate) struct Campaign {
    profile: Profile,
    screen: Screen,
    press: Press,
    focus: usize,
    last: Option<usize>,
    age: usize,
    sound: Option<OnceCell<Output>>,
}

/// Use the opening camera without pins or actors for the briefing plate.
fn briefing(game: &Game) -> Result<RgbaImage> {
    Ok(imageops::resize(
        &game.backdrop(crate::district::Ambient {
            tick: 0,
            flashes: false,
        })?,
        1440,
        810,
        FilterType::Triangle,
    ))
}

impl Campaign {
    /// Begin with a still warning unless the player has disabled the flashes.
    pub(crate) fn new(profile: Profile, sound: bool) -> Result<Self> {
        let screen = if profile.options.flashes {
            Screen::Warning
        } else {
            Screen::Title
        };
        Ok(Self {
            profile,
            screen,
            press: Press::new()?,
            focus: 0,
            last: None,
            age: 0,
            sound: sound.then(OnceCell::new),
        })
    }

    /// Change focus without carrying a previous page's entrance animation forward.
    fn enter(&mut self, screen: Screen, focus: usize) {
        self.screen = screen;
        self.focus = focus;
        self.age = 0;
    }

    /// Switching panels must leave the board, current turn and camera untouched.
    fn panel(&mut self, panel: Field, focus: usize) {
        if let Screen::Sortie(game, field) = &mut self.screen {
            if let Some(device) = &mut game.audio {
                device.paused(!matches!(
                    panel,
                    Field::Live | Field::Finishing | Field::Report
                ));
            }
            game.reset_wheel();
            *field = panel;
            self.focus = focus;
            self.age = 0;
        }
    }

    fn title(&mut self, focus: usize) {
        self.profile.retry();
        self.enter(Screen::Title, focus);
    }

    fn archive(&mut self) {
        let selected = match &self.screen {
            Screen::Sortie(game, _) => game.battle.map.id,
            _ => self.profile.progress.next().unwrap_or(STAGES),
        };
        self.enter(Screen::Archive, selected - 1);
    }

    /// Use the actual deployment for the photograph and retain it for the first order.
    fn brief(&mut self, id: usize) -> Result<()> {
        if self.profile.progress.available(id) {
            let game = Box::new(Game::city(id, 0, false)?);
            let shot = briefing(&game)?;
            self.enter(Screen::Sortie(game, Field::Briefing(shot)), 0);
        }
        Ok(())
    }

    fn deploy(&mut self) -> Result<()> {
        if let Screen::Sortie(game, Field::Briefing(_)) = &mut self.screen {
            let output = self
                .sound
                .as_ref()
                .map(|slot| slot.get_or_init(Output::open).clone());
            game.deploy(self.profile.options, output)?;
            self.panel(Field::Live, 0);
        }
        Ok(())
    }

    fn restart(&mut self) -> Result<()> {
        if let Screen::Sortie(game, _) = &self.screen {
            self.brief(game.battle.map.id)?;
            self.deploy()?;
        }
        Ok(())
    }

    fn options(&mut self) {
        if matches!(self.screen, Screen::Sortie(..)) {
            self.panel(Field::Options, 0);
        } else {
            self.enter(Screen::Options, 0);
        }
    }

    fn configure(&mut self, options: Options) -> Result<()> {
        self.profile.configure(options);
        if let Screen::Sortie(game, Field::Options) = &mut self.screen {
            game.apply(options)?;
        }
        Ok(())
    }

    /// Commit a real win immediately. Presentation may still have a stair flight to show.
    fn after_order(&mut self) {
        let Screen::Sortie(game, Field::Live) = &self.screen else {
            return;
        };
        match game.battle.status {
            Status::Live => return,
            Status::Won => self.profile.complete(game.battle.map.id),
            Status::Lost => (),
        }
        let next = if game.playback.playing() {
            Field::Finishing
        } else {
            Field::Report
        };
        self.panel(next, 0);
    }

    /// Consume the clock once, even if the OS requests several repaints of one tick.
    fn advance(&mut self, tick: usize) -> Result<()> {
        if let Some(group) = self.screen.guide_mut() {
            group.advance(self.focus, self.last != Some(tick))?;
        }
        if self.last == Some(tick) {
            return Ok(());
        }
        self.last = Some(tick);
        self.age = self.age.saturating_add(1);
        if let Screen::Sortie(game, Field::Report) = &mut self.screen
            && let Some(radio) = &mut game.radio
        {
            radio.advance();
        }
        Ok(())
    }

    /// Render exactly the current screen. No menu redraw submits a game order.
    #[cfg(test)]
    pub(crate) fn draw(&mut self, tick: usize) -> Result<RgbaImage> {
        self.draw_at(tick, super::logical_time(tick))
    }

    /// The desktop supplies elapsed presentation time for the selection marker.
    pub(crate) fn draw_at(&mut self, tick: usize, elapsed: Duration) -> Result<RgbaImage> {
        self.advance(tick)?;
        if let Screen::Sortie(game, panel @ (Field::Live | Field::Finishing)) = &mut self.screen {
            let image = game.draw_at(tick, elapsed)?;
            if matches!(panel, Field::Live) || game.playback.playing() {
                return Ok(image);
            }
            self.panel(Field::Report, 0);
        }
        self.press.draw(&print::Page {
            screen: &self.screen,
            profile: &self.profile,
            focus: self.focus,
            age: (!self.profile.options.reduced).then_some(self.age),
        })
    }

    /// Static pages can wait for input, for example before the flash warning is accepted.
    pub(crate) fn animating(&self) -> bool {
        match &self.screen {
            Screen::Sortie(_, Field::Live | Field::Finishing) => true,
            Screen::Sortie(game, Field::Report) => game.subtitle().is_some(),
            Screen::Guide(group) | Screen::Sortie(_, Field::Guide(group, _)) => group
                .sample
                .as_ref()
                .is_some_and(super::motion::Study::playing),
            Screen::Title => !self.profile.options.reduced,
            _ => false,
        }
    }
}
