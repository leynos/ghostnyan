//! Local light, directional strokes and short-lived confirmation marks.
use super::{GOLD, Game, Ink, PAPER, RED, RgbaImage, bar, diamond, dot};
use crate::play::{
    battle::Notice,
    board::{Pos, Route},
};

type Point = (i32, i32);

#[derive(Default)]
pub(in crate::play) struct Feedback {
    pub reduced: bool,
    focus: Option<Point>,
    impact: Option<(Pos, usize)>,
}

impl Feedback {
    /// Slide the secondary rim one half-tile per tick. Never move the hit box.
    pub fn track(&mut self, target: Option<Point>) {
        self.focus = match (self.focus, target) {
            (Some((a, b)), Some((x, y))) if !self.reduced => {
                let span = (x - a).abs().max(2 * (y - b).abs());
                let step = |change: i32| (change * 28).div_euclid(span.max(28));
                Some((a + step(x - a), b + step(y - b)))
            }
            _ => target,
        };
    }

    /// Only confirmed damage earns an impact, for example a shot into a rifle.
    pub fn commit(&mut self, p: Pos, event: Notice, tick: usize) {
        self.impact =
            matches!(event, Notice::Fire { damage: 1.., .. } | Notice::Strike).then_some((p, tick));
    }

    /// A new order cancels any remaining cosmetic effect.
    pub const fn cancel(&mut self) { self.impact = None; }
}

const fn tint([r, g, b, _]: Ink, alpha: u8) -> Ink { [r, g, b, alpha] }

fn wash(im: &mut RgbaImage, (x, y): Point, c: Ink) {
    for dy in -25_i32..=25 {
        let half = 51 - 2 * dy.abs();
        bar(im, (x - half, y + dy), (2 * half + 1, 1), tint(c, 36));
    }
    for (radius, alpha) in [(59, 18), (56, 36), (54, 64), (52, 210), (51, 204)] {
        diamond(im, (x, y), radius, tint(c, alpha));
    }
}

fn stroke(im: &mut RgbaImage, (x, y): Point, (end_x, end_y): Point, (c, tick): (Ink, i32)) {
    let n = (end_x - x).abs().max((end_y - y).abs()).max(1);
    for j in 0..=n {
        let px = x + ((end_x - x) * j).div_euclid(n);
        let py = y + ((end_y - y) * j).div_euclid(n);
        let lit = (j - tick * 5).rem_euclid(33) < 9;
        bar(im, (px - 3, py - 3), (7, 7), tint(c, 10));
        bar(im, (px - 1, py - 1), (3, 3), tint(c, 132));
        if lit {
            dot(im, px, py, PAPER);
        }
    }
}

fn phase(g: &Game) -> i32 {
    if g.feedback.reduced {
        0
    } else {
        i32::try_from(g.last_tick.unwrap_or_default().rem_euclid(99)).unwrap_or_default()
    }
}

/// The solid edge always marks the true target even when the rim is moving.
pub(super) fn focus(im: &mut RgbaImage, g: &Game, xy: Point) {
    if let Some(pos) = g.feedback.focus.filter(|p| *p != xy) {
        diamond(im, pos, 53, tint(PAPER, 125));
    }
    diamond(im, xy, 50, PAPER);
}

/// Trace the exact preview, retaining a distinct end cap even without motion.
pub(super) fn route(im: &mut RgbaImage, g: &Game, path: &Route) {
    let mut points = path
        .steps
        .iter()
        .filter(|p| g.visible(**p))
        .map(|p| g.screen(*p));
    let Some(mut start) = points.next() else {
        return;
    };
    for end in points {
        wash(im, end, GOLD);
        stroke(im, start, end, (GOLD, phase(g)));
        start = end;
    }
    let (x, y) = start;
    diamond(im, start, 43, PAPER);
    bar(im, (x - 4, y - 4), (9, 9), PAPER);
}

fn brackets(im: &mut RgbaImage, (x, y): Point, r: i32, c: Ink) {
    for horizontal in [-1, 1] {
        for vertical in [-1, 1] {
            let end_x = x + horizontal * r;
            let end_y = y + vertical * r;
            bar(
                im,
                (end_x.min(end_x - 14 * horizontal), end_y - 1),
                (15, 3),
                c,
            );
            bar(
                im,
                (end_x - 1, end_y.min(end_y - 14 * vertical)),
                (3, 15),
                c,
            );
        }
    }
}

/// The centre stays open so the targeted sprite remains readable.
pub(super) fn aim(im: &mut RgbaImage, g: &Game, (x, y): Point) {
    let t = phase(g);
    wash(im, (x, y), RED);
    if let Some(actor) = g.battle.unit(g.battle.selected) {
        let (end_x, end_y) = g.screen(actor.pos);
        stroke(im, (end_x, end_y - 50), (x, y - 50), (RED, t));
    }
    let radius = if g.confirm.is_some() { 35 } else { 41 };
    brackets(im, (x, y - 50), radius, RED);
    if t == 37 && !g.feedback.reduced {
        bar(im, (x + radius - 10, y - 52 - radius), (15, 2), PAPER);
    }
}

/// The impact expands for four ticks and never displaces the camera.
pub(super) fn impact(im: &mut RgbaImage, g: &Game) {
    let Some((p, then)) = g.feedback.impact else {
        return;
    };
    let elapsed = g.last_tick.unwrap_or_default().saturating_sub(then);
    let Some(&alpha) = [255, 192, 112, 48].get(elapsed) else {
        return;
    };
    let (x, y) = g.screen(p);
    let distance = if g.feedback.reduced {
        36
    } else {
        24 + 8 * i32::try_from(elapsed).unwrap_or_default()
    };
    brackets(im, (x, y - 50), distance, tint(PAPER, alpha));
}

/// Keep the halo attached to the interpolated feet at the original travel speed.
pub(super) fn selected(im: &mut RgbaImage, pos: Point) {
    wash(im, pos, GOLD);
    diamond(im, pos, 47, PAPER);
}

#[cfg(test)]
mod tests {
    //! Check that the renderer can drop motion without changing an order.
    use proptest::prelude::*;

    use super::{Feedback, Game, Notice, Pos};
    use crate::play::{Key, NamedKey, battle::Aim};

    #[test]
    fn reverse_mid_slide() {
        let mut fx = Feedback::default();
        fx.track(Some((0, 0)));
        fx.track(Some((56, 28)));
        assert_eq!(fx.focus, Some((28, 14)), "half a tile per tick");
        fx.track(Some((0, 0)));
        assert_eq!(fx.focus, Some((0, 0)), "new input replaces old target");
        fx.track(None);
        assert_eq!(fx.focus, None, "no stale pointer");
    }

    #[test]
    fn hit_only() {
        let mut fx = Feedback::default();
        let p = Pos(1, 2, 0);
        for damage in [4, 0] {
            fx.commit(
                p,
                Notice::Fire {
                    actor: 0,
                    target: 5,
                    aim: Aim::Snap,
                    damage,
                    roll: 35,
                },
                3,
            );
            assert_eq!(
                fx.impact,
                (damage > 0).then_some((p, 3)),
                "miss clears impact"
            );
        }
    }

    #[test]
    fn reduced_motion_key_preserves_an_active_hit() -> crate::Result<()> {
        let mut game = Game::start(1, 0, false)?;
        let target = Pos(1, 2, 0);
        game.feedback.commit(
            target,
            Notice::Fire {
                actor: 0,
                target: 4,
                aim: Aim::Snap,
                damage: 4,
                roll: 35,
            },
            3,
        );
        game.last_tick = Some(4);
        for key in ["f", "m", "a", "p", "1"] {
            game.key(&Key::Character(key.into()))?;
            assert_eq!(
                game.feedback.impact,
                Some((target, 3)),
                "presentation and selection key {key} must preserve the active hit"
            );
        }
        game.hover = Some(game.battle.unit(1).ok_or("missing teammate")?.pos);
        game.click()?;
        assert_eq!(
            game.battle.selected, 1,
            "a friendly click must select the teammate"
        );
        assert_eq!(
            game.feedback.impact,
            Some((target, 3)),
            "a friendly click must preserve the hit location and its original clock"
        );
        let mut active = super::RgbaImage::new(1440, 980);
        super::impact(&mut active, &game);
        assert!(
            active.pixels().any(|pixel| pixel.0[3] > 0),
            "the active impact must remain visible after changing settings"
        );
        game.last_tick = Some(7);
        let mut expired = super::RgbaImage::new(1440, 980);
        super::impact(&mut expired, &game);
        assert!(
            expired.pixels().all(|pixel| pixel.0[3] == 0),
            "the impact must still expire after four ticks"
        );
        Ok(())
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(64))]
        #[test]
        fn focus_stays_between_its_previous_and_current_targets(
            targets in prop::collection::vec(
                prop::option::of((-1000_i32..1000, -1000_i32..1000)),
                0..32,
            ),
        ) {
            let mut normal = Feedback::default();
            let mut reduced = Feedback { reduced: true, ..Feedback::default() };
            for target in targets {
                let previous = normal.focus;
                normal.track(target);
                reduced.track(target);
                prop_assert_eq!(reduced.focus, target, "reduced motion must snap on every target change");
                match (previous, target, normal.focus) {
                    (Some((old_x, old_y)), Some((x, y)), Some((focus_x, focus_y))) => {
                        prop_assert!(
                            (old_x.min(x)..=old_x.max(x)).contains(&focus_x)
                                && (old_y.min(y)..=old_y.max(y)).contains(&focus_y),
                            "sliding focus must stay between old and new targets"
                        );
                    }
                    (None, Some(point), Some(focus)) => {
                        prop_assert_eq!(focus, point, "first focus must appear on the target");
                    }
                    (_, None, None) => {}
                    _ => prop_assert!(false, "focus presence must follow target presence"),
                }
            }
        }

        #[test]
        fn only_positive_damage_marks_any_tick(damage in -100_i32..100, tick in any::<usize>()) {
            let mut feedback = Feedback::default();
            let target = Pos(1, 2, 0);
            feedback.commit(target, Notice::Fire {
                actor: 0,
                target: 4,
                aim: Aim::Snap,
                damage,
                roll: 35,
            }, tick);
            prop_assert_eq!(
                feedback.impact,
                (damage > 0).then_some((target, tick)),
                "only positive damage should create an impact mark"
            );
        }
    }

    #[rstest::rstest]
    #[case(true)]
    #[case(false)]
    fn movement(#[case] reduced: bool) -> crate::Result<()> {
        let mut game = Game::start(1, 0, false)?;
        if reduced {
            game.key(&Key::Character("f".into()))?;
        }
        let target = Pos(-3, 4, 0);
        game.hover = Some(target);
        game.click()?;
        assert_eq!(game.confirm, Some(target), "click should only preview");
        game.key(&Key::Named(NamedKey::Enter))?;
        let unit = game.battle.unit(0).ok_or("no scout")?;
        assert_eq!(
            (unit.pos, unit.ap),
            (target, 96),
            "commit before presenting"
        );
        let offsets = std::iter::from_fn(|| game.travel.next()).collect::<Vec<_>>();
        assert_eq!(
            offsets.len(),
            if reduced { 0 } else { 2 },
            "preserve the original two ticks or skip"
        );
        if !reduced {
            assert_eq!(
                offsets,
                [(56, 28, 56), (28, 14, 28)],
                "half-step stays attached"
            );
        }
        Ok(())
    }
}
