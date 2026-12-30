//! Summarize defender offers and deltas in the decision ledger.
use super::{Intent, Row};

/// Counts retain the same first-step duplicates as the DBSP join.
#[derive(Default, Debug, PartialEq, Eq, serde::Serialize)]
pub(in crate::play) struct Counts {
    pub shoot: usize,
    step: usize,
    report: usize,
    wait: usize,
}

impl Counts {
    /// Count one actor's rows, e.g. an empty join yields zero shots.
    pub(super) fn rows<'a>(rows: impl Iterator<Item = &'a Row>, slot: usize) -> Self {
        let mut result = Self::default();
        for row in rows.filter(|row| row.0 == slot) {
            match row.1 {
                1 => result.shoot += 1,
                2 => result.step += 1,
                3 => result.report += 1,
                _ => result.wait += 1,
            }
        }
        result
    }
}

/// Privileged diagnostics for the selected actor only. Exclude speculative bids.
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
pub(in crate::play) struct Decision {
    pub turn: i32,
    pub slot: usize,
    pub gun: bool,
    pub proposed: Counts,
    pub admitted: Counts,
    pub added: Counts,
    pub removed: Counts,
    pub chosen: Intent,
}
