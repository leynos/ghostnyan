//! Travel and gesture loops using the current foot position for occlusion.

use std::collections::HashMap;

use image::{Luma, Pixel, RgbaImage, imageops};

use super::{Cell, Depth, Glass, assets};
use crate::Result;

const MUZZLE_OFFSET: i64 = 15;

struct Actor {
    name: String,
    origin: (i64, i64),
    distance: i64,
}

pub(crate) struct Motion {
    pub(super) depth: Depth,
    pub(crate) glass: Box<Glass>,
    actors: Vec<Actor>,
    beam: RgbaImage,
    shadow: RgbaImage,
    strips: HashMap<String, RgbaImage>,
}

/// Select motion artwork separately from the architectural palette.
fn animation(key: &str) -> Result<Option<&'static [u8]>> {
    match key {
        "patrol" => Ok(Some(assets::piece("forward")?)),
        "tenant" | "shield" | "sparks" | "glints" | "pulse" | "p.torrent" | "signal" | "scope"
        | "lift" | "ascend" | "recon" => Ok(Some(assets::piece(key)?)),
        "pearl" | "onyx" | "silver" | "copper" | "indigo" | "guard" | "sentry" | "walker"
        | "parked" => Ok(Some(crate::catalogue::artwork(key)?)),
        _ => Ok(None),
    }
}

/// Return frame, travel and facing for one loop. The patrol pauses to turn.
fn pose(key: &str, tick: u32) -> (u32, i64, i64, bool) {
    let phase = tick.rem_euclid(96);

    match key {
        "tenant" | "shield" => (0, 0, 0, false),
        "sparks" | "glints" | "pulse" | "p.torrent" => (tick.rem_euclid(16), 0, 0, false),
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
    pub(super) fn new(size: (u32, u32)) -> Result<Self> {
        Ok(Self {
            beam: image::load_from_memory(crate::catalogue::artwork("beam")?)?.into_rgba8(),
            shadow: image::load_from_memory(crate::catalogue::artwork("contact")?)?.into_rgba8(),
            depth: Depth::from_pixel(size.0, size.1, Luma([i64::MIN])),
            glass: Box::default(),
            actors: Vec::new(),
            strips: HashMap::new(),
        })
    }

    /// Claim animated names such as `patrol`, leaving static names to the builder.
    pub(super) fn place(&mut self, name: &str, cell: Cell) -> Result<bool> {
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
            distance: cell.distance(),
        });
        Ok(true)
    }

    /// Compose moving frames, e.g. tick 16 advances a patrol by one cell.
    pub(crate) fn draw(&self, output: &mut RgbaImage, tick: usize) {
        self.draw_at(output, tick, (0, 0));
    }

    /// Sample the source depth buffer, e.g. to ghost an obscured marker.
    pub(crate) fn surface(&self, (x, y): (i32, i32)) -> Option<i64> {
        let &Luma([d]) = self
            .depth
            .get_pixel_checked(x.try_into().ok()?, y.try_into().ok()?)?;
        Some(d)
    }

    /// Sample a translucent pane only when it stands in front of an actor.
    pub(crate) fn foreground_glass(
        &self,
        (x, y): (i32, i32),
        actor_depth: i64,
    ) -> Option<image::Rgba<u8>> {
        let at = (u32::try_from(x).ok()?, u32::try_from(y).ok()?);
        self.glass
            .get(&at)
            .and_then(|&(depth, ink)| (depth > actor_depth).then_some(ink))
    }

    /// Crop ambient effects with the same source origin as the baked artwork.
    pub(crate) fn draw_at(&self, output: &mut RgbaImage, tick: usize, offset: (i32, i32)) {
        let time = u32::try_from(tick.rem_euclid(480)).unwrap_or_default();
        let mut poses: Vec<_> = self
            .actors
            .iter()
            .map(|actor| actor.position(time))
            .collect();
        poses.sort_by_key(|pose| pose.distance);
        for pass in [Pass::Contact, Pass::Light, Pass::Body] {
            for pose in &poses {
                let mut canvas = Canvas {
                    out: output,
                    depth: &self.depth,
                    distance: pose.distance,
                    pass,
                    offset,
                };
                self.draw_layer(&mut canvas, pose);
            }
        }
    }

    /// Every pass uses the same foot pivot and facing.
    fn draw_layer(&self, canvas: &mut Canvas<'_>, pose: &Position<'_>) {
        match canvas.pass {
            Pass::Contact => self.draw_contact(canvas, pose),
            Pass::Light => self.draw_light(canvas, pose),
            Pass::Body => self.draw_body(canvas, pose),
        }
    }

    /// Effects cast no contact shadow; actors keep theirs at the foot pivot.
    fn draw_contact(&self, canvas: &mut Canvas<'_>, pose: &Position<'_>) {
        if !matches!(pose.key, "sparks" | "glints" | "pulse" | "p.torrent") {
            canvas.blit(&self.shadow, (pose.x - 80, pose.y - 26), false);
        }
    }

    /// Attach the torch to the muzzle on either facing.
    fn draw_light(&self, canvas: &mut Canvas<'_>, pose: &Position<'_>) {
        if pose.back || !matches!(pose.key, "guard" | "patrol") {
            return;
        }
        let left = if pose.mirror {
            pose.x - i64::from(self.beam.width()) - MUZZLE_OFFSET
        } else {
            pose.x + MUZZLE_OFFSET
        };
        canvas.blit(&self.beam, (left, pose.y - 57), pose.mirror);
    }

    /// Crop the current pose from its strip and place it above the ground.
    fn draw_body(&self, canvas: &mut Canvas<'_>, pose: &Position<'_>) {
        let Some(strip) = self.strips.get(if pose.back { "return" } else { pose.key }) else {
            return;
        };
        let size = strip.height();
        let width = strip.width().min(size);
        let body = imageops::crop_imm(strip, pose.frame * width, 0, width, size);
        let bottom = match pose.key {
            "sparks" => -24,
            "pulse" => -50,
            "glints" => 90,
            "p.torrent" => 70,
            _ => 7,
        };
        canvas.blit(
            &*body,
            (
                pose.x - i64::from(width.midpoint(0)),
                pose.y + bottom - i64::from(size),
            ),
            pose.mirror,
        );
    }
}

#[derive(Clone, Copy)]
enum Pass {
    Contact,
    Light,
    Body,
}

struct Position<'a> {
    key: &'a str,
    frame: u32,
    back: bool,
    mirror: bool,
    x: i64,
    y: i64,
    distance: i64,
}

impl Actor {
    /// Stair travel moves towards the rear even when reflected horizontally.
    fn position(&self, time: u32) -> Position<'_> {
        let key = self.name.trim_start_matches('-');
        let (frame, dx, dy, back) = pose(key, time + self.delay());
        let mirror = self.name.starts_with('-');
        let distance = self.distance
            + if matches!(key, "ascend" | "recon") {
                28 - super::depth::climb(dx + 28)
            } else if key == "p.torrent" {
                128
            } else {
                dy * 2
            };
        Position {
            key,
            frame,
            back,
            mirror,
            x: self.origin.0 + if mirror { -dx } else { dx },
            y: self.origin.1 + dy,
            distance,
        }
    }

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
    pass: Pass,
    offset: (i32, i32),
    out: &'a mut RgbaImage,
    depth: &'a Depth,
    distance: i64,
}

impl Canvas<'_> {
    /// Resolve a signed canvas location only if no foreground surface hides it.
    fn visible_pixel(&mut self, col: i64, row: i64, along: u32) -> Option<&mut image::Rgba<u8>> {
        let u = u32::try_from(col).ok()?;
        let v = u32::try_from(row).ok()?;
        let &Luma([surface]) = self.depth.get_pixel_checked(u, v)?;
        // A torch follows the projected ground axis, advancing one depth unit
        // per column. A constant clip plane cuts the cone off horizontally.
        let reach = match self.pass {
            Pass::Light => i64::from(along) + MUZZLE_OFFSET,
            _ => 0,
        };
        if surface > self.distance + reach {
            return None;
        }
        self.out.get_pixel_mut_checked(
            u32::try_from(col - i64::from(self.offset.0)).ok()?,
            u32::try_from(row - i64::from(self.offset.1)).ok()?,
        )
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
            if let Some(dest) = self.visible_pixel(col, row, x) {
                dest.blend(&pixel);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    //! Assert the motion paths independently of changes in sprite silhouettes.
    use proptest::prelude::*;
    use rstest::rstest;

    use super::pose;

    type Family = (&'static str, u32, u32, (i64, i64), (i64, i64));

    const FAMILIES: [Family; 20] = [
        ("tenant", 1, 1, (0, 0), (0, 0)),
        ("shield", 1, 1, (0, 0), (0, 0)),
        ("sparks", 16, 16, (0, 0), (0, 0)),
        ("glints", 16, 16, (0, 0), (0, 0)),
        ("pulse", 16, 16, (0, 0), (0, 0)),
        ("patrol", 96, 16, (0, 112), (0, 56)),
        ("ascend", 160, 16, (-28, 196), (-290, 14)),
        ("recon", 160, 16, (-28, 196), (-290, 14)),
        ("signal", 48, 8, (0, 0), (0, 0)),
        ("scope", 48, 8, (0, 0), (0, 0)),
        ("lift", 48, 8, (0, 0), (0, 0)),
        ("pearl", 8, 4, (0, 0), (0, 0)),
        ("onyx", 8, 4, (0, 0), (0, 0)),
        ("silver", 8, 4, (0, 0), (0, 0)),
        ("copper", 8, 4, (0, 0), (0, 0)),
        ("indigo", 8, 4, (0, 0), (0, 0)),
        ("guard", 8, 4, (0, 0), (0, 0)),
        ("sentry", 8, 4, (0, 0), (0, 0)),
        ("walker", 8, 4, (0, 0), (0, 0)),
        ("parked", 8, 4, (0, 0), (0, 0)),
    ];

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(128))]
        #[test]
        fn every_animation_family_stays_in_its_loop(tick in any::<u32>()) {
            for (key, period, frames, x_range, y_range) in FAMILIES {
                let (frame, dx, dy, back) = pose(key, tick);
                prop_assert_eq!(
                    (frame, dx, dy, back), pose(key, tick.rem_euclid(period)),
                    "{} must repeat at its declared period for tick {}", key, tick
                );
                prop_assert!(frame < frames, "{key} frame {frame} exceeds {frames}");
                prop_assert!((x_range.0..=x_range.1).contains(&dx), "{key} x offset {dx}");
                prop_assert!((y_range.0..=y_range.1).contains(&dy), "{key} y offset {dy}");
                prop_assert_eq!(
                    back, key == "patrol" && tick.rem_euclid(96) >= 48,
                    "{} has an unexpected rear-facing pose at tick {}", key, tick
                );
            }
        }
    }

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
