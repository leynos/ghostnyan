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
use super::{
    Game,
    audio::{Audio, Output},
    battle::Status,
};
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

    /// Commit a new menu row and its guide sample as one input operation.
    fn select(&mut self, focus: usize) -> Result<()> {
        if let Some(group) = self.screen.guide_mut() {
            group.select(focus)?;
        }
        self.focus = focus;
        Ok(())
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
        let audio = self
            .sound
            .as_ref()
            .map(|slot| Audio::new(slot.get_or_init(Output::open).clone()));
        self.deploy_with(audio)
    }

    /// Supply the output at the campaign boundary, including a test probe.
    fn deploy_with(&mut self, audio: Option<Audio>) -> Result<()> {
        if let Screen::Sortie(game, Field::Briefing(_)) = &mut self.screen {
            game.deploy(self.profile.options, audio)?;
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
        let _save = self.profile.configure(options);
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
            Status::Won => {
                let _save = self.profile.complete(game.battle.map.id);
            }
            Status::Lost => (),
        }
        let next = if game.playback.playing() {
            Field::Finishing
        } else {
            Field::Report
        };
        self.panel(next, 0);
    }

    /// Advance the active order and report once, independently of repaints.
    #[cfg(test)]
    pub(crate) fn tick(&mut self, tick: usize) -> Result<()> {
        self.tick_at(tick, super::logical_time(tick))
    }

    /// Advance gameplay before painting, using the window clock for pointer motion.
    pub(crate) fn tick_at(&mut self, tick: usize, elapsed: Duration) -> Result<()> {
        if let Some(group) = self.screen.guide_mut() {
            group.advance(self.last != Some(tick));
        }
        if self.last == Some(tick) {
            return Ok(());
        }
        self.last = Some(tick);
        self.age = self.age.saturating_add(1);
        match &mut self.screen {
            Screen::Sortie(game, panel @ (Field::Live | Field::Finishing)) => {
                game.prepare_at(tick, elapsed)?;
                if matches!(panel, Field::Finishing) && !game.playback.playing() {
                    self.panel(Field::Report, 0);
                }
            }
            Screen::Sortie(game, Field::Report) => {
                if let Some(radio) = &mut game.radio {
                    radio.advance();
                }
            }
            _ => (),
        }
        Ok(())
    }

    /// Render the current screen without advancing campaign state.
    pub(crate) fn draw(&mut self, tick: usize) -> Result<RgbaImage> {
        if let Screen::Sortie(game, Field::Live | Field::Finishing) = &mut self.screen {
            return game.draw(tick);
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
