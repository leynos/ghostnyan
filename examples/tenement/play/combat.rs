//! Single-event DBSP filter and projection for shot resolution.

use crate::Result;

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

/// Apply penetration before armour, e.g. 32 against 6 with 4 yields 30.
pub(super) fn damage(power: i32, armour: i32, penetration: i32) -> i32 {
    (power - (armour - penetration).max(0)).max(0)
}
