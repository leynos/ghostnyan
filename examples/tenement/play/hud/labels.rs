//! Choose the active camera label and unit colours for the HUD.

use super::{GOLD, GREEN, Game, Ink, PAPER, RED};
use crate::play::battle::{Battle, Side, Unit};

/// Distinguish the active operative, allies and disabled defenders.
pub(super) const fn health_colour(i: usize, selected: usize, unit: Unit, offline: bool) -> Ink {
    let disabled_loader = i == 6 && offline;
    if i == selected {
        GOLD
    } else if matches!(Battle::side(i), Side::Crew) {
        GREEN
    } else if unit.gun == 0 || disabled_loader {
        PAPER
    } else {
        RED
    }
}

/// Describe the active cut plane or the compact seed in the masthead.
pub(super) fn camera_label(g: &Game) -> String {
    if g.battle.patrol != super::super::battle::Patrol::Live {
        format!(
            "F{} / 3   TRIAL   ENEMY POWER {}",
            g.level + 1,
            g.battle.patrol.power()
        )
    } else if g.battle.map.expanded {
        format!("F{} / 3   QWED  PG UP/DN  Z ZOOM", g.level + 1)
    } else {
        format!(
            "SEED {}   /   PAN {}+{}",
            g.battle.map.seed,
            g.pan,
            g.battle.map.extra - g.pan
        )
    }
}
