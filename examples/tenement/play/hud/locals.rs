//! Distinguish observed stations from mission objectives and orderable combatants.
use super::{DARK, GREEN, Game, Ink, PAPER, RgbaImage, bar, diamond, signals::tint};
use crate::play::{
    Pos,
    battle::Sight,
    cast::{Duty, Placement, Side},
    motion::Frame,
};

/// Reserve health bars and red targeting ink for live opponents.
/// For example, even an enemy command platform on standby has a hollow lozenge.
pub(super) const fn badge(post: Placement) -> (&'static str, Ink) {
    match post.actor.side {
        Side::Ally => ("ALLY", GREEN),
        Side::Neutral => ("LOCAL", PAPER),
        Side::Enemy => ("SECURITY", [244, 169, 101, 255]),
    }
}

/// Name an observed resident, e.g. a SAVE sign identifies the tenant on site.
pub(super) fn resident(game: &Game, seen: &Sight, p: Pos) -> [String; 4] {
    let name = game
        .battle
        .map
        .cast
        .visible(seen)
        .find(|post| post.at == p)
        .map_or_else(|| "Resident".into(), |post| post.actor.name.clone());
    let next = if seen.cache.is_some() {
        format!("TAKE marks {}.", game.battle.map.item)
    } else {
        "Keep the carrier safe.".into()
    };
    [
        "SAVE   /   RESIDENT".into(),
        name,
        "Stop here to free this tenant.".into(),
        next,
    ]
}

/// Break an identifying line close to its midpoint without splitting a name.
fn couplet(line: &str) -> [String; 2] {
    let length = line.chars().count();
    let split = line.match_indices(' ').min_by_key(|(n, _)| {
        line.get(..*n)
            .map_or(length, |s| (2 * s.chars().count()).abs_diff(length))
    });
    if length > 32
        && let Some((n, _)) = split
    {
        let (a, b) = line.split_at(n);
        return [a.into(), b.trim_start().into()];
    }
    [line.into(), String::new()]
}

/// Profile the observed post, e.g. Ken can explain his presence without costing AP.
pub(super) fn profile(post: Placement) -> [String; 4] {
    let actor = post.actor;
    let (group, _) = badge(post);
    let role = Duty::Station(post.at).label(actor.side);
    let [a, b] = couplet(&actor.line);
    [
        actor.name.clone(),
        format!("{group}  /  {role}   ·   {:02}", actor.id.0),
        a,
        b,
    ]
}

/// A separate symbol above each post stays legible against light and dark scenery.
pub(super) fn badges(im: &mut RgbaImage, g: &Game, frame: &Frame) {
    for post in g.battle.map.cast.observed(&frame.sight) {
        let alpha = g.strength(post.at.2);
        if alpha == 0 {
            continue;
        }
        let (x, y) = g.camera.window.project(post.anchor().point);
        let top = y - post.actor.pivot[1] - 12;
        let colour = tint(badge(post).1, alpha);
        for offset in -9_i32..=9 {
            let extent = 9 - offset.abs();
            bar(
                im,
                (x - extent, top + offset),
                (2 * extent + 1, 1),
                tint(DARK, alpha),
            );
        }
        for n in 5..=7 {
            diamond(im, (x, top), n, colour);
        }
    }
}
