//! Coordinate local campaign choices with the persistence adapter.

mod policy;
mod storage;

pub(crate) use policy::{Dialogue, Options, Progress, STAGES};
pub(crate) use storage::{SaveIssues, SaveOutcome};

#[cfg(test)]
mod tests;

use storage::Store;

/// Persisted choices are independent of campaign success.
pub(crate) struct Profile {
    pub options: Options,
    pub progress: Progress,
    store: Store,
}

impl Profile {
    /// Apply the choice immediately; a failed save leaves the session usable.
    pub fn configure(&mut self, options: Options) -> SaveOutcome {
        self.options = options;
        self.store.configure(&mut self.options)
    }

    /// A replay can retry a previous failed write. It cannot revoke a later win.
    pub fn complete(&mut self, id: usize) -> SaveOutcome {
        if self.progress.award(id) || self.store.progress_pending() {
            self.store.complete(&mut self.progress)
        } else {
            SaveOutcome::Unchanged
        }
    }

    /// Retry failed writes, e.g. after closing the other game window.
    pub fn retry(&mut self) { self.store.retry(&mut self.progress, &mut self.options); }

    /// Return storage fault categories for the menu, with no presentation wording.
    pub fn issues(&self) -> SaveIssues { self.store.issues() }
}
