//! Pure campaign progress and accessibility choices. No storage format lives here.

/// The last published operation is Vacant Possession, number 29.
pub(crate) const STAGES: usize = 29;

/// Each local slot can independently play or transcribe radio messages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Dialogue {
    pub voice: bool,
    pub subtitles: bool,
}

/// Defaults require the warning before any moving artwork appears.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Options {
    pub dialogue: Dialogue,
    pub reduced: bool,
    pub flashes: bool,
    pub music: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            dialogue: Dialogue {
                voice: true,
                subtitles: true,
            },
            reduced: false,
            flashes: true,
            music: true,
        }
    }
}

/// Stable one-based campaign order. The count is the last mission won.
#[derive(Default, Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct Progress(usize);

impl TryFrom<usize> for Progress {
    type Error = &'static str;

    fn try_from(cleared: usize) -> Result<Self, Self::Error> {
        (cleared <= STAGES)
            .then_some(Self(cleared))
            .ok_or("unknown campaign length")
    }
}

impl Progress {
    /// Count replays, e.g. clearing the opener leaves one replay available.
    pub const fn cleared(self) -> usize { self.0 }

    /// Return the first unbeaten operation, e.g. two after winning the first.
    pub const fn next(self) -> Option<usize> {
        if self.0 < STAGES {
            Some(self.0 + 1)
        } else {
            None
        }
    }

    /// Permit earlier operations and the current one, e.g. 1 and 2 after one win.
    pub const fn available(self, id: usize) -> bool { id > 0 && id <= STAGES && id <= self.0 + 1 }

    /// Return whether a confirmed victory advances the frontier. A replay never does.
    pub(super) fn award(&mut self, id: usize) -> bool {
        if self.next() != Some(id) {
            return false;
        }
        self.0 = id;
        true
    }
}
