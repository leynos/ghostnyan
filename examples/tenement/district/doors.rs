//! Hinge an actual door leaf into the room. The cutaway keeps one open
//! background and only restores the pixels touched by the previous pose.
use std::borrow::Cow;

use image::{Luma, Pixel, Rgba, RgbaImage};

use super::{
    Cell,
    Depth,
    depth::{Light, Surface},
};

/// World coordinate of the front tile and the direction along the lintel.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Opening {
    pub front: (i32, i32),
    pub along_y: bool,
    pub level: i32,
    pub phase: u8,
}

/// Convert a projected bay to an exposed section or a deliberately broken wall.
/// For instance, a breached window has a ragged, one-square opening in the middle.
pub(super) fn finish(key: &str, art: &mut RgbaImage) {
    let style = key.split_once('.').map_or("", |(style, _)| style);
    if !matches!(style, "cut" | "breach") {
        return;
    }
    for (u, v, pixel) in art.enumerate_pixels_mut() {
        let elevation = (192 + u.div_euclid(2)).saturating_sub(v);
        let Some(cap) = remaining_height(style, u, v) else {
            continue;
        };
        if elevation > cap {
            *pixel = Rgba([0; 4]);
        } else if elevation + 3 >= cap && pixel.0[3] != 0 {
            *pixel = Rgba([133, 110, 87, 255]);
        }
    }
}

/// Frame coordinates in the original, unmirrored elevation, excluding the jamb.
fn panel(key: &str) -> Option<(u32, u32, u32)> {
    match key {
        "door.flat1" => Some((53, 121, 135)),
        "door.ward3" => Some((47, 116, 128)),
        "door.cells1" => Some((34, 116, 139)),
        _ => None,
    }
}

struct Leaf {
    cell: Cell,
    front: (i32, i32),
    along_y: bool,
    pin: i64,
    columns: Vec<Vec<Rgba<u8>>>,
}

struct Under {
    x: u32,
    y: u32,
    colour: Rgba<u8>,
    depth: Luma<i64>,
}

/// Translate a cropped storey back to its map coordinates and static light.
pub(super) struct Exposure<'a> {
    pub origin: (i32, i32),
    pub light: Option<&'a Light>,
    pub size: (u32, u32),
}

impl Exposure<'_> {
    /// Sample the closed door once, before the hinge starts moving.
    fn shade(&self, ink: Rgba<u8>, (left, bottom): (i64, i64), h: u32) -> Rgba<u8> {
        let Some(lamps) = self.light else { return ink };
        let (Ok(x), Ok(y)) = (u32::try_from(left), u32::try_from(bottom - i64::from(h))) else {
            return ink;
        };
        if x < self.size.0 && y < self.size.1 {
            lamps.shade(ink, (x, y), Surface::Wall)
        } else {
            ink
        }
    }
}

#[derive(Default)]
pub(super) struct Doors {
    leaves: Vec<Leaf>,
    last: Option<Vec<Opening>>,
    current: Vec<Opening>,
    under: Vec<Under>,
}

impl Doors {
    /// A lower door can remain visible in a cutaway after the squad goes upstairs.
    pub(super) fn separate<'a>(
        &mut self,
        (key, cell): (&str, Cell),
        art: &'a RgbaImage,
        exposure: &Exposure<'_>,
    ) -> Cow<'a, RgbaImage> {
        let Some((first, last, height)) =
            panel(key.trim_start_matches('-')).filter(|_| (-2..=0).contains(&cell.z))
        else {
            return Cow::Borrowed(art);
        };
        let mut jamb = art.clone();
        let along_y = key.starts_with('-');
        let front = (
            cell.x + exposure.origin.0 + i32::from(!along_y),
            cell.y + exposure.origin.1 + i32::from(along_y),
        );
        let mut leaf = Leaf {
            cell,
            front,
            along_y,
            pin: i64::from(last - 1),
            columns: Vec::new(),
        };
        for along in (first..last).rev() {
            let x = if along_y {
                art.width() - 1 - along
            } else {
                along
            };
            let foot = leaf.position(i64::from(along), i64::from(along));
            let mut column = Vec::new();
            for h in 1..=height {
                let y = 192 + along.div_euclid(2) - h;
                let pixel = jamb.get_pixel_mut(x, y);
                column.push(exposure.shade(*pixel, foot, h));
                *pixel = Rgba([0; 4]);
            }
            leaf.columns.push(column);
        }
        self.leaves.push(leaf);
        Cow::Owned(jamb)
    }

    /// Recover each overwritten pixel, including its previous depth.
    fn restore(&mut self, base: &mut RgbaImage, depth: &mut Depth) {
        for under in self.under.drain(..).rev() {
            base.put_pixel(under.x, under.y, under.colour);
            depth.put_pixel(under.x, under.y, under.depth);
        }
    }

    /// Dim captured leaves with the backing store, e.g. skip a missing mezzanine.
    pub(super) fn recede(&mut self) {
        for leaf in &mut self.leaves {
            for ink in leaf.columns.iter_mut().flatten() {
                *ink = super::dim(*ink);
            }
        }
    }

    /// Restore in reverse depth order so overlapping leaves never leave a trail.
    pub(super) fn paint(
        &mut self,
        base: &mut RgbaImage,
        depth: &mut Depth,
        active: impl IntoIterator<Item = Opening>,
    ) {
        if self.leaves.is_empty() {
            return;
        }
        self.current.clear();
        self.current.extend(active);
        if self.last.as_ref() == Some(&self.current) {
            return;
        }
        self.restore(base, depth);
        let last = self.last.get_or_insert_default();
        std::mem::swap(last, &mut self.current);
        let mut canvas = Canvas {
            base,
            depth,
            under: &mut self.under,
        };
        for leaf in &self.leaves {
            let phase = last
                .iter()
                .find(|o| {
                    o.front == leaf.front && o.along_y == leaf.along_y && o.level == leaf.cell.z
                })
                .map_or(0, |o| o.phase);
            leaf.paint(phase, &mut canvas);
        }
    }
}

impl Leaf {
    /// Project the two horizontal axes independently, including mirroring.
    fn position(&self, span: i64, distance: i64) -> (i64, i64) {
        let (x, y) = self.cell.centre();
        let dx = if self.along_y { -span - 1 } else { span };
        (x + dx, y - 28 + distance.div_euclid(2))
    }

    /// Rotate each column around the far hinge. At 45 degrees the leaf is
    /// edge-on. Beyond that point the adjacent plaster hides its back.
    fn paint(&self, phase: u8, canvas: &mut Canvas<'_>) {
        let Some(&(cos, sin)) =
            [(256, 0), (251, 50), (237, 98), (213, 142), (181, 181)].get(usize::from(phase))
        else {
            return;
        };
        let mut last = None;
        for (index, strip) in self.columns.iter().enumerate() {
            let n = i64::try_from(index).unwrap_or_default();
            let projected = self.pin - (n * (cos - sin) + 128).div_euclid(256);
            if last == Some(projected) {
                continue;
            }
            last = Some(projected);
            let distance = self.pin - (n * (cos + sin) + 128).div_euclid(256);
            let plane = self.cell.distance() - 56 + distance;
            canvas.column(self.position(projected, distance), plane, strip);
        }
    }
}

struct Canvas<'a> {
    base: &'a mut RgbaImage,
    depth: &'a mut Depth,
    under: &'a mut Vec<Under>,
}

impl Canvas<'_> {
    /// Occlude the revealed room and remember the exact displaced pixels.
    fn column(&mut self, (left, bottom): (i64, i64), plane: i64, strip: &[Rgba<u8>]) {
        let Ok(x) = u32::try_from(left) else { return };
        for (row, ink) in strip.iter().enumerate() {
            let Ok(y) = u32::try_from(bottom - 1 - i64::try_from(row).unwrap_or_default()) else {
                continue;
            };
            self.paint_pixel((x, y), plane, *ink);
        }
    }

    /// Save visible backing pixels before blending the leaf.
    fn paint_pixel(&mut self, (x, y): (u32, u32), plane: i64, ink: Rgba<u8>) {
        let Some(cell) = self.depth.get_pixel_mut_checked(x, y) else {
            return;
        };
        if cell.0[0] > plane || ink.0[3] == 0 {
            return;
        }
        let colour = self.base.get_pixel_mut(x, y);
        self.under.push(Under {
            x,
            y,
            colour: *colour,
            depth: *cell,
        });
        if ink.0[3] >= 128 {
            *cell = Luma([plane]);
        }
        colour.blend(&ink);
    }
}

/// Retain a low sill or a chipped shoulder around the gap.
fn remaining_height(style: &str, u: u32, v: u32) -> Option<u32> {
    let chip = (u * 17 + v.div_euclid(5) * 23).rem_euclid(7);
    match (style, u) {
        ("cut", _) => Some(20),
        (_, 56..112) => Some(chip),
        (_, 48..120) => Some(32 + chip * 7),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    //! Compare animated and static bays, including the depth hidden behind each leaf.
    use rstest::rstest;

    use super::Opening;
    use crate::district::{Motion, assemble};

    fn bay_map(style: &str, key: &str, along_y: bool, level: i32) -> String {
        let prefix = if along_y { "-" } else { "" };
        let bay = format!("{prefix}{style}.{key}");
        [
            "@district".into(),
            "@origin 3 -5 0".into(),
            format!("g.slab -2 -2 {level} 8 8"),
            format!("{bay} 0 0 {level}"),
            format!("{bay} 4 -4 {level}"),
        ]
        .join("\n")
    }

    fn assert_independent_leaf(
        (base, motion): (&mut super::RgbaImage, &mut Motion),
        (closed, open): (&super::RgbaImage, &super::RgbaImage),
        first: Opening,
        sample: (u32, u32),
    ) {
        let second = Opening {
            front: (first.front.0 + 4, first.front.1 - 4),
            ..first
        };
        motion.set_opening(base, [first, second]);
        assert!(
            base != open && base != closed,
            "the second leaf opens independently"
        );
        assert_eq!(
            base.get_pixel(sample.0, sample.1),
            open.get_pixel(sample.0, sample.1),
            "opening the second leaf cannot restore the first"
        );
        motion.set_opening(base, [first]);
        assert!(base == open, "closing one leaf must preserve the other");
        motion.set_opening(base, None);
    }

    #[rstest]
    fn hinge_and_restore(
        #[values("flat1", "ward3", "cells1")] key: &str,
        #[values(false, true)] along_y: bool,
        #[values(0, -1, -2)] level: i32,
    ) {
        let (mut base, mut motion) =
            assemble(&bay_map("door", key, along_y, level)).expect("build hinged door");
        let (closed, still) =
            assemble(&bay_map("w", key, along_y, level)).expect("build static bay");
        let opening = |phase| {
            Some(Opening {
                front: if along_y { (3, -4) } else { (4, -5) },
                along_y,
                level,
                phase,
            })
        };
        assert!(
            base == closed && motion.depth == still.depth,
            "match intact {key} when shut"
        );
        motion.set_opening(&mut base, opening(2));
        assert!(
            base != closed && motion.depth != still.depth,
            "hinge must begin to rotate"
        );
        let ajar = base.clone();
        motion.set_opening(&mut base, opening(8));
        assert!(base != ajar && base != closed, "show the entire threshold");
        let door_x = if along_y { 655 } else { 816 };
        let sample = (
            door_x,
            u32::try_from(365 - 192 * level).expect("door in frame"),
        );
        let depth = |plane: &super::Depth| plane.get_pixel(sample.0, sample.1).0[0];
        assert!(
            depth(&motion.depth) < depth(&still.depth),
            "expose objects behind the leaf"
        );
        let far = (door_x + 448, sample.1);
        assert_eq!(
            base.get_pixel(far.0, far.1),
            closed.get_pixel(far.0, far.1),
            "leave the other door shut"
        );
        let open = base.clone();
        motion.set_opening(&mut base, opening(8));
        assert!(base == open, "redraw must be idempotent");
        let first = opening(8).expect("first door");
        assert_independent_leaf((&mut base, &mut motion), (&closed, &open), first, sample);
        assert!(
            base == closed && motion.depth == still.depth,
            "restore colour and depth exactly"
        );
    }
}
