//! Keep camera, cutaway picking and the painter on the same storey.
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

    const fn dimensions(self) -> (u32, u32) {
        match self {
            Self::Survey => (2160, 1215),
            Self::Panorama => (2592, 1458),
            Self::Close => (1440, 810),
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

    /// Invert the final reduction for picking, e.g. (200,120) becomes (300,180).
    pub(super) const fn canvas(self, (x, y): (i32, i32)) -> (i32, i32) {
        match self {
            Self::Survey => ((3 * x).div_euclid(2), (3 * y).div_euclid(2)),
            Self::Panorama => ((9 * x).div_euclid(5), (9 * y).div_euclid(5)),
            Self::Close => (x, y),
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

impl Game {
    /// Open a full district. For example, city 1 starts on the tenement street.
    pub(crate) fn city(id: usize, seed: u32, sound: bool) -> Result<Self> {
        let mut game = Self::start(id, seed, sound)?;
        game.load_city(id, seed)?;
        Ok(game)
    }

    pub(super) fn load_city(&mut self, id: usize, seed: u32) -> Result<()> {
        self.battle = Battle::new(District::tower(id, seed)?)?;
        self.lens = Lens::overview(id);
        self.look(opening(id))
    }

    fn look(&mut self, Pos(x, y, z): Pos) -> Result<()> {
        let eye = Pos(x.clamp(-14, 14), y.clamp(-10, 10), z.clamp(0, 2));
        let origin = Pos(eye.0 - self.lens.columns(), eye.1, eye.2);
        self.scene = Scene::district_view(&self.battle.map.slice(origin)?, self.lens.dimensions())?;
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
                "z" => {
                    self.lens = match self.lens {
                        Lens::Survey | Lens::Panorama => Lens::Close,
                        Lens::Close => Lens::overview(self.battle.map.id),
                    };
                    Pos(x, y, z)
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

    /// A confirmed move can arrive on a different level via either kind of link.
    pub(super) fn follow(&mut self, p: Pos) -> Result<()> {
        if self.battle.map.expanded && p.2 != self.level {
            self.look(p)?;
        }
        Ok(())
    }

    /// Translate a visible actor to the painter's local tile coordinates.
    pub(super) const fn local(&self, p: Pos) -> [i32; 3] {
        [
            p.0 - self.pan + self.lens.columns(),
            p.1 - self.row,
            p.2 - self.level,
        ]
    }

    /// Off-plane actors and markers must also be absent from hit testing.
    pub(super) const fn visible(&self, p: Pos) -> bool {
        !self.battle.map.expanded || p.2 == self.level
    }

    /// Project into the map canvas, e.g. the close lens centres on (736,402).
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

    /// Report access labels clipped by the HUD on the opening floor.
    fn clipped_links(g: &Game, id: usize, covered: &mut Vec<(usize, Pos, usize, i32)>) {
        for &p in g.battle.map.board.links.keys().filter(|p| p.2 == 0) {
            let (x, y) = g.screen(p);
            let (width, end) = g.lens.canvas((1440, 748));
            let (_, top) = g.lens.canvas((0, 76));
            if !(50..width - 50).contains(&x) || !(top + 30..end - 41).contains(&y) {
                covered.push((id, p, 0, y));
            }
        }
    }

    #[rstest]
    #[case(1..=7)]
    #[case(8..=14)]
    #[case(15..=21)]
    #[case(22..=29)]
    fn opening_silhouettes(#[case] stages: std::ops::RangeInclusive<usize>) -> Result<()> {
        let mut covered = Vec::new();
        for id in stages {
            let g = Game::city(id, 0, false)?;
            let geometry = g.scene.district.as_ref().ok_or("district missing")?;
            clipped_links(&g, id, &mut covered);
            let people = g.battle.map.crew.into_iter().chain(g.battle.map.hostiles());
            for p in people.filter(|p| p.2 == 0) {
                let samples = geometry.clearance(g.local(p));
                let y = g.screen(p).1;
                let top = g.lens.canvas((0, 76)).1 + 90;
                let bottom = g.lens.canvas((0, 734)).1;
                if samples < 12 || !(top..=bottom).contains(&y) {
                    covered.push((id, p, samples, y));
                }
            }
        }
        assert!(
            covered.is_empty(),
            "deployment or access label hidden by scenery or HUD (stage, cell, visible of 15, y): \
             {covered:?}"
        );
        Ok(())
    }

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

#[cfg(test)]
mod scale {
    //! Picking, camera state and the wider opening composition agree.

    use winit::dpi::{PhysicalPosition, PhysicalSize};

    use super::*;

    #[rstest::rstest]
    #[case(1, (2160, 1215))]
    #[case(8, (2592, 1458))]
    #[case(9, (2592, 1458))]
    fn zoom_is_a_free_inspection(#[case] id: usize, #[case] area: (u32, u32)) -> Result<()> {
        let mut g = Game::city(id, 0, false)?;
        let actor = g.battle.unit(0).ok_or("missing operative")?;
        for size in [area, (1440, 810), area] {
            assert_eq!(
                g.scene.dimensions(),
                size,
                "zoom must change the visible neighbourhood"
            );
            let (x, y) = g.screen(actor.pos);
            let scaled =
                |v: i32| -> Result<u32> { Ok((u32::try_from(v)? * 1440).div_euclid(size.0)) };
            g.pointer(
                PhysicalPosition::new(scaled(x)?, scaled(y)?),
                PhysicalSize::new(1440, 980),
            );
            assert_eq!(
                g.hover,
                Some(actor.pos),
                "foot anchor must remain clickable at {size:?}"
            );
            g.key(&Key::Character("z".into()))?;
            assert_eq!(
                g.battle.unit(0).map(|u| u.ap),
                Some(actor.ap),
                "zoom spends no AP"
            );
        }
        Ok(())
    }
}
