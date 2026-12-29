//! Seeded campaign layouts. Render stamps and navigation share one placement pass.
#[cfg(test)]
mod landmarks;
mod towers;

use std::fmt::Write;

use super::{
    board::{Board, Cells, Pos},
    cast::Deployment,
};
use crate::Result;

pub(super) const EXIT: Pos = Pos(-3, 5, 0);
pub(super) const CREW: [Pos; 4] = [Pos(-2, 4, 0), Pos(0, 5, 0), Pos(1, 4, 0), Pos(4, 5, 0)];
pub(super) const SWITCH: Pos = Pos(0, 1, 0);
pub(super) const RESIDENTS: [Pos; 2] = [Pos(-5, 2, 0), Pos(-2, -2, 0)];

pub(super) struct District {
    pub id: usize,
    pub expanded: bool,
    pub crew: [Pos; 4],
    watch: [Pos; 2],
    pub seed: u32,
    pub name: &'static str,
    pub area: &'static str,
    pub item: &'static str,
    pub board: Board,
    pub cast: Deployment,
    pub cache: Pos,
    pub extra: i32,
    stamps: Vec<(&'static str, Pos, i32, i32)>,
}

/// The venue is shared by the briefing, mission select and map compiler.
pub(super) struct Venue {
    pub name: &'static str,
    pub area: &'static str,
    pub item: &'static str,
    art: &'static str,
}

/// Read the same row for the briefing and the board, e.g. 2 gives Wash Day.
pub(super) fn venue(id: usize) -> Result<Venue> {
    let line = include_str!("../venues")
        .lines()
        .nth(id.checked_sub(1).ok_or("mission starts at 1")?)
        .ok_or("mission outside 1..29")?;
    let [name, area, item, art] = line
        .split('|')
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| "broken mission")?;
    Ok(Venue {
        name,
        area,
        item,
        art,
    })
}

impl District {
    /// Generate an operation. Seed zero keeps the first wing compact.
    pub fn generate(id: usize, seed: u32) -> Result<Self> {
        let Venue {
            name,
            area,
            item,
            art,
        } = venue(id)?;
        let [floor, wall, window, hero, side, small, light] = art
            .split_whitespace()
            .collect::<Vec<_>>()
            .try_into()
            .map_err(|_| "broken art list")?;
        let extra = i32::try_from(seed.rem_euclid(3))? * 6;
        let mut plan = Self {
            id,
            expanded: false,
            crew: CREW,
            watch: [Pos(-1, -2, 0), Pos(4, 2, 0)],
            seed,
            name,
            area,
            item,
            board: Board::default(),
            cast: Deployment::default(),
            extra,
            cache: Pos(4 + extra, -2, 1),
            stamps: Vec::new(),
        };
        plan.shell(floor, wall, window);
        plan.gallery()?;
        plan.furnish([hero, side, small, light]);
        plan.script()?;
        plan.validate()?;
        Ok(plan)
    }

    /// Emit a camera-relative district for the existing painter.
    pub fn map(&self, pan: i32) -> Result<String> { self.layout(pan, 0) }

    /// Translate both axes for export, e.g. (-8, -4) leaves space for rooftops.
    pub(super) fn layout(&self, pan: i32, row: i32) -> Result<String> {
        let mut text = String::from("@district\n");
        for (name, Pos(x, y, z), w, h) in &self.stamps {
            writeln!(text, "{name} {} {} {z} {w} {h}", x - pan, y - row)?;
        }
        Ok(text)
    }

    /// Export a `VoxelForge` `place_many` array with the vertical axis mapped to Y.
    pub fn voxels(&self) -> String {
        let blocks = self
            .board
            .floor
            .iter()
            .map(|p| (p, "#377f82"))
            .chain(self.board.cover.iter().map(|p| (p, "#e34529")))
            .map(|(p, c)| format!("[{},{},{},\"{c}\"]", p.0, p.2 * 4, p.1))
            .collect::<Vec<_>>();
        format!("[{}]", blocks.join(","))
    }

    fn stamp(&mut self, key: &'static str, p: Pos) { self.stamps.push((key, p, 1, 1)); }

    fn block(&mut self, key: &'static str, p: Pos) {
        self.stamp(key, p);
        self.board.floor.remove(&p);
        self.board.cover.insert(p);
    }

    /// Surround the arena with repeating elevations and leave the front open.
    fn shell(&mut self, floor: &'static str, wall: &'static str, window: &'static str) {
        self.stamps
            .push(("asphalt", Pos(-16, -16, 0), 34 + self.extra, 34));
        self.stamps
            .push((floor, Pos(-6, -6, 0), 13 + self.extra, 13));
        for x in -5..=5 + self.extra {
            for y in -4..=5 {
                self.board.floor.insert(Pos(x, y, 0));
            }
        }
        for x in (-6..=10 + self.extra).step_by(2) {
            self.stamp(
                if x.rem_euclid(4) == 0 { wall } else { window },
                Pos(x, -5, 0),
            );
        }
        for y in (-5..=9).step_by(2) {
            let key = match wall {
                "ward" => "-ward",
                "glass" => "-glass",
                "brick" => "-brick",
                "plaster" => "-plaster",
                _ => "-bay",
            };
            self.stamp(if y == 3 { "-door" } else { key }, Pos(-6, y, 0));
        }
        for x in -5..=5 + self.extra {
            self.stamp("lip", Pos(x, 7, 0));
        }
    }

    /// Put stairs and ladder in separate open bays. No walkable floor underneath.
    fn gallery(&mut self) -> Result<()> {
        let s = self.extra;
        let offset = i32::from(self.id.rem_euclid(3) == 1);
        let stair = 2 + s + i32::from(self.id.is_multiple_of(3));
        let edge = offset - 1;
        for x in 1 + s..=5 + s {
            for y in -4..edge {
                self.board.floor.remove(&Pos(x, y, 0));
                self.board.cover.insert(Pos(x, y, 0));
            }
            for y in edge - 2..edge {
                self.board.floor.insert(Pos(x, y, 1));
            }
            if x != stair && x != 5 + s {
                self.stamp("rail", Pos(x, edge, 1));
            }
        }
        self.cache = Pos(4 + s, edge - 1, 1);
        self.stamps.push(("deck", Pos(1 + s, edge - 2, 1), 5, 2));
        self.stamps.push(("-rail", Pos(1 + s, edge - 2, 1), 1, 2));
        self.stamps.push(("-rail", Pos(6 + s, edge - 2, 1), 1, 2));
        for y in edge..edge + 4 {
            self.board.floor.remove(&Pos(stair, y, 0));
            self.board.cover.insert(Pos(stair, y, 0));
        }
        let foot = Pos(stair, edge + 3, 0);
        self.stamp("stairs", foot);
        self.stamp("banister", foot);
        self.stamp("ladder", Pos(5 + s, edge, 0));
        self.board
            .link(Pos(stair, edge + 4, 0), Pos(stair, edge - 1, 1))?;
        self.board
            .link(Pos(5 + s, edge, 0), Pos(5 + s, edge - 1, 1))
    }

    /// Apply authored changes after seeding. Refuse conflicts with protected cells.
    fn script(&mut self) -> Result<()> {
        let row = include_str!("../dressing")
            .lines()
            .filter(|s| !s.starts_with('#'))
            .nth(self.id - 1)
            .ok_or("missing edits")?;
        let mut tokens = row.split_whitespace();
        if tokens.next().ok_or("missing id")?.parse::<usize>()? != self.id {
            return Err("unmatched edits".into());
        }
        for edit in tokens {
            let mut parts = edit.split(':');
            let name = parts.next().ok_or("missing asset")?;
            let mut x = parts.next().ok_or("missing x")?.parse::<i32>()?;
            let y = parts.next().ok_or("missing y")?.parse::<i32>()?;
            let width = parts.next().map_or(Ok(1), str::parse)?;
            let height = parts.next().map_or(Ok(1), str::parse)?;
            if x >= 4 {
                x += self.extra;
            }
            let p = Pos(x, y, 0);
            if let Some(key) = name.strip_prefix('!') {
                self.reserve(key, p)?;
            } else {
                self.stamps.push((name, p, width, height));
            }
        }
        Ok(())
    }

    fn reserve(&mut self, key: &'static str, p: Pos) -> Result<()> {
        if !self.board.floor.contains(&p) || self.board.links.contains_key(&p) || CREW.contains(&p)
        {
            return Err(format!("blocked edit {key} at {p:?}").into());
        }
        self.block(key, p);
        Ok(())
    }

    /// Keep each landmark's footprint clear and vary only secondary cover.
    fn furnish(&mut self, [hero, side, small, light]: [&'static str; 4]) {
        let s = self.extra;
        let height = self.cache.1 - 1;
        let spot = if self.id.is_multiple_of(2) { -1 } else { 0 };
        self.block(hero, Pos(-4, spot, 0));
        for x in -5..=-3 {
            for y in spot - 1..=spot + 1 {
                let p = Pos(x, y, 0);
                self.board.floor.remove(&p);
                self.board.cover.insert(p);
            }
        }
        self.stamp(light, Pos(-4, spot, 0));
        self.block(side, Pos(-4, 4, 0));
        self.stamp(small, Pos(7 + s, -1, 0));
        self.stamp("pool", Pos(5 + s, 5, 0));
        self.block("lamp", Pos(-5, -4, 0));
        self.stamp("gold", Pos(-5, -4, 0));
        self.block("lamp", Pos(1 + s, height, 1));
        self.stamp(light, Pos(1 + s, height, 1));
        self.stamp("shine", SWITCH);
        self.stamp("pool", EXIT);
        self.stamp("pool", self.cache);
        let mut state = self
            .seed
            .wrapping_add(u32::try_from(self.id).unwrap_or_default());
        for x in (-2..=s).step_by(2) {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let y = if state & 0x8000 == 0 { 0 } else { 2 };
            self.block(
                if state & 0x1000 == 0 {
                    "case"
                } else {
                    "barrels"
                },
                Pos(x, y, 0),
            );
        }
        for x in (3..=s).step_by(3) {
            self.block(side, Pos(x, -3, 0));
            self.block(small, Pos(x, 4, 0));
            self.stamp(light, Pos(x, 4, 0));
        }
        for p in [Pos(-3, 3, 0), Pos(3 + s, 4, 0), Pos(-1, -3, 0)] {
            self.stamp("litter", p);
        }
        self.decor(small);
    }

    /// Location-specific staging stays outside the travel lanes.
    fn decor(&mut self, small: &'static str) {
        let s = self.extra;
        let ground = match self.id {
            3 | 13 | 18 | 21 | 25 | 28 | 29 => "basin",
            8 | 11 | 17 | 26 => "asphalt",
            _ => "iron",
        };
        self.stamps.push((ground, Pos(-8, 7, 0), 17 + s, 5));
        for x in (-5..=5 + s).step_by(3) {
            let key = match self.id {
                3 | 18 => "lilies",
                13 | 21 | 25 | 28 | 29 => "glints",
                12 | 24 | 27 => "cargo",
                8 | 20 | 26 => "lights",
                5 | 15 | 16 | 17 => "reels",
                7 | 10 | 22 => small,
                _ => "litter",
            };
            self.stamp(key, Pos(x, 8, 0));
        }
        self.stamp("cool", Pos(4 + s, 0, 0));
        self.stamp("post", Pos(1 + s, self.cache.1, 0));
        self.stamp("post", Pos(6 + s, self.cache.1, 0));
        self.stamp("mains", Pos(-4, -5, 0));
        if self.id == 16 {
            self.stamp("sparks", Pos(-4, 0, 0));
        }
    }

    /// Anchor the shield and loader to the moving gallery.
    pub const fn hostiles(&self) -> [Pos; 3] {
        let [guard, mut shield] = self.watch;
        if self.expanded {
            return [guard, shield, Pos(3, -7, 2)];
        }
        shield.0 += self.extra;
        let loader = Pos(3 + self.extra, self.cache.1 - 1, 1);
        [guard, shield, loader]
    }

    fn validate(&self) -> Result<()> {
        let empty = Cells::new();
        for p in self
            .crew
            .into_iter()
            .chain(self.board.links.keys().copied())
            .chain(self.hostiles())
            .chain([self.cache, SWITCH])
            .chain(RESIDENTS)
        {
            if self.board.route(EXIT, p, &empty).is_none() {
                return Err(format!("operation {} disconnected at {p:?}", self.id).into());
            }
        }
        Ok(())
    }
}
