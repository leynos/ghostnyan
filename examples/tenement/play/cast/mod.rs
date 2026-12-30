//! Fixed field guide identities, ground contacts and mission assignments.
//! Images and indexes are embedded so opening a save never needs the source books.

mod appearance;
mod deployment;
pub(super) use deployment::{Deployment, Duty, Placement};
#[cfg(test)]
mod field_tests;
#[cfg(test)]
mod framing;
mod plates;
#[cfg(test)]
mod tests;

use std::sync::LazyLock;

use image::{RgbaImage, SubImage, imageops};
pub(super) use plates::Portraits;
use serde::Deserialize;

use crate::{Result, profile::STAGES};

/// A field guide number persists across appearances, e.g. Pip is 60 in every operation.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub(super) struct Id(pub usize);

impl Id {
    /// Return the zero-based position for layout, e.g. Desmond starts sheet five at 40.
    pub(super) fn offset(self) -> Result<usize> {
        self.0
            .checked_sub(1)
            .ok_or_else(|| "cast numbers start at one".into())
    }
}

/// Affiliation in the books, independent of an appearance's job in a battle.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
pub(super) enum Side {
    Ally,
    Enemy,
    Neutral,
}

/// A guide entry owns a single footprint even when drawn in different poses.
#[derive(Debug, Deserialize)]
pub(super) struct Person {
    #[serde(rename = "i")]
    pub id: Id,
    pub name: String,
    pub side: Side,
    pub meta: String,
    pub look: String,
    pub line: String,
    pub span: [u8; 2],
    pub pivot: [i32; 2],
    frame: [u32; 4],
}

impl Person {
    /// Lou's extended berth is the only four-column site on the current boards.
    fn fits_berth(&self) -> bool {
        match self.id {
            Id(19) => self.span == [4, 3],
            _ => self.span.iter().all(|n| (1..=3).contains(n)),
        }
    }

    /// Cut the real playing piece, e.g. Bandstand retains the full aerial and all four legs.
    pub fn figure(&self) -> Result<SubImage<&'static RgbaImage>> {
        let [x, y, w, h] = self.frame;
        let image = plates::field()?;
        if w == 0 || w > image.width() {
            return Err(format!("bad cast frame for {}", self.name).into());
        }
        if h == 0 || h > image.height() {
            return Err(format!("bad cast frame for {}", self.name).into());
        }
        if x > image.width() - w || y > image.height() - h {
            return Err(format!("bad cast frame for {}", self.name).into());
        }
        Ok(imageops::crop_imm(image, x, y, w, h))
    }
}

#[derive(Deserialize)]
pub(super) struct Roster {
    pub people: Vec<Person>,
    stages: Vec<Vec<Id>>,
}

impl Roster {
    /// Resolve an authored number, e.g. 41 is Desmond irrespective of deployment slot.
    pub fn person(&self, id: Id) -> Result<&Person> {
        self.people
            .get(id.offset()?)
            .filter(|actor| actor.id == id)
            .ok_or_else(|| format!("unregistered cast number {}", id.0).into())
    }

    /// Preserve the printed order, e.g. No Hot Water starts with both detained residents.
    pub fn stage(&self, id: usize) -> Result<&[Id]> {
        let offset = id.checked_sub(1).ok_or("operation numbers start at one")?;
        self.stages
            .get(offset)
            .map(Vec::as_slice)
            .ok_or_else(|| format!("missing cast for operation {id}").into())
    }

    /// Link recurrent characters without revealing their current square or state.
    pub fn appearances(&self, id: Id) -> impl Iterator<Item = usize> + '_ {
        self.stages
            .iter()
            .enumerate()
            .filter_map(move |(i, list)| list.contains(&id).then_some(i + 1))
    }

    /// Validate every join once before exposing a slice to either consumer.
    fn checked(json: &str) -> Result<Self> {
        let list: Self = serde_json::from_str(json)?;
        if list.people.len() != 60 || list.stages.len() != STAGES {
            return Err("incomplete field guide".into());
        }
        for (offset, actor) in list.people.iter().enumerate() {
            list.check_actor(offset, actor)?;
        }
        for group in &list.stages {
            list.check_group(group)?;
        }
        if list.stages.iter().map(Vec::len).sum::<usize>() != 107 {
            return Err("incomplete mission assignments".into());
        }
        Ok(list)
    }

    /// Reject an invalid number, support rectangle or unassigned identity.
    fn check_actor(&self, offset: usize, actor: &Person) -> Result<()> {
        let invalid = || format!("invalid field guide entry {}", actor.name);
        if actor.id.0 != offset + 1 {
            return Err(invalid().into());
        }
        if !actor.fits_berth() {
            return Err(invalid().into());
        }
        if self.appearances(actor.id).next().is_none() {
            return Err(invalid().into());
        }
        Ok(())
    }

    /// Reject an unknown or repeated number even if the book contains that many entries.
    fn check_group(&self, group: &[Id]) -> Result<()> {
        if group.is_empty() || group.len() > 6 {
            return Err("invalid mission cast length".into());
        }
        for (index, id) in group.iter().enumerate() {
            self.person(*id)?;
            if group.iter().take(index).any(|prior| prior == id) {
                return Err(format!("duplicate cast identity {}", id.0).into());
            }
        }
        Ok(())
    }
}

/// Share the validated guide, e.g. browsing two missions parses its text once.
pub(super) fn roster() -> Result<&'static Roster> {
    static BOOK: LazyLock<std::result::Result<Roster, String>> = LazyLock::new(|| {
        Roster::checked(include_str!("art/guide.json")).map_err(|error| error.to_string())
    });
    BOOK.as_ref().map_err(|error| error.as_str().into())
}
