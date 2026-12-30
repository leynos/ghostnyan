//! Keep camera, cutaway picking and the painter on the same storey.
use winit::keyboard::{Key, NamedKey};

use super::{Battle, District, Game, Pos};
use crate::{Result, Scene};

impl Game {
    /// Open a full district. For example, city 1 starts on the tenement street.
    pub(crate) fn city(id: usize, seed: u32, sound: bool) -> Result<Self> {
        let mut game = Self::start(id, seed, sound)?;
        game.load_city(id, seed)?;
        Ok(game)
    }

    pub(super) fn load_city(&mut self, id: usize, seed: u32) -> Result<()> {
        self.battle = Battle::new(District::tower(id, seed)?)?;
        self.look(Pos(0, 0, 0))
    }

    fn look(&mut self, Pos(x, y, z): Pos) -> Result<()> {
        let eye = Pos(x.clamp(-14, 14), y.clamp(-10, 10), z.clamp(0, 2));
        self.scene = Scene::parse(&self.battle.map.slice(eye)?)?;
        self.pan = eye.0;
        self.row = eye.1;
        self.level = eye.2;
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
            Key::Named(NamedKey::PageUp) => Pos(x, y, z + 1),
            Key::Named(NamedKey::PageDown) => Pos(x, y, z - 1),
            Key::Named(NamedKey::Home) => {
                self.battle
                    .unit(self.battle.selected)
                    .ok_or("missing actor")?
                    .pos
            }
            Key::Character(c) => match c.to_lowercase().as_str() {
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

    /// A confirmed move can arrive on a different level via either kind of link.
    pub(super) fn follow(&mut self, p: Pos) -> Result<()> {
        if self.battle.map.expanded && p.2 != self.level {
            self.look(p)?;
        }
        Ok(())
    }

    /// Translate a visible actor to the painter's local tile coordinates.
    pub(super) const fn local(&self, p: Pos) -> [i32; 3] {
        [p.0 - self.pan, p.1 - self.row, p.2 - self.level]
    }

    /// Off-plane actors and markers must also be absent from hit testing.
    pub(super) const fn visible(&self, p: Pos) -> bool {
        !self.battle.map.expanded || p.2 == self.level
    }

    /// Translate a world tile to the HUD, e.g. the camera centre maps to (736,402).
    pub(super) const fn screen(&self, p: Pos) -> (i32, i32) {
        if !self.visible(p) {
            return (-2048, -2048);
        }
        let [x, y, z] = self.local(p);
        Pos(x, y, z).screen(0)
    }
}

#[cfg(test)]
mod tests {
    //! Check that floor inspection and movement agree with the sculpt.
    use rstest::rstest;
    use winit::dpi::{PhysicalPosition, PhysicalSize};

    use super::*;
    use crate::play::{board::Cells, district::EXIT};

    #[test]
    fn full_campaign() -> Result<()> {
        for id in 1..=29 {
            let baseline = District::generate(id, 0)?.board.floor.len();
            let map = District::tower(id, 0)?;
            let board = &map.board;
            assert!(
                (9 * baseline..=16 * baseline).contains(&board.floor.len()),
                "stage {id} outside requested size"
            );
            assert!(
                board.floor.is_disjoint(&board.cover),
                "overlapping terrain on {id}"
            );
            assert_eq!(
                board.links.len(),
                8,
                "two alternate routes per transition on {id}"
            );
            let mut reached = Cells::new();
            let mut todo = vec![EXIT];
            let empty = Cells::new();
            while let Some(p) = todo.pop() {
                if reached.insert(p) {
                    todo.extend(board.edges(p, &empty).map(|(q, _)| q));
                }
            }
            assert_eq!(board.floor, reached, "unreachable island on stage {id}");
            assert_eq!(
                map.cache.2, 2,
                "objective must require both ascents on {id}"
            );
            for (&p, q) in &board.links {
                assert_eq!(
                    board
                        .links
                        .get(&q.destination)
                        .map(|back| (back.destination, back.kind)),
                    Some((p, q.kind)),
                    "unpaired link on stage {id}"
                );
            }
        }
        Ok(())
    }

    #[rstest]
    #[case(-8,-3)]
    #[case(11,-3)]
    fn climb(#[case] x: i32, #[case] y: i32) -> Result<()> {
        let mut g = Game::city(1, 0, false)?;
        let target = Pos(x, y, 1);
        let before = g.battle.unit(0).ok_or("missing unit")?.ap;
        g.key(&Key::Named(NamedKey::PageUp))?;
        g.look(target)?;
        assert!(
            !g.visible(Pos(x, y, 0)),
            "lower tile must not intercept clicks"
        );
        g.pointer(
            PhysicalPosition::new(736, 402),
            PhysicalSize::new(1440, 980),
        );
        assert_eq!(g.hover, Some(target), "pick the upper landing");
        assert_eq!(
            g.battle.unit(0).ok_or("missing actor")?.ap,
            before,
            "inspection costs nothing"
        );
        g.click()?;
        g.click()?;
        let actor = g.battle.unit(0).ok_or("missing operative")?;
        assert_eq!(actor.pos, target, "confirmed ascent ends on the upper deck");
        assert!(actor.ap <= before - 20, "charge at least the link cost");
        g.key(&Key::Named(NamedKey::PageDown))?;
        g.key(&Key::Named(NamedKey::Home))?;
        assert_eq!(g.level, 1, "home follows the operative upstairs");
        Ok(())
    }
}
