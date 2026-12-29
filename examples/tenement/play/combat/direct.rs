//! Evaluate one event and recompute the join for the direct reference build.

use std::collections::BTreeSet;

use super::{ActionJoin, Facts, FireControl, Row, Shot, hit, impact, required};
use crate::Result;

pub(in crate::play) struct Ballistics;

impl FireControl for Ballistics {
    fn new() -> Result<Self> { Ok(Self) }

    fn resolve(&self, event: Shot) -> Result<i32> {
        Ok(if hit(&event) { impact(&event) } else { 0 })
    }
}

pub(in crate::play) struct Eligibility;

impl ActionJoin for Eligibility {
    fn new() -> Result<Self> { Ok(Self) }

    fn update(&mut self, _before: &Facts, after: &Facts, active: &mut BTreeSet<Row>) -> Result<()> {
        active.clear();
        active.extend(
            after
                .offers
                .iter()
                .filter(|row| after.enabled.contains(&required(row)))
                .copied(),
        );
        Ok(())
    }
}
