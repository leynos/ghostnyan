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
    signals::tint,
};
use crate::play::{
    Pos,
    district::{EXIT, SWITCH},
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

    fn ring(&self, im: &mut RgbaImage, radius: i32, c: Ink) {
        for dx in -radius..=radius {
            let h = (radius - dx.abs()).div_euclid(2);
            self.ink(im, (dx, h), c);
            self.ink(im, (dx, -h), c);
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

    fn label(&self, hud: &Hud, im: &mut RgbaImage, (name, c): (&str, Ink)) {
        let (x, y) = self.point;
        let Ok(right) = i32::try_from(im.width()) else {
            return;
        };
        let Ok(height) = i32::try_from(im.height()) else {
            return;
        };
        if !(36..right - 40).contains(&x) || !(50..height - 28).contains(&y) {
            return;
        }
        for radius in 44..48 {
            self.ring(im, radius, c);
        }
        let width = 16 + 10 * i32::try_from(name.len()).unwrap_or_default();
        let left = x - width.midpoint(0);
        bar(
            im,
            (left, y + 16),
            (width, 24),
            tint(tint(DARK, 207), self.strength),
        );
        hud.fonts
            .text(im, ((left + 8, y + 16), 19, tint(c, self.strength)), name);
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
    if matches!(order, Order::Shoot { .. }) {
        cursor.wash(im, RED);
    }
    for x in -3..=3 {
        for y in -3..=3 {
            cursor.ink(im, (x, y), PAPER);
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
        let mark = |p: Pos, name: &str, c: Ink| {
            if g.strength(p.2) > 0 {
                Tile::level(g, p).label(self, im, (name, c));
            }
        };
        Self::labels(g, frame, mark);
        preview(im, g);
        Self::selection(im, g, frame);
    }
    /// Name visible objectives and links on their own storeys.
    fn labels(g: &Game, frame: &Frame, mut mark: impl FnMut(Pos, &str, Ink)) {
        for (&p, q) in &g.battle.map.board.links {
            mark(
                p,
                if q.kind == crate::play::board::LinkKind::Stairs {
                    "STAIR"
                } else {
                    "LADDER"
                },
                PAPER,
            );
        }
        if !frame.sight.offline {
            mark(SWITCH, "POWER", GREEN);
        }
        if let Some(p) = frame.sight.cache {
            mark(p, "TAKE", GOLD);
        }
        for p in frame.sight.residents.into_iter().flatten() {
            mark(p, "SAVE", GOLD);
        }
        if let Some(p) = frame.sight.smoke {
            mark(p, "SMOKE", PAPER);
        }
        mark(EXIT, "EXIT", GREEN);
    }

    fn selection(im: &mut RgbaImage, g: &Game, frame: &Frame) {
        let slot = frame.sight.selected;
        if let Some(foot) = g.feedback.selected
            && let Some((_, pose)) = frame.people(g).find(|(i, _)| *i == slot)
        {
            let tile = Tile::at(g, foot, pose.alpha);
            tile.wash(im, GOLD);
            tile.ring(im, 47, PAPER);
        }
    }
}
