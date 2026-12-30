//! Subtle stationary motion and flash-free recoil for a field silhouette.

use super::{Clip, Game, Player, Pose};

impl Player {
    /// Move shoulders and the sling by a pixel while keeping boots planted.
    pub(super) fn breath(&self, game: &Game) -> i32 {
        if self.guest.is_some() {
            return 0;
        }
        if game.feedback.reduced {
            return 0;
        }
        let mounted_walker = self.slot == 6 && game.battle.map.cast.defender(self.slot).is_some();
        if mounted_walker {
            return 0;
        }
        if !matches!(self.pose.clip, Clip::Rest | Clip::Brace) {
            return 0;
        }
        let t = game
            .last_tick
            .unwrap_or_default()
            .wrapping_add(self.slot * 17)
            .rem_euclid(108);
        i32::from((21..74).contains(&t)) + i32::from((33..61).contains(&t))
    }

    /// Some firing frames contain several painted bursts. Recoil the steady
    /// torso instead, using the same bearing and planted boots.
    pub(super) fn shooting_pose(&self, g: &Game) -> (Pose, i32) {
        let mut pose = self.pose;
        if pose.clip != Clip::Fire {
            return (pose, 0);
        }
        if g.flashes() {
            return (pose, 0);
        }
        if g.battle.map.cast.defender(self.slot).is_some() {
            return (pose, 0);
        }
        let lift = match pose.image {
            2 | 5 => 1,
            3 | 4 => 3,
            _ => 0,
        };
        pose.clip = Clip::Rest;
        pose.image = 0;
        (pose, lift)
    }
}
