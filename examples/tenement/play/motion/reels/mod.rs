//! One mission owns its decoded performances. Reuse individual drawings across
//! bearings and repeated ticks without ever changing a combatant's grid anchor.

mod study;
use std::{collections::BTreeMap, fmt::Display, sync::OnceLock};

use image::{RgbaImage, SubImage, imageops};
use serde::Deserialize;
pub(in crate::play) use study::Study;

use super::{Accent, Clip, Frame, Point, turns};
use crate::{
    Result,
    play::{
        Game,
        cast::{Id, Person},
    },
};

/// A cropped image and the position of its ground pivot within that crop.
/// The pivot can lie below all of the visible ink on an airborne machine.
pub(in crate::play) type Drawing<'a> = (SubImage<&'a RgbaImage>, Point);

struct Source {
    picture: &'static [u8],
    register: &'static str,
}

macro_rules! reel {
    ($name:literal) => {
        Source {
            picture: include_bytes!(concat!("../../cast/art/motion/", $name, ".png")),
            register: include_str!(concat!("../../cast/art/motion/", $name, ".json")),
        }
    };
}

// The same row indexes the steady bearing and the corresponding set of actions.
const SOURCES: [Source; 12] = [
    reel!("21"),
    reel!("22"),
    reel!("23"),
    reel!("24"),
    reel!("26"),
    reel!("27"),
    reel!("29"),
    reel!("30"),
    reel!("31"),
    reel!("35b"),
    reel!("39"),
    reel!("22-shield"),
];

const STATIONS: [Source; 4] = [
    reel!("night"),
    reel!("weather"),
    reel!("tenants"),
    reel!("contact"),
];

#[derive(Deserialize)]
struct Cell(u32, u32, u32, u32, i32, i32);

impl Cell {
    /// Check the signed registration independently of the unsigned crop.
    fn inside(&self, page: &RgbaImage) -> bool {
        let Self(x, y, w, h, foot_x, foot_y) = *self;
        w > 0
            && h > 0
            && x.checked_add(w).is_some_and(|right| right <= page.width())
            && y.checked_add(h)
                .is_some_and(|bottom| bottom <= page.height())
            && foot_x.unsigned_abs() <= 512
            && foot_y.unsigned_abs() <= 512
    }
}

struct Sheet<K> {
    page: RgbaImage,
    clips: BTreeMap<K, Vec<Cell>>,
}

impl<K: Ord + Display + Deserialize<'static>> Sheet<K> {
    /// Validate all cells on first use, before any unchecked crop reaches the painter.
    fn read(art: &Source) -> Result<Self> {
        let page = image::load_from_memory(art.picture)?.into_rgba8();
        let clips: BTreeMap<K, Vec<Cell>> = serde_json::from_str(art.register)?;
        for (name, cells) in &clips {
            if cells.is_empty() || !cells.iter().all(|cell| cell.inside(&page)) {
                return Err(format!("invalid crop or ground registration in {name}").into());
            }
        }
        Ok(Self { page, clips })
    }

    /// Preserve the pivot even for two frames with identical ink and different heights.
    fn draw(&self, clip: &K, index: usize) -> Result<Drawing<'_>> {
        let &Cell(x, y, w, h, foot_x, foot_y) = self
            .clips
            .get(clip)
            .and_then(|seq| seq.get(index))
            .ok_or_else(|| format!("missing field frame {clip} {index}"))?;
        Ok((imageops::crop_imm(&self.page, x, y, w, h), (foot_x, foot_y)))
    }
}

type Page<K> = OnceLock<std::result::Result<Sheet<K>, String>>;

/// Per-operation cache. A hidden actor never forces a page to be loaded.
#[derive(Default)]
pub(in crate::play) struct Reels {
    combat: Box<[Page<&'static str>; SOURCES.len()]>,
    work: Box<[Page<usize>; STATIONS.len()]>,
}

/// Hold either the validated page or its failure until the next deployment.
fn sheet<'a, K: Ord + Display + Deserialize<'static>>(
    sources: &[Source],
    pages: &'a [Page<K>],
    row: usize,
) -> Result<&'a Sheet<K>> {
    let source = sources.get(row).ok_or("unknown cast action page")?;
    let page = pages.get(row).ok_or("missing cast cache entry")?;
    page.get_or_init(|| Sheet::read(source).map_err(|e| format!("cast page {row}: {e}")))
        .as_ref()
        .map_err(|error| error.as_str().into())
}

/// Convert the sender's twenty-tick pulse to a six-drawing gesture and a held peak.
fn report(frame: &Frame, slot: usize) -> Option<u32> {
    let (Accent::Radio(sender), at) = frame.accent? else {
        return None;
    };
    if sender != slot {
        return None;
    }
    radio_beat(at)
}

/// Lean towards the radio, hold through the call and return to neutral.
fn radio_beat(at: i32) -> Option<u32> {
    (0..20)
        .contains(&at)
        .then(|| at.min(19 - at).min(5).cast_unsigned())
}

/// Expanded flights rise north-east. On ladders the actor faces the wall both ways.
fn validate_approach(clip: Clip, bearing: u32) -> Result<()> {
    let supported = match clip {
        Clip::Rise | Clip::Rungs => bearing == 7,
        Clip::Descend => bearing == 3,
        _ => bearing < 8,
    };
    if !supported {
        return Err(format!("missing bearing {bearing} for {clip:?}").into());
    }
    Ok(())
}

struct Take {
    name: &'static str,
    index: usize,
}

impl Take {
    /// Return a single link approach or the indicated bearing's complete action.
    fn select(
        (clip, image): (Clip, u32),
        bearing: u32,
        sender: Option<u32>,
        hover: Option<u32>,
    ) -> Result<Option<Self>> {
        validate_approach(clip, bearing)?;
        let (name, row, length, tick) = match clip {
            Clip::Rest => match (sender, hover) {
                (Some(t), _) => ("radio", bearing, 6, t),
                (_, Some(t)) => ("rest", bearing, 12, t),
                _ => return Ok(None),
            },
            Clip::Pace => ("pace", bearing, clip.period(), image),
            Clip::Rise => ("rise", 0, clip.period(), image),
            Clip::Descend => ("descend", 0, clip.period(), image),
            Clip::Rungs => ("rungs", 0, clip.period(), image),
            Clip::Fire => ("fire", bearing, 8, image),
            Clip::Hurt => ("hurt", bearing, 8, image),
            Clip::Down => ("down", bearing, 11, image),
            Clip::Reach => ("reach", bearing, 6, image),
            _ => return Err(format!("unsupported field action {clip:?}").into()),
        };
        if tick >= length {
            return Err(format!("invalid {name} tick {tick}").into());
        }
        Ok(Some(Self {
            name,
            index: usize::try_from(row * length + tick)?,
        }))
    }
}

impl Game {
    /// Resolve only observed uniforms, e.g. Regular may carry a rifle or a shield.
    pub(super) fn defender_art(
        &self,
        person: &Person,
        slot: usize,
        frame: &Frame,
    ) -> Result<Drawing<'_>> {
        let pose = frame.pose(slot).ok_or("missing defender pose")?;
        let hover = if person.id == Id(35) && !self.feedback.reduced {
            Some(u32::try_from(
                self.last_tick
                    .unwrap_or_default()
                    .div_euclid(2)
                    .rem_euclid(12),
            )?)
        } else {
            None
        };
        let request = Take::select(
            (pose.clip, pose.image),
            pose.facing.index(),
            report(frame, slot),
            hover,
        )?;
        let page = self.reels.loadout(person, slot)?;
        let Some(take) = request else {
            return turns::uniform(person, slot, pose.facing);
        };
        page.draw(&take.name, take.index)
    }

    /// Ground a parked machine at each actual pad, e.g. all four feet of Bandstand.
    pub(super) fn contact_art(&self, actor: &Person) -> Result<Drawing<'_>> {
        sheet(&STATIONS, self.reels.work.as_slice(), 3)?.draw(&actor.id.0, 0)
    }

    /// Return the same frame for paint and picking, e.g. the gap beneath Lou's load.
    pub(in crate::play) fn post_art(&self, actor: &Person) -> Result<Drawing<'_>> {
        if actor.is_precast(self.battle.map.id) {
            let tick = self.last_tick.unwrap_or_default();
            let beat = if self.feedback.reduced {
                0
            } else {
                work_beat(actor.id.0, tick)
            };
            let (sprite, [x, y]) = actor.field_pose(self.battle.map.id, beat)?;
            return Ok((sprite, (x, y)));
        }
        if self.feedback.reduced {
            let [x, y] = actor.pivot;
            return Ok((actor.figure()?, (x, y)));
        }
        let beat = work_beat(actor.id.0, self.last_tick.unwrap_or_default());
        self.reels.work(actor, beat)
    }
}

impl Reels {
    /// Decode at first sight so a later interrupt can use the same page.
    fn loadout(&self, actor: &Person, slot: usize) -> Result<&Sheet<&'static str>> {
        let row = usize::try_from(turns::row(actor.id, slot)?)?;
        sheet(&SOURCES, self.combat.as_slice(), row)
    }

    /// Share the work drawing between the printed guide and the field.
    fn work(&self, actor: &Person, beat: usize) -> Result<Drawing<'_>> {
        let book = actor.id.offset()?.div_euclid(20);
        let page = sheet(&STATIONS, self.work.as_slice(), book)?;
        page.draw(&actor.id.0, beat)
    }
}

/// Stagger neighbours and vary the time to complete one twelve-drawing cycle.
const fn work_beat(id: usize, tick: usize) -> usize {
    let span = 43 + (id * 11).rem_euclid(19);
    let phase = tick.wrapping_add(id * 17).rem_euclid(span);
    (phase * 12).div_euclid(span)
}
