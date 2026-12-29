//! Decode only the used action pages. Resolve bodies in depth after floor annotations.

use std::sync::OnceLock;

use image::{GenericImageView, Pixel, Rgba, RgbaImage, imageops};

use super::{Anchor, Bearing, Clip, Frame, Point, Pose, veil::Veil};
use crate::{
    Result,
    play::{Game, cast::Placement, controls::Bounds},
};

const SIDE: u32 = 128;
type Page = OnceLock<image::ImageResult<RgbaImage>>;

/// Each expansion is one embedded, lazily decoded page shared by all local viewers.
macro_rules! page {
    ($file:expr) => {{
        static SHEET: Page = OnceLock::new();
        SHEET
            .get_or_init(|| {
                image::load_from_memory(include_bytes!($file)).map(image::DynamicImage::into_rgba8)
            })
            .as_ref()
            .map_err(|e| format!("{}: {e}", $file).into())
    }};
}

macro_rules! body {
    ($actor:literal, $clip:expr) => {{
        match $clip {
            Clip::Pace | Clip::Rest => page!(concat!("art/", $actor, "-pace.png")),
            Clip::Rise | Clip::Descend | Clip::Rungs => {
                page!(concat!("art/", $actor, "-links.png"))
            }
            Clip::Fire => page!(concat!("art/", $actor, "-shoot.png")),
            Clip::Hurt => page!(concat!("art/", $actor, "-flinch.png")),
            Clip::Down => page!(concat!("art/", $actor, "-down.png")),
            _ => Err("invalid defender gesture".into()),
        }
    }};
}

macro_rules! operative {
    ($actor:literal, $clip:expr) => {{
        match $clip {
            Clip::Reach => page!(concat!("art/", $actor, "-use.png")),
            Clip::Reload => page!(concat!("art/", $actor, "-mag.png")),
            Clip::Brace => page!(concat!("art/", $actor, "-brace.png")),
            Clip::Strike => page!(concat!("art/", $actor, "-stun.png")),
            _ => body!($actor, $clip),
        }
    }};
}

fn sheet(slot: usize, clip: Clip) -> Result<&'static RgbaImage> {
    match slot {
        0 => operative!("onyx", clip),
        1 => operative!("silver", clip),
        _ => support(slot, clip),
    }
}

fn support(slot: usize, clip: Clip) -> Result<&'static RgbaImage> {
    match slot {
        2 => operative!("copper", clip),
        3 => operative!("indigo", clip),
        _ => defender(slot, clip),
    }
}
fn defender(slot: usize, clip: Clip) -> Result<&'static RgbaImage> {
    match slot {
        4 => body!("guard", clip),
        5 => body!("shield", clip),
        6 => body!("walker", clip),
        _ => page!("../../district/art/tenant.png"),
    }
}

impl Pose {
    const fn row(self) -> u32 {
        match self.clip {
            Clip::Rise => 0,
            Clip::Descend => 1,
            Clip::Rungs => 2,
            _ => self.facing.index(),
        }
    }
}

/// Share the eight-direction duty sheet with the guide's registered cast.
pub(super) fn turns() -> Result<&'static RgbaImage> { page!("../cast/art/turns.png") }

struct Player {
    guest: Option<Placement>,
    slot: usize,
    pose: Pose,
    origin: Point,
}

impl Player {
    /// A silhouette entering sight, or leaving a cut plane, also fades its shadow.
    fn shadow<'a>(&self, shade: &'a RgbaImage) -> std::borrow::Cow<'a, RgbaImage> {
        let alpha = self.pose.alpha;
        if alpha == 255 {
            return std::borrow::Cow::Borrowed(shade);
        }
        let mut tinted = shade.clone();
        for pixel in tinted.pixels_mut() {
            pixel.apply_with_alpha(
                |v| v,
                |a| {
                    u8::try_from((u16::from(a) * u16::from(alpha)).div_euclid(255))
                        .unwrap_or_default()
                },
            );
        }
        std::borrow::Cow::Owned(tinted)
    }

    /// The light under a wide chassis lands on the floor at each wheel's depth.
    fn ground(&self, game: &Game, out: &mut RgbaImage, post: Placement) -> Result<()> {
        let (mask, (u, v)) = game.contact_art(post.actor)?;
        for (x, y, mut pixel) in mask.pixels().filter(|(_, _, p)| p.0[3] > 0) {
            let row = i32::try_from(y)? - v;
            let point = (self.origin.0 + i32::try_from(x)? - u, self.origin.1 + row);
            let (Ok(col), Ok(line)) = (u32::try_from(point.0), u32::try_from(point.1)) else {
                continue;
            };
            if let Some(dest) = out.get_pixel_mut_checked(col, line)
                && !game.covered(point, self.pose.foot.depth + 2 * row)
            {
                let weight = u16::from(pixel.0[3]) * u16::from(self.pose.alpha);
                pixel.0[3] = u8::try_from(weight.div_euclid(255))?;
                dest.blend(&pixel);
            }
        }
        Ok(())
    }

    /// Move shoulders and the sling by a pixel while keeping boots planted.
    fn breath(&self, game: &Game) -> i32 {
        if self.guest.is_some()
            || game.feedback.reduced
            || (self.slot == 6 && game.battle.map.cast.defender(self.slot).is_some())
            || !matches!(self.pose.clip, Clip::Rest | Clip::Brace)
        {
            return 0;
        }
        let t = game
            .last_tick
            .unwrap_or_default()
            .wrapping_add(self.slot * 17)
            .rem_euclid(108);
        i32::from((21..74).contains(&t)) + i32::from((33..61).contains(&t))
    }

    /// Some firing frames contain several painted bursts. Recoil the steady
    /// torso instead, using the same bearing and planted boots.
    fn shooting_pose(&self, g: &Game) -> (Pose, i32) {
        let mut pose = self.pose;
        if pose.clip != Clip::Fire || g.flashes() || g.battle.map.cast.defender(self.slot).is_some()
        {
            return (pose, 0);
        }
        let lift = match pose.image {
            2 | 5 => 1,
            3 | 4 => 3,
            _ => 0,
        };
        pose.clip = Clip::Rest;
        pose.image = 0;
        (pose, lift)
    }

    /// Build a stationary player at the centre of its physical supports.
    fn guest(g: &Game, place: Placement) -> Option<Self> {
        let alpha = g.strength(place.at.2);
        let foot = place.anchor();
        (alpha > 0).then_some(Self {
            guest: Some(place),
            slot: 7,
            pose: Pose {
                foot,
                clip: Clip::Rest,
                image: 0,
                facing: Bearing::default(),
                alpha,
            },
            origin: g.camera.window.project(foot.point),
        })
    }

    /// Keep compact battles and the original squad on their authored action pages.
    fn stock(&self, g: &Game, pose: Pose) -> Result<(image::SubImage<&'static RgbaImage>, Point)> {
        let (page, row) = if pose.clip == Clip::Fire && g.patrol_lift(self.slot, pose.facing) {
            let patrol: Result<&RgbaImage> = page!("../cast/art/motion/patrol.png");
            (patrol?, 0)
        } else {
            (sheet(self.slot, pose.clip)?, pose.row())
        };
        let (w, h) = if self.slot >= 7 {
            page.dimensions()
        } else {
            (SIDE, SIDE)
        };
        // The squad's twelve-pose loops use the same gait clock as the full-rate cast.
        let column = (pose.image * 12).div_euclid(pose.clip.period());
        if (row + 1) * h > page.height() || (column + 1) * w > page.width() {
            return Err(format!("invalid frame {:?} for slot {}", pose, self.slot).into());
        }
        let tile = imageops::crop_imm(page, column * w, row * h, w, h);
        Ok((
            tile,
            (
                i32::try_from(w.midpoint(0))?,
                if self.slot >= 7 { 91 } else { 111 },
            ),
        ))
    }

    /// Choose one drawing and ground registration for the whole depth pass.
    fn source<'a>(
        &self,
        g: &'a Game,
        frame: &Frame,
        pose: Pose,
    ) -> Result<super::reels::Drawing<'a>> {
        if let Some(post) = self.guest {
            return g.post_art(post.actor);
        }
        if let Some(person) = g.battle.map.cast.defender(self.slot) {
            return g.defender_art(person, self.slot, frame);
        }
        self.stock(g, pose)
    }

    fn paint(&self, g: &Game, frame: &Frame, out: &mut RgbaImage) -> Result<()> {
        let (pose, recoil) = self.shooting_pose(g);
        let (tile, (cx, cy)) = self.source(g, frame, pose)?;
        let left = self.origin.0 - cx;
        let top = self.origin.1 - cy;
        let bounds = Bounds(
            left,
            top - 4,
            i32::try_from(tile.width())?,
            i32::try_from(tile.height())? + 4,
        );
        let veil = self.guest.map_or_else(Veil::default, |_| {
            Veil::over(g, frame, self.pose.foot.depth, bounds)
        });
        let breathing = self.breath(g) + recoil;
        let belt = cy - 16;
        for (x, y, pixel) in tile.pixels() {
            if pixel.0.last() == Some(&0) {
                continue;
            }
            let py = i32::try_from(y)?;
            let rise = (breathing * (belt - py).clamp(0, 45)).div_euclid(45);
            let col = left + i32::try_from(x)?;
            let row = top + py - rise;
            self.texel(g, out, veil.tint((col, row), pixel));
            if rise > (breathing * (belt - 1 - py).clamp(0, 45)).div_euclid(45) {
                self.texel(g, out, veil.tint((col, row + 1), pixel));
            }
        }
        Ok(())
    }

    /// Use a subdued blue silhouette for an observed person behind solid cover.
    fn texel(&self, g: &Game, im: &mut RgbaImage, ((x, y), pixel): (Point, Rgba<u8>)) {
        let (Ok(col), Ok(row)) = (u32::try_from(x), u32::try_from(y)) else {
            return;
        };
        let Some(dest) = im.get_pixel_mut_checked(col, row) else {
            return;
        };
        let [red, green, blue, opacity] = pixel.0;
        let strength = u16::from(self.pose.alpha) * u16::from(opacity);
        let alpha = u8::try_from(strength.div_euclid(255)).unwrap_or_default();
        let offset = self.guest.map_or(0, |post| {
            crate::district::support_depth(post.actor.span, (x - self.origin.0, y - self.origin.1))
        });
        if g.covered((x, y), i64::from(self.pose.foot.depth) + offset) {
            dest.blend(&Rgba([
                78 + red.midpoint(0),
                117 + green.midpoint(0),
                127 + blue.midpoint(0),
                alpha.div_euclid(3),
            ]));
        } else {
            dest.blend(&Rgba([red, green, blue, alpha]));
        }
    }
}

impl Frame {
    /// A person is visible on the inspected floor or a link to that floor.
    pub(in crate::play) fn people<'a>(
        &'a self,
        g: &'a Game,
    ) -> impl Iterator<Item = (usize, Pose)> + 'a {
        let level = g.level;
        self.sight.cast().filter_map(move |(slot, u)| {
            let climbing =
                self.active(slot) && (slot < 4 || self.travelling == Some((slot, level)));
            let mut pose = self.pose(slot)?;
            if !climbing {
                let faded = u16::from(pose.alpha) * u16::from(g.strength(u.pos.2));
                pose.alpha = u8::try_from(faded.div_euclid(255)).ok()?;
            }
            (pose.alpha > 0).then_some((slot, pose))
        })
    }
}

impl Game {
    /// Paint shadows, followed by all bodies in one depth order including civilians.
    pub(in crate::play) fn paint_cast(&self, im: &mut RgbaImage, frame: &Frame) -> Result<()> {
        let people = frame.people(self);
        let bystanders = frame
            .sight
            .residents
            .into_iter()
            .flatten()
            .filter(|p| !self.battle.map.expanded && self.strength(p.2) > 0)
            .map(|p| {
                (
                    7,
                    Pose {
                        foot: Anchor::from(p),
                        clip: Clip::Rest,
                        image: 0,
                        facing: Bearing::default(),
                        alpha: self.strength(p.2),
                    },
                )
            });
        let mut cast = people
            .chain(bystanders)
            .map(|(slot, pose)| Player {
                guest: None,
                slot,
                pose,
                origin: self.camera.window.project(pose.foot.point),
            })
            .collect::<Vec<_>>();
        cast.extend(
            self.battle
                .map
                .cast
                .visible(&frame.sight)
                .filter_map(|p| Player::guest(self, p)),
        );
        cast.sort_by_key(|p| p.pose.foot.depth);
        let shadow: Result<&RgbaImage> = page!("../../art/contact.png");
        let shade = shadow?;
        for p in &cast {
            if let Some(post) = p.guest {
                p.ground(self, im, post)?;
            } else if p.pose.clip != Clip::Rungs && !self.covered(p.origin, p.pose.foot.depth) {
                let contact = p.shadow(shade);
                imageops::overlay(
                    im,
                    contact.as_ref(),
                    i64::from(p.origin.0) - 80,
                    i64::from(p.origin.1) - 26,
                );
            }
        }
        for p in cast {
            p.paint(self, frame, im)?;
        }
        Ok(())
    }
}
