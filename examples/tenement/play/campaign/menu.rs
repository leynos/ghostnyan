//! Shared hit boxes, labels and ordered commands for the printed menu rows.

use super::{Field, Screen, Status};
use crate::profile::{Options, Progress, STAGES};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Action {
    Continue,
    Disable,
    Start,
    Archive,
    Options,
    Quit,
    Voice,
    Subtitles,
    Reduced,
    Flashes,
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
            Self::Options => "OPTIONS",
            Self::Quit => "QUIT",
            Self::Voice => "VOICE",
            Self::Subtitles => "SUBTITLES",
            Self::Reduced => "REDUCED MOTION",
            Self::Flashes => "STROBE EFFECTS",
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

#[derive(Clone, Copy)]
pub(super) struct Bounds(pub i32, pub i32, pub i32, pub i32);

impl Bounds {
    /// Test a native canvas point against a menu strip, excluding the far edges.
    pub(super) fn contains(self, (x, y): (i32, i32)) -> bool {
        let Self(left, top, width, height) = self;
        (left..left + width).contains(&x) && (top..top + height).contains(&y)
    }
}

pub(super) const BACK: Bounds = Bounds(44, 905, 215, 63);
pub(super) const PREV: Bounds = Bounds(538, 823, 93, 61);
pub(super) const NEXT: Bounds = Bounds(648, 823, 93, 61);
pub(super) const ROWS: usize = 6;

/// Keep the page steady while the pointer moves between neighbouring rows.
pub(super) const fn first(focus: usize) -> usize { focus.div_euclid(ROWS) * ROWS }

/// Keep the same row on the neighbouring page, clamping only on a short final sheet.
/// For example, the next page from mission six starts on mission twelve.
pub(super) const fn adjacent(focus: usize, later: bool) -> Option<usize> {
    if !later {
        return focus.checked_sub(ROWS);
    }
    if first(focus) + ROWS >= STAGES {
        return None;
    }
    let candidate = focus + ROWS;
    Some(if candidate >= STAGES {
        STAGES - 1
    } else {
        candidate
    })
}

impl Screen {
    /// Shared navigation order, e.g. the negative choice first when abandoning a sortie.
    pub(super) fn actions(&self) -> &'static [Action] {
        use Action as A;
        match self {
            Self::Warning => &[A::Continue, A::Disable],
            Self::Title => &[A::Start, A::Archive, A::Options, A::Quit],
            Self::Options | Self::Sortie(_, Field::Options) => {
                &[A::Voice, A::Subtitles, A::Reduced, A::Flashes, A::Back]
            }
            Self::Archive | Self::Sortie(_, Field::Live | Field::Finishing) => &[],
            Self::Sortie(_, Field::Briefing(_)) => &[A::Deploy, A::Controls, A::Back],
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
            Self::Title => Bounds(77, 536 + i * 86, 541, 73),
            Self::Archive => Bounds(63, 219 + 98 * i, 669, 86),
            Self::Options | Self::Sortie(_, Field::Options) => Bounds(87, 270 + 101 * i, 680, 85),
            Self::Sortie(_, Field::Briefing(_)) => Bounds(72, 658 + 77 * i, 457, 66),
            Self::Sortie(_, Field::Paused) => Bounds(86, 378 + 91 * i, 595, 77),
            Self::Sortie(_, Field::Controls(_)) => Bounds(67, 812, 320, 68),
            Self::Sortie(_, Field::Confirm(_)) => Bounds(85, 573 + 97 * i, 546, 78),
            Self::Sortie(..) => Bounds(81, 562 + 80 * i, 552, 69),
        }
    }
}
