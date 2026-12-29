//! Move the crop, height cut and lens around one common world projection.

use image::RgbaImage;

use super::{Game, Lens, Pos, Scene};
use crate::{
    Result,
    play::motion::{FLOOR_FADE, Point},
};

/// Overscan includes the front wall and the top of a rear tower.
pub(super) const SIZE: (u32, u32) = (3360, 2160);
pub(super) const BASE: Pos = Pos(-20, -3, 0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::play) struct Window {
    left: i32,
    top: i32,
    scale: i32,
}

impl Window {
    pub(super) const fn new(eye: Pos, lens: Lens) -> Self {
        let x = eye.0 - lens.columns();
        Self {
            left: 56 * (x - eye.1),
            top: 28 * (x + eye.1) - 192 * eye.2,
            scale: lens.scale(),
        }
    }

    /// Preserve the aspect ratio throughout a zoom. One scale unit is 16 by 9.
    pub(in crate::play) fn size(self) -> (u32, u32) {
        let n = u32::try_from(self.scale).unwrap_or(90);
        (16 * n, 9 * n)
    }

    /// Invert the reduction at the current tick, including mid-zoom clicks.
    pub(in crate::play) const fn canvas(self, (x, y): Point) -> Point {
        (
            (x * self.scale).div_euclid(90),
            (y * self.scale).div_euclid(90),
        )
    }

    /// Project an absolute foot or marker, e.g. during a turn.
    pub(in crate::play) const fn project(self, (x, y): Point) -> Point {
        (x - self.left, y - self.top)
    }

    /// The backing store uses a local floor and fixed margins.
    const fn source(self, floor: i32) -> Point {
        (
            self.left - 56 * (BASE.0 - BASE.1),
            self.top - 28 * (BASE.0 + BASE.1) + 192 * floor,
        )
    }

    fn advance(&mut self, goal: Self, steps: i32) {
        let ease = |a: i32, b: i32| a + ((b - a) + steps.midpoint(0)).div_euclid(steps);
        self.left = ease(self.left, goal.left);
        self.top = ease(self.top, goal.top);
        self.scale = ease(self.scale, goal.scale);
    }

    fn duration(self, to: Self) -> i32 {
        let span = (self.left - to.left)
            .abs()
            .max((self.top - to.top).abs())
            .max((self.scale - to.scale).abs() * 12);
        (span + 23).div_euclid(24).clamp(9, 48)
    }
}

struct Dissolve {
    floor: i32,
    left: i32,
}

pub(in crate::play) struct Camera {
    pub window: Window,
    target: Window,
    remaining: i32,
    previous: Option<Dissolve>,
    pub(super) decks: std::collections::BTreeMap<i32, Scene>,
}

impl Default for Camera {
    fn default() -> Self {
        let window = Window::new(Pos(0, 0, 0), Lens::Close);
        Self {
            window,
            target: window,
            remaining: 0,
            previous: None,
            decks: std::collections::BTreeMap::new(),
        }
    }
}

impl Camera {
    /// Align the original compact board with its native-size camera.
    pub(in crate::play) fn compact(&mut self, pan: i32, animate: bool) {
        self.aim(Window::new(Pos(pan, 0, 0), Lens::Close), animate);
    }

    pub(super) fn aim(&mut self, to: Window, animate: bool) {
        self.target = to;
        self.remaining = if self.window == to {
            0
        } else {
            self.window.duration(to)
        };
        if !animate {
            self.settle();
        }
    }

    /// Snap to the requested viewpoint when motion is reduced.
    pub(in crate::play) const fn settle(&mut self) {
        self.window = self.target;
        self.previous = None;
        self.remaining = 0;
    }

    /// A level cut replaces the geometry under a continuous world-space path.
    pub(super) fn replace(&mut self, scene: Scene, floor: i32) {
        self.decks.insert(floor, scene);
        self.previous = Some(Dissolve {
            floor,
            left: FLOOR_FADE,
        });
    }

    /// Advance once, even if the window receives several redraws in one tick.
    pub(in crate::play) fn tick(&mut self) {
        if self.remaining > 0 {
            self.window.advance(self.target, self.remaining);
            self.remaining -= 1;
        }
        if let Some(old) = &mut self.previous {
            old.left -= 1;
            if old.left == 0 {
                self.previous = None;
            }
        }
    }

    /// Fade newly exposed floor markers in with their deck.
    pub(in crate::play) fn opacity(&self) -> u8 {
        self.previous.as_ref().map_or(255, |old| {
            u8::try_from(((FLOOR_FADE - old.left) * 255).div_euclid(FLOOR_FADE)).unwrap_or_default()
        })
    }

    /// Ensure a confirmed path starts inside the frame before feet advance.
    pub(in crate::play) const fn panning(&self) -> bool { self.remaining > 0 }

    /// Follow a player near the edge, preserving a dead band in the centre.
    pub(super) fn follow(&mut self, foot: Point) {
        if self.panning() {
            return;
        }
        let (x, y) = self.window.project(foot);
        let (left, top) = self.window.canvas((230, 240));
        let (right, bottom) = self.window.canvas((1210, 610));
        self.window.left += (x - x.clamp(left, right)).clamp(-14, 14);
        self.window.top += (y - y.clamp(top, bottom)).clamp(-14, 14);
        self.target = self.window;
    }
}

impl Game {
    /// Draw the exposed cut planes. No sprite is baked into this background.
    pub(in crate::play) fn backdrop(&self, ambient: crate::district::Ambient) -> Result<RgbaImage> {
        let area = self.camera.window;
        if !self.battle.map.expanded {
            return self
                .scene
                .window(ambient, (area.left, area.top), area.size());
        }
        let mut im = self
            .scene
            .window(ambient, area.source(self.level), area.size())?;
        if let Some(old) = &self.camera.previous {
            let source = self
                .camera
                .decks
                .get(&old.floor)
                .ok_or("missing previous deck")?;
            let prev = source.window(ambient, area.source(old.floor), area.size())?;
            let a = u16::from(self.camera.opacity());
            for (x, &y) in im.as_mut().iter_mut().zip(prev.as_raw()) {
                let mixed = u16::from(*x) * a + u16::from(y) * (255 - a);
                *x = u8::try_from(mixed.div_euclid(255)).unwrap_or_default();
            }
        }
        Ok(im)
    }

    /// Test a screen pixel against the same depth field used for architecture.
    pub(in crate::play) fn covered(&self, (x, y): Point, depth: impl Into<i64>) -> bool {
        let ((dx, dy), delta) = if self.battle.map.expanded {
            (
                self.camera.window.source(self.level),
                56 * (BASE.0 + BASE.1 + self.level),
            )
        } else {
            ((self.camera.window.left, self.camera.window.top), 0)
        };
        self.scene
            .district
            .as_ref()
            .and_then(|m| m.surface((x + dx, y + dy)))
            .is_some_and(|z| z > depth.into() - i64::from(delta))
    }

    /// Retrieve a pane in front of the actor in the active cutaway.
    pub(in crate::play) fn foreground_glass(
        &self,
        (x, y): Point,
        depth: i64,
    ) -> Option<image::Rgba<u8>> {
        let ((dx, dy), delta) = if self.battle.map.expanded {
            (
                self.camera.window.source(self.level),
                56 * (BASE.0 + BASE.1 + self.level),
            )
        } else {
            ((self.camera.window.left, self.camera.window.top), 0)
        };
        self.scene
            .district
            .as_ref()?
            .foreground_glass((x + dx, y + dy), depth - i64::from(delta))
    }

    /// Fade the old and new floor together while retaining only one hit plane.
    pub(in crate::play) fn strength(&self, level: i32) -> u8 {
        if self.visible(Pos(0, 0, level)) {
            self.camera.opacity()
        } else if self
            .camera
            .previous
            .as_ref()
            .is_some_and(|p| p.floor == level)
        {
            255 - self.camera.opacity()
        } else {
            0
        }
    }

    /// Inspect the operative's storey, including paths ordered from another cut.
    pub(in crate::play) fn approach(&mut self, start: Pos) -> Result<()> {
        if !self.battle.map.expanded {
            return Ok(());
        }
        let (x, y) = self.camera.target.project(start.screen(0));
        let (left, top) = self.camera.target.canvas((98, 190));
        let (right, bottom) = self.camera.target.canvas((1342, 704));
        let in_view = (left..right).contains(&x) && (top..bottom).contains(&y);
        if self.level != start.2 || !in_view {
            self.look(start)?;
        }
        Ok(())
    }

    /// Keep the active subject on screen during a committed order.
    pub(in crate::play) fn tracking(&mut self) -> Result<()> {
        let Some(frame) = self.playback.current else {
            return Ok(());
        };
        let Some((slot, level)) = frame.travelling.filter(|(slot, _)| *slot < 4) else {
            return Ok(());
        };
        if !self.battle.map.expanded {
            return Ok(());
        }
        if let Some(pose) = frame.pose(slot) {
            self.camera.follow(pose.foot.point);
        }
        if self.level != level {
            self.change_plane(level)?;
        }
        let Window { left, top, .. } = self.camera.window;
        let y = 2 * (top + 192 * self.level);
        self.pan = (y + left + 56).div_euclid(112) + self.lens.columns();
        self.row = (y - left + 56).div_euclid(112);
        Ok(())
    }
}

/// The projection captured under the pointer. Always measure from this origin.
#[derive(Clone, Copy)]
pub(in crate::play) struct Grab {
    anchor: Point,
    start: Window,
}

impl Camera {
    /// Stop a camera glide at the actual frame grabbed by the player.
    pub(in crate::play) const fn grab(&mut self, anchor: Point) -> Grab {
        self.target = self.window;
        self.remaining = 0;
        Grab {
            anchor,
            start: self.window,
        }
    }
}

impl Game {
    /// Move the grabbed world point with the pointer, keeping fractional tile offsets.
    pub(in crate::play) fn drag(&mut self, grab: Grab, (x, y): Point) {
        let Window { left, top, scale } = grab.start;
        let (dx, dy) = grab.start.canvas((x - grab.anchor.0, y - grab.anchor.1));
        let u = left - dx;
        let v = 2 * (top - dy + 192 * self.level);
        let margin = 112 * self.lens.columns();
        let col = (v + u + margin).clamp(-14 * 112, 14 * 112);
        let row = (v - u).clamp(-10 * 112, 10 * 112);
        let window = Window {
            left: (col - margin - row).div_euclid(2),
            top: (col - margin + row).div_euclid(4) - 192 * self.level,
            scale,
        };
        self.camera.aim(window, false);
        self.pan = (col + 56).div_euclid(112);
        self.row = (row + 56).div_euclid(112);
    }
}
