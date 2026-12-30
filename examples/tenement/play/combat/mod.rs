//! In-memory DBSP operations for shots and equipment-dependent proposals.

mod eligibility;

use std::collections::BTreeSet;

pub(super) use eligibility::Eligibility;

use crate::Result;

/// Apply penetration before armour, e.g. 32 against 6 with 4 yields 30.
pub(super) fn damage(power: i32, armour: i32, penetration: i32) -> i32 {
    (power - (armour - penetration).max(0)).max(0)
}

/// Input fields are power, protection, penetration, chance and percentile roll.
type Shot = (i32, i32, i32, i32, i32);

/// A battle supplies its own roll and commits the result before its next shot.
pub(super) trait FireControl: Sized {
    /// Open one evaluator when the units deploy.
    fn new() -> Result<Self>;

    /// Resolve one shot. For example, a roll of 70 misses at 70 percent.
    fn resolve(&self, event: Shot) -> Result<i32>;
}

/// One positive input row per tick means the output is empty or a single hit.
pub(super) struct Ballistics;

impl FireControl for Ballistics {
    fn new() -> Result<Self> { Ok(Self) }

    fn resolve(&self, (power, armour, penetration, chance, roll): Shot) -> Result<i32> {
        Ok(if roll < chance {
            damage(power, armour, penetration)
        } else {
            0
        })
    }
}

/// A proposal carries the actor, required capability, action payload and score.
pub(super) type Row = (usize, u8, (i32, i32, i32), i32);
pub(super) type Capability = (usize, u8);

/// A working rifle on one defender cannot authorize another defender's shot.
const fn required(row: &Row) -> Capability { (row.0, row.1) }

/// The inputs for one arbitration, including the unchanged slots.
#[derive(Default)]
pub(super) struct Facts {
    pub enabled: BTreeSet<Capability>,
    pub offers: BTreeSet<Row>,
}

/// Admit exactly those proposals the acting unit's equipment permits.
pub(super) trait ActionJoin: Sized {
    /// Start from the empty set at deployment.
    fn new() -> Result<Self>;

    /// Advance from the last inputs to the next, updating the caller's set.
    /// For example, losing a rifle retracts that unit's shooting offers.
    fn update(&mut self, before: &Facts, after: &Facts, active: &mut BTreeSet<Row>) -> Result<()>;
}
