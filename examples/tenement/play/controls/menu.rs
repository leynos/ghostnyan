//! A stationary operative can preview one turn, crossing or door order at a time.

use winit::keyboard::{Key, NamedKey};

use super::{Bounds, Game, Gesture, Point, Pos, Rejection, Result, Spin, Turn};
use crate::play::{
    Battle,
    battle::Notice,
    board::{Cells, DoorAction},
};

/// Remember actual stops, never the intermediate links of a longer route.
#[derive(Default)]
pub(in crate::play) struct Landings {
    visited: Cells,
    pub first: Option<Pos>,
}

impl Landings {
    /// Offer the first-use prompt once per landing, including the return end.
    pub fn arrive(&mut self, p: Pos) { self.first = self.visited.insert(p).then_some(p); }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::play) enum Local {
    Climb { from: Pos, to: Pos },
    Door(DoorAction),
}

impl Local {
    /// Reuse the normal route and threshold validators for an explicit action.
    fn price(self, battle: &Battle) -> std::result::Result<i32, Rejection> {
        match self {
            Self::Climb { from, to } => battle.crossing_price(from, to),
            Self::Door(order) => battle.door_price(order),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::play) struct Offer {
    pub action: Local,
    pub price: std::result::Result<i32, Rejection>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::play) enum Choice {
    Facing(Turn),
    Tile(Offer),
}

impl Choice {
    /// The dial shows the current bearing while inspecting a door or climb.
    pub fn turn(self) -> Turn {
        match self {
            Self::Facing(turn) => turn,
            Self::Tile(_) => Turn::default(),
        }
    }

    /// Draw the confirmation button only for a priced action or non-zero turn.
    pub fn valid(self, b: &Battle) -> bool {
        match self {
            Self::Facing(turn) => b.turn_preview(turn).is_ok(),
            Self::Tile(offer) => offer.price.is_ok(),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::play) enum Button {
    Rotate(Spin),
    Tile(Offer),
    Commit,
    Cancel,
}

pub(in crate::play) struct Menu {
    pub choice: Choice,
    offers: Vec<Offer>,
    at: Pos,
}

impl Menu {
    /// Price only once on entry. Neither a redraw nor a pointer move reruns pathfinding.
    fn new(b: &Battle, pos: Pos) -> Self {
        let board = &b.map.board;
        let climb = board.links.get(&pos).map(|link| Local::Climb {
            from: pos,
            to: link.destination,
        });
        let doors = board.partitions.adjacent(pos).map(Local::Door);
        let offers = climb
            .into_iter()
            .chain(doors)
            .map(|action| Offer {
                action,
                price: action.price(b),
            })
            .collect();
        Self {
            choice: Choice::Facing(Turn::default()),
            offers,
            at: pos,
        }
    }

    /// Place the compact controls inside the playable view, including at corners.
    pub fn halo(&self, game: &Game) -> (Point, impl Iterator<Item = (Button, Bounds)> + '_) {
        let (x, y) = game.camera.window.project(self.at.screen(0));
        let scale = i32::try_from(game.camera.window.size().0).unwrap_or(i32::MAX);
        let centre = (
            (x * 1440).div_euclid(scale).clamp(161, 1279),
            (y * 1440).div_euclid(scale).clamp(295, 605) - 45,
        );
        let fixed = [
            (
                Button::Rotate(Spin::Anticlockwise),
                Bounds(centre.0 - 160, centre.1 - 23, 104, 46),
            ),
            (
                Button::Rotate(Spin::Clockwise),
                Bounds(centre.0 + 56, centre.1 - 23, 104, 46),
            ),
            (
                Button::Commit,
                Bounds(centre.0 - 57, centre.1 + 104, 114, 46),
            ),
        ];
        let local = self
            .offers
            .iter()
            .copied()
            .enumerate()
            .map(move |(i, offer)| {
                let (dx, dy) = [(-112, -105), (4, -105), (-112, 55), (4, 55), (-54, -157)]
                    .get(i)
                    .copied()
                    .unwrap_or((-54, -157));
                (
                    Button::Tile(offer),
                    Bounds(centre.0 + dx, centre.1 + dy, 108, 43),
                )
            });
        (centre, fixed.into_iter().chain(local))
    }

    /// Give the original panel priority whenever its full-size control is hit.
    pub fn halo_at(&self, game: &Game, point: Point) -> Option<Button> {
        let (centre, mut buttons) = self.halo(game);
        buttons
            .find(|(_, bounds)| bounds.contains(point))
            .map(|(button, _)| button)
            .or_else(|| {
                ((point.0 - centre.0).abs() <= 38
                    && (centre.1 - 29..=centre.1 + 53).contains(&point.1))
                .then_some(Button::Cancel)
            })
    }

    /// A regular square needs only the four facing controls.
    pub const fn has_actions(&self) -> bool { !self.offers.is_empty() }

    /// Keep the confirm and cancel rows fixed, e.g. if a landing adds a third option.
    pub fn buttons(&self) -> impl Iterator<Item = (Button, Bounds)> + '_ {
        let (w, x) = if self.offers.is_empty() {
            (472, 936)
        } else {
            (229, 693)
        };
        let fixed = [
            (Button::Rotate(Spin::Anticlockwise), Bounds(450, 804, w, 50)),
            (Button::Rotate(Spin::Clockwise), Bounds(x, 804, w, 50)),
            (Button::Cancel, Bounds(450, 864, 472, 50)),
            (Button::Commit, Bounds(936, 864, 472, 50)),
        ];
        let count = i32::try_from(self.offers.len()).unwrap_or(1).max(1);
        let span = 480_i32.div_euclid(count);
        let local = (0..).zip(&self.offers).map(move |(i, &offer)| {
            (
                Button::Tile(offer),
                Bounds(936 + i * span, 804, span - 8, 50),
            )
        });
        fixed.into_iter().chain(local)
    }

    /// Exclude the gutter from both neighbouring controls.
    pub fn at(&self, point: Point) -> Option<Button> {
        self.buttons()
            .find(|(_, bounds)| bounds.contains(point))
            .map(|(button, _)| button)
    }

    /// Route keys to this panel first, e.g. pressing Space cannot end the turn.
    pub(super) fn key(&self, key: &Key) -> Option<Button> {
        match key {
            Key::Named(NamedKey::ArrowLeft) => Some(Button::Rotate(Spin::Anticlockwise)),
            Key::Named(NamedKey::ArrowRight) => Some(Button::Rotate(Spin::Clockwise)),
            Key::Named(NamedKey::Enter) => Some(Button::Commit),
            Key::Named(NamedKey::Escape) => Some(Button::Cancel),
            Key::Character(k) if k.eq_ignore_ascii_case("t") => Some(Button::Cancel),
            Key::Character(k) if k.eq_ignore_ascii_case("u") => self
                .offers
                .iter()
                .find(|o| matches!(o.action, Local::Climb { .. }))
                .copied()
                .map(Button::Tile),
            Key::Character(k) => self
                .offers
                .get(k.parse::<usize>().ok()?.checked_sub(1)?)
                .copied()
                .map(Button::Tile),
            _ => None,
        }
    }
}

impl Game {
    /// Draw and hit-test the same panel, e.g. after choosing a door.
    pub(in crate::play) const fn menu(&self) -> Option<&Menu> {
        if let Gesture::Menu(ref menu) = self.gesture {
            Some(menu)
        } else {
            None
        }
    }

    /// Clicking the selected actor cancels a pinned map order for free.
    pub(super) fn compass(&mut self) -> Result<()> {
        if let Ok(actor) = self.battle.operative() {
            self.approach(actor.pos)?;
            self.hover = None;
            self.confirm = None;
            self.landings.first = None;
            self.reset_wheel();
            self.feedback.invalidate();
            self.gesture = Gesture::Menu(Menu::new(&self.battle, actor.pos));
        }
        Ok(())
    }

    /// Choosing a tile action replaces the turn preview, so confirmation spends once.
    pub(super) fn choose(&mut self, button: Button) -> Result<()> {
        let Gesture::Menu(menu) = &mut self.gesture else {
            return Ok(());
        };
        match button {
            Button::Cancel => self.gesture = Gesture::Idle,
            Button::Rotate(spin) => menu.choice = Choice::Facing(menu.choice.turn().advance(spin)),
            Button::Tile(offer) => menu.choice = Choice::Tile(offer),
            Button::Commit if menu.choice.valid(&self.battle) => {
                let choice = menu.choice;
                self.gesture = Gesture::Idle;
                self.commit_choice(choice)?;
            }
            Button::Commit => (),
        }
        Ok(())
    }

    /// Validate on the current turn. An occupied stair exit can never become a shot.
    fn commit_choice(&mut self, choice: Choice) -> Result<()> {
        self.feedback.invalidate();
        match choice {
            Choice::Facing(turn) => {
                self.battle.watch();
                self.battle.turn_in_place(turn);
            }
            Choice::Tile(Offer {
                action: Local::Door(order),
                ..
            }) => {
                self.battle.watch();
                self.battle.operate(order)?;
            }
            Choice::Tile(Offer {
                action: Local::Climb { from, to },
                ..
            }) => {
                match self.battle.crossing_price(from, to) {
                    Ok(_) => self.execute(to)?,
                    Err(reason) => self.battle.notice = Notice::Denied(reason),
                }
                return self.sound();
            }
        }
        self.present();
        self.sound()
    }
}
