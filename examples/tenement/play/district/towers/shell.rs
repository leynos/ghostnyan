//! Extract sides from the same pieces the painter receives. Open scenery
//! has no perimeter promise. An intact room has to keep every single bay.
use std::collections::BTreeSet;

use super::{Board, Cells, EXIT, Pos, Result};
use crate::play::board::{Partition, Side};

#[derive(Default)]
pub(super) struct Shell {
    rooms: Vec<Room>,
    seen: BTreeSet<Side>,
}

struct Room {
    origin: Pos,
    width: i32,
    height: i32,
}

impl Room {
    /// Enumerate the outside faces, including the cutaway facing the camera.
    fn perimeter(&self) -> impl Iterator<Item = Side> {
        let Pos(x, y, z) = self.origin;
        let (end, bottom) = (x + self.width, y + self.height);
        let sides = (y..bottom).flat_map(move |row| {
            [x, end].map(|col| Side::between(Pos(col - 1, row, z), Pos(col, row, z)))
        });
        sides.chain((x..end).flat_map(move |col| {
            [y, bottom].map(|row| Side::between(Pos(col, row - 1, z), Pos(col, row, z)))
        }))
    }

    /// Furnishings can occupy the interior. Voids cannot support it.
    fn footprint(&self) -> impl Iterator<Item = Pos> {
        let Pos(x, y, z) = self.origin;
        (x..x + self.width)
            .flat_map(move |col| (y..y + self.height).map(move |row| Pos(col, row, z)))
    }

    /// A room declaration cannot hide a missing panel behind furniture.
    fn validate(&self, board: &Board, claimed: &mut Cells) -> Result<()> {
        for p in self.footprint() {
            if !claimed.insert(p) || !(board.floor.contains(&p) || board.cover.contains(&p)) {
                return Err(format!("overlapping or unsupported room at {p:?}").into());
            }
        }
        let mut door = false;
        for side in self.perimeter() {
            match board.partitions.get(side.back, side.front) {
                Some(Partition::Wall) => (),
                Some(Partition::Door) => door = true,
                None => return Err(format!("open perimeter at {side:?}").into()),
            }
        }
        if !door {
            return Err(format!("no door to room at {:?}", self.origin).into());
        }
        Ok(())
    }
}

impl Shell {
    /// Keep both approaches free, including a breach with no blocking wall.
    pub(super) fn thresholds(&self, board: &Board) -> impl Iterator<Item = Pos> {
        self.seen
            .iter()
            .filter(|s| board.partitions.get(s.back, s.front) != Some(Partition::Wall))
            .flat_map(|s| [s.back, s.front])
    }

    /// Collect declarations while keeping the original art keys on the district.
    /// For example, a mirrored door at (8,4) joins (7,5) to (8,5).
    pub(super) fn record(
        &mut self,
        board: &mut Board,
        key: &str,
        [x, y, z, width, height]: [i32; 5],
    ) -> Result<()> {
        if key == "@room" {
            self.rooms.push(Room {
                origin: Pos(x, y, z),
                width,
                height,
            });
            return Ok(());
        }
        let name = key.trim_start_matches('+');
        let Some((style, panel)) = name.trim_start_matches('-').split_once('.') else {
            return Ok(());
        };
        if z < 0 || !matches!(style, "w" | "cut" | "door" | "breach") {
            return Ok(());
        }
        if (width, height) != (1, 1) || panel.is_empty() {
            return Err("invalid partition".into());
        }
        if style == "door" && !matches!(panel, "flat1" | "ward3" | "cells1") {
            return Err(format!("unknown door panel: {panel}").into());
        }
        let dx = i32::from(name.starts_with('-'));
        let dy = 1 - dx;
        let span = if matches!(panel, "bath" | "turn") {
            1
        } else {
            3
        };
        for n in 0..span {
            let front = Pos(x + n * dy, y + n * dx, z);
            let back = Pos(front.0 - dx, front.1 - dy, z);
            self.add(
                board,
                Side::between(back, front),
                if n == 1 { style } else { "w" },
            )?;
        }
        Ok(())
    }

    /// Both sides of an opening need unobstructed floor, including breaches.
    fn add(&mut self, board: &mut Board, side: Side, style: &str) -> Result<()> {
        if !self.seen.insert(side) {
            return Err(format!("duplicate partition at {side:?}").into());
        }
        if matches!(style, "door" | "breach")
            && [side.back, side.front]
                .iter()
                .any(|p| !board.floor.contains(p) || board.links.contains_key(p))
        {
            return Err(format!("obstructed threshold at {side:?}").into());
        }
        match style {
            "breach" => Ok(()),
            "door" => board.partitions.insert(side, Partition::Door),
            _ => board.partitions.insert(side, Partition::Wall),
        }
    }

    /// A terrace can have a retaining face under the top tread, never above it.
    fn clearance(&self, board: &Board, Pos(x, row, z): Pos, Pos(_, top, upper): Pos) -> Result<()> {
        for level in [z, upper] {
            let back = Pos(x, row - 1, level);
            if level == z && row == top + 1 && board.cover.contains(&back) {
                continue;
            }
            if self.seen.contains(&Side::between(back, Pos(x, row, level))) {
                return Err(format!("obstructed flight at {x},{row},{level}").into());
            }
        }
        Ok(())
    }

    /// Check both heights at each tread before admitting a flight.
    fn flights(&self, board: &Board, claimed: &Cells) -> Result<()> {
        for (&Pos(x, y, z), &landing) in &board.links {
            if z >= landing.2 {
                continue;
            }
            if (landing.1 + 1..y).any(|row| claimed.contains(&Pos(x, row, z))) {
                return Err("shaft inside a room".into());
            }
            for row in landing.1 + 1..=y {
                self.clearance(board, Pos(x, row, z), landing)?;
            }
        }
        Ok(())
    }

    /// Reject islands even when every mission objective is still reachable.
    /// For example, a sealed one-tile cupboard fails the same check as a flat.
    pub(super) fn validate(self, board: &Board) -> Result<()> {
        let mut claimed = Cells::new();
        for room in &self.rooms {
            room.validate(board, &mut claimed)?;
        }
        for (side, kind) in board.partitions.iter() {
            if kind == Partition::Door
                && !self.rooms.iter().any(|r| r.perimeter().any(|p| p == side))
            {
                return Err(format!("orphan door at {side:?}").into());
            }
        }
        self.flights(board, &claimed)?;
        let mut unseen = board.floor.clone();
        let mut todo = vec![EXIT];
        let empty = Cells::new();
        while let Some(p) = todo.pop() {
            if unseen.remove(&p) {
                todo.extend(board.edges(p, &empty).map(|(q, _)| q));
            }
        }
        if let Some(p) = unseen.first() {
            return Err(format!("unreachable cell at {p:?}").into());
        }
        Ok(())
    }
}
