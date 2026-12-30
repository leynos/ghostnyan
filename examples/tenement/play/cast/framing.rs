//! Inspect the actual depth field under the cast at deployment. A legal floor
//! does not imply that a crane behind a gantry will read in the opening shot.

use image::GenericImageView;
use rstest::rstest;

use super::Placement;
use crate::play::{Game, Pos, controls::Bounds};

#[derive(Debug, Default)]
struct Coverage {
    solid: usize,
    behind: usize,
    translucent: usize,
}

impl Coverage {
    /// Permit a small cut for translucent instructions. Solid occlusion is stricter.
    fn clear(&self) -> bool {
        self.solid > 0 && self.behind * 100 <= self.solid && self.translucent * 20 <= self.solid
    }
}

/// Count solid ink behind the architecture or the fixed masthead and ribbon.
fn coverage(game: &Game, post: Placement) -> Coverage {
    let (sprite, [u, v]) = post
        .actor
        .field_form(game.battle.map.id)
        .expect("accepted field art");
    let anchor = post.anchor();
    let window = game.camera.window;
    let (left, top) = window.project(anchor.point);
    let (min_x, min_y) = window.canvas((0, 76));
    let (max_x, max_y) = window.canvas((1440, 749));
    let seen = game.battle.sight();
    let bars = seen
        .cast()
        .filter(|(_, unit)| game.visible(unit.pos))
        .map(|(slot, unit)| {
            let (x, y) = game.screen(unit.pos);
            Bounds(x - 25, y - game.bar_height(slot) - 1, 50, 10)
        });
    let occupied = bars.collect::<Vec<_>>();
    let signs = game
        .placards(&seen)
        .map(|(rect, _)| rect)
        .collect::<Vec<_>>();
    let mut mask = Coverage::default();
    for (x, y, _) in sprite.pixels().filter(|(_, _, p)| p.0[3] > 100) {
        let col = left - u + i32::try_from(x).expect("small sprite");
        let row = top - v + i32::try_from(y).expect("small sprite");
        mask.solid += 1;
        if signs.iter().any(|b| b.contains((col, row))) {
            mask.translucent += 1;
        }
        let is_hidden = !(min_x..max_x).contains(&col)
            || !(min_y..max_y).contains(&row)
            || occupied.iter().any(|b| b.contains((col, row)))
            || game.covered(
                (col, row),
                i64::from(anchor.depth)
                    + crate::district::support_depth(post.actor.span, (col - left, row - top)),
            );
        if is_hidden {
            mask.behind += 1;
        }
    }
    mask
}

/// Show neighbouring clear corners when a new scenic piece hides a station.
/// These are visual suggestions. The full placement check still applies.
fn neighbours(game: &Game, post: Placement) -> Vec<Pos> {
    let mut choices = game
        .battle
        .map
        .board
        .floor
        .iter()
        .copied()
        .filter(|p| p.2 == post.at.2 && p.planar(post.at) <= 14)
        .collect::<Vec<_>>();
    choices.sort_by_key(|p| p.planar(post.at));
    choices
        .into_iter()
        .filter(|&at| {
            let sample = Placement { at, ..post };
            if !sample
                .cells()
                .all(|p| post.contains(p) || game.battle.map.board.floor.contains(&p))
            {
                return false;
            }
            coverage(game, sample).clear()
        })
        .take(8)
        .collect()
}

#[rstest]
#[case(1..=5)]
#[case(6..=10)]
#[case(11..=15)]
#[case(16..=20)]
#[case(21..=25)]
#[case(26..=29)]
fn opening_cast_stays_legible(#[case] stages: std::ops::RangeInclusive<usize>) {
    let mut problems = vec![];
    for id in stages {
        let game = Game::city(id, 0, false).expect("open campaign");
        let seen = game.battle.sight();
        let cast = &game.battle.map.cast;
        for post in cast.stations() {
            let mask = coverage(&game, post);
            let in_sight = cast.at_station(&seen, post.at).is_some();
            if !mask.clear() || !in_sight {
                let alternatives = neighbours(&game, post);
                problems.push(format!(
                    "{} {} {:?} {mask:?} in sight {in_sight} options {alternatives:?}",
                    id, post.actor.id.0, post.at
                ));
            }
        }
    }
    assert!(
        problems.is_empty(),
        "check foreground scenery\n{}",
        problems.join("\n")
    );
}
