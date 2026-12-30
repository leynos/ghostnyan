//! Apply validated movement and preserve intermediate contact history.

use super::{Battle, Pos, Sight};

impl Battle {
    /// Advance a validated route while retaining observations only for watchers.
    pub(super) fn cross_route(
        &mut self,
        slot: usize,
        path: &[Pos],
    ) -> crate::Result<Option<Vec<Sight>>> {
        let mut sights = self.observing().map(|sight| vec![sight]);
        self.observe();
        self.remember();
        for &step in path.iter().skip(1) {
            self.edit(slot, |unit| unit.pos = step);
            self.remember();
            self.observe();
            self.refresh_candidates()?;
            if let Some(history) = &mut sights {
                history.push(self.sight());
            }
        }
        Ok(sights)
    }
}
