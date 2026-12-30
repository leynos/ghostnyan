//! Depth increases towards the viewer, in half-screen-row units.

mod finish;
mod footprint;
mod night;
#[cfg(test)]
mod tests;

use footprint::Footprint;
pub(crate) use footprint::support_depth;
use image::{Luma, Pixel, Rgba, RgbaImage};
pub(super) use night::Light;

use super::{Cell, Depth, Glass, offset};

type Canvas<'a> = (&'a mut RgbaImage, &'a mut Depth, &'a mut Glass);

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
    Canopy,
    Hanging,
    Glow,
}

impl Surface {
    /// Choose the geometry of the visible face before mirroring it.
    fn of(name: &str) -> Self {
        let visible_name = name.trim_start_matches('-');
        Self::module(visible_name).unwrap_or_else(|| Self::legacy(visible_name))
    }

    /// Classify the authored module names from the sculpted district kit.
    fn module(name: &str) -> Option<Self> {
        Self::direct_module(name).or_else(|| Self::prefixed_module(name))
    }

    /// Classify modules whose complete name determines their face.
    fn direct_module(name: &str) -> Option<Self> {
        Some(match name {
            "p.pagodaroof" | "p.pergola" => Self::Canopy,
            "p.loom" | "p.hook" | "p.suspension" | "p.skeleton" | "p.railmast" | "p.crossbeam" => {
                Self::Hanging
            }
            "t.cap" => Self::Trim,
            "i.helix" => Self::Decal,
            _ => return None,
        })
    }

    /// Classify families whose prefix determines their face.
    fn prefixed_module(name: &str) -> Option<Self> {
        Some(match name.split_once('.')?.0 {
            "a" => Self::Flight,
            "n" => Self::Stringer,
            "g" => Self::Floor,
            "w" | "door" | "cut" | "breach" => Self::Wall,
            "d" => Self::Decal,
            "r" | "e" => Self::Railing,
            _ => return None,
        })
    }

    /// Preserve depth assignment for the original free-standing scenery names.
    fn legacy(name: &str) -> Self {
        match name {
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
            "p.beam" | "gold" | "ember" | "mint" | "ice" | "ruby" | "flare" | "cool" | "smoke" => {
                Self::Glow
            }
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
            Self::Canopy => 462,
            Self::Hanging => 120,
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
    footprint: Footprint,
}

impl<'map> Piece<'map> {
    /// Retain a placement until all pieces are known, e.g. a rail and its deck.
    pub(super) fn new(key: &'map str, cell: Cell) -> crate::Result<Self> {
        let (name, footprint) = Footprint::read(key)?;
        Ok(Self {
            name,
            cell,
            surface: Surface::of(name),
            footprint,
        })
    }

    /// Identify an active panel, e.g. the mirrored flat front on this storey.
    pub(super) const fn location(self) -> (&'map str, Cell) { (self.name, self.cell) }

    /// All passes use this same origin for the shape and its shadow.
    fn centre(self) -> (i64, i64) { self.footprint.centre(self.cell.centre()) }

    /// Each half-tile shift changes the depth by half a cell.
    fn distance(self) -> i64 { self.cell.distance() + self.footprint.shift() }

    /// Bake supporting surfaces before furniture, then apply translucent light.
    pub(super) fn priority(&self) -> (i32, Surface, i64) {
        (self.cell.z, self.surface, self.distance())
    }

    /// Resolve the embedded texture phase, e.g. one of the sixteen plank tiles.
    pub(super) fn key(self, origin: (i32, i32)) -> (&'map str, i32) {
        if self.name.starts_with("g.") || matches!(self.name, "asphalt" | "plank") {
            let x = (self.cell.x + origin.0).rem_euclid(4);
            let y = (self.cell.y + origin.1).rem_euclid(4);
            return (self.name, 4 * y + x);
        }
        self.cell.key(self.name)
    }

    /// Wheel contact can lie well in front of the anchor of a long vehicle.
    /// A plane through its centre would slice the tyres off at a constant row.
    fn local_depth(self, along: u32, ordinal: u32, (column, top): (i64, i64)) -> i64 {
        let row = i64::from(ordinal);
        let local = row + top;
        match self.surface {
            Surface::Flight if matches!(self.name, "a.marble" | "a.glass") => {
                climb((local * 14).div_euclid(19)) - 24
            }
            Surface::Stringer if matches!(self.name, "n.marble" | "n.glass") => {
                154 - climb(i64::from(along) - 156)
            }
            // The rung plane sits between the -36 deck and the climber at -28.
            Surface::Prop if self.name == "t.ladder" => -32,
            Surface::Prop => self.prop_depth(column, local),

            Surface::Decal => 2 * local - 35,
            _ => self.surface.distance(i64::from(along), row),
        }
    }

    /// A long load can exceed one storey in projected height even when it
    /// fits under the gallery. Bound its back edge to the roof plane, leaving
    /// twelve pixels between that plane and the slab at 192 pixels.
    fn prop_depth(self, column: i64, local: i64) -> i64 {
        let depth = self.footprint.depth(column, local);
        match self.name.trim_start_matches('-') {
            "p.redbank" | "p.bluebank" | "p.piston" | "p.marine" | "p.bluecargo" | "p.redcargo"
            | "p.officecargo" | "p.sleeping" | "p.motorway" | "p.tram" | "p.carriage"
            | "p.depot" => depth.min(2 * (local + 180)),
            _ => depth,
        }
    }

    /// Only light the intended storey, including at holes in a gallery.
    fn hidden(self, previous: i64, distance: i64) -> bool {
        if self.surface == Surface::Decal && self.name.trim_start_matches('-').starts_with("d.") {
            return previous != distance - 1;
        }
        self.surface != Surface::Glow && previous > distance
    }

    /// A fitted curve inherits the light on the paving that it replaces.
    fn lighting_face(self) -> Surface {
        match self.name {
            "d.arc" | "i.helix" => Surface::Floor,
            _ => self.surface,
        }
    }

    /// Rasterize a piece and retain its coverage for later actors.
    pub(super) fn paint(
        self,
        art: &RgbaImage,
        (base, depth, glass): Canvas<'_>,
        light: Option<&Light>,
    ) {
        let (x, y) = self.centre();
        let (dx, dy) = offset(self.name, art);
        let left = x + dx;
        let top = y + dy;
        if outside((left, top), art, base) {
            return;
        }
        if let Some(lamps) = light {
            lamps.finish.reflect(self, art, (base, depth));
        }
        self.paint_visible((art, light), (base, depth, glass), (left, top, dx, dy));
    }

    /// Local depth is measured in the unmirrored sprite.
    fn source_column(self, column: u32, art: &RgbaImage) -> u32 {
        if self.name.starts_with('-') {
            art.width() - 1 - column
        } else {
            column
        }
    }

    /// Blend the clipped sprite after its reflection, retaining opaque depths.
    fn paint_visible(
        self,
        (art, light): (&RgbaImage, Option<&Light>),
        (base, depth, glass): Canvas<'_>,
        (left, top, dx, dy): (i64, i64, i64, i64),
    ) {
        let lighting_face = self.lighting_face();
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
            let along = self.source_column(u, art);
            let distance = self.distance() + self.local_depth(along, v, (dx + i64::from(u), dy));
            let Luma([previous]) = *slot;
            if self.hidden(previous, distance) {
                continue;
            }
            let ink = light.map_or(*pixel, |source| {
                source.shade(*pixel, (col, row), lighting_face)
            });
            base.get_pixel_mut(col, row).blend(&ink);
            record_glass(self.name, glass, ((col, row), distance, ink, alpha));
            if !soft && alpha >= 128 {
                *slot = Luma([distance]);
            }
        }
    }
}

/// Retain only pane ink that remains in front of subsequent solid surfaces.
fn record_glass(
    name: &str,
    glass: &mut Glass,
    (point, distance, ink, alpha): ((u32, u32), i64, Rgba<u8>, u8),
) {
    if matches!(
        name.trim_start_matches('-'),
        "glass" | "r.glass" | "r.glass-post" | "n.glass"
    ) && alpha < 128
    {
        if glass
            .get(&point)
            .is_none_or(|(prior, _)| *prior <= distance)
        {
            glass.insert(point, (distance, ink));
        }
    } else if alpha >= 128
        && glass
            .get(&point)
            .is_some_and(|(prior, _)| *prior <= distance)
    {
        glass.remove(&point);
    }
}

/// Avoid examining a large sprite if none of its pixels can reach the canvas.
fn outside((left, top): (i64, i64), art: &RgbaImage, base: &RgbaImage) -> bool {
    left >= i64::from(base.width())
        || left + i64::from(art.width()) <= 0
        || top >= i64::from(base.height())
        || top + i64::from(art.height()) <= 0
}
