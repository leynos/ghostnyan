//! Draw the next step from public observations. During a replay, committed
//! outcomes may be many frames ahead of the people still on screen.

use super::{Aim, EXIT, GOLD, GREEN, Game, Hud, NAMES, Order, PAPER, RgbaImage, Status, bar};
use crate::play::{
    Pos,
    battle::{Notice, Sight, Unit},
    board::{Board, DoorAction},
    district::SWITCH,
};

type Advice = [String; 4];

pub(super) struct Guide<'a> {
    game: &'a Game,
    seen: &'a Sight,
}

impl<'a> Guide<'a> {
    /// Pair an observation with its controls, e.g. the frame before a rescue.
    pub(super) const fn new(game: &'a Game, seen: &'a Sight) -> Self { Self { game, seen } }

    fn carrier(&self) -> Option<(&'static str, Unit)> {
        let (i, u) = self.seen.cast().find(|(_, u)| u.cargo)?;
        Some((NAMES.get(i)?, u))
    }

    fn waiting(&self) -> usize { self.seen.residents.iter().flatten().count() }

    /// The headline tracks the next objective even while the pointer is elsewhere.
    pub(super) fn goal(&self) -> String {
        if self.game.battle.status != Status::Live && !self.game.playback.playing() {
            return "OPERATION OVER".into();
        }
        match self.waiting() {
            2 => return "SAVE BOTH RESIDENTS   /   F1".into(),
            1 => return "SAVE ONE RESIDENT   /   F1".into(),
            _ => (),
        }
        if let Some((carrier, _)) = self.carrier() {
            return format!("{carrier} TO EXIT   /   F1");
        }
        let item = self.game.battle.map.item.to_uppercase();
        let floor = self.seen.cache.map_or(1, |p| p.2 + 1);
        format!("TAKE {item}   /   F{floor}")
    }

    fn escape(&self) -> Advice {
        let occupant = self.seen.cast().find(|(_, u)| u.pos == EXIT && !u.cargo);
        let move_first = if let Some((i, _)) = occupant {
            format!("{} must clear EXIT first.", NAMES.get(i).unwrap_or(&"ALLY"))
        } else {
            "Stop on EXIT to extract.".into()
        };
        let recover = if let Some((carrier, u)) = self.carrier() {
            if u.pos == EXIT {
                format!("Keep {carrier} on EXIT.")
            } else {
                format!("{carrier} must reach EXIT on F1.")
            }
        } else {
            let floor = self.seen.cache.map_or(1, |p| p.2 + 1);
            format!("Recover {} on F{floor}.", self.game.battle.map.item)
        };
        let left = match self.waiting() {
            2 => "Free both people at SAVE.",
            1 => "Free the last person at SAVE.",
            _ => "Only the carrier must exit.",
        };
        ["EXIT   /   STREET".into(), recover, left.into(), move_first]
    }

    fn resident(&self) -> Advice {
        let more = self.waiting() > 0;
        let next = if more {
            "Go to the other SAVE on F1.".into()
        } else if let Some((name, actor)) = self.carrier() {
            if actor.pos == EXIT {
                "All residents are safe.".into()
            } else {
                format!("Get {name} to EXIT on F1.")
            }
        } else {
            format!(
                "TAKE {} on F{}.",
                self.game.battle.map.item,
                self.seen.cache.map_or(1, |p| p.2 + 1)
            )
        };
        let [first, second] = if more {
            [
                "Just rent slips in my case.",
                "Our leases are in the registry.",
            ]
        } else {
            [
                "They listed my flat as empty.",
                "The registry proves I live here.",
            ]
        };
        [
            "RESIDENT   /   SAFE".into(),
            first.into(),
            second.into(),
            next,
        ]
    }

    fn item(&self, p: Pos) -> Advice {
        [
            format!("TAKE   /   F{}", p.2 + 1),
            format!("Stop here for {}.", self.game.battle.map.item),
            "Any operative can collect.".into(),
            "Send the carrier to EXIT on F1.".into(),
        ]
    }

    fn landing(&self, p: Pos, q: Pos) -> Advice {
        let (verb, link) = super::markers::Marker::climb_words(p, q);
        let way = if p.2 < q.2 { "UP" } else { "DOWN" };
        let standing = self
            .seen
            .unit(self.seen.selected)
            .is_some_and(|u| u.pos == p);
        let heading = format!("{link}   /   {way} TO F{}", q.2 + 1);
        if standing && self.game.landings.first == Some(p) {
            let actor = NAMES.get(self.seen.selected).unwrap_or(&"the operative");
            return [
                heading,
                format!("Click {actor}. Choose {verb}."),
                format!("Confirm to cross for {} AP.", Board::CLIMB),
                "Shortcut   [U] then ENTER".into(),
            ];
        }
        let (action, confirm) = if self.game.confirm == Some(q) && standing {
            ("Click the sign again.", "Or press ENTER to cross.")
        } else if standing {
            ("Click the operative for orders.", "[U] or click the sign.")
        } else {
            ("Stop here to use the link.", "Then click the operative.")
        };
        [
            heading,
            format!("Crossing costs {} AP.", Board::CLIMB),
            action.into(),
            confirm.into(),
        ]
    }

    fn shield(&self, unit: Unit) -> Advice {
        let b = &self.game.battle;
        let part = match b.aim {
            Aim::Rifle => "Gun",
            Aim::Sensor => "Sensor",
            Aim::Drive => "Drive",
            _ => "Body",
        };
        let (how, why) = if matches!(b.aim, Aim::Snap | Aim::Aimed) {
            let weapon = if unit.gun == 0 {
                "Gun already disabled."
            } else {
                "[A] cycle to WEAPON (6 armour)."
            };
            ("Aim improves hit chance only.", weapon)
        } else {
            (
                "A hit damages equipment only.",
                "Zero disables this component.",
            )
        };
        [
            "SHIELD   /   HIT FORECAST".into(),
            format!(
                "{part} armour {}   /   {} DMG",
                b.aim.armour(5),
                b.forecast(5)
            ),
            how.into(),
            why.into(),
        ]
    }

    /// Explain a specific target only after confirming it belongs to this observation.
    fn inspection(&self, p: Pos) -> Option<Advice> {
        if let Some(u) = self.seen.unit(5).filter(|u| u.pos == p) {
            return Some(self.shield(u));
        }
        if p == EXIT {
            return Some(self.escape());
        }
        if self.seen.cache == Some(p) {
            return Some(self.item(p));
        }
        if self.seen.residents.contains(&Some(p)) {
            return Some([
                "SAVE   /   RESIDENT".into(),
                "Stop on this square.".into(),
                "The tenant leaves safely.".into(),
                if self.seen.cache.is_some() {
                    format!("TAKE marks {}.", self.game.battle.map.item)
                } else {
                    "Keep the carrier safe.".into()
                },
            ]);
        }
        if p == SWITCH && !self.seen.offline {
            return Some([
                "POWER   /   OPTIONAL".into(),
                "Stop here to cut the circuit.".into(),
                "40 AP included in move cost.".into(),
                "Shuts down the loader.".into(),
            ]);
        }
        None
    }

    fn route(&self, p: Pos) -> Option<Advice> {
        let b = &self.game.battle;
        if let Some(actor) = self.seen.unit(self.seen.selected)
            && b.map
                .board
                .links
                .get(&actor.pos)
                .map(|link| &link.destination)
                == Some(&p)
        {
            return Some(self.landing(actor.pos, p));
        }
        if let Some(&dest) = b.map.board.links.get(&p).map(|link| &link.destination) {
            return Some(self.landing(p, dest));
        }
        if let Some((_, Order::Walk(route))) = &self.game.feedback.preview {
            let cost = b.map.board.partitions.opening_cost(&route.steps);
            if cost > 0 {
                return Some([
                    "DOOR   /   AUTO".into(),
                    format!("Opening adds {cost} AP in total."),
                    "Included in this route.".into(),
                    "Closes behind you for free.".into(),
                ]);
            }
        }
        None
    }

    /// Distinguish inspecting a floor remotely from standing beside an interaction.
    fn at_feet(&self, actor: Unit) -> Option<Advice> {
        let g = self.game;
        if actor.pos == EXIT {
            return Some(self.escape());
        }
        if let Some(&dest) = g
            .battle
            .map
            .board
            .links
            .get(&actor.pos)
            .map(|link| &link.destination)
        {
            return Some(self.landing(actor.pos, dest));
        }
        if let Some(order) = g.battle.map.board.partitions.adjacent(actor.pos).next() {
            let open = matches!(order, DoorAction::Close(_));
            return Some([
                if open {
                    "DOOR   /   OPEN"
                } else {
                    "DOOR   /   CLOSED"
                }
                .into(),
                "Click the operative for orders.".into(),
                if open {
                    "Close to block sight."
                } else {
                    "Open to see through."
                }
                .into(),
                format!("{} AP   /   Stay in place.", Board::OPEN),
            ]);
        }
        None
    }

    /// Keep a newly reached stair or ladder visible until its first order.
    fn arrival_hint(&self) -> Option<Advice> {
        let g = self.game;
        let p = g.landings.first?;
        if g.confirm.is_some() || !g.visible(p) {
            return None;
        }
        let actor = self.seen.unit(self.seen.selected)?;
        if actor.pos != p {
            return None;
        }
        let to = g.battle.map.board.links.get(&p)?.destination;
        Some(self.landing(p, to))
    }

    /// Explain a hovered target or route before a more general objective.
    fn preview_hint(&self) -> Option<Advice> {
        let (p, _) = self.game.feedback.preview.as_ref()?;
        self.inspection(*p).or_else(|| self.route(*p))
    }

    /// Explain the latest committed result before the next general objective.
    fn notice_hint(&self) -> Option<Advice> {
        match self.game.battle.notice {
            Notice::Rescue => Some(self.resident()),
            Notice::Pickup => Some(self.escape()),
            Notice::Drop => self.seen.cache.map(|p| self.item(p)),
            Notice::Fire { target: 5, .. } => self.seen.unit(5).map(|u| self.shield(u)),
            _ => None,
        }
    }

    /// Keep the hand-off visible until the next order, including after a skip.
    pub(super) fn advice(&self) -> Option<Advice> {
        if self.game.playback.playing() {
            return None;
        }
        self.arrival_hint()
            .or_else(|| self.preview_hint())
            .or_else(|| self.notice_hint())
            .or_else(|| self.next_objective())
    }

    /// Suggest a local affordance when no event needs explanation.
    fn next_objective(&self) -> Option<Advice> {
        let g = self.game;
        let actor = self.seen.unit(self.seen.selected)?;
        if g.visible(actor.pos)
            && let Some(note) = self.at_feet(actor)
        {
            return Some(note);
        }
        if self.waiting() > 0
            && let Some(p) = self.seen.cache
        {
            return Some([
                "EVICTION   /   HELIOS".into(),
                "The registry proves tenancy.".into(),
                "Stop at each SAVE to help.".into(),
                format!("Find the registry on F{}.", p.2 + 1),
            ]);
        }
        if actor.cargo {
            return Some(self.escape());
        }
        if let Some(p) = self.seen.cache.filter(|p| p.2 != g.level) {
            return Some([
                format!("TAKE {}   /   F{}", g.battle.map.item, p.2 + 1),
                "PG UP / DN to view floors.".into(),
                "Click TAKE to plot a route.".into(),
                "Or use [U] at a landing.".into(),
            ]);
        }
        None
    }
}

impl Hud {
    /// Print the context separately from the subtitle and the action price.
    pub(super) fn tips(&self, im: &mut RgbaImage, guide: &Guide<'_>) {
        let lines = guide.advice().unwrap_or_else(|| {
            [
                "1-4 SELECT     G COVER 20".into(),
                "V VENT 25      H HEAL 25".into(),
                "L RELOAD 12    S SMOKE 20".into(),
                "SPACE   END PHASE".into(),
            ]
        });
        bar(im, (1019, 767), (2, 144), [68, 80, 98, 255]);
        for (line, (y, size, ink)) in lines.iter().zip([
            (765, 22, GOLD),
            (805, 20, PAPER),
            (843, 20, PAPER),
            (881, 20, GREEN),
        ]) {
            self.fonts.text(im, ((1040, y), size, ink), line);
        }
    }
}
