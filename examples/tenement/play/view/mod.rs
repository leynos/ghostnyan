//! Keep camera, cutaway picking and the painter on the same storey.
mod camera;
use camera::{BASE, SIZE, Window};
pub(super) use camera::{Camera, Grab};
use winit::keyboard::{Key, NamedKey};

use super::{Battle, District, Game, Pos};
use crate::{Result, Scene};

/// Survey frames include the landmark and deployment. Close frames use native pixels.
#[derive(Clone, Copy)]
pub(super) enum Lens {
    Survey,
    Panorama,
    Close,
}

impl Lens {
    /// Leave room under the masthead for tall rigs and the pagoda eaves.
    const fn overview(id: usize) -> Self {
        match id {
            4 | 8..=11 | 14 | 17..=19 | 22 | 23 | 26 => Self::Panorama,
            _ => Self::Survey,
        }
    }

    const fn scale(self) -> i32 {
        match self {
            Self::Survey => 135,
            Self::Panorama => 162,
            Self::Close => 90,
        }
    }

    /// Keep both axes on whole cells, e.g. seven more columns contribute (392,196).
    const fn columns(self) -> i32 {
        match self {
            Self::Survey => 7,
            Self::Panorama => 10,
            Self::Close => 0,
        }
    }
}

/// Bias the frame towards the approach to each landmark, leaving the squad visible.
const fn opening(id: usize) -> Pos {
    match id {
        1 | 2 | 7 | 11 | 15 | 18 | 21 | 24 => Pos(-3, -2, 0),
        14 => Pos(-4, -5, 0),
        17 | 19 => Pos(-5, -5, 0),
        13 => Pos(-1, 3, 0),
        5 | 22 | 26 => Pos(-1, -1, 0),
        8 => Pos(-2, -2, 0),
        9 => Pos(-2, -5, 0),
        16 | 27 => Pos(0, -3, 0),
        6 | 20 | 23 | 25 | 28 | 29 => Pos(-1, -4, 0),
        _ => Pos(-2, -3, 0),
    }
}

/// Bake one floor, using the same margins for initial and later views.
fn deck(map: &District, z: i32) -> Result<Scene> {
    let slice = map.slice(Pos(BASE.0, BASE.1, z))?;
    Scene::district_view(&slice, SIZE)
}

impl Game {
    /// Open a full district. For example, city 1 starts on the tenement street.
    pub(crate) fn city(id: usize, seed: u32, sound: bool) -> Result<Self> {
        let map = District::tower(id, seed)?;
        let scene = deck(&map, 0)?;
        let mut game = Self::on_board(map, scene, sound)?;
        game.lens = Lens::overview(id);
        game.look(opening(id))?;
        Ok(game)
    }

    /// Reload a workshop deployment while keeping its chosen patrol.
    pub(super) fn load_city(&mut self, id: usize, seed: u32) -> Result<()> {
        self.battle = Battle::with_patrol(District::tower(id, seed)?, self.battle.patrol)?;
        self.reels = super::motion::Reels::default();
        self.lens = Lens::overview(id);
        self.camera = Camera::default();
        self.level = -1;
        self.last_tick = None;
        self.look(opening(id))
    }

    /// Bake each of the three storeys at most once per operation.
    pub(super) fn prepare(&mut self, z: i32) -> Result<()> {
        if !self.battle.map.expanded || z == self.level {
            return Ok(());
        }
        if let std::collections::btree_map::Entry::Vacant(entry) = self.camera.decks.entry(z) {
            entry.insert(deck(&self.battle.map, z)?);
        }
        Ok(())
    }

    /// Override only the swinging leaf while preserving every held door in the cut.
    pub(super) fn paint_doors(&mut self, moving: Option<(super::board::Side, u8)>) {
        let floor = self.level;
        let held = self
            .battle
            .map
            .board
            .partitions
            .openings()
            .filter(|&door| moving.is_none_or(|(side, _)| side != door))
            .map(|side| (side, 8));
        let poses = moving
            .into_iter()
            .chain(held)
            .filter(|(side, _)| side.front.2 <= floor)
            .map(|(side, phase)| crate::district::Opening {
                front: (side.front.0, side.front.1),
                along_y: side.back.0 != side.front.0,
                level: side.front.2 - floor,
                phase,
            });
        self.scene.doorway(poses);
    }

    fn change_plane(&mut self, z: i32) -> Result<()> {
        if self.level == z {
            return Ok(());
        }
        self.prepare(z)?;
        let next = self
            .camera
            .decks
            .remove(&z)
            .ok_or("missing prepared deck")?;
        self.paint_doors(None);
        let old = std::mem::replace(&mut self.scene, next);
        if self.level >= 0 {
            self.camera.replace(old, self.level);
        }
        self.level = z;
        Ok(())
    }

    /// Render the full compact wing once, including right-hand extensions.
    pub(super) fn compact(map: &District) -> Result<Scene> {
        let extra = u32::try_from(map.extra)?;
        Scene::district_view(
            &super::projection::map(map, 0)?,
            (1440 + 56 * extra, 810 + 28 * extra),
        )
    }

    /// Inspect a known position, e.g. a friendly slot after a self-play prefix.
    pub(super) fn look(&mut self, Pos(x, y, z): Pos) -> Result<()> {
        let eye = Pos(x.clamp(-14, 14), y.clamp(-10, 10), z.clamp(0, 2));
        self.change_plane(eye.2)?;
        self.camera.aim(
            Window::new(eye, self.lens),
            self.last_tick.is_some() && !self.feedback.reduced,
        );
        self.pan = eye.0;
        self.row = eye.1;
        self.hover = None;
        self.confirm = None;
        Ok(())
    }

    /// Page keys change the cut plane without spending an action.
    pub(super) fn inspect(&mut self, key: &Key) -> Result<bool> {
        if !self.battle.map.expanded {
            return Ok(false);
        }
        let Pos(x, y, z) = Pos(self.pan, self.row, self.level);
        let target = match key {
            Key::Named(k @ (NamedKey::PageUp | NamedKey::PageDown)) => {
                self.page(*k)?;
                return Ok(true);
            }
            Key::Named(NamedKey::Home) => {
                self.battle
                    .unit(self.battle.selected)
                    .ok_or("missing actor")?
                    .pos
            }
            Key::Character(c) => match c.to_lowercase().as_str() {
                "z" => {
                    self.lens = match self.lens {
                        Lens::Survey | Lens::Panorama => Lens::Close,
                        Lens::Close => Lens::overview(self.battle.map.id),
                    };
                    self.battle
                        .unit(self.battle.selected)
                        .filter(|u| u.pos.2 == z)
                        .map_or(Pos(x, y, z), |u| u.pos)
                }
                "q" => Pos(x - 2, y + 2, z),
                "e" => Pos(x + 2, y - 2, z),
                "w" => Pos(x - 2, y - 2, z),
                "d" => Pos(x + 2, y + 2, z),
                _ => return Ok(false),
            },
            _ => return Ok(false),
        };
        self.look(target)?;
        Ok(true)
    }

    #[cfg(test)]
    const fn local(&self, p: Pos) -> [i32; 3] { [p.0 - BASE.0, p.1 - BASE.1, p.2 - self.level] }

    /// Off-plane actors and markers must also be absent from hit testing.
    pub(super) const fn visible(&self, p: Pos) -> bool {
        !self.battle.map.expanded || p.2 == self.level
    }

    /// Project into the map canvas, e.g. the close lens centres on (736,402).
    pub(super) const fn screen(&self, p: Pos) -> (i32, i32) {
        if !self.visible(p) {
            return (-2048, -2048);
        }
        self.camera.window.project(p.screen(0))
    }
}

#[cfg(test)]
mod tests;
