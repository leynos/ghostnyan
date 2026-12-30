//! Bake the district using projected surfaces and retain depth for moving sprites.

mod assets;
#[cfg(test)]
mod clearance;
#[cfg(test)]
pub(crate) use clearance::climb_blockers;
mod depth;
mod doors;
pub(crate) use doors::Opening;
mod motion;
#[cfg(test)]
mod review_tests;
pub(crate) mod scenery;
#[cfg(test)]
mod tests;

use std::collections::{HashMap, hash_map::Entry};

use depth::Piece;
pub(crate) use depth::support_depth;
use image::{ImageBuffer, Luma, Rgba, RgbaImage, imageops};
pub(super) use motion::{Ambient, Motion};

use crate::{Result, scene::rectangle};

type Depth = ImageBuffer<Luma<i64>, Vec<i64>>;
type Glass = HashMap<(u32, u32), (i64, Rgba<u8>)>;
type Atlas<'map> = HashMap<(&'map str, i32), RgbaImage>;

#[derive(Clone, Copy)]
struct Cell {
    x: i32,
    y: i32,
    z: i32,
}
impl Cell {
    /// Project to the centre of the walking surface.
    fn centre(self) -> (i64, i64) {
        (
            i64::from(736 + 56 * (self.x - self.y)),
            i64::from(402 + 28 * (self.x + self.y) - 192 * self.z),
        )
    }

    /// Choose a material phase by world position across rectangle boundaries.
    fn key(self, name: &str) -> (&str, i32) {
        let phase = if matches!(name, "asphalt" | "plank") {
            4 * self.y.rem_euclid(4) + self.x.rem_euclid(4)
        } else {
            0
        };
        (name, phase)
    }
}

/// Align wall origins, free-standing props and stair landings on a common grid.
fn offset(name: &str, art: &RgbaImage) -> (i64, i64) {
    let w = i64::from(art.width());
    let h = i64::from(art.height());
    if let Some(anchor) = scenery::anchor(name, w, h) {
        return anchor;
    }
    let half = w.midpoint(0);
    let left = if name.starts_with('-') { -w } else { 0 };
    match name.trim_start_matches('-') {
        "brick" | "lit" | "broken" | "steel" | "plaster" | "door" | "open" | "picture" | "ward"
        | "bay" | "glass" => (left, -220),
        "post" | "pipe" | "ladder" => (-half, -220),
        "rail" | "fence" | "lip" => (left, 22 - h),
        "stairs" | "flight" => (left + if left == 0 { -56 } else { 56 }, -304),
        "banister" => (left, -344),
        "deck" | "tiles" | "basin" | "iron" | "plank" | "asphalt" => (-56, -28),
        "wires" => (left, -219),
        "mains" => (left, -190),
        "crucible" => (if left == 0 { -36 } else { 36 - w }, -h - 40),
        "bulb" => (-half, -150),
        "flare" => (-half, -120 - h.midpoint(0)),
        "gold" | "ember" | "mint" | "ice" | "ruby" => (-half, -130 - h.midpoint(0)),
        "litter" | "helipad" | "ripples" | "shade" | "slick" | "shine" | "cool" | "pool"
        | "smoke" => (-half, -h.midpoint(0)),
        _ => (-half, 6 - h),
    }
}

/// Keep one decoded copy of each static piece and orientation.
fn sprite<'a, 'map>(atlas: &'a mut Atlas<'map>, lookup: (&'map str, i32)) -> Result<&'a RgbaImage> {
    if lookup.0.starts_with("g.") {
        return scenery::paving(atlas, lookup);
    }
    let slot = match atlas.entry(lookup) {
        Entry::Occupied(slot) => return Ok(slot.into_mut()),
        Entry::Vacant(slot) => slot,
    };
    let (name, phase) = lookup;
    let key = if matches!(name, "asphalt" | "plank") {
        format!("{name}{phase}")
    } else {
        name.to_owned()
    };
    if matches!(key.trim_start_matches('-'), "forward" | "return") {
        return Err("use patrol for a directional walk".into());
    }
    let plain = key.trim_start_matches('-');
    let mut image = match plain.split_once('.') {
        Some(("door" | "cut" | "breach", panel)) => {
            let mut art =
                image::load_from_memory(assets::piece(&format!("w.{panel}"))?)?.into_rgba8();
            doors::finish(plain, &mut art);
            art
        }
        _ => image::load_from_memory(assets::piece(plain)?)?.into_rgba8(),
    };
    if key.starts_with('-') {
        imageops::flip_horizontal_in_place(&mut image);
    }
    Ok(slot.insert(image))
}

struct Builder<'map> {
    base: RgbaImage,
    atlas: Atlas<'map>,
    motion: Motion,
    pieces: Vec<Piece<'map>>,
    count: usize,
    origin: (i32, i32),
    night: bool,
}

impl<'map> Builder<'map> {
    /// Resolve the static scene once, including occlusion across storeys.
    fn bake(mut self) -> Result<(RgbaImage, Motion)> {
        self.pieces.sort_by_key(Piece::priority);
        let mut light = self
            .night
            .then(|| depth::Light::new(self.base.dimensions()));
        for floor in self
            .pieces
            .chunk_by(|a, b| a.priority().0 == b.priority().0)
        {
            if let Some(lamps) = &mut light {
                lamps.expose(floor);
            }
            for &piece in floor {
                let art = sprite(&mut self.atlas, piece.key(self.origin))?;
                let panel = self.motion.doors.separate(
                    piece.location(),
                    art,
                    &doors::Exposure {
                        origin: self.origin,
                        light: light.as_ref(),
                        size: self.base.dimensions(),
                    },
                );
                piece.paint(
                    &panel,
                    (
                        &mut self.base,
                        &mut self.motion.depth,
                        self.motion.glass.as_mut(),
                    ),
                    light.as_ref(),
                );
            }
            if floor.first().is_some_and(|piece| piece.priority().0 < 0) {
                recede(&mut self.base);
                self.motion.doors.recede();
            }
        }
        self.motion.set_opening(&mut self.base, None);
        Ok((self.base, self.motion))
    }

    /// Separate still geometry from actors before sorting.
    fn place(&mut self, name: &'map str, cell: Cell) -> Result<()> {
        self.count += 1;
        if self.count > 4096 {
            return Err("map exceeds 4096 pieces".into());
        }
        if !self.motion.place(name, cell)? {
            self.pieces.push(Piece::new(name, cell)?);
        }
        Ok(())
    }

    /// Night lighting applies to the whole scene.
    fn set_night(&mut self, rect: [i32; 5]) -> Result<()> {
        if self.count != 0 || rect != [0, 0, 0, 1, 1] {
            return Err("place venue lighting before the scene".into());
        }
        self.night = true;
        Ok(())
    }

    /// Texture coordinates must be fixed before the first piece.
    fn set_origin(&mut self, [x, y, z, width, height]: [i32; 5]) -> Result<()> {
        if self.count != 0 || (z, width, height) != (0, 1, 1) {
            return Err("place texture origin first".into());
        }
        self.origin = (x, y);
        Ok(())
    }

    /// Traverse each rectangle in map order.
    fn expand(&mut self, line: &'map str) -> Result<()> {
        let (name, [x, y, z, width, height]) = rectangle(line)?;
        match name {
            "@night" => return self.set_night([x, y, z, width, height]),
            "@origin" => return self.set_origin([x, y, z, width, height]),
            _ => {}
        }
        for col in x..x + width {
            for row in y..y + height {
                self.place(name, Cell { x: col, y: row, z })?;
            }
        }
        Ok(())
    }
}

/// Bake a layout, e.g. `assemble("@district\ndeck 0 0 1")` makes a raised landing.
#[cfg(test)]
pub(super) fn assemble(map: &str) -> Result<(RgbaImage, Motion)> { assemble_at(map, (1440, 810)) }

/// Bake a district at a trusted canvas size, e.g. the full campaign stage.
pub(super) fn assemble_at(map: &str, size: (u32, u32)) -> Result<(RgbaImage, Motion)> {
    prepare(map, size)?.bake()
}

/// Collect the exact same pieces for rendering and diagnostic climb checks.
fn prepare(map: &str, size: (u32, u32)) -> Result<Builder<'_>> {
    let mut builder = Builder {
        base: RgbaImage::from_pixel(size.0, size.1, Rgba([12, 13, 20, 255])),
        atlas: Atlas::new(),
        motion: Motion::new(size)?,
        pieces: Vec::new(),
        count: 0,
        origin: (0, 0),
        night: false,
    };
    for (index, line) in map.lines().enumerate().skip(1) {
        let content = line.split_once('#').map_or(line, |(text, _)| text).trim();
        if !content.is_empty() {
            builder
                .expand(content)
                .map_err(|err| format!("line {}: {err}", index + 1))?;
        }
    }
    if builder.count == 0 {
        return Err("empty district".into());
    }
    Ok(builder)
}

/// Attenuate a storey once while preserving the alpha of a detached leaf.
const fn dim(ink: Rgba<u8>) -> Rgba<u8> {
    let [r, g, b, alpha] = ink.0;
    Rgba([
        r - r.div_ceil(4) + 3,
        g - g.div_ceil(4) + 4,
        b - b.div_ceil(4) + 8,
        alpha,
    ])
}

/// Keep depth across cut planes so a tall machine still masks a more distant deck.
fn recede(base: &mut RgbaImage) {
    for pixel in base.pixels_mut() {
        *pixel = dim(*pixel);
        pixel.0[3] = 255;
    }
}
