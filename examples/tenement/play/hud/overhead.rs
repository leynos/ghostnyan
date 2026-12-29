//! Health, targeting and actual combat feedback in front of the cast.

use super::{
    DARK,
    GOLD,
    GREEN,
    Game,
    Hud,
    Ink,
    NAMES,
    Order,
    PAPER,
    RED,
    RgbaImage,
    bar,
    diamond,
    dot,
    ground::phase,
    signals::tint,
};
use crate::play::{
    battle::{Notice, Utility},
    motion::{Accent, Clip, Frame, Point},
};

fn brackets(im: &mut RgbaImage, (x, y): Point, radius: i32, colour: Ink) {
    for h in [-1, 1] {
        for v in [-1, 1] {
            let a = x + h * radius;
            let b = y + v * radius;
            bar(im, (a.min(a - 14 * h), b - 1), (15, 3), colour);
            bar(im, (a - 1, b.min(b - 14 * v)), (3, 15), colour);
        }
    }
}

impl Game {
    /// Place a health bar above the tallest equipped item, e.g. a radio aerial.
    pub(in crate::play) fn bar_height(&self, slot: usize) -> i32 {
        let height = self
            .battle
            .map
            .cast
            .defender(slot)
            .map_or(0, |p| p.pivot[1] + 18);
        height.max(if slot == 6 { 125 } else { 112 })
    }
}

fn health(im: &mut RgbaImage, g: &Game, frame: &Frame) {
    for (slot, pose) in frame.people(g) {
        let Some(unit) = frame.sight.unit(slot) else {
            continue;
        };
        let (x, y) = g.camera.window.project(pose.foot.point);
        let colour =
            super::labels::health_colour(slot, frame.sight.selected, unit, frame.sight.offline);
        let top = y - g.bar_height(slot);
        let full = match slot {
            4 => 60,
            5 => 75,
            6 => 90,
            _ => 80,
        };
        let width = (44 * unit.hp).div_euclid(full);
        bar(im, (x - 24, top), (48, 8), tint(DARK, pose.alpha));
        bar(im, (x - 22, top + 2), (width, 4), tint(colour, pose.alpha));
        if pose.clip == Clip::Brace {
            bar(im, (x - 17, top - 5), (34, 2), tint(GREEN, pose.alpha));
        }
    }
}

/// A planning line starts outside the selected figure. A confirmed shot
/// can follow the actual firearm when its owner is in this observation.
struct Launch {
    centre: Point,
    muzzle: Option<Point>,
}

impl Launch {
    /// Match the emitter through the sampled frame, including the current floor cut.
    fn observed(g: &Game, frame: &Frame, from: Point) -> Option<Self> {
        let (slot, pose) = frame.people(g).find(|(_, p)| p.foot.point == from)?;
        Some(Self {
            centre: g.camera.window.project(from),
            muzzle: g.muzzle(slot, pose.facing),
        })
    }

    /// Leave out the tracer when a long barrel already overlaps the target.
    fn segment(self, (tx, ty): Point) -> Option<(Point, Point, i32)> {
        let (x, y) = self.centre;
        let (u, v) = self.muzzle.unwrap_or((0, -51));
        let (dx, dy) = (tx - x - u, ty - 51 - y - v);
        if dx * (tx - x) + dy * (ty - y) <= 0 {
            return None;
        }
        let skip = if self.muzzle.is_some() { 1 } else { 24 };
        Some(((x + u, y + v), (dx, dy), skip))
    }
}

/// Project a bullet line between visible bodies. Leave both silhouettes clear.
fn ray(im: &mut RgbaImage, start: Launch, end: Point, (colour, phase): (Ink, i32)) {
    let Some(((x, y), (dx, dy), skip)) = start.segment(end) else {
        return;
    };
    let span = dx.abs().max(dy.abs());
    for i in skip..span - 26 {
        let u = x + (i * dx).div_euclid(span);
        let v = y + (i * dy).div_euclid(span);
        let lit = (i - 3 * phase).rem_euclid(27) < 9;
        bar(im, (u - 2, v - 2), (5, 5), tint(colour, 11));
        dot(im, u, v, if lit { PAPER } else { colour });
    }
}

fn target(im: &mut RgbaImage, g: &Game, point: Point) {
    let tick = phase(g);
    let (x, y) = g.camera.window.project(g.feedback.focus.unwrap_or(point));
    if let Some(actor) = g
        .battle
        .unit(g.battle.selected)
        .filter(|a| g.visible(a.pos))
    {
        let start = Launch {
            centre: g.screen(actor.pos),
            muzzle: None,
        };
        ray(im, start, (x, y), (RED, tick));
    }
    let radius = if g.confirm.is_some() { 35 } else { 41 };
    brackets(im, (x, y - 50), radius, RED);
    if tick == 74 {
        bar(im, (x + radius - 10, y - 52 - radius), (15, 2), PAPER);
    }
}

fn impact(im: &mut RgbaImage, (x, y): Point, t: i32, hit: bool) {
    if !(0..10).contains(&t) {
        return;
    }
    let alpha = u8::try_from(255 - 25 * t).unwrap_or_default();
    if hit {
        brackets(im, (x, y - 51), 18 + 3 * t, tint(PAPER, alpha));
    }
    for sign in [-1, 1] {
        let x0 = x + sign * (27 + t * 4);
        let colour = if hit { GOLD } else { PAPER };
        bar(im, (x0, y - 70 + sign * 4 * t), (9, 2), tint(colour, alpha));
    }
}

/// Steam and smoke separate into translucent eddies that drift with age.
fn vapour(im: &mut RgbaImage, (x, y): Point, age: i32, colour: Ink) {
    for plume in 0..7 {
        let age_step = (age + plume * 7).rem_euclid(51);
        let u = x + (plume * 39).rem_euclid(69) - 37 + age_step.midpoint(0);
        let v = y - 13 - age_step * 2;
        let size = 5 + age_step.midpoint(0);
        let alpha = u8::try_from(2 * age_step.min(51 - age_step)).unwrap_or_default();
        for h in -size..size {
            let half = (size * size - h * h).isqrt();
            bar(im, (u - half, v + h), (half * 2, 1), tint(colour, alpha));
        }
    }
}

fn pulse(im: &mut RgbaImage, (x, y): Point, t: i32, notice: Notice) {
    let alpha = u8::try_from((20 - t) * 12).unwrap_or_default();
    match notice {
        Notice::Use(Utility::Vent | Utility::Smoke) => vapour(im, (x, y), t, tint(PAPER, alpha)),
        Notice::Use(Utility::Heal) => {
            bar(im, (x + 24, y - 82 - t), (7, 22), tint(GREEN, alpha));
            bar(im, (x + 17, y - 75 - t), (21, 7), tint(GREEN, alpha));
        }
        _ => {
            for n in [0, 6] {
                diamond(im, (x, y - 57), 23 + t * 2 + n, tint(GREEN, alpha));
            }
        }
    }
}

fn effect(im: &mut RgbaImage, g: &Game, frame: &Frame) {
    if let Some(p) = frame.sight.smoke.filter(|p| g.visible(*p)) {
        vapour(im, g.screen(p), phase(g), PAPER);
    }
    let Some((accent, t)) = frame.accent else {
        return;
    };
    let project = |point| g.camera.window.project(point);
    let position = |slot| {
        frame
            .people(g)
            .find(|(i, _)| *i == slot)
            .map(|(_, p)| project(p.foot.point))
    };
    match accent {
        Accent::Fire(..) if !g.flashes() => (),
        Accent::Fire(from, to, hit) => fire_effect(im, g, frame, (from, to, hit, t)),
        Accent::Radio(i) => {
            if let Some((x, y)) = position(i) {
                pulse(im, (x, y - 41), t, Notice::Quiet);
            }
        }
        Accent::Task(i, notice) => {
            if let Some(p) = position(i) {
                pulse(im, p, t, notice);
            }
        }
        Accent::Shutdown => {
            if let Some(p) = position(6) {
                vapour(im, p, t, PAPER);
            }
        }
    }
}

/// Give the next input for a previewed order.
fn confirmation(g: &Game) -> &'static str { g.confirm.map_or("CLICK", |_| "ENTER") }
/// Draw a tracer only when both endpoints belong to currently visible bodies.
fn fire_effect(
    im: &mut RgbaImage,
    g: &Game,
    frame: &Frame,
    (from, to, hit, tick): (Option<Point>, Option<Point>, bool, i32),
) {
    let seen = |p: &Point| frame.people(g).any(|(_, pose)| pose.foot.point == *p);
    let Some(target) = to.filter(seen) else {
        return;
    };
    let project = |point| g.camera.window.project(point);
    if let Some(source) = from
        .filter(seen)
        .and_then(|point| Launch::observed(g, frame, point))
        && (-1..=1).contains(&tick)
    {
        ray(im, source, project(target), (GOLD, tick));
    }
    impact(im, project(target), tick, hit);
}

fn preview(im: &mut RgbaImage, g: &Game, frame: &Frame) -> String {
    let b = &g.battle;
    let Some((p, order)) = &g.feedback.preview else {
        return b.notice.describe(b);
    };
    if let Some(post) = b.map.cast.at_station(&frame.sight, *p) {
        let [width, height] = post.actor.span;
        return format!("FIELD GUIDE  /  {width} x {height}  /  STATIONARY   ·   NO ORDER");
    }
    let prefix = confirmation(g);
    match order {
        Order::Select(i) => selection_hint(g, *p, *i),
        Order::Denied(reason) => reason.text().into(),
        Order::Walk(route) => {
            let opening = b.map.board.partitions.opening_cost(&route.steps);
            let remaining = b.unit(b.selected).map_or(0, |u| u.ap - route.ap);
            move_hint(prefix, route.ap, opening, remaining)
        }
        Order::Shoot {
            target: i,
            cost,
            chance,
        } => {
            let Some(mut unit) = frame.sight.unit(*i).filter(|u| u.pos == *p) else {
                return "No contact".into();
            };
            let name = b.call_sign(*i);
            if g.visible(*p) {
                target(im, g, p.screen(0));
            }
            let hp = *b.aim.pool(&mut unit);
            let hit = b.forecast(*i);
            format!("{prefix}  {name} {hp} HP  /  {chance}%  {hit} DMG  -{cost} AP")
        }
    }
}

/// Use the impact marker alone during reduced motion.
fn reduced_impact(im: &mut RgbaImage, g: &Game) {
    if !g.feedback.reduced || !g.flashes() {
        return;
    }
    let Some((point, then)) = g.feedback.impact else {
        return;
    };
    let elapsed = g.last_tick.unwrap_or_default().saturating_sub(then);
    if elapsed < 10 {
        let (x, y) = g.screen(point);
        let alpha = u8::try_from(255 - elapsed * 25).unwrap_or_default();
        brackets(im, (x, y - 51), 36, tint(PAPER, alpha));
    }
}

impl Hud {
    /// Keep labels legible even through a muzzle flash.
    pub(super) fn overhead(im: &mut RgbaImage, g: &Game, frame: &Frame) -> String {
        effect(im, g, frame);
        reduced_impact(im, g);
        health(im, g, frame);
        super::locals::badges(im, g, frame);
        if g.playback.playing() {
            return Self::description(frame, g);
        }
        preview(im, g, frame)
    }

    fn description(frame: &Frame, g: &Game) -> String {
        let note = match frame.accent {
            Some((Accent::Radio(_), _)) => "Radio traffic",
            Some((Accent::Fire(_, _, false), t)) if t >= 0 => "Miss",
            Some((Accent::Fire(_, _, true), t)) if t >= 0 => "Impact",
            Some((Accent::Fire(..), _)) => "Contact",
            Some((Accent::Shutdown, _)) => {
                return format!("{} offline    /    ENTER  SKIP", g.battle.call_sign(6));
            }
            Some((Accent::Task(_, n), _)) => return n.describe(&g.battle),
            None if frame.travelling.is_some() => "In transit",
            None => "On watch",
        };
        format!("{note}    /    ENTER  SKIP")
    }
}

/// Distinguish a landing sign from a turn on the same square.
fn selection_hint(game: &Game, p: crate::play::Pos, slot: usize) -> String {
    match slot {
        i if i == game.battle.selected && game.battle.map.board.links.contains_key(&p) => {
            "CLICK SIGN TO CLIMB  /  BODY TO TURN".into()
        }
        i if i == game.battle.selected => "CLICK  TURN IN PLACE  /  1 AP PER 45 DEG".into(),
        i => format!("Select {}", NAMES.get(i).unwrap_or(&"")),
    }
}

/// Show the opening surcharge only for a route through a closed door.
fn move_hint(prefix: &str, cost: i32, opening: i32, remaining: i32) -> String {
    if opening == 0 {
        format!("{prefix}   MOVE   -{cost} AP    /   {remaining} LEFT")
    } else {
        format!("{prefix}  -{cost} AP INCL DOOR {opening} / {remaining} LEFT")
    }
}

#[cfg(test)]
mod tests {
    //! A tracer can be shorter than its weapon when two silhouettes overlap.

    use rstest::rstest;

    use super::{GOLD, Launch, RgbaImage, ray};

    #[rstest]
    #[case(56, false)]
    #[case(75, false)]
    #[case(112, true)]
    fn a_long_barrel_cannot_shoot_back_through_its_owner(
        #[case] distance: i32,
        #[case] visible: bool,
    ) {
        let weapon = Launch {
            centre: (88, 142),
            muzzle: Some((75, -91)),
        };
        let mut ink = RgbaImage::new(240, 190);
        ray(&mut ink, weapon, (88 + distance, 142), (GOLD, 0));
        assert_eq!(
            ink.pixels().any(|p| p.0[3] > 0),
            visible,
            "at distance {distance}, the target must clear the muzzle before a tracer appears"
        );
    }
}
