//! Shared hit boxes, labels and ordered commands for the printed menu rows.

use super::{Field, Screen, Status};
use crate::{
    play::{
        cast::{self, Person},
        motion::Study,
    },
    profile::{Options, Progress, STAGES},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Action {
    Continue,
    Disable,
    Start,
    Archive,
    Index,
    Cast,
    Options,
    Quit,
    Voice,
    Subtitles,
    Reduced,
    Flashes,
    Music,
    Back,
    Deploy,
    Resume,
    Controls,
    Restart,
    Title,
    Cancel,
    Confirm,
    Next,
    Retry,
}

impl Action {
    /// Identify the toggle and the visible state, e.g. Voice / On.
    pub(super) const fn setting(self, options: Options) -> Option<bool> {
        match self {
            Self::Voice => Some(options.dialogue.voice),
            Self::Subtitles => Some(options.dialogue.subtitles),
            Self::Reduced => Some(options.reduced),
            Self::Flashes => Some(options.flashes),
            Self::Music => Some(options.music),
            _ => None,
        }
    }

    /// Set a specific value or toggle it, as with Right or Enter in Options.
    pub(super) fn change(self, mut options: Options, desired: Option<bool>) -> Options {
        let target = match self {
            Self::Voice => &mut options.dialogue.voice,
            Self::Subtitles => &mut options.dialogue.subtitles,
            Self::Reduced => &mut options.reduced,
            Self::Flashes => &mut options.flashes,
            Self::Music => &mut options.music,
            _ => return options,
        };
        *target = desired.unwrap_or(!*target);
        options
    }

    /// Use the same wording on the poster and the active row.
    pub(super) const fn label(self, progress: Progress) -> &'static str {
        match self {
            Self::Continue => "KEEP FLASHES ON",
            Self::Disable => "DISABLE FLASHES",
            Self::Start if progress.cleared() == 0 => "START CAMPAIGN",
            Self::Start if progress.next().is_some() => "CONTINUE",
            Self::Start => "REPLAY CAMPAIGN",
            Self::Archive => "MISSION SELECT",
            Self::Index => "FIELD GUIDE",
            Self::Cast => "MISSION CAST",
            Self::Options => "OPTIONS",
            Self::Quit => "QUIT GAME   /   ESC",
            Self::Voice => "VOICE",
            Self::Subtitles => "SUBTITLES",
            Self::Reduced => "REDUCED MOTION",
            Self::Flashes => "STROBE EFFECTS",
            Self::Music => "MUSIC",
            Self::Back => "BACK",
            Self::Deploy => "DEPLOY",
            Self::Resume => "RESUME",
            Self::Controls => "CONTROLS",
            Self::Restart => "RESTART MISSION",
            Self::Title => "RETURN TO TITLE",
            Self::Cancel => "CANCEL",
            Self::Confirm => "CONFIRM",
            Self::Next => "NEXT MISSION",
            Self::Retry => "PLAY AGAIN",
        }
    }
}

pub(super) use super::super::controls::Bounds;

pub(super) const BACK: Bounds = Bounds(44, 905, 215, 63);
pub(super) const PREV: Bounds = Bounds(538, 823, 93, 61);
pub(super) const NEXT: Bounds = Bounds(648, 823, 93, 61);
pub(super) const SAMPLE: Bounds = Bounds(1085, 830, 280, 55);
pub(super) const ROWS: usize = 6;

/// Keep the page steady while the pointer moves between neighbouring rows.
pub(super) const fn first(focus: usize) -> usize { focus.div_euclid(ROWS) * ROWS }

/// Keep the same row on the neighbouring page, clamping only on a short final sheet.
/// For example, the next page from mission six starts on mission twelve.
pub(super) const fn adjacent(focus: usize, later: bool, count: usize) -> Option<usize> {
    if !later {
        return focus.checked_sub(ROWS);
    }
    if first(focus) + ROWS >= count {
        return None;
    }
    let candidate = focus + ROWS;
    Some(if candidate >= count {
        count - 1
    } else {
        candidate
    })
}

/// The printed list is fixed while it is open. Selection is the same row as in the archive.
pub(super) struct Guide {
    pub sample: Option<Study>,
    pub operation: Option<usize>,
    pub entries: Vec<&'static Person>,
}

impl Guide {
    /// Start the first entry in either list. Reduced motion waits for Next pose.
    pub(super) fn open(operation: Option<usize>, reduced: bool) -> crate::Result<Self> {
        let book = cast::roster()?;
        let entries: Vec<_> = match operation {
            None => book.people.iter().collect(),
            Some(id) => book
                .stage(id)?
                .iter()
                .map(|&key| book.person(key))
                .collect::<crate::Result<_>>()?,
        };
        let sample = if reduced {
            None
        } else {
            let first = entries.first().ok_or("empty cast list")?;
            Some(Study::open(first, operation, false)?)
        };
        Ok(Self {
            sample,
            operation,
            entries,
        })
    }

    /// Reconcile a selected row at the command boundary before the next draw.
    pub(super) fn select(&mut self, focus: usize) -> crate::Result<()> {
        let actor = self.entries.get(focus).ok_or("invalid cast row")?;
        let Some(study) = &self.sample else {
            return Ok(());
        };
        if study.shows(actor) {
            return Ok(());
        }
        self.sample = if study.playing() {
            Some(Study::open(actor, self.operation, false)?)
        } else {
            None
        };
        Ok(())
    }

    /// Stop playback or step a still for the selected row.
    pub(super) fn toggle(&mut self, focus: usize, reduced: bool) -> crate::Result<()> {
        let actor = self.entries.get(focus).ok_or("invalid cast row")?;
        self.sample = match self.sample.take() {
            Some(study) if study.playing() || study.shows(actor) => study.next(),
            _ => Some(Study::open(actor, self.operation, reduced)?),
        };
        Ok(())
    }

    /// Advance the selected running sample once per new presentation tick.
    pub(super) const fn advance(&mut self, fresh: bool) {
        if fresh && let Some(study) = &mut self.sample {
            study.advance();
        }
    }
}

impl Screen {
    /// Indexed pages share keyboard navigation, e.g. Page Down preserves the current row.
    pub(super) const fn indexed(&self) -> bool {
        matches!(
            self,
            Self::Archive | Self::Guide(_) | Self::Sortie(_, Field::Guide(..))
        )
    }

    /// The guide has narrower gutters than mission select, e.g. the first page has six portraits.
    pub(super) const fn tabs(&self) -> [Bounds; 2] {
        if matches!(self, Self::Archive) {
            [PREV, NEXT]
        } else {
            [Bounds(298, 821, 78, 61), Bounds(390, 821, 78, 61)]
        }
    }

    /// Resolve the active guide, e.g. a briefing returns a mission-specific list.
    pub(super) const fn guide(&self) -> Option<&Guide> {
        match self {
            Self::Guide(index) | Self::Sortie(_, Field::Guide(index, _)) => Some(index),
            _ => None,
        }
    }

    /// Change only the current page, e.g. start a sample without deploying.
    pub(super) const fn guide_mut(&mut self) -> Option<&mut Guide> {
        match self {
            Self::Guide(index) | Self::Sortie(_, Field::Guide(index, _)) => Some(index),
            _ => None,
        }
    }

    /// Shared navigation order, e.g. the negative choice first when abandoning a sortie.
    pub(super) fn actions(&self) -> &'static [Action] {
        use Action as A;
        match self {
            Self::Warning => &[A::Continue, A::Disable],
            Self::Title => &[A::Start, A::Archive, A::Options, A::Index, A::Quit],
            Self::Options | Self::Sortie(_, Field::Options) => &[
                A::Voice,
                A::Subtitles,
                A::Reduced,
                A::Flashes,
                A::Music,
                A::Back,
            ],
            Self::Archive
            | Self::Guide(_)
            | Self::Sortie(_, Field::Live | Field::Finishing | Field::Guide(..)) => &[],
            Self::Sortie(_, Field::Briefing(_)) => &[A::Deploy, A::Controls, A::Cast, A::Back],
            Self::Sortie(_, Field::Paused) => {
                &[A::Resume, A::Controls, A::Options, A::Restart, A::Title]
            }
            Self::Sortie(_, Field::Controls(_)) => &[A::Back],
            Self::Sortie(_, Field::Confirm(_)) => &[A::Cancel, A::Confirm],
            Self::Sortie(game, Field::Report) if game.battle.status == Status::Lost => {
                &[A::Restart, A::Archive, A::Title]
            }
            Self::Sortie(game, Field::Report) if game.battle.map.id == STAGES => {
                &[A::Archive, A::Retry, A::Title]
            }
            Self::Sortie(_, Field::Report) => &[A::Next, A::Retry, A::Archive, A::Title],
        }
    }

    /// Choose one layout for the current page, e.g. row zero of the campaign title.
    pub(super) fn bounds(&self, row: usize) -> Bounds {
        let i = i32::try_from(row).unwrap_or_default();
        match self {
            Self::Warning => Bounds(105, 635 + i * 91, 617, 78),
            Self::Title => Bounds(77, 536 + i * 71, 541, 61),
            Self::Guide(_) | Self::Sortie(_, Field::Guide(..)) => {
                Bounds(50, 185 + 104 * i, 418, 92)
            }
            Self::Archive => Bounds(63, 219 + 98 * i, 669, 86),
            Self::Options | Self::Sortie(_, Field::Options) => Bounds(87, 263 + 86 * i, 680, 74),
            Self::Sortie(_, Field::Briefing(_)) if row == 2 => Bounds(924, 773, 419, 74),
            Self::Sortie(_, Field::Briefing(_)) => Bounds(72, 658 + 77 * i.min(2), 457, 66),
            Self::Sortie(_, Field::Paused) => Bounds(86, 378 + 91 * i, 595, 77),
            Self::Sortie(_, Field::Controls(_)) => Bounds(67, 812, 320, 68),
            Self::Sortie(_, Field::Confirm(_)) => Bounds(85, 573 + 97 * i, 546, 78),
            Self::Sortie(..) => Bounds(81, 562 + 80 * i, 552, 69),
        }
    }
}
