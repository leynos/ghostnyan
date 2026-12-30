//! Interpret Voxel Forge sections in the same coordinate system as orders.
mod shell;
mod stations;
use std::fmt::Write as _;

use super::{Board, Cells, District, EXIT, Pos, SWITCH};
use crate::{Result, scene::rectangle};

const ROWS: usize = 3 * 21;

/// Match each stair to the tread material and leave wide ceremonial flights open.
const fn flight(id: usize, floor: i32) -> (&'static str, Option<&'static str>) {
    match id {
        6 | 9 => ("a.stone", None),
        19 if floor == 0 => ("a.marble", Some("n.marble")),
        4 if floor == 0 => ("a.glass", Some("n.glass")),
        4 | 19 | 23 => ("a.stone", Some("n.brass")),
        3 | 10 | 12 => ("a.tile", Some("n.silver")),
        26 if floor == 0 => ("a.concrete", None),
        2 | 11 | 26 => ("a.concrete", Some("n.silver")),
        29 if floor == 0 => ("a.iron", Some("n.brass")),
        20 | 29 => ("a.carpet", Some("n.brass")),
        5 | 13..=17 | 24 | 27 => ("a.signal", Some("n.brass")),
        _ => ("a.iron", Some("n.silver")),
    }
}

/// Keep the next landing above a cut. A temporary lip closes a cut through a slab.
fn cutaway(stamp: &str, relative: i32) -> Option<&str> {
    match (material(stamp), relative) {
        ("p.pagodaroof" | "p.pergola", ..=-1) | ("p.skeleton" | "p.suspension", ..=-2) => {
            return None;
        }
        _ => (),
    }
    match relative {
        ..=0 => (!stamp.starts_with(':')).then(|| stamp.trim_start_matches('+')),
        1 => stamp.strip_prefix(['+', ':']),
        _ => None,
    }
}

/// Compare materials independently of mirroring, landing cuts and footprint.
fn material(key: &str) -> &str {
    key.split_once('@')
        .map_or(key, |(name, _)| name)
        .trim_start_matches(['+', '-'])
}

/// Hold the markers that can only be resolved once the grid is complete.
#[derive(Default)]
struct Markers {
    posts: std::collections::BTreeMap<u8, Pos>,
    shafts: Cells,
    rises: Vec<(Pos, u8)>,
}

impl Markers {
    /// Reject repeated numbers before one unit can displace another.
    fn record(&mut self, p: Pos, key: u8) -> Result<()> {
        match key {
            b'1'..=b'6' => {
                if self.posts.insert(key, p).is_some() {
                    return Err("duplicate post".into());
                }
            }
            b'^' => {
                self.shafts.insert(p);
            }
            b'S' | b'H' => self.rises.push((p, key)),
            _ => (),
        }
        Ok(())
    }
}

impl District {
    /// Load the expanded operation, e.g. the first registry is on the roof.
    pub(in crate::play) fn tower(id: usize, seed: u32) -> Result<Self> {
        let mut map = Self::generate(id, seed)?;
        map.expanded = true;
        map.extra = 0;
        map.board = Board::default();
        map.stamps.clear();
        map.cache = Pos(4, -7, 2);
        let index = id.checked_sub(1).ok_or("missing stage")?;
        let section = crate::play::embedded::sections()
            .nth(index)
            .ok_or("missing sections")?;
        map.sculpt(section)?;
        map.stamp("d.ice", SWITCH);
        map.stamp("d.warm", EXIT);
        map.stamp("d.warm", map.cache);
        map.validate()?;
        Ok(map)
    }

    /// Read occupancy before adding links, which require both ends to be present.
    fn sculpt(&mut self, section: &'static str) -> Result<()> {
        let mut lines = section.lines();
        self.load_grid(&mut lines)?;
        let mut shell = shell::Shell::default();
        for line in lines {
            let (key, rect @ [x, y, z, width, height]) = rectangle(line)?;
            shell.record(&mut self.board, key, rect)?;
            if key == "@room" {
                continue;
            }
            let piece = if key == "service" {
                self.service(Pos(x, y, z))?
            } else {
                key
            };
            self.stamps.push((piece, Pos(x, y, z), width, height));
        }
        self.assign(&shell)?;
        shell.validate(&self.board)
    }

    /// Accept a link only when its entire run has reserved space and headroom.
    fn load_grid(&mut self, lines: &mut std::str::Lines<'_>) -> Result<()> {
        let mut markers = Markers::default();
        for row in 0..ROWS {
            let n = i32::try_from(row)?;
            let line = lines.next().ok_or("missing voxel row")?;
            if line.len() != 29 {
                return Err("wrong voxel row length".into());
            }
            for (column, key) in line.bytes().enumerate() {
                let p = Pos(
                    i32::try_from(column)? - 14,
                    n.rem_euclid(21) - 10,
                    n.div_euclid(21),
                );
                self.tile(p, key)?;
                markers.record(p, key)?;
            }
        }
        let Markers {
            posts,
            mut shafts,
            rises,
        } = markers;
        let [onyx, silver, copper, indigo, guard, shield]: [Pos; 6] = posts
            .into_values()
            .collect::<Vec<_>>()
            .try_into()
            .map_err(|_| "missing deployment")?;
        self.crew = [onyx, silver, copper, indigo];
        self.watch = [guard, shield];
        for (p, key) in rises {
            self.rise(p, key, &mut shafts)?;
        }
        if !shafts.is_empty() || self.board.links.len() != 8 {
            return Err("unmatched shafts or landings".into());
        }
        Ok(())
    }

    fn service(&self, Pos(x, y, z): Pos) -> Result<&'static str> {
        let utility = ["genbox", "ducts", "caged", "vents"];
        let slot = usize::try_from((x + 3 * y + z).rem_euclid(4))?;
        let variant = usize::try_from(self.seed)?.wrapping_add(self.id + slot);
        utility
            .get(variant.rem_euclid(utility.len()))
            .copied()
            .ok_or_else(|| "service cabinet".into())
    }

    fn tile(&mut self, p: Pos, key: u8) -> Result<()> {
        match key {
            b'1'..=b'6' if invalid_ground_post(p) => {
                return Err("expected an unoccupied ground post".into());
            }
            b'.' | b'H' | b'S' | b'1'..=b'6' => {
                self.board.floor.insert(p);
            }
            b'#' | b'^' => {
                self.board.cover.insert(p);
            }
            b'-' => (),
            _ => return Err("unknown voxel material".into()),
        }
        Ok(())
    }

    fn rise(&mut self, p: Pos, key: u8, shafts: &mut Cells) -> Result<()> {
        let Pos(x, y, z) = p;
        let stairs = key == b'S';
        let top = Pos(x, y - if stairs { 5 } else { 1 }, z + 1);
        self.reserve_shaft(p, top, shafts)?;
        let kind = if stairs {
            super::LinkKind::Stairs
        } else {
            super::LinkKind::Ladder
        };
        self.board.link(p, top, kind)?;
        self.paint_flight(p, top, stairs);
        Ok(())
    }

    /// Check headroom and consume each intermediate shaft cell once.
    fn reserve_shaft(&self, p: Pos, top: Pos, shafts: &mut Cells) -> Result<()> {
        let Pos(x, y, z) = p;
        for row in top.1 + 1..=y {
            let ceiling = Pos(x, row, z + 1);
            let blocked =
                self.board.floor.contains(&ceiling) || self.board.cover.contains(&ceiling);
            let open_run = row == y || shafts.remove(&Pos(x, row, z));
            if blocked || !open_run {
                return Err(format!("obstructed shaft above {p:?}").into());
            }
        }
        Ok(())
    }

    /// Register both landings and the hardware between them.
    fn paint_flight(&mut self, p: Pos, top: Pos, stairs: bool) {
        let Pos(x, y, z) = p;
        if stairs {
            let (tread, handrail) = flight(self.id, p.2);
            self.stamp(tread, Pos(x, y - 1, z));
            if let Some(rail) = handrail {
                self.stamp(rail, Pos(x, y - 1, z));
            }
        } else {
            self.stamp("t.ladder", p);
        }
        self.stamp("t.cap", Pos(top.0, top.1, z));
        self.stamp("d.warm", p);
        self.stamp("d.ice", top);
    }

    /// Isolate one storey, e.g. a roof inspection hides street actors and props.
    pub(in crate::play) fn slice(&self, origin: Pos) -> Result<String> {
        let weather = match self.id {
            1 | 8 | 9 | 14 | 15 | 17 | 21..=26 | 28 => " exposed",
            _ => " dry",
        };
        let mut text = format!(
            "@district{weather}\n@night 0 0 0\n@origin {} {} 0\n",
            origin.0, origin.1
        );
        for &(key, Pos(x, y, z), width, height) in &self.stamps {
            if let Some(name) = cutaway(key, z - origin.2) {
                writeln!(
                    text,
                    "{name} {} {} {} {width} {height}",
                    x - origin.0,
                    y - origin.1,
                    z - origin.2
                )?;
            }
        }
        Ok(text)
    }
}

/// Markers reserve the street and the occupied objective squares.
fn invalid_ground_post(p: Pos) -> bool {
    p.2 != 0 || [EXIT, SWITCH].contains(&p) || super::RESIDENTS.contains(&p)
}

#[cfg(test)]
mod tests;
