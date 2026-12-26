//! Travel and gesture loops masked by later pieces in the authored cutaway.

use std::collections::HashMap;

use image::{Luma, Pixel, RgbaImage, imageops};

use super::{Cell, Depth, assets};
use crate::Result;

struct Actor {
    name: String,
    origin: (i64, i64),
    order: u16,
}

pub(crate) struct Motion {
    pub(super) depth: Depth,
    actors: Vec<Actor>,
    beam: RgbaImage,
    shadow: RgbaImage,
    strips: HashMap<String, RgbaImage>,
}

/// Select motion artwork separately from the architectural palette.
fn animation(key: &str) -> Result<Option<&'static [u8]>> {
    match key {
        "patrol" => Ok(Some(assets::piece("forward")?)),
        "signal" | "scope" | "lift" | "ascend" | "recon" => Ok(Some(assets::piece(key)?)),
        "pearl" | "onyx" | "silver" | "copper" | "indigo" | "guard" | "sentry" | "walker"
        | "parked" => Ok(Some(crate::catalogue::artwork(key)?)),
        _ => Ok(None),
    }
}

/// Return frame, travel and facing for one loop. The patrol pauses to turn.
fn pose(key: &str, tick: u32) -> (u32, i64, i64, bool) {
    let phase = tick.rem_euclid(96);

    match key {
        "patrol" => {
            let back = phase >= 48;
            let step = phase.rem_euclid(48).min(32);
            let d = i64::from(if back { 32 - step } else { step });
            (
                step.rem_euclid(16),
                (d * 112).div_euclid(32),
                (d * 56).div_euclid(32),
                back,
            )
        }
        "ascend" | "recon" => {
            let advance = tick.rem_euclid(160);
            let step = i64::from(advance.min(160 - advance).clamp(8, 72) - 8);
            (
                u32::try_from(step.rem_euclid(16)).unwrap_or_default(),
                -28 + (step * 224).div_euclid(64),
                14 - (step * 304).div_euclid(64),
                false,
            )
        }
        "signal" | "scope" | "lift" => {
            let step = phase.rem_euclid(48).min(24);
            (step.min(24 - step).min(7), 0, 0, false)
        }
        _ => (tick.div_euclid(2).rem_euclid(4), 0, 0, false),
    }
}

impl Motion {
    /// Start a blank mask for a district canvas, e.g. before placing its first deck.
    pub(super) fn new() -> Result<Self> {
        Ok(Self {
            beam: image::load_from_memory(crate::catalogue::artwork("beam")?)?.into_rgba8(),
            shadow: image::load_from_memory(crate::catalogue::artwork("contact")?)?.into_rgba8(),
            depth: Depth::new(1440, 810),
            actors: Vec::new(),
            strips: HashMap::new(),
        })
    }

    /// Claim animated names such as `patrol`, leaving static names to the builder.
    pub(super) fn place(&mut self, name: &str, cell: Cell, order: u16) -> Result<bool> {
        let key = name.strip_prefix('-').unwrap_or(name);
        let Some(bytes) = animation(key)? else {
            return Ok(false);
        };
        if self.actors.len() >= 64 {
            return Err("district exceeds 64 actors".into());
        }
        if !self.strips.contains_key(key) {
            let mut strip = image::load_from_memory(bytes)?.into_rgba8();
            if strip.height() == 192 {
                strip = imageops::resize(&strip, 536, 134, imageops::FilterType::Lanczos3);
            }
            self.strips.insert(key.to_owned(), strip);
            if key == "patrol" {
                self.strips.insert(
                    "return".into(),
                    image::load_from_memory(assets::piece("return")?)?.into_rgba8(),
                );
            }
        }
        self.actors.push(Actor {
            name: name.into(),
            origin: cell.centre(),
            order,
        });
        Ok(true)
    }

    /// Compose moving frames, e.g. tick 16 advances a patrol by one cell.
    pub(crate) fn draw(&self, output: &mut RgbaImage, tick: usize) {
        let time = u32::try_from(tick.rem_euclid(480)).unwrap_or_default();
        for actor in &self.actors {
            self.draw_actor(output, actor, time);
        }
    }

    /// Place the contact shadow, body and rifle light relative to one foot pivot.
    fn draw_actor(&self, out: &mut RgbaImage, actor: &Actor, time: u32) {
        let key = actor.name.trim_start_matches('-');
        let (frame, dx, dy, back) = pose(key, time + actor.delay());
        let Some(strip) = self.strips.get(if back { "return" } else { key }) else {
            return;
        };
        let mirror = actor.name.starts_with('-');
        let x = actor.origin.0 + if mirror { -dx } else { dx };
        let y = actor.origin.1 + dy;
        let size = strip.height();
        let body = imageops::crop_imm(strip, frame * size, 0, size, size);
        let mut canvas = Canvas {
            out,
            depth: &self.depth,
            order: actor.order,
        };
        canvas.blit(&self.shadow, (x - 80, y - 26), false);
        canvas.blit(
            &*body,
            (x - i64::from(size.midpoint(0)), y + 7 - i64::from(size)),
            mirror,
        );
        if !back && matches!(key, "guard" | "patrol") {
            canvas.blit(
                &self.beam,
                (x + if mirror { -211 } else { 15 }, y - 57),
                mirror,
            );
        }
    }
}

impl Actor {
    /// Stagger both stair routes and offset the foreground patrol by a stride.
    fn delay(&self) -> u32 {
        match self.name.trim_start_matches('-') {
            "recon" => 16,
            "ascend" => 4,
            "patrol" if self.origin.1 > 480 => 32,
            _ => 0,
        }
    }
}

struct Canvas<'a> {
    out: &'a mut RgbaImage,
    depth: &'a Depth,
    order: u16,
}

impl Canvas<'_> {
    /// Resolve a signed canvas location only if no foreground surface hides it.
    fn visible_pixel(&mut self, col: i64, row: i64) -> Option<&mut image::Rgba<u8>> {
        let u = u32::try_from(col).ok()?;
        let v = u32::try_from(row).ok()?;
        let &Luma([order]) = self.depth.get_pixel_checked(u, v)?;
        if order >= self.order {
            return None;
        }
        self.out.get_pixel_mut_checked(u, v)
    }

    /// Test coverage at the destination before alpha blending.
    fn blit(
        &mut self,
        art: &impl image::GenericImageView<Pixel = image::Rgba<u8>>,
        (left, top): (i64, i64),
        mirror: bool,
    ) {
        for (x, y, pixel) in art.pixels() {
            if pixel.0.last() == Some(&0) {
                continue;
            }
            let col = left + i64::from(if mirror { art.width() - 1 - x } else { x });
            let row = top + i64::from(y);
            if let Some(dest) = self.visible_pixel(col, row) {
                dest.blend(&pixel);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    //! Assert the motion paths independently of changes in sprite silhouettes.
    use rstest::rstest;

    use super::pose;

    #[rstest]
    #[case("patrol",0,(0,0,false))]
    #[case("patrol",32,(112,56,false))]
    #[case("patrol",48,(112,56,true))]
    #[case("patrol",80,(0,0,true))]
    #[case("ascend",8,(-28,14,false))]
    #[case("recon",72,(196,-290,false))]
    #[case("ascend",152,(-28,14,false))]
    fn path_anchors(#[case] name: &str, #[case] tick: u32, #[case] expected: (i64, i64, bool)) {
        let (_, x, y, back) = pose(name, tick);
        assert_eq!(
            (x, y, back),
            expected,
            "{name} must reach its anchor with the expected facing at tick {tick}"
        );
    }
}
