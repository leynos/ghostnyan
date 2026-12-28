//! Rules for the local campaign. Only a contiguous run of clearances is saved.

use serde::{Deserialize, Serialize};

/// The last published operation is Vacant Possession, number 29.
pub(crate) const STAGES: usize = 29;

/// Each local slot can independently play or transcribe radio messages.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Dialogue {
    pub voice: bool,
    pub subtitles: bool,
}

/// Defaults require the warning before any moving artwork appears.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Options {
    pub dialogue: Dialogue,
    pub reduced: bool,
    pub flashes: bool,
    #[serde(default = "music_on")]
    pub music: bool,
}

/// Four-switch profiles used the same format before the score was added.
const fn music_on() -> bool { true }

impl Default for Options {
    fn default() -> Self {
        Self {
            dialogue: Dialogue {
                voice: true,
                subtitles: true,
            },
            reduced: false,
            flashes: true,
            music: music_on(),
        }
    }
}

/// Stable one-based campaign order. The count is the last mission won.
#[derive(Default, Clone, Copy, Debug, Deserialize, Serialize, Eq, Ord, PartialEq, PartialOrd)]
#[serde(try_from = "usize")]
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
    fn award(&mut self, id: usize) -> bool {
        if self.next() != Some(id) {
            return false;
        }
        self.0 = id;
        true
    }
}

#[cfg(test)]
mod tests;

mod storage;
use std::io;

use cap_std::fs_utf8::Dir;
use storage::Slot;

/// Persisted choices are independent of campaign success.
pub(crate) struct Profile {
    pub options: Options,
    pub progress: Progress,
    config: Slot,
    data: Slot,
}

impl Profile {
    /// Open e.g. separate XDG data and configuration directories at startup.
    pub fn open(data_dir: io::Result<Dir>, settings_dir: io::Result<Dir>) -> Self {
        let (data, progress) = Slot::load(data_dir, "progress.json");
        let (config, options) = Slot::load(settings_dir, "options.json");
        Self {
            options,
            progress,
            config,
            data,
        }
    }

    /// Apply the change immediately even on a read-only installation.
    pub fn configure(&mut self, options: Options) {
        self.options = options;
        self.config.save(&mut self.options, |_, o| *o);
    }

    /// A replay can retry a previous failed write. It cannot revoke a later win.
    pub fn complete(&mut self, id: usize) {
        if self.progress.award(id) || self.data.pending() {
            self.data
                .save(&mut self.progress, |disk, session| disk.max(*session));
        }
    }

    /// Retry failed writes, e.g. after closing the other game window.
    pub fn retry(&mut self) {
        if self.config.pending() {
            self.configure(self.options);
        }
        if self.data.pending() {
            self.data
                .save(&mut self.progress, |disk, session| disk.max(*session));
        }
    }

    /// Show a concise warning for unavailable or protected records.
    pub fn warning(&self) -> Option<&'static str> {
        match (self.data.failure(), self.config.failure()) {
            (None, None) => None,
            (Some(_), Some(_)) => Some("Session only  /  Progress and options cannot be saved"),
            (Some(io::ErrorKind::InvalidData), _) => {
                Some("Session only  /  Unrecognized progress file preserved")
            }
            (_, Some(io::ErrorKind::InvalidData)) => {
                Some("Session only  /  Unrecognized options file preserved")
            }
            (Some(_), _) => Some("Progress not saved  /  Check the data folder"),
            (_, Some(_)) => Some("Options not saved  /  Check the settings folder"),
        }
    }
}
