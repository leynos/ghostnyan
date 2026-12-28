//! Validate explicit access orders against the current operative and shared geometry.

use super::{Battle, Command, Notice, Pos, Rejection};
use crate::play::board::{Board, DoorAction};

impl Battle {
    /// Quote one linked crossing. A soldier on the far landing cannot become a target.
    pub fn crossing_price(&self, from: Pos, to: Pos) -> Result<i32, Rejection> {
        let actor = self.operative()?;
        if actor.pos != from || self.map.board.links.get(&from) != Some(&to) {
            return Err(Rejection::Landing);
        }
        let route = self.walk_preview(actor, to)?;
        if route.steps != [from, to] {
            return Err(Rejection::Blocked);
        }
        Ok(route.ap)
    }

    /// Quote the action from either face, e.g. four unreserved AP to shut a door.
    pub fn door_price(&self, order: DoorAction) -> Result<i32, Rejection> {
        let actor = self.operative()?;
        let side = order.side();
        if side.opposite(actor.pos).is_none()
            || self.map.board.partitions.action(side) != Some(order)
        {
            return Err(Rejection::Unavailable);
        }
        if actor.ap - actor.reserve < Board::OPEN {
            return Err(Rejection::Ap);
        }
        Ok(Board::OPEN)
    }

    /// Apply an explicit order, e.g. a second Open cannot close a leaf or spend AP.
    pub fn operate(&mut self, order: DoorAction) {
        let cost = match self.door_price(order) {
            Ok(cost) => cost,
            Err(reason) => {
                self.notice = Notice::Denied(reason);
                return;
            }
        };
        let slot = self.selected;
        let before = self.observing();
        if matches!(order, DoorAction::Close(_)) {
            self.remember();
        }
        self.map.board.partitions.apply(order);
        self.edit(slot, |unit| unit.ap -= cost);
        self.observe();
        let event = Notice::Door(order);
        self.handling(before.as_ref(), event);
        self.emit(event);
        self.checkpoint(Command::Door(slot, order));
    }
}
