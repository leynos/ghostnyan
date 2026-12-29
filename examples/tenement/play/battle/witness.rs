//! Opt-in player observations at accepted changes, independent of the replay tape.

use super::{Aim, Battle, Notice, Pos, Unit, Weapon};

/// The squad's view of deployment slots and scenario objects at one instant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::play) struct Sight {
    pub units: [Option<Unit>; 7],
    pub stations: u8,
    pub residents: [Option<Pos>; 2],
    pub cache: Option<Pos>,
    pub smoke: Option<Pos>,
    pub offline: bool,
    pub selected: usize,
    pub turn: i32,
}

impl Sight {
    /// Look up a visible slot, e.g. an unseen guard returns None.
    pub fn unit(&self, slot: usize) -> Option<Unit> { self.units.get(slot).copied().flatten() }

    /// Retain deployment order, e.g. the loader is always slot six.
    pub fn cast(&self) -> impl Iterator<Item = (usize, Unit)> + '_ {
        self.units
            .iter()
            .enumerate()
            .filter_map(|(i, u)| u.map(|v| (i, v)))
    }
}

/// A shot exposes neither an unseen muzzle nor a hidden target or roll.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::play) struct Exchange {
    pub origin: Option<(usize, Weapon)>,
    pub hit: Option<(usize, Aim, i32)>,
}

/// A crossing of the visibility boundary contains only its visible endpoint.
#[derive(Debug)]
pub(in crate::play) enum Action {
    Walk(usize, Vec<Pos>),
    Route(usize, Vec<Pos>, Vec<Sight>),
    Contact(usize, bool),
    Attack(Exchange),
    Handle(usize, Notice),
    Report(usize),
}

/// Keep simultaneous outcomes ordered, e.g. a step precedes its interrupt.
#[derive(Debug)]
pub(in crate::play) struct Event {
    pub sight: Sight,
    pub action: Action,
}

impl Battle {
    /// Read public objects and visible units, e.g. before an observed step.
    pub fn sight(&self) -> Sight {
        let mut units = [None; 7];
        for (slot, unit) in self.observed() {
            if let Some(value) = units.get_mut(slot) {
                *value = Some(unit);
            }
        }
        let cargo = units.iter().flatten().any(|u| u.cargo);
        let mut residents = self.rescues.iter().copied();
        Sight {
            stations: self.station_mask(),
            units,
            residents: std::array::from_fn(|_| residents.next()),
            cache: (!cargo).then_some(self.map.cache),
            smoke: self.smoke,
            offline: self.offline,
            selected: self.selected,
            turn: self.turn,
        }
    }

    /// The roster holds at most six appearances. Capture sight once, before a replay
    /// can advance the squad past an opening or smoke can disperse.
    fn station_mask(&self) -> u8 {
        self.map
            .cast
            .stations()
            .enumerate()
            .fold(0, |mask, (n, place)| {
                let observed = place.cells().any(|p| self.in_view(p));
                mask | (u8::from(observed) << n)
            })
    }

    /// Watch one order. For example, a UI can bracket a whole opposing phase.
    pub fn watch(&mut self) { self.observations = Some(Vec::new()); }

    /// Stop watching and transfer events, e.g. for local playback after a move.
    pub fn take_events(&mut self) -> Vec<Event> { self.observations.take().unwrap_or_default() }

    /// Search and replay never request a player observation.
    pub(super) fn observing(&self) -> Option<Sight> {
        self.observations.as_ref().map(|_| self.sight())
    }

    /// Only observed actions belong in this feed.
    fn publish(&mut self, sight: &Sight, action: Action) {
        if let Some(out) = self.observations.as_mut() {
            out.push(Event {
                sight: *sight,
                action,
            });
        }
    }

    /// Preserve every accepted arrival observation for route playback.
    pub(super) fn travelled(&mut self, slot: usize, path: &[Pos], sights: Option<Vec<Sight>>) {
        if let Some(history) = sights
            && let Some(&first) = history.first()
        {
            self.publish(&first, Action::Route(slot, path.to_vec(), history));
        }
    }

    /// Mask each endpoint independently, including movement into smoke.
    pub(super) fn crossing(&mut self, slot: usize, start: Option<&Sight>) {
        let Some(before) = start else { return };
        let after = self.sight();
        match (before.unit(slot), after.unit(slot)) {
            (Some(from), Some(to)) => {
                self.publish(before, Action::Walk(slot, vec![from.pos, to.pos]));
            }
            (Some(_), None) => self.publish(before, Action::Contact(slot, false)),
            (None, Some(_)) => self.publish(&after, Action::Contact(slot, true)),
            (None, None) => {}
        }
    }

    /// Record a performed task, e.g. opening the circuit or reloading.
    pub(super) fn handling(&mut self, before: Option<&Sight>, event: Notice) {
        if let Some(sight) = before
            && matches!(
                event,
                Notice::Use(_)
                    | Notice::Turned(_)
                    | Notice::Door(_)
                    | Notice::Offline
                    | Notice::Pickup
                    | Notice::Rescue
            )
        {
            self.publish(sight, Action::Handle(sight.selected, event));
        }
    }

    /// A visible sender gives no information about the radio recipient.
    pub(super) fn reporting(&mut self, slot: usize) {
        if let Some(sight) = self.observing()
            && sight.unit(slot).is_some()
        {
            self.publish(&sight, Action::Report(slot));
        }
    }

    /// Sample before damage removes a defender or the last friendly observer.
    pub(super) fn firing(&mut self, slots: (usize, usize), aim: Aim, damage: i32) {
        let Some(sight) = self.observing() else {
            return;
        };
        let (source, target) = slots;
        let weapon = if self.defender.is_some() {
            Weapon::Standard
        } else {
            self.output
        };
        let origin = sight.unit(source).map(|_| (source, weapon));
        let hit = sight.unit(target).map(|_| (target, aim, damage));
        if origin.is_some() || hit.is_some() {
            self.publish(&sight, Action::Attack(Exchange { origin, hit }));
        }
    }
}
