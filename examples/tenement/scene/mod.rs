//! Expand map rectangles into depth-ordered isometric stamps.

mod weather;
mod window;

use std::{collections::HashMap, error::Error, sync::Arc};

use image::{Rgba, RgbaImage, imageops};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
type Atlas = HashMap<String, Arc<Vec<RgbaImage>>>;

pub(super) struct Scene {
    base: RgbaImage,
    rain: Option<u32>,
    pub(super) district: Option<crate::district::Motion>,
    stamps: Vec<Stamp>,
}

struct Stamp {
    depth: (i32, bool, i32, i32),
    left: i64,
    top: i64,
    frames: Arc<Vec<RgbaImage>>,
}

/// Decode the selected strip once per orientation.
fn decode(name: &str, native: bool) -> Result<Vec<RgbaImage>> {
    let key = name.strip_prefix('-').unwrap_or(name);
    let bytes = crate::catalogue::artwork(key)?;
    let strip = image::load_from_memory(bytes)?.into_rgba8();
    let animated = has_animation(key);
    let width = if animated {
        strip.height()
    } else {
        strip.width()
    };
    if animated && strip.dimensions() != (768, 192) {
        return Err(format!("invalid animation strip {key}").into());
    }
    Ok((0..strip.width())
        .step_by(width as usize)
        .map(|x| orient_frame(&strip, (x, width), name, animated && !native))
        .collect())
}

/// The registered shot and close-up actors use four poses in one strip.
fn has_animation(key: &str) -> bool {
    key.starts_with("close-")
        || matches!(
            key,
            "walker"
                | "silver"
                | "onyx"
                | "indigo"
                | "copper"
                | "guard"
                | "pearl"
                | "sentry"
                | "parked"
                | "folded"
        )
}

/// Orient one frame and scale only the small-map actor poses.
fn orient_frame(strip: &RgbaImage, (x, width): (u32, u32), name: &str, small: bool) -> RgbaImage {
    let mut frame = imageops::crop_imm(strip, x, 0, width, strip.height()).to_image();
    if name.starts_with('-') {
        imageops::flip_horizontal_in_place(&mut frame);
    }
    if small {
        frame = imageops::resize(&frame, 72, 72, imageops::FilterType::Lanczos3);
    }
    frame
}

/// Place sprites by their feet and wall panels along either rear edge.
fn stamp(name: &str, frames: Arc<Vec<RgbaImage>>, [x, y, z]: [i32; 3]) -> Result<Stamp> {
    let frame = frames.first().ok_or("empty strip")?;
    let (width, height) = frame.dimensions();
    let (dx, dy, order) = match name.trim_start_matches('-') {
        "wet" | "paving" | "boards" | "mesh" | "drain" => (0, 16, 0),
        "sconce" => (16, -16, 3),
        "stairs" => (-32, 16, 2),
        "shadow" => (0, i64::from(height.midpoint(0)), 1),
        "amber" | "blue" | "red" => (0, i64::from(height.midpoint(0)), 3),
        _ if width == 32 => (if name.starts_with('-') { -16 } else { 16 }, 0, 1),
        _ => (0, 4, 2),
    };
    Ok(Stamp {
        depth: (
            z,
            order != 0,
            x + y - if name == "stairs" { 2 } else { 0 },
            order,
        ),
        left: i64::from(408 + 32 * (x - y) + dx) - i64::from(width.midpoint(0)),
        top: i64::from(78 + 16 * (x + y) - 96 * z) + dy - i64::from(height),
        frames,
    })
}

/// Validate one placement, defaulting e.g. `deck 1 2 0` to a single cell.
pub(super) fn rectangle(line: &str) -> Result<(&str, [i32; 5])> {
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
    Ok((name, [x, y, z, width, height]))
}

/// Expand a small grid rectangle into individual stamps.
fn expand(line: &str, atlas: &mut Atlas, stamps: &mut Vec<Stamp>) -> Result<()> {
    let (name, [x, y, z, width, height]) = rectangle(line)?;
    if !atlas.contains_key(name) {
        atlas.insert(name.to_owned(), Arc::new(decode(name, false)?));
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

/// Register one full-resolution layer by its bottom centre.
fn register(line: &str, atlas: &mut Atlas, stamps: &mut Vec<Stamp>) -> Result<()> {
    let fields = line.split_whitespace().collect::<Vec<_>>();
    let &[name, x, y] = fields.as_slice() else {
        return Err("expected name x y".into());
    };
    if stamps.len() >= 256 {
        return Err("too many registered layers".into());
    }
    if !atlas.contains_key(name) {
        atlas.insert(name.to_owned(), Arc::new(decode(name, true)?));
    }
    let frames = atlas.get(name).ok_or("missing layer")?;
    let (width, height) = frames.first().ok_or("empty layer")?.dimensions();
    stamps.push(Stamp {
        depth: (0, false, 0, 0),
        left: i64::from(x.parse::<i32>()?) - i64::from(width.midpoint(0)),
        top: i64::from(y.parse::<i32>()?) - i64::from(height),
        frames: Arc::clone(frames),
    });
    Ok(())
}

impl Scene {
    /// Return the framebuffer size, for example (864, 512) for a grid map.
    pub(super) fn dimensions(&self) -> (u32, u32) { self.base.dimensions() }

    /// Set a custom cutaway size, e.g. 2160 by 1215 for the wider city camera.
    pub(super) fn district_view(map: &str, size: (u32, u32)) -> Result<Self> {
        let (base, motion) = crate::district::assemble_at(map, size)?;
        Ok(Self {
            base,
            rain: match map.lines().next() {
                Some("@district dry") => None,
                Some("@district exposed") => Some(size.0),
                _ => Some(512),
            },
            stamps: Vec::new(),
            district: Some(motion),
        })
    }

    /// Parse one layout, for example `Scene::parse("boards 1 2 0")` places one floor.
    pub(super) fn parse(map: &str) -> Result<Self> {
        let header = map.lines().next();
        if matches!(
            header,
            Some("@district" | "@district dry" | "@district exposed")
        ) {
            return Self::district_view(map, (1440, 810));
        }
        let registered = map.lines().next() == Some("@block");
        let place = if registered { register } else { expand };
        let mut atlas = Atlas::new();
        let mut stamps = Vec::new();
        for (index, line) in map.lines().enumerate().skip(usize::from(registered)) {
            let content = line
                .split_once('#')
                .map_or(line, |(before, _)| before)
                .trim();
            if !content.is_empty() {
                place(content, &mut atlas, &mut stamps)
                    .map_err(|err| format!("line {}: {err}", index + 1))?;
            }
        }
        if stamps.is_empty() {
            return Err("empty map".into());
        }
        let base = if registered {
            image::load_from_memory(include_bytes!("../art/block.png"))?.into_rgba8()
        } else {
            stamps.sort_by_key(|item| item.depth);
            RgbaImage::from_pixel(864, 512, Rgba([13, 16, 26, 255]))
        };
        Ok(Self {
            base,
            rain: Some(512),
            stamps,
            district: None,
        })
    }

    /// Set animation cadence in milliseconds, e.g. 80 for walking cycles.
    pub(super) const fn interval(&self) -> u64 { if self.district.is_some() { 80 } else { 160 } }

    /// Compose a frame. For example `scene.draw(0)` shows the initial pose.
    pub(super) fn draw(&self, tick: usize) -> RgbaImage {
        let mut output = self.base.clone();
        if let Some(motion) = &self.district {
            motion.draw(&mut output, tick);
        }
        for item in &self.stamps {
            let index = tick.rem_euclid(item.frames.len());
            if let Some(frame) = item.frames.get(index) {
                imageops::overlay(&mut output, frame, item.left, item.top);
            }
        }
        if let Some(width) = self.rain {
            weather::rain(&mut output, tick, width);
        }
        output
    }
}

#[cfg(test)]
mod tests {
    //! Exercise actual bundled pixels, including animation without rain.
    use rstest::rstest;

    use super::*;

    #[rstest]
    fn animated_strips(
        #[values(
            "silver", "copper", "indigo", "onyx", "guard", "walker", "sentry", "pearl", "parked",
            "folded"
        )]
        name: &str,
    ) {
        let frames = decode(name, false).expect("decode frames");
        assert_eq!(frames.len(), 4, "{name} needs a four-frame loop");
        let scene = Scene::parse(&format!("{name} 9 2 0")).expect("parse test scene");
        let sample = |tick| imageops::crop_imm(&scene.draw(tick), 570, 150, 120, 120).to_image();
        assert_ne!(sample(0), sample(1), "{name} must move outside the rain");
        assert_eq!(sample(0), sample(4), "{name} must loop");
    }

    #[rstest]
    fn reject_invalid_maps(
        #[values(
            "",
            "void 0 0 0",
            "@block\nguard 0 0 0",
            "@block\nvoid 0 0",
            "wet 0 0",
            "mesh 0 0 0 0 1",
            "wet 0 0 0 64 64\nrail 1 2 3"
        )]
        map: &str,
    ) {
        assert!(Scene::parse(map).is_err(), "invalid layout accepted: {map}");
    }

    #[test]
    fn rectangle_matches_individual_tiles() {
        let rectangle = Scene::parse("boards 4 2 1 2 1\n-guard 5 2 1").expect("parse test scene");
        let singles =
            Scene::parse("-guard 5 2 1\nboards 4 2 1\nboards 5 2 1").expect("parse test scene");
        assert!(
            rectangle.draw(0) == singles.draw(0),
            "floor must remain behind the guard"
        );
    }

    #[test]
    fn registered_scene_has_independent_actors() {
        let view = crate::commands::layout("infiltration").expect("parse fixture layout");
        assert_eq!(view.dimensions(), (1672, 941), "preserve the source frame");
        let actors = view
            .stamps
            .iter()
            .filter(|stamp| stamp.frames.len() == 4)
            .count();
        assert_eq!(
            actors, 12,
            "expect five operatives, five guards and two loaders"
        );
        let before = view.draw(0);
        let after = view.draw(1);
        for (x, y) in [
            (688, 165),
            (612, 455),
            (1006, 360),
            (1320, 500),
            (988, 745),
            (1436, 143),
            (1559, 380),
            (1264, 148),
        ] {
            let sample =
                |image: &RgbaImage| imageops::crop_imm(image, x - 45, y - 46, 90, 92).to_image();
            assert!(
                sample(&before) != sample(&after),
                "actor at {x},{y} must be animated"
            );
        }
    }

    #[test]
    fn layouts_differ() {
        let raid = crate::commands::layout("raid").expect("parse fixture layout");
        let service = crate::commands::layout("service").expect("parse fixture layout");
        assert!(
            raid.draw(0) != service.draw(0),
            "alternative layout must change pixels"
        );
    }
}

#[cfg(test)]
mod coverage {
    //! Verify assembled tiles and native placement with the real exports.
    use rstest::rstest;

    use super::*;

    #[rstest]
    fn opaque_ground_has_no_pinholes(#[values("boards", "wet")] material: &str) {
        let patch = Scene::parse(&format!("{material} 1 1 0 10 10")).expect("parse test scene");
        let frame = patch.draw(0);
        for x in 285..530 {
            for y in 194..315 {
                assert_ne!(
                    frame.get_pixel(x, y),
                    &Rgba([13, 16, 26, 255]),
                    "visible gap in {material} at {x},{y}"
                );
            }
        }
    }

    #[test]
    fn moving_an_actor_restores_the_backdrop() {
        let original = Scene::parse("@block\nclose-silver 690 242").expect("parse test scene");
        let moved = Scene::parse("@block\nclose-silver 990 400").expect("parse test scene");
        let region = |frame: &RgbaImage| imageops::crop_imm(frame, 594, 50, 192, 192).to_image();
        let clear = region(&original.base);
        assert!(
            region(&original.draw(0)) != clear,
            "silver should occupy the landing"
        );
        assert!(
            region(&moved.draw(0)) == clear,
            "moving silver must clear the landing"
        );
    }
}
