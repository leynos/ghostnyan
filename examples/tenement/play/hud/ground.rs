//! Floor ink uses the camera's depth buffer. Obscured cells retain a broken outline.

use super::{
    DARK,
    GOLD,
    GREEN,
    Game,
    Hud,
    Ink,
    Order,
    PAPER,
    RED,
    RgbaImage,
    bar,
    dot,
    markers::Marker,
    signals::tint,
};
use crate::play::{
    Pos,
    battle::Bearing,
    board::Partition,
    controls::Bounds,
    motion::{Anchor, Frame, Point},
};

struct Tile<'a> {
    game: &'a Game,
    point: Point,
    depth: i32,
    strength: u8,
}

impl<'a> Tile<'a> {
    const fn at(game: &'a Game, foot: Anchor, strength: u8) -> Self {
        Self {
            game,
            point: game.camera.window.project(foot.point),
            depth: foot.depth,
            strength,
        }
    }

    fn level(game: &'a Game, p: Pos) -> Self { Self::at(game, p.into(), game.strength(p.2)) }

    /// Highlight the full base on inspection. Preserve a dotted rim otherwise.
    fn station(&self, im: &mut RgbaImage, colour: Ink, focus: bool) {
        if focus {
            self.ring(im, 54, colour);
            self.wash(im, colour);
            return;
        }
        for x in (-53_i32..=53).filter(|v| v.abs().rem_euclid(16) < 8) {
            let y = (53 - x.abs()).midpoint(0);
            for v in [-y, y] {
                self.ink(im, (x, v), tint(colour, 140));
            }
        }
    }

    /// A diamond slopes in depth even though all four corners share a height.
    fn ink(&self, im: &mut RgbaImage, (dx, dy): Point, c: Ink) {
        let x = self.point.0 + dx;
        let y = self.point.1 + dy;
        let hidden = self.game.covered((x, y), self.depth + 2 * dy);
        let strength = if hidden {
            if dx.abs().rem_euclid(13) > 8 { 26 } else { 121 }
        } else {
            255
        };
        dot(im, x, y, tint(tint(c, self.strength), strength));
    }

    /// Skip depth lookups for diamonds wholly outside the moving camera.
    fn ring(&self, im: &mut RgbaImage, radius: i32, c: Ink) {
        if !self.ring_visible(im, radius) {
            return;
        }
        self.ring_edges(im, radius, c);
    }

    /// Cull a diamond before sampling the camera depth at each edge pixel.
    fn ring_visible(&self, im: &RgbaImage, radius: i32) -> bool {
        let outside = |centre: i32, half: i32, limit: u32| {
            centre < -half || i64::from(centre - half) >= i64::from(limit)
        };
        !outside(self.point.0, radius, im.width())
            && !outside(self.point.1, radius.div_euclid(2), im.height())
    }

    /// Trace both projected edges against the same occlusion mask.
    fn ring_edges(&self, im: &mut RgbaImage, radius: i32, c: Ink) {
        for dx in -radius..=radius {
            let h = (radius - dx.abs()).div_euclid(2);
            self.ink(im, (dx, h), c);
            self.ink(im, (dx, -h), c);
        }
    }

    /// Draw the current or proposed heading on the ground before the body pass.
    fn facing(&self, im: &mut RgbaImage, bearing: Bearing, choosing: bool) {
        let (vx, vy) = super::compass::axis(bearing);
        let size: i32 = if choosing { 22 } else { 13 };
        let face = if choosing { GREEN } else { GOLD };
        let shade = |edge| if edge { DARK } else { face };
        for i in 0..=size {
            let reach = 55 + size - i;
            let wing = (i * 3).div_euclid(4);
            for j in -wing..=wing {
                let dx = (reach * vx - j * vy).div_euclid(10);
                let dy = (reach * vy + j * vx).div_euclid(20);
                let colour = shade(wing - j.abs() < 3 || i > size - 3);
                self.ink(im, (dx, dy), colour);
            }
        }
    }

    fn wash(&self, im: &mut RgbaImage, c: Ink) {
        for dy in -25_i32..=25 {
            let half = 51 - 2 * dy.abs();
            for x in -half..=half {
                self.ink(im, (x, dy), tint(c, 40));
            }
        }
        for (radius, alpha) in [(59, 18), (56, 36), (54, 64), (52, 210), (51, 204)] {
            self.ring(im, radius, tint(c, alpha));
        }
    }

    fn label(&self, hud: &Hud, im: &mut RgbaImage, marker: &Marker) {
        let c = marker.colour;
        let (x, y) = self.point;
        let Ok(right) = i32::try_from(im.width()) else {
            return;
        };
        let Ok(bottom) = i32::try_from(im.height()) else {
            return;
        };
        if !(36..right - 40).contains(&x) || !(50..bottom - 28).contains(&y) {
            return;
        }
        for radius in 44..48 {
            self.ring(im, radius, c);
        }
        let Bounds(left, top, width, height) = marker.bounds(self.point);
        bar(
            im,
            (left, top),
            (width, height),
            tint(tint(DARK, 227), self.strength),
        );
        let (offset, size) = marker.rise.map_or((8, 19), |direction| {
            for n in 0..6 {
                let row = top + 12 + direction * (n - 3);
                bar(
                    im,
                    (left + 10 - n, row),
                    (2 * n + 1, 1),
                    tint(GREEN, self.strength),
                );
            }
            (20, 18)
        });
        hud.fonts.text(
            im,
            ((left + offset, top), size, tint(c, self.strength)),
            marker.text,
        );
    }

    /// Two brass strips sit on the crossing itself, even when the door is closed.
    fn threshold(&self, im: &mut RgbaImage, along_y: bool) {
        let sign = if along_y { 1 } else { -1 };
        for d in -19_i32..=19 {
            for (rim, colour) in [(-2, GOLD), (-1, GOLD), (0, PAPER), (1, GOLD), (2, GOLD)] {
                let offset = ((28 + d) * sign, (28 - d).div_euclid(2) + rim);
                self.ink(im, offset, colour);
            }
        }
    }
}

fn segment(im: &mut RgbaImage, start: &Tile<'_>, end: &Tile<'_>, age: i32) {
    let (start_x, start_y) = start.point;
    let dx = end.point.0 - start_x;
    let dy = end.point.1 - start_y;
    let span = dx.abs().max(dy.abs()).max(1);
    for i in 0..=span {
        let x = start_x + (dx * i).div_euclid(span);
        let y = start_y + (dy * i).div_euclid(span);
        let z = start.depth + ((end.depth - start.depth) * i).div_euclid(span);
        let strength = if end.game.covered((x, y), z) {
            end.strength.midpoint(0)
        } else {
            end.strength
        };
        let colour = if (i - age * 2).rem_euclid(33) < 8 {
            PAPER
        } else {
            GOLD
        };
        bar(
            im,
            (x - 3, y - 3),
            (7, 7),
            tint(colour, strength.div_euclid(23)),
        );
        bar(
            im,
            (x - 1, y - 1),
            (3, 3),
            tint(colour, strength.midpoint(0)),
        );
        dot(im, x, y, tint(colour, strength));
    }
}

/// Fade a single step independently at a floor transition.
fn trail(im: &mut RgbaImage, g: &Game, (a, b, alpha): (Pos, Pos, u8)) {
    let opacity = tint(PAPER, g.strength(b.2));
    let [_, _, _, weighted] = tint(opacity, alpha);
    if weighted == 0 {
        return;
    }
    let end = Tile::at(g, b.into(), weighted);
    end.wash(im, GOLD);
    if g.strength(a.2) > 0 {
        segment(im, &Tile::level(g, a), &end, phase(g));
    }
}

fn preview(im: &mut RgbaImage, g: &Game) {
    let fx = &g.feedback;
    for &(a, b, alpha) in &fx.trails {
        trail(im, g, (a, b, alpha));
    }
    let Some((p, order)) = fx.preview.as_ref().filter(|(p, _)| g.visible(*p)) else {
        return;
    };
    let foot = Anchor::from(*p);
    let point = fx.focus.unwrap_or(foot.point);
    let depth = foot.depth + 2 * (point.1 - foot.point.1);
    let cursor = Tile::at(g, Anchor { point, depth }, g.strength(p.2));
    cursor.ring(im, 52, PAPER);
    cursor.ring(im, 51, tint(PAPER, 160));
    // The centre and fire tint identify the priced cell even during the rim's glide.
    let destination = Tile::level(g, *p);
    if matches!(order, Order::Shoot { .. }) {
        destination.wash(im, RED);
    }
    for x in -3..=3 {
        for y in -3..=3 {
            destination.ink(im, (x, y), PAPER);
        }
    }
}

pub(super) fn phase(g: &Game) -> i32 {
    if g.feedback.reduced || !g.flashes() {
        return 0;
    }
    i32::try_from(g.last_tick.unwrap_or_default().rem_euclid(198)).unwrap_or_default()
}

impl Hud {
    /// Place every floor annotation before the contact shadow and body pass.
    pub(super) fn board(&self, im: &mut RgbaImage, g: &Game, frame: &Frame) {
        let b = &g.battle;
        let ink = [172, 206, 232, if b.map.expanded { 18 } else { 46 }];
        for &p in b.map.board.floor.iter().filter(|p| g.strength(p.2) > 0) {
            Tile::level(g, p).ring(im, 55, ink);
        }
        Self::thresholds(im, g);
        self.markers(im, g, frame);
        Self::work_areas(im, g, frame);
        preview(im, g);
        Self::selection(im, g, frame);
    }

    /// Mark visible doors along their shared side.
    fn thresholds(im: &mut RgbaImage, g: &Game) {
        let b = &g.battle;
        for (side, partition) in b.map.board.partitions.iter() {
            if partition == Partition::Door && g.strength(side.back.2) > 0 {
                Tile::level(g, side.back).threshold(im, side.front.0 != side.back.0);
            }
        }
    }

    /// Keep printed signs on visible storeys.
    fn markers(&self, im: &mut RgbaImage, g: &Game, frame: &Frame) {
        for marker in Marker::all(g, &frame.sight) {
            if g.strength(marker.pos.2) > 0 {
                Tile::level(g, marker.pos).label(self, im, &marker);
            }
        }
    }
    /// A visible work area has a dashed edge and a solid inspection highlight.
    pub(super) fn work_areas(im: &mut RgbaImage, g: &Game, frame: &Frame) {
        for place in g.battle.map.cast.observed(&frame.sight) {
            if g.strength(place.at.2) == 0 {
                continue;
            }
            let focus = g
                .feedback
                .preview
                .as_ref()
                .is_some_and(|(p, _)| place.contains(*p));
            let (_, colour) = super::locals::badge(place);
            for p in place.cells() {
                Tile::level(g, p).station(im, colour, focus);
            }
        }
    }

    fn selection(im: &mut RgbaImage, g: &Game, frame: &Frame) {
        let slot = frame.sight.selected;
        if let Some(foot) = g.feedback.selected
            && let Some((_, pose)) = frame.people(g).find(|(i, _)| *i == slot)
        {
            let tile = Tile::at(g, foot, pose.alpha);
            tile.wash(im, GOLD);
            tile.ring(im, 47, PAPER);
            let facing = g.turning().map_or(pose.facing, |t| t.apply(pose.facing));
            tile.facing(im, facing, g.turning().is_some());
        }
    }
}
