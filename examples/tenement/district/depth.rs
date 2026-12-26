//! Depth increases towards the viewer, in half-screen-row units.

use image::{Luma, Pixel, RgbaImage};

use super::{Cell, Depth, offset};

impl Cell {
    /// Raise each storey by one depth cell so its floor covers the wall cap below.
    pub(super) fn distance(self) -> i64 { 56 * i64::from(self.x + self.y + self.z) }
}

/// A flight recedes four cells and rises one, e.g. 224 pixels recede 168 units.
pub(super) const fn climb(run: i64) -> i64 { (3 * run).div_euclid(4) }

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Surface {
    Street,
    Floor,
    Decal,
    Wall,
    Trim,
    Column,
    Flight,
    Prop,
    Railing,
    Stringer,
    Glow,
}

impl Surface {
    /// Choose the geometry of the visible face before mirroring it.
    fn of(name: &str) -> Self {
        match name.trim_start_matches('-') {
            "asphalt" => Self::Street,
            "deck" | "tiles" | "basin" | "iron" | "plank" => Self::Floor,
            "litter" | "helipad" | "ripples" | "slick" | "shine" | "pool" | "shade" => Self::Decal,
            "brick" | "lit" | "broken" | "steel" | "plaster" | "door" | "open" | "picture"
            | "ward" | "bay" | "glass" => Self::Wall,
            "wires" | "mains" => Self::Trim,
            "pipe" | "post" | "ladder" => Self::Column,
            "stairs" | "flight" => Self::Flight,
            "rail" | "lip" | "fence" => Self::Railing,
            "banister" => Self::Stringer,
            "gold" | "ember" | "mint" | "ice" | "ruby" | "flare" | "cool" | "smoke" => Self::Glow,
            _ => Self::Prop,
        }
    }

    /// Floor depth sits below the tread so boots and the ten-pixel deck lip
    /// have room for antialiased edges. Trim stands just proud of its wall.
    /// Elevations run away from the rear vertex. The stair rail runs uphill.
    const fn distance(self, along: i64, row: i64) -> i64 {
        match self {
            Self::Street | Self::Floor => 2 * (row - 28) - 36,
            Self::Wall => along - 56,
            Self::Railing | Self::Trim => along - 54,
            Self::Column => -50,
            Self::Stringer => 56 - climb(along),
            Self::Flight => climb(((row - 304) * 14).div_euclid(19)) - 24,
            _ => 0,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Piece<'map> {
    name: &'map str,
    cell: Cell,
    surface: Surface,
}

impl<'map> Piece<'map> {
    /// Retain a placement until all pieces are known, e.g. a rail and its deck.
    pub(super) fn new(name: &'map str, cell: Cell) -> Self {
        Self {
            name,
            cell,
            surface: Surface::of(name),
        }
    }

    /// Bake supporting surfaces before furniture, then apply translucent light.
    pub(super) fn priority(&self) -> (i32, Surface, i64) {
        (self.cell.z, self.surface, self.cell.distance())
    }

    /// Resolve the embedded texture phase, e.g. one of the sixteen plank tiles.
    pub(super) fn key(self) -> (&'map str, i32) { self.cell.key(self.name) }

    /// Rasterize a piece and retain its coverage for later actors.
    pub(super) fn paint(self, art: &RgbaImage, base: &mut RgbaImage, depth: &mut Depth) {
        let (x, y) = self.cell.centre();
        let (dx, dy) = offset(self.name, art);
        let left = x + dx;
        let top = y + dy;
        if left >= i64::from(base.width())
            || left + i64::from(art.width()) <= 0
            || top >= i64::from(base.height())
            || top + i64::from(art.height()) <= 0
        {
            return;
        }
        let mirrored = self.name.starts_with('-');
        let soft = matches!(self.surface, Surface::Glow | Surface::Decal);
        for (u, v, pixel) in art.enumerate_pixels() {
            let [_, _, _, alpha] = pixel.0;
            if alpha == 0 {
                continue;
            }
            let (Ok(col), Ok(row)) = (
                u32::try_from(left + i64::from(u)),
                u32::try_from(top + i64::from(v)),
            ) else {
                continue;
            };
            let Some(slot) = depth.get_pixel_mut_checked(col, row) else {
                continue;
            };
            let along = if mirrored { art.width() - 1 - u } else { u };
            let distance =
                self.cell.distance() + self.surface.distance(i64::from(along), i64::from(v));
            let Luma([previous]) = *slot;
            if !soft && previous > distance {
                continue;
            }
            if let Some(dest) = base.get_pixel_mut_checked(col, row) {
                dest.blend(pixel);
            }
            if !soft && alpha >= 128 {
                *slot = Luma([distance]);
            }
        }
    }
}
