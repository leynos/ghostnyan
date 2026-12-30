//! Printed instructions and their hit areas share one storey and one projection.

use super::{GOLD, GREEN, Game, Ink, PAPER};
use crate::play::{
    Pos,
    battle::Sight,
    controls::Bounds,
    district::{EXIT, SWITCH},
    motion::Point,
};

pub(super) struct Marker {
    pub pos: Pos,
    pub text: &'static str,
    pub colour: Ink,
    pub rise: Option<i32>,
}

impl Marker {
    /// Keep the order and arrival hint in step, e.g. DESCEND STAIRS at the top.
    pub(super) const fn climb_words(from: Pos, to: Pos) -> (&'static str, &'static str) {
        let verb = if to.2 > from.2 { "ASCEND" } else { "DESCEND" };
        let link = if from.planar(to) > 1 {
            "STAIRS"
        } else {
            "LADDER"
        };
        (verb, link)
    }

    /// Signal the kind of crossing and the actual destination floor.
    const fn landing((p, q): (&Pos, &Pos)) -> Self {
        let text = match (p.planar(*q) > 1, q.2) {
            (true, 0) => "STAIR F1",
            (true, 1) => "STAIR F2",
            (true, _) => "STAIR F3",
            (false, 0) => "LADDER F1",
            (false, 1) => "LADDER F2",
            (false, _) => "LADDER F3",
        };
        Self {
            pos: *p,
            text,
            colour: PAPER,
            rise: Some(q.2 - p.2),
        }
    }

    /// Keep the foot of the sprite above its label, e.g. on a crowded landing.
    pub(super) fn bounds(&self, (x, y): Point) -> Bounds {
        let width = if self.rise.is_some() {
            104
        } else {
            16 + 10 * i32::try_from(self.text.len()).unwrap_or_default()
        };
        Bounds(x - width.midpoint(0), y + 16, width, 24)
    }

    /// City and workshop modes draw the same public goals, e.g. a dropped case.
    pub(super) fn all<'a>(g: &'a Game, seen: &Sight) -> impl Iterator<Item = Self> + 'a {
        let tag = |pos, text, colour| Self {
            pos,
            text,
            colour,
            rise: None,
        };
        g.battle
            .map
            .board
            .links
            .iter()
            .map(|(pos, link)| Self::landing((pos, &link.destination)))
            .chain((!seen.offline).then_some(tag(SWITCH, "POWER", GREEN)))
            .chain(seen.cache.map(|p| tag(p, "TAKE", GOLD)))
            .chain(
                seen.residents
                    .into_iter()
                    .flatten()
                    .map(move |p| tag(p, "SAVE", GOLD)),
            )
            .chain(seen.smoke.map(|p| tag(p, "SMOKE", PAPER)))
            .chain([tag(EXIT, "EXIT", GREEN)])
    }
}

impl Game {
    /// Share the printed areas with foreground clipping, e.g. under a crane boom.
    pub(in crate::play) fn placards<'a>(
        &'a self,
        seen: &Sight,
    ) -> impl Iterator<Item = (Bounds, u8)> + 'a {
        Marker::all(self, seen).filter_map(|sign| {
            let alpha = self.strength(sign.pos.2);
            let point = self.camera.window.project(sign.pos.screen(0));
            (alpha > 0).then(|| (sign.bounds(point), alpha))
        })
    }

    /// A click on a sign selects its square, including the part over the next diamond.
    pub(in crate::play) fn sign(&self, at: Point, seen: &Sight) -> Option<Pos> {
        Marker::all(self, seen)
            .filter(|sign| self.visible(sign.pos))
            .find(|sign| sign.bounds(self.screen(sign.pos)).contains(at))
            .map(|sign| sign.pos)
    }
}

#[cfg(test)]
mod tests {
    //! Neighbouring diamonds stay selectable on either side of a placard.
    use super::{Marker, Pos};

    #[rstest::rstest]
    fn keep_floor_centres_clear(#[values(1, 5)] span: i32, #[values(0, 1)] floor: i32) {
        let a = Pos(1, 3, floor);
        let b = Pos(1, 3 - span, floor + 1);
        for sign in [Marker::landing((&a, &b)), Marker::landing((&b, &a))] {
            let rect = sign.bounds((0, 0));
            assert!(
                rect.contains((0, 28)),
                "middle of the printed instruction must work"
            );
            for x in [-56, 56] {
                assert!(
                    !rect.contains((x, 28)),
                    "{} covers a neighbouring destination at x={x}",
                    sign.text
                );
            }
        }
    }
}
