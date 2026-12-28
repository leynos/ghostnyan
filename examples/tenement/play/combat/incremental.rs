//! Single-worker DBSP evaluation of shots and available defender actions.

use std::collections::BTreeSet;

use dbsp::{CircuitHandle, OrdZSet, OutputHandle, RootCircuit, ZSetHandle};

use super::{ActionJoin, Capability, Facts, FireControl, Row, Shot, hit, impact, required};
use crate::Result;

pub(in crate::play) struct Ballistics {
    circuit: CircuitHandle,
    shots: ZSetHandle<Shot>,
    hits: OutputHandle<OrdZSet<i32>>,
}

impl FireControl for Ballistics {
    fn new() -> Result<Self> {
        let (circuit, (shots, hits)) = RootCircuit::build(|c| {
            let (input, handle) = c.add_input_zset::<Shot>();
            let out = input.filter(hit).map(impact).output();
            Ok((handle, out))
        })?;
        Ok(Self {
            circuit,
            shots,
            hits,
        })
    }
    fn resolve(&self, event: Shot) -> Result<i32> {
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

/// The incremental join retains facts until the next change in equipment or sight.
pub(in crate::play) struct Eligibility {
    circuit: CircuitHandle,
    skills: ZSetHandle<Capability>,
    offers: ZSetHandle<Row>,
    output: OutputHandle<OrdZSet<Row>>,
}

impl ActionJoin for Eligibility {
    fn new() -> Result<Self> {
        let (circuit, (skills, offers, output)) = RootCircuit::build(|c| {
            let (abilities, skills) = c.add_input_zset::<Capability>();
            let (proposals, offers) = c.add_input_zset::<Row>();
            let eligible = abilities.map_index(|&key| (key, ()));
            let output = proposals
                .map_index(|&row| (required(&row), row))
                .join(&eligible, |_, row, ()| *row)
                .output();
            Ok((skills, offers, output))
        })?;
        Ok(Self {
            circuit,
            skills,
            offers,
            output,
        })
    }

    fn update(&mut self, before: &Facts, after: &Facts, active: &mut BTreeSet<Row>) -> Result<()> {
        for &old in before.enabled.difference(&after.enabled) {
            self.skills.push(old, -1);
        }
        for &new in after.enabled.difference(&before.enabled) {
            self.skills.push(new, 1);
        }
        for &old in before.offers.difference(&after.offers) {
            self.offers.push(old, -1);
        }
        for &new in after.offers.difference(&before.offers) {
            self.offers.push(new, 1);
        }
        self.circuit.step()?;
        for (row, (), weight) in self.output.consolidate().iter() {
            match weight {
                1 => {
                    active.insert(row);
                }
                -1 => {
                    active.remove(&row);
                }
                _ => return Err("invalid candidate multiplicity".into()),
            }
        }
        Ok(())
    }
}
