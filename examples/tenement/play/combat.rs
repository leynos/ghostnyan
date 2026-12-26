//! A single-worker DBSP circuit for hit validation and armour resolution.

use dbsp::{CircuitHandle, OrdZSet, OutputHandle, RootCircuit, ZSetHandle};

use crate::Result;

/// Input fields are power, protection, penetration, chance and percentile roll.
type Shot = (i32, i32, i32, i32, i32);

pub(super) struct Ballistics {
    circuit: CircuitHandle,
    shots: ZSetHandle<Shot>,
    hits: OutputHandle<OrdZSet<i32>>,
}

impl Ballistics {
    /// Build once per battle. Each step consumes one firing event.
    pub fn new() -> Result<Self> {
        let (circuit, (shots, hits)) = RootCircuit::build(|c| {
            let (input, handle) = c.add_input_zset::<Shot>();
            let out = input
                .filter(|s| s.4 < s.3)
                .map(|s| damage(s.0, s.1, s.2))
                .output();
            Ok((handle, out))
        })?;
        Ok(Self {
            circuit,
            shots,
            hits,
        })
    }
    /// A standard hit on six armour deals 30 damage with four penetration.
    pub fn resolve(&self, event: Shot) -> Result<i32> {
        self.shots.push(event, 1);
        self.circuit.step()?;
        Ok(self
            .hits
            .consolidate()
            .iter()
            .map(|(amount, (), _)| amount)
            .next()
            .unwrap_or_default())
    }
}

/// Apply penetration before armour, e.g. 32 against 6 with 4 yields 30.
pub(super) fn damage(power: i32, armour: i32, penetration: i32) -> i32 {
    (power - (armour - penetration).max(0)).max(0)
}
