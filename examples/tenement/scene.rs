//! Expand map rectangles into depth-ordered isometric stamps.

use std::{collections::HashMap, error::Error, sync::Arc};

use image::{Rgba, RgbaImage, imageops};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
type Atlas = HashMap<String, Arc<Vec<RgbaImage>>>;

pub(super) struct Scene(Vec<Stamp>);

struct Stamp {
    depth: (i32, bool, i32, i32),
    left: i64,
    top: i64,
    frames: Arc<Vec<RgbaImage>>,
}

/// Decode the selected strip once per orientation.
fn decode(name: &str) -> Result<Vec<RgbaImage>> {
    let key = name.strip_prefix('-').unwrap_or(name);
    let bytes: &[u8] = match key {
        "amber" => include_bytes!("art/amber.png"),
        "blue" => include_bytes!("art/blue.png"),
        "boards" => include_bytes!("art/boards.png"),
        "boiler" => include_bytes!("art/boiler.png"),
        "cabinet" => include_bytes!("art/cabinet.png"),
        "copper" => include_bytes!("art/copper.png"),
        "crate" => include_bytes!("art/crate.png"),
        "door" => include_bytes!("art/door.png"),
        "drain" => include_bytes!("art/drain.png"),
        "furnace" => include_bytes!("art/furnace.png"),
        "guard" => include_bytes!("art/guard.png"),
        "indigo" => include_bytes!("art/indigo.png"),
        "ladder" => include_bytes!("art/ladder.png"),
        "lamp" => include_bytes!("art/lamp.png"),
        "masonry" => include_bytes!("art/masonry.png"),
        "mesh" => include_bytes!("art/mesh.png"),
        "onyx" => include_bytes!("art/onyx.png"),
        "paving" => include_bytes!("art/paving.png"),
        "radiator" => include_bytes!("art/radiator.png"),
        "rail" => include_bytes!("art/rail.png"),
        "red" => include_bytes!("art/red.png"),
        "shadow" => include_bytes!("art/shadow.png"),
        "silver" => include_bytes!("art/silver.png"),
        "sofa" => include_bytes!("art/sofa.png"),
        "steel" => include_bytes!("art/steel.png"),
        "stucco" => include_bytes!("art/stucco.png"),
        "truck" => include_bytes!("art/truck.png"),
        "turbine" => include_bytes!("art/turbine.png"),
        "valves" => include_bytes!("art/valves.png"),
        "walker" => include_bytes!("art/walker.png"),
        "window" => include_bytes!("art/window.png"),
        "stairs" => include_bytes!("art/stairs.png"),
        "sconce" => include_bytes!("art/sconce.png"),
        "wet" => include_bytes!("art/wet.png"),
        _ => return Err(format!("unknown tile {name}").into()),
    };
    let strip = image::load_from_memory(bytes)?.into_rgba8();
    let width = match key {
        "walker" | "silver" | "onyx" | "indigo" | "copper" | "guard" => strip.height(),
        _ => strip.width(),
    };
    let mut frames = Vec::new();
    for x in (0..strip.width()).step_by(width as usize) {
        let mut frame = imageops::crop_imm(&strip, x, 0, width, strip.height()).to_image();
        if name.starts_with('-') {
            imageops::flip_horizontal_in_place(&mut frame);
        }
        frames.push(frame);
    }
    Ok(frames)
}

/// Place sprites by their feet and wall panels along either rear edge.
fn stamp(name: &str, frames: Arc<Vec<RgbaImage>>, [x, y, z]: [i32; 3]) -> Result<Stamp> {
    let frame = frames.first().ok_or("empty strip")?;
    let (width, height) = frame.dimensions();
    let (dx, dy, order) = match name.trim_start_matches('-') {
        "wet" | "paving" | "boards" | "mesh" | "drain" => (0, 16, 0),
        "sconce" => (16, -16, 3),
        "stairs" => (-32, 16, 2),
        "amber" | "blue" | "red" | "shadow" => (0, i64::from(height.midpoint(0)), 3),
        _ if width == 32 => (if name.starts_with('-') { -16 } else { 16 }, 0, 1),
        _ => (0, 4, 2),
    };
    Ok(Stamp {
        depth: (z, order != 0, x + y, order),
        left: i64::from(408 + 32 * (x - y) + dx) - i64::from(width.midpoint(0)),
        top: i64::from(78 + 16 * (x + y) - 96 * z) + dy - i64::from(height),
        frames,
    })
}

/// Reject large rectangles before allocating their stamps.
fn expand(line: &str, atlas: &mut Atlas, stamps: &mut Vec<Stamp>) -> Result<()> {
    let mut fields = line.split_whitespace();
    let name = fields.next().ok_or("missing name")?;
    let values = fields
        .map(str::parse::<i32>)
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let (x, y, z, width, height) = match *values.as_slice() {
        [x, y, z] => (x, y, z, 1, 1),
        [x, y, z, width, height] => (x, y, z, width, height),
        _ => return Err("expected name x y z [width height]".into()),
    };
    if !values.iter().all(|v| (-64..=64).contains(v)) || width.min(height) < 1 {
        return Err("invalid rectangle".into());
    }
    if !atlas.contains_key(name) {
        atlas.insert(name.to_owned(), Arc::new(decode(name)?));
    }
    let frames = atlas.get(name).ok_or("missing strip")?;
    for col in x..x + width {
        for row in y..y + height {
            if stamps.len() >= 4096 {
                return Err("map exceeds 4096 stamps".into());
            }
            stamps.push(stamp(name, Arc::clone(frames), [col, row, z])?);
        }
    }
    Ok(())
}

impl Scene {
    /// Parse one layout, for example `Scene::parse("boards 1 2 0")` places one floor.
    pub(super) fn parse(map: &str) -> Result<Self> {
        let mut atlas = Atlas::new();
        let mut stamps = Vec::new();
        for (index, line) in map.lines().enumerate() {
            let content = line
                .split_once('#')
                .map_or(line, |(before, _)| before)
                .trim();
            if !content.is_empty() {
                expand(content, &mut atlas, &mut stamps)
                    .map_err(|err| format!("line {}: {err}", index + 1))?;
            }
        }
        if stamps.is_empty() {
            return Err("empty map".into());
        }
        stamps.sort_by_key(|item| item.depth);
        Ok(Self(stamps))
    }

    /// Compose a frame. For example `scene.draw(0)` shows the initial pose.
    pub(super) fn draw(&self, tick: usize) -> RgbaImage {
        let mut output = RgbaImage::from_pixel(864, 512, Rgba([13, 16, 26, 255]));
        for item in &self.0 {
            let index = tick.rem_euclid(item.frames.len());
            if let Some(frame) = item.frames.get(index) {
                imageops::overlay(&mut output, frame, item.left, item.top);
            }
        }
        rain(&mut output, tick);
        output
    }
}

/// Stagger thin, cool highlights across the exposed street.
fn rain(image: &mut RgbaImage, tick: usize) {
    let phase = u32::try_from(tick.rem_euclid(512)).unwrap_or_default();
    for i in 0..470_u32 {
        let x = (i * 173 + i * i * 13 + phase * 3).rem_euclid(512);
        let y = (i * 97 + i * i * 7 + phase * 29).rem_euclid(512);
        for j in 0..5 {
            if let Some(pixel) = image.get_pixel_mut_checked(x + u32::from(j >= 3), y + j) {
                pixel
                    .0
                    .iter_mut()
                    .take(3)
                    .for_each(|channel| *channel = channel.saturating_add(28));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    //! Exercise actual bundled pixels, including animation without rain.

    use rstest::rstest;

    use super::*;

    #[rstest]
    fn animated_strips(
        #[values("silver", "copper", "indigo", "onyx", "guard", "walker")] name: &str,
    ) -> Result<()> {
        let frames = decode(name)?;
        assert_eq!(frames.len(), 4, "{name} needs a four-frame loop");
        let scene = Scene::parse(&format!("{name} 9 2 0"))?;
        let sample = |tick| imageops::crop_imm(&scene.draw(tick), 570, 150, 120, 120).to_image();
        assert_ne!(sample(0), sample(1), "{name} must move outside the rain");
        assert_eq!(sample(0), sample(4), "{name} must loop");
        Ok(())
    }

    #[rstest]
    fn reject_invalid_maps(
        #[values(
            "",
            "void 0 0 0",
            "wet 0 0",
            "mesh 0 0 0 0 1",
            "wet 0 0 0 64 64\nrail 1 2 3"
        )]
        map: &str,
    ) {
        assert!(Scene::parse(map).is_err(), "invalid layout accepted: {map}");
    }

    #[test]
    fn rectangle_matches_individual_tiles() -> Result<()> {
        let rectangle = Scene::parse("boards 4 2 1 2 1\n-guard 5 2 1")?;
        let singles = Scene::parse("-guard 5 2 1\nboards 4 2 1\nboards 5 2 1")?;
        assert!(
            rectangle.draw(0) == singles.draw(0),
            "floor must remain behind the guard"
        );
        Ok(())
    }

    #[test]
    fn layouts_differ() -> Result<()> {
        let raid = crate::layout("raid")?;
        let service = crate::layout("service")?;
        assert!(
            raid.draw(0) != service.draw(0),
            "alternative layout must change pixels"
        );
        Ok(())
    }
}
