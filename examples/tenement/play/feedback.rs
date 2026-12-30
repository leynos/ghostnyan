//! Translate typed simulation effects into the HUD and audio vocabulary.
use super::{
    battle::{Aim, NAMES, Notice, Rejection, Utility},
    board::{Board, DoorAction},
};

impl Rejection {
    pub const fn text(self) -> &'static str {
        match self {
            Self::Ended => "R to replay",
            Self::Actor => "Choose operative",
            Self::Blocked => "Blocked",
            Self::Landing => "Stop on a STAIR or LADDER square first.",
            Self::Ap => "Insufficient AP",
            Self::Hot => "Thermal limit / P for pistol",
            Self::Empty => "Reload first",
            Self::Broken => "Already disabled",
            Self::Reach => "Baton requires adjacent target",
            Self::Sight => "No clear line of fire",
            Self::Unavailable => "Unavailable",
        }
    }
}

impl super::Battle {
    /// Resolve an observed deployment slot, e.g. the powered machine on this operation.
    pub(super) fn call_sign(&self, slot: usize) -> &'static str {
        self.map.cast.defender(slot).map_or_else(
            || NAMES.get(slot).copied().unwrap_or("Unknown"),
            |actor| actor.name.as_str(),
        )
    }
}

impl Notice {
    pub const fn sound(self) -> &'static str {
        match self {
            Self::Door(DoorAction::Open(_)) => "open",
            Self::Door(DoorAction::Close(_)) => "close",
            Self::Ready => "ready",
            Self::Win => "clear",
            Self::Loss => "lost",
            Self::Pickup => "pickup",
            Self::Use(Utility::Guard) => "guard",
            Self::Fire { .. } | Self::Drop => "shot",
            Self::Use(_) | Self::Rescue | Self::Offline | Self::Strike => "metal",
            _ => "select",
        }
    }

    /// Name only the slot reported in the public notice, e.g. a hit on a shield.
    pub fn describe(self, battle: &super::Battle) -> String {
        match self {
            Self::Ready => "Click a gold sign to preview a route.",
            Self::Win => "Extraction complete",
            Self::Loss => "Extraction failed",
            Self::Pickup => "Package secure  /  Return to EXIT",
            Self::Rescue => "Resident escorted to safety",
            Self::Offline => return format!("Circuit cut  /  {} offline", battle.call_sign(6)),
            Self::Quiet => "No contact",
            Self::Use(key) => match key {
                Utility::Guard => "Cover order changed",
                Utility::Vent => "Vented",
                Utility::Heal => "Medkit used",
                Utility::Reload => "Reloaded",
                Utility::Smoke => "Smoke deployed",
            },
            Self::Denied(reason) => reason.text(),
            Self::Turned(turn) => return format!("Turned  /  -{} AP", turn.cost()),
            Self::Moved(ap) => return format!("Moved  /  -{ap} AP"),
            Self::Fire {
                target,
                aim,
                damage,
                ..
            } => {
                let name = battle.call_sign(target);
                return if damage == 0 {
                    format!("{name}  /  MISS")
                } else if matches!(aim, Aim::Snap | Aim::Aimed) {
                    format!("{name}  /  -{damage} HP")
                } else {
                    format!("{name}  /  {aim:?} hit for {damage}")
                };
            }
            Self::Door(order) => {
                let verb = match order {
                    DoorAction::Open(_) => "opened",
                    DoorAction::Close(_) => "closed",
                };
                return format!("Door {verb}  /  -{} AP", Board::OPEN);
            }
            Self::Strike => "Baton strike",
            Self::Swing => "Baton  /  MISS",
            Self::Drop => "Package dropped",
        }
        .into()
    }
}
