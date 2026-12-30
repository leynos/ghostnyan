//! In-memory DBSP evaluation of individual shots and changes to eligible orders.

use std::collections::{BTreeMap, BTreeSet};

use super::{ActionJoin, Capability, Facts, FireControl, Row, Shot, hit, impact, required};
use crate::Result;

/// A single positive event per step yields one impact or an empty output.
pub(in crate::play) struct Ballistics;

impl FireControl for Ballistics {
    fn new() -> Result<Self> { Ok(Self) }

    fn resolve(&self, event: Shot) -> Result<i32> {
        Ok(Some(event).filter(hit).as_ref().map_or(0, impact))
    }
}

/// The battle retains both input sets and the ordered output between decisions.
pub(in crate::play) struct Eligibility;

impl ActionJoin for Eligibility {
    fn new() -> Result<Self> { Ok(Self) }

    fn update(&mut self, before: &Facts, after: &Facts, active: &mut BTreeSet<Row>) -> Result<()> {
        let delta = changes(before, after);
        validate(&delta, active)?;
        apply(delta, active);
        Ok(())
    }
}

/// Validate the entire signed step before changing any materialized row.
fn validate(delta: &BTreeMap<Row, i8>, active: &BTreeSet<Row>) -> Result<()> {
    for (row, weight) in delta {
        if !matches!((weight, active.contains(row)), (1, false) | (-1, true)) {
            return Err("invalid candidate multiplicity".into());
        }
    }
    Ok(())
}

/// Apply only the previously validated insertions and retractions.
fn apply(delta: BTreeMap<Row, i8>, active: &mut BTreeSet<Row>) {
    for (row, weight) in delta {
        if weight == 1 {
            active.insert(row);
        } else {
            active.remove(&row);
        }
    }
}

/// Count a simultaneous change once by using old keys and current offers.
fn changes(before: &Facts, after: &Facts) -> BTreeMap<Row, i8> {
    let mut delta = BTreeMap::new();
    offer_changes(before, after, &mut delta);
    capability_changes(before, after, &mut delta);
    delta.retain(|_, weight| *weight != 0);
    delta
}

/// Match changed offers to the capabilities held before this step.
fn offer_changes(before: &Facts, after: &Facts, delta: &mut BTreeMap<Row, i8>) {
    for (&row, weight) in difference(&before.offers, &after.offers) {
        if before.enabled.contains(&required(&row)) {
            delta.insert(row, weight);
        }
    }
}

/// Match changed capabilities to offers present after this step.
fn capability_changes(before: &Facts, after: &Facts, delta: &mut BTreeMap<Row, i8>) {
    for (&key, weight) in difference(&before.enabled, &after.enabled) {
        for &row in offers_for(&after.offers, key) {
            *delta.entry(row).or_default() += weight;
        }
    }
}

/// Set inputs contribute at most one signed unit per distinct row.
fn difference<'a, T: Ord>(
    old: &'a BTreeSet<T>,
    new: &'a BTreeSet<T>,
) -> impl Iterator<Item = (&'a T, i8)> {
    old.difference(new)
        .map(|item| (item, -1))
        .chain(new.difference(old).map(|item| (item, 1)))
}

/// The first two fields of the ordered row form the join key.
fn offers_for(
    offers: &BTreeSet<Row>,
    (actor, capability): Capability,
) -> impl Iterator<Item = &Row> {
    let edge = |n| (actor, capability, (n, n, n), n);
    offers.range(edge(i32::MIN)..=edge(i32::MAX))
}

#[cfg(test)]
mod tests;
