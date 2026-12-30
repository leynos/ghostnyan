//! Inspect field actions at their actual scale, independent of a battle or save.

use super::{Clip, Drawing, Reels, Result, Take, work_beat};
use crate::play::cast::{self, Deployment, Person};

/// A controlled loop or a series of stills. Neither can submit an order.
enum Clock {
    Running(u32),
    Manual(usize),
}

/// One preview owns at most one decoded uniform or book. Selecting another
/// identity releases the previous page even when the full guide stays open.
pub(in crate::play) struct Study {
    actor: &'static Person,
    slot: Option<usize>,
    mission: Option<usize>,
    clock: Clock,
    reels: Reels,
}

impl Study {
    /// Use the selected mission's actual duty. Outside a briefing, use the
    /// first appearance so Regular demonstrates the shield from No Hot Water.
    pub(in crate::play) fn open(
        actor: &'static Person,
        mission: Option<usize>,
        reduced: bool,
    ) -> Result<Self> {
        let first = cast::roster()?.appearances(actor.id).next();
        let deployment = Deployment::at(mission.or(first).ok_or("missing performance")?)?;
        let job = deployment
            .parts()
            .iter()
            .find(|p| p.actor.id == actor.id)
            .ok_or("guide entry absent from selected mission")?;
        Ok(Self {
            actor,
            slot: job.duty.slot(),
            mission,
            clock: if reduced {
                Clock::Manual(0)
            } else {
                Clock::Running(0)
            },
            reels: Reels::default(),
        })
    }

    /// Identify the cached figure, e.g. after paging to a different book.
    pub(in crate::play) fn shows(&self, person: &Person) -> bool { self.actor.id == person.id }

    /// A single manual sample, e.g. a radio gesture, cannot wake the window loop.
    pub(in crate::play) const fn playing(&self) -> bool { matches!(self.clock, Clock::Running(_)) }

    /// Advance just once per presentation tick, e.g. leaving a manual pose alone.
    pub(in crate::play) const fn advance(&mut self) {
        if let Clock::Running(tick) = &mut self.clock {
            *tick = tick.wrapping_add(1);
        }
    }

    /// Clicking again steps to the next still or stops a running sample.
    /// Returning None restores the unaltered printed figure.
    pub(in crate::play) fn next(self) -> Option<Self> {
        let Clock::Manual(index) = self.clock else {
            return None;
        };
        (index < 11).then(|| Self {
            clock: Clock::Manual(index + 1),
            ..self
        })
    }

    /// Draw one demonstration, e.g. the same twenty-two grips used on a ladder.
    pub(in crate::play) fn draw(&self) -> Result<(&'static str, Drawing<'_>)> {
        let Some(slot) = self.slot else {
            let image = match self.clock {
                Clock::Manual(i) => i,
                Clock::Running(t) => work_beat(self.actor.id.0, usize::try_from(t)?),
            };
            if let Some(id) = self.mission.filter(|&id| self.actor.is_precast(id)) {
                let (sprite, [x, y]) = self.actor.field_pose(id, image)?;
                return Ok(("ON SITE", (sprite, (x, y))));
            }
            return Ok(("ON SITE", self.reels.work(self.actor, image)?));
        };
        let tick = match self.clock {
            Clock::Manual(i) => *STILLS.get(i).ok_or("missing still")?,
            Clock::Running(t) => t.rem_euclid(LENGTH),
        };
        let (label, take) = action(tick)?;
        let page = self.reels.loadout(self.actor, slot)?;
        Ok((label, page.draw(&take.name, take.index)?))
    }
}

// Sample two walking bearings and each distinct discipline before returning to
// the first. The two end poses of a terminal action need a longer hold.
const LENGTH: u32 = 284;
const STILLS: [u32; 12] = [2, 43, 70, 91, 109, 128, 154, 185, 202, 221, 236, 264];

/// Inspect the same poses as playback at the normal tick rate. The ground
/// diamond stays still so boots, weapons and clearances can be compared.
fn action(tick: u32) -> Result<(&'static str, Take)> {
    let (name, clip, bearing, image) = match tick {
        0..32 => ("PACE", Clip::Pace, 3, tick.rem_euclid(16)),
        32..64 => ("PACE", Clip::Pace, 7, tick.rem_euclid(16)),
        64..100 => ("ASCEND", Clip::Rise, 7, (tick - 64).rem_euclid(18)),
        100..144 => ("LADDER", Clip::Rungs, 7, (tick - 100).rem_euclid(22)),
        144..180 => ("DESCEND", Clip::Descend, 3, (tick - 144).rem_euclid(18)),
        180..192 => ("REACH", Clip::Reach, 3, (tick - 180).min(191 - tick)),
        192..212 => ("RADIO", Clip::Rest, 3, 0),
        212..228 => ("RECOIL", Clip::Fire, 3, (tick - 212).div_euclid(2)),
        228..244 => ("HIT", Clip::Hurt, 3, (tick - 228).div_euclid(2)),
        _ => ("DOWN", Clip::Down, 3, (tick - 244).div_euclid(2).min(10)),
    };
    let radio = super::radio_beat(i32::try_from(tick)? - 192);
    let take = Take::select((clip, image), bearing, radio, None)?.ok_or("missing demonstration")?;
    Ok((name, take))
}

#[cfg(test)]
mod tests;
