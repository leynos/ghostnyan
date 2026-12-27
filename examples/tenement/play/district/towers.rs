//! Interpret Voxel Forge sections in the same coordinate system as orders.
use std::fmt::Write as _;

use super::{Board, District, EXIT, Pos, SWITCH};
use crate::Result;

struct Palette {
    floor: &'static str,
    wall: &'static str,
    window: &'static str,
    light: &'static str,
    props: [&'static str; 8],
}

impl Palette {
    fn load(id: usize) -> Result<Self> {
        let line = include_str!("../venues")
            .lines()
            .nth(id)
            .ok_or("unknown venue")?;
        let [floor, wall, window, hero, side, small, light] = line
            .rsplit('|')
            .next()
            .ok_or("missing palette")?
            .split_whitespace()
            .collect::<Vec<_>>()
            .try_into()
            .map_err(|_| "invalid palette")?;
        let landmark = include_str!("../landmarks")
            .lines()
            .nth(id)
            .ok_or("missing landmark")?;
        let [work, storage] = match floor {
            "tiles" => [small, side],
            "plank" => [side, "case"],
            "asphalt" => ["hoist", small],
            _ => ["hoist", "toolbox"],
        };
        Ok(Self {
            floor,
            wall,
            window,
            light,
            props: [landmark, hero, side, small, "brace", work, "vents", storage],
        })
    }
}

impl District {
    /// Load the full operation. For example, stage one places the registry on the roof.
    pub(in crate::play) fn tower(id: usize, seed: u32) -> Result<Self> {
        let mut map = Self::generate(id, seed)?;
        map.expanded = true;
        map.extra = 0;
        map.board = Board::default();
        map.stamps.clear();
        map.cache = Pos(4, -7, 2);
        let index = id.checked_sub(1).ok_or("missing stage")?;
        let paint = Palette::load(index)?;
        let section = include_str!("../sections")
            .split("\n\n")
            .nth(index)
            .ok_or("missing sections")?;
        let mut rises = Vec::new();
        for (row, line) in section.lines().enumerate() {
            let n = i32::try_from(row)?;
            for (column, key) in line.bytes().enumerate() {
                let p = Pos(
                    i32::try_from(column)? - 14,
                    n.rem_euclid(21) - 10,
                    n.div_euclid(21),
                );
                map.tile(p, key, &paint)?;
                rises.extend(matches!(key, b'S' | b'H').then_some((p, key)));
            }
        }
        for (p, key) in rises {
            map.rise(p, key)?;
        }
        map.edges(&paint);
        map.stamp("shine", SWITCH);
        map.stamp("pool", EXIT);
        map.stamp("pool", map.cache);
        map.validate()?;
        Ok(map)
    }

    fn tile(&mut self, p: Pos, key: u8, paint: &Palette) -> Result<()> {
        match key {
            b'-' => return Ok(()),
            b'~' => {
                self.stamp("basin", p);
                return Ok(());
            }
            b'^' => {
                self.board.cover.insert(p);
                return Ok(());
            }
            _ => {}
        }
        let material = match key {
            b'=' => "deck",
            b'#' => "iron",
            _ if p.2 == 2 => "iron",
            _ if p.2 == 1 && p.1 >= 0 => "deck",
            _ => paint.floor,
        };
        self.stamp(material, p);
        match key {
            b'.' | b'=' | b'H' | b'S' => {
                self.board.floor.insert(p);
            }
            b'W' => self.block(paint.wall, p),
            b'w' => {
                self.board.cover.insert(p);
            }
            b'#' => self.yard(p, paint),
            b'a'..=b'i' => self.equipment(p, key, paint)?,
            _ => return Err("unknown voxel material".into()),
        }
        Ok(())
    }

    fn yard(&mut self, p: Pos, paint: &Palette) {
        self.board.cover.insert(p);
        let Pos(x, y, _) = p;
        let prop = match (x, y) {
            (-3 | 3, 9) => paint.props.first().copied(),
            (0, 9) => paint.props.get(1).copied(),
            (-4 | 4, 7) => Some("brace"),
            (-2 | 2, 8) => Some("cargo"),
            (_, 10) if x.rem_euclid(2) == 0 => Some("barrels"),
            _ => None,
        };
        if let Some(key) = prop {
            self.stamp(key, p);
        }
        if y == 7 {
            self.stamp("fence", p);
        }
        if x == 0 && y == 9 {
            self.stamp(paint.light, p);
        }
    }

    fn equipment(&mut self, p: Pos, key: u8, paint: &Palette) -> Result<()> {
        let slot = usize::from(key - b'a');
        let variant = usize::try_from(self.seed)?.wrapping_add(self.id);
        let utility = [
            "pylon", "genbox", "ducts", "pipeset", "skipbin", "stacks", "caged",
        ];
        let prop = if slot == 8 {
            *utility
                .get(variant.rem_euclid(utility.len()))
                .ok_or("utility")?
        } else {
            *paint.props.get(slot).ok_or("unknown prop")?
        };
        self.stamp("shade", p);
        self.block(prop, p);
        if slot.is_multiple_of(3) {
            self.stamp(paint.light, p);
            self.stamp("pool", p);
        }
        Ok(())
    }

    fn rise(&mut self, p: Pos, key: u8) -> Result<()> {
        let Pos(x, y, z) = p;
        let stairs = key == b'S';
        let top = Pos(x, y - if stairs { 5 } else { 1 }, z + 1);
        let kind = if stairs {
            super::LinkKind::Stairs
        } else {
            super::LinkKind::Ladder
        };
        self.board.link(p, top, kind)?;
        if stairs {
            self.stamp("stairs", Pos(x, y - 1, z));
            self.stamp("banister", Pos(x, y - 1, z));
        } else {
            self.stamp("ladder", p);
        }
        self.stamp("gold", p);
        self.stamp("shine", top);
        Ok(())
    }

    fn edges(&mut self, paint: &Palette) {
        self.north_edge(paint);
        self.west_edge();
        self.railings();
    }

    /// Vary the rear elevation while keeping lighting on regular bays.
    fn north_edge(&mut self, paint: &Palette) {
        for (z, x) in (0..=2).flat_map(|z| (-10_i32..10).step_by(2).map(move |x| (z, x))) {
            self.stamp(
                if x.rem_euclid(4) == 0 {
                    paint.wall
                } else {
                    paint.window
                },
                Pos(x, -10, z),
            );
            if x.rem_euclid(6) == 0 {
                self.stamp("mains", Pos(x, -10, z));
                self.stamp(paint.light, Pos(x, -10, z));
            }
        }
    }

    /// Close the west perimeter with alternating solid and glazed panels.
    fn west_edge(&mut self) {
        for (z, y) in (0..=2).flat_map(|z| (-8_i32..=2).step_by(2).map(move |y| (z, y))) {
            let west = z - 14;
            let base = Pos(west, y, z);
            if !self.board.floor.contains(&base) && !self.board.cover.contains(&base) {
                continue;
            }
            self.stamp(
                if y.rem_euclid(4) == 0 {
                    "-bay"
                } else {
                    "-glass"
                },
                Pos(west, y, z),
            );
            self.stamp("-wires", Pos(west, y, z));
        }
    }

    fn railings(&mut self) {
        let exposed = self
            .board
            .floor
            .iter()
            .copied()
            .filter(|p| self.needs_railing(*p))
            .collect::<Vec<_>>();
        for p in exposed {
            self.rail_face(p);
        }
    }

    /// Identify a high, exposed edge that is not an active climb landing.
    fn needs_railing(&self, p: Pos) -> bool {
        if p.2 == 0 {
            return false;
        }
        if self.board.links.contains_key(&p) {
            return false;
        }
        let front = Pos(p.0, p.1 + 1, p.2);
        if self.board.floor.contains(&front) {
            return false;
        }
        !self.board.cover.contains(&front)
    }

    /// Add the rail, tread lip and regularly spaced support or light.
    fn rail_face(&mut self, Pos(x, y, z): Pos) {
        let front = Pos(x, y + 1, z);
        self.stamps.push(("rail", front, 1, 1));
        self.stamps.push(("lip", front, 1, 1));
        if x.rem_euclid(4) != 0 {
            return;
        }
        let foot = Pos(x, y + 1, z - 1);
        if !self.board.floor.contains(&foot) && !self.board.cover.contains(&foot) {
            self.stamps.push(("post", foot, 1, 1));
        }
        self.stamps.push(("bulb", front, 1, 1));
        self.stamps.push(("flare", front, 1, 1));
    }

    /// Isolate one storey, e.g. a roof inspection hides street actors and props.
    pub(in crate::play) fn slice(&self, origin: Pos) -> Result<String> {
        let mut text = String::from("@district\n");
        for &(key, Pos(x, y, z), w, h) in &self.stamps {
            if z <= origin.2 {
                writeln!(
                    text,
                    "{key} {} {} {} {w} {h}",
                    x - origin.0,
                    y - origin.1,
                    z - origin.2
                )?;
            }
        }
        Ok(text)
    }
}
