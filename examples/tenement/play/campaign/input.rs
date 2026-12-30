//! Dispatch menu commands once. Workshop shortcuts never reach a campaign battle.

use super::{
    Action,
    Campaign,
    Departure,
    Field,
    Key,
    NamedKey,
    Origin,
    Result,
    STAGES,
    Screen,
    menu::{BACK, Guide, ROWS, SAMPLE, adjacent, first},
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Hit {
    Row(usize),
    Back,
    Earlier,
    Later,
    Sample,
}

impl Campaign {
    /// Only a live sortie can receive battlefield gestures, e.g. a map drag.
    pub(crate) fn live_mut(&mut self) -> Option<&mut super::Game> {
        if let Screen::Sortie(game, Field::Live) = &mut self.screen {
            Some(game)
        } else {
            None
        }
    }

    /// A quit or Escape at the warning or title exits the application.
    pub(crate) fn key(&mut self, key: &Key) -> Result<bool> {
        match &self.screen {
            Screen::Sortie(_, Field::Live) => return self.order(key),
            Screen::Sortie(_, Field::Finishing) => {
                if *key == Key::Named(NamedKey::Enter) {
                    self.finish()?;
                }
                return Ok(false);
            }
            _ => (),
        }
        match key {
            Key::Named(NamedKey::ArrowUp) => self.move_by(-1)?,
            Key::Named(NamedKey::ArrowDown) => self.move_by(1)?,
            Key::Named(NamedKey::ArrowLeft) => self.horizontal(false)?,
            Key::Named(NamedKey::ArrowRight) => self.horizontal(true)?,
            Key::Named(NamedKey::PageUp) => self.page(false)?,
            Key::Named(NamedKey::PageDown) => self.page(true)?,
            Key::Named(NamedKey::Home) => self.select(0)?,
            Key::Named(NamedKey::End) => self.select(self.count().saturating_sub(1))?,
            Key::Named(NamedKey::Space) if self.screen.guide().is_some() => self.sample()?,
            Key::Named(NamedKey::Enter | NamedKey::Space) => return self.choose(),
            Key::Named(NamedKey::Escape) => return Ok(self.back()),
            _ => (),
        }
        Ok(false)
    }

    /// A pause consumes no game command, including during a climb.
    fn order(&mut self, key: &Key) -> Result<bool> {
        if let Some(game) = self.live_mut()
            && game.capturing()
        {
            game.key(key)?;
            self.after_order();
            return Ok(false);
        }
        match key {
            Key::Named(NamedKey::Escape) => self.panel(Field::Paused, 0),
            Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowRight) => (),
            Key::Character(k) if k.eq_ignore_ascii_case("n") => (),
            Key::Character(k) if k.eq_ignore_ascii_case("r") => {
                self.panel(Field::Confirm(Departure::Restart), 0);
            }
            Key::Character(k) if k.eq_ignore_ascii_case("f") => {
                self.toggle_reduced()?;
            }
            _ => self.forward_order(key)?,
        }
        Ok(false)
    }

    /// Apply the accessibility choice to both the saved profile and live game.
    fn toggle_reduced(&mut self) -> Result<()> {
        let mut options = self.profile.options;
        options.reduced = !options.reduced;
        let _save = self.profile.configure(options);
        if let Screen::Sortie(game, _) = &mut self.screen {
            game.apply(options)?;
        }
        Ok(())
    }

    /// Forward an order once, then inspect the resulting terminal status.
    fn forward_order(&mut self, key: &Key) -> Result<()> {
        if let Screen::Sortie(game, _) = &mut self.screen {
            game.key(key)?;
        }
        self.after_order();
        Ok(())
    }

    /// Skip the tail of a confirmed result without losing or doubling the final line.
    fn finish(&mut self) -> Result<()> {
        if let Screen::Sortie(game, Field::Finishing) = &mut self.screen {
            game.skip()?;
            self.panel(Field::Report, 0);
        }
        Ok(())
    }

    fn count(&self) -> usize {
        match &self.screen {
            Screen::Archive => STAGES,
            Screen::Guide(index) | Screen::Sortie(_, Field::Guide(index, _)) => index.entries.len(),
            _ => self.screen.actions().len(),
        }
    }

    fn move_by(&mut self, delta: isize) -> Result<()> {
        let len = self.count();
        if len == 0 {
            return Ok(());
        }
        let focus = if delta < 0 && self.focus == 0 {
            len - 1
        } else {
            self.focus.saturating_add_signed(delta).rem_euclid(len)
        };
        self.select(focus)
    }

    fn page(&mut self, down: bool) -> Result<()> {
        if self.screen.indexed()
            && let Some(row) = adjacent(self.focus, down, self.count())
        {
            self.select(row)?;
        }
        Ok(())
    }

    fn horizontal(&mut self, right: bool) -> Result<()> {
        if let Some(action) = self.screen.actions().get(self.focus)
            && action.setting(self.profile.options).is_some()
        {
            return self.configure(action.change(self.profile.options, Some(right)));
        }
        self.page(right)?;
        Ok(())
    }

    /// Return to the same page and row, keeping the opening view across help visits.
    fn toggle_controls(&mut self) {
        let Screen::Sortie(_, field) = &mut self.screen else {
            return;
        };
        let (next, focus) = match field {
            Field::Briefing(image) => (Field::Controls(Origin::Briefing(std::mem::take(image))), 0),
            Field::Controls(Origin::Briefing(image)) => (Field::Briefing(std::mem::take(image)), 1),
            Field::Paused => (Field::Controls(Origin::Pause), 0),
            Field::Controls(Origin::Pause) => (Field::Paused, 1),
            _ => return,
        };
        self.panel(next, focus);
    }

    /// Preserve the original map picture across a visit to the cast list.
    fn cast(&mut self) -> Result<()> {
        if let Screen::Sortie(game, Field::Briefing(image)) = &mut self.screen {
            let group = Guide::open(Some(game.battle.map.id), self.profile.options.reduced)?;
            let photo = std::mem::take(image);
            self.panel(Field::Guide(group, photo), 0);
        }
        Ok(())
    }

    fn back(&mut self) -> bool {
        match &mut self.screen {
            Screen::Warning | Screen::Title => return true,
            Screen::Archive => self.title(1),
            Screen::Guide(_) => self.title(3),
            Screen::Sortie(_, Field::Guide(_, image)) => {
                let photo = std::mem::take(image);
                self.panel(Field::Briefing(photo), 2);
            }
            Screen::Options => self.title(2),
            Screen::Sortie(_, Field::Briefing(_)) => self.archive(),
            Screen::Sortie(_, Field::Options) => self.panel(Field::Paused, 2),
            Screen::Sortie(_, Field::Controls(_)) => self.toggle_controls(),
            Screen::Sortie(_, Field::Confirm(departure)) => {
                let row = if matches!(departure, Departure::Title) {
                    4
                } else {
                    3
                };
                self.panel(Field::Paused, row);
            }
            Screen::Sortie(_, Field::Paused) => self.panel(Field::Live, 0),
            Screen::Sortie(_, Field::Report) => self.title(0),
            Screen::Sortie(_, Field::Live | Field::Finishing) => (),
        }
        false
    }

    /// All of the archive's launch paths recheck eligibility at the same boundary.
    fn choose(&mut self) -> Result<bool> {
        if matches!(self.screen, Screen::Archive) {
            self.brief(self.focus + 1)?;
            return Ok(false);
        }
        let Some(&action) = self.screen.actions().get(self.focus) else {
            return Ok(false);
        };
        match action {
            Action::Quit => return Ok(true),
            Action::Back | Action::Cancel => return Ok(self.back()),
            Action::Continue => self.title(0),
            Action::Disable => {
                self.configure(Action::Flashes.change(self.profile.options, Some(false)))?;
                self.title(0);
            }
            Action::Start => self.brief(self.profile.progress.next().unwrap_or(1))?,
            Action::Archive => self.archive(),
            Action::Index => {
                let guide = Guide::open(None, self.profile.options.reduced)?;
                self.enter(Screen::Guide(guide), 0);
            }
            Action::Cast => self.cast()?,
            Action::Options => self.options(),
            Action::Voice
            | Action::Subtitles
            | Action::Reduced
            | Action::Flashes
            | Action::Music => {
                self.configure(action.change(self.profile.options, None))?;
            }
            _ => self.sortie(action)?,
        }
        Ok(false)
    }

    fn sortie(&mut self, action: Action) -> Result<()> {
        let Screen::Sortie(game, field) = &self.screen else {
            return Ok(());
        };
        match action {
            Action::Deploy => self.deploy()?,
            Action::Resume => self.panel(Field::Live, 0),
            Action::Controls => self.toggle_controls(),
            Action::Title if matches!(field, Field::Paused) => {
                self.panel(Field::Confirm(Departure::Title), 0);
            }
            Action::Restart if matches!(field, Field::Paused) => {
                self.panel(Field::Confirm(Departure::Restart), 0);
            }
            Action::Confirm if matches!(field, Field::Confirm(Departure::Title)) => self.title(0),
            Action::Title => self.title(0),
            Action::Retry | Action::Restart | Action::Confirm => self.restart()?,
            Action::Next => self.brief(game.battle.map.id + 1)?,
            _ => (),
        }
        Ok(())
    }

    /// Route keyboard and mouse previews to the same selected entry.
    fn sample(&mut self) -> Result<()> {
        self.screen
            .guide_mut()
            .ok_or("missing guide")?
            .toggle(self.focus, self.profile.options.reduced)
    }

    fn hit(&self, point: (i32, i32)) -> Option<Hit> {
        if self.screen.guide().is_some() && SAMPLE.contains(point) {
            return Some(Hit::Sample);
        }
        let indexed = self.screen.indexed();
        if indexed {
            let [early, late] = self.screen.tabs();
            if early.contains(point) {
                return Some(Hit::Earlier);
            }
            if late.contains(point) {
                return Some(Hit::Later);
            }
            if BACK.contains(point) {
                return Some(Hit::Back);
            }
        }
        let start = if indexed { first(self.focus) } else { 0 };
        (start..self.count())
            .take(ROWS)
            .find(|&n| self.screen.bounds(n - start).contains(point))
            .map(Hit::Row)
    }

    /// Hover on a row uses the same bounds as a click, including after resizing.
    pub(crate) fn pointer(&mut self, point: Option<(i32, i32)>) -> Result<()> {
        if let Screen::Sortie(game, Field::Live) = &mut self.screen {
            game.point(point);
        } else if let Some(Hit::Row(i)) = point.and_then(|p| self.hit(p)) {
            self.select(i)?;
        }
        Ok(())
    }

    /// Scroll one mission at a time, e.g. through the six visible archive rows.
    pub(crate) fn scroll(&mut self, down: bool) -> Result<()> {
        if self.screen.indexed() {
            self.move_by(if down { 1 } else { -1 })?;
        }
        Ok(())
    }

    /// A click outside a control never activates the previously highlighted row.
    pub(crate) fn click(&mut self, point: (i32, i32)) -> Result<bool> {
        self.pointer(Some(point))?;
        if let Screen::Sortie(game, Field::Live) = &mut self.screen {
            game.click()?;
            self.after_order();
            return Ok(false);
        }
        match self.hit(point) {
            Some(Hit::Row(_)) => return self.choose(),
            Some(Hit::Earlier) => self.page(false)?,
            Some(Hit::Later) => self.page(true)?,
            Some(Hit::Sample) => self.sample()?,
            Some(Hit::Back) => return Ok(self.back()),
            None => (),
        }
        Ok(false)
    }
}
