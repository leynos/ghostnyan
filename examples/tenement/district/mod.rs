//! Bake a painter-ordered cutaway and retain occlusion for moving sprites.

mod assets;
mod motion;
#[cfg(test)]
mod tests;

use std::collections::{HashMap, hash_map::Entry};

use image::{ImageBuffer, Luma, Rgba, RgbaImage, imageops};
pub(super) use motion::Motion;

use crate::{Result, scene::rectangle};

type Depth = ImageBuffer<Luma<u16>, Vec<u16>>;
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
    let half = w.midpoint(0);
    let left = if name.starts_with('-') { -w } else { 0 };
    match name.trim_start_matches('-') {
        "brick" | "lit" | "broken" | "steel" | "plaster" | "door" | "open" | "picture" => {
            (left, -220)
        }
        "post" | "pipe" | "ladder" => (-half, -220),
        "rail" | "fence" | "lip" => (left, 22 - h),
        "stairs" | "flight" => (left + if left == 0 { -56 } else { 56 }, -304),
        "banister" => (left, -344),
        "deck" | "plank" | "asphalt" => (-56, -28),
        "wires" => (left, -219),
        "mains" => (left, -190),
        "bulb" => (-half, -150),
        "flare" => (-half, -120 - h.midpoint(0)),
        "gold" | "ice" | "ruby" => (-half, -130 - h.midpoint(0)),
        "litter" | "ripples" | "shade" | "slick" | "shine" | "cool" | "pool" | "smoke" => {
            (-half, -h.midpoint(0))
        }
        _ => (-half, 6 - h),
    }
}

/// Keep one decoded copy of each static piece and orientation.
fn sprite<'a, 'map>(atlas: &'a mut Atlas<'map>, lookup: (&'map str, i32)) -> Result<&'a RgbaImage> {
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
    let mut image = image::load_from_memory(assets::piece(key.strip_prefix('-').unwrap_or(&key))?)?
        .into_rgba8();
    if key.starts_with('-') {
        imageops::flip_horizontal_in_place(&mut image);
    }
    Ok(slot.insert(image))
}

struct Builder<'map> {
    base: RgbaImage,
    atlas: Atlas<'map>,
    motion: Motion,
    order: u16,
}

impl<'map> Builder<'map> {
    /// Save the frontmost solid surface. Translucent light cannot hide a character.
    fn paint(&mut self, name: &'map str, cell: Cell) -> Result<()> {
        self.order += 1;
        if self.order > 4096 {
            return Err("map exceeds 4096 pieces".into());
        }
        if self.motion.place(name, cell, self.order)? {
            return Ok(());
        }
        let art = sprite(&mut self.atlas, cell.key(name))?;
        let (x, y) = cell.centre();
        let (dx, dy) = offset(name, art);
        imageops::overlay(&mut self.base, art, x + dx, y + dy);
        if matches!(
            name.trim_start_matches('-'),
            "shade"
                | "slick"
                | "shine"
                | "cool"
                | "pool"
                | "smoke"
                | "gold"
                | "ruby"
                | "ice"
                | "flare"
        ) {
            return Ok(());
        }
        for (u, v, pixel) in art.enumerate_pixels() {
            if pixel.0.last().is_none_or(|a| *a < 128) {
                continue;
            }
            if let (Ok(col), Ok(row)) = (
                u32::try_from(x + dx + i64::from(u)),
                u32::try_from(y + dy + i64::from(v)),
            ) && let Some(slot) = self.motion.depth.get_pixel_mut_checked(col, row)
            {
                *slot = Luma([self.order]);
            }
        }
        Ok(())
    }
    /// Traverse each rectangle in map order.
    fn expand(&mut self, line: &'map str) -> Result<()> {
        let (name, [x, y, z, width, height]) = rectangle(line)?;
        for col in x..x + width {
            for row in y..y + height {
                self.paint(name, Cell { x: col, y: row, z })?;
            }
        }
        Ok(())
    }
}

/// Bake a layout, e.g. `assemble("@district\ndeck 0 0 1")` makes a raised landing.
pub(super) fn assemble(map: &str) -> Result<(RgbaImage, Motion)> {
    let mut builder = Builder {
        base: RgbaImage::from_pixel(1440, 810, Rgba([12, 13, 20, 255])),
        atlas: Atlas::new(),
        motion: Motion::new()?,
        order: 0,
    };
    for (index, line) in map.lines().enumerate().skip(1) {
        let content = line.split_once('#').map_or(line, |(text, _)| text).trim();
        if !content.is_empty() {
            builder
                .expand(content)
                .map_err(|err| format!("line {}: {err}", index + 1))?;
        }
    }
    if builder.order == 0 {
        return Err("empty district".into());
    }
    Ok((builder.base, builder.motion))
}
