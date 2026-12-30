//! Camera, picking, and level coverage across the full expanded campaign.
mod campaign {
    //! Check that floor inspection and movement agree with the sculpt.
    use rstest::rstest;

    use super::super::*;
    use crate::play::{board::Cells, district::EXIT};

    /// Report access labels clipped by the HUD on the opening floor.
    fn clipped_links(g: &Game, id: usize, covered: &mut Vec<(usize, Pos, usize, i32)>) {
        for &p in g.battle.map.board.links.keys().filter(|p| p.2 == 0) {
            let (x, y) = g.screen(p);
            let (width, end) = g.camera.window.canvas((1440, 748));
            let (_, top) = g.camera.window.canvas((0, 76));
            if !(50..width - 50).contains(&x) || !(top + 30..end - 41).contains(&y) {
                covered.push((id, p, 0, y));
            }
        }
    }

    #[rstest]
    #[case(1..=7)]
    #[case(8..=14)]
    #[case(15..=21)]
    #[case(22..=29)]
    fn opening_silhouettes(#[case] stages: std::ops::RangeInclusive<usize>) {
        let mut covered = Vec::new();
        for id in stages {
            let g = Game::city(id, 0, false).expect("load district");
            let geometry = g.scene.district.as_ref().expect("district missing");
            clipped_links(&g, id, &mut covered);
            let people = g.battle.map.crew.into_iter().chain(g.battle.map.hostiles());
            for p in people.filter(|p| p.2 == 0) {
                let samples = geometry.clearance(g.local(p));
                let y = g.screen(p).1;
                let top = g.camera.window.canvas((0, 76)).1 + 90;
                let bottom = g.camera.window.canvas((0, 734)).1;
                if samples < 12 || !(top..=bottom).contains(&y) {
                    covered.push((id, p, samples, y));
                }
            }
        }
        assert!(
            covered.is_empty(),
            "deployment or access label hidden by scenery or HUD (stage, cell, visible of 15, y): \
             {covered:?}"
        );
    }

    /// Flood all legal edges independently of the route chosen by A*.
    fn reachable(board: &crate::play::board::Board) -> Cells {
        let mut reached = Cells::new();
        let mut todo = vec![EXIT];
        let empty = Cells::new();
        while let Some(p) = todo.pop() {
            if reached.insert(p) {
                todo.extend(board.edges(p, &empty).map(|(q, _)| q));
            }
        }
        reached
    }

    #[test]
    fn full_campaign() {
        for id in 1..=29 {
            let baseline = District::generate(id, 0)
                .expect("generate compact map")
                .board
                .floor
                .len();
            let map = District::tower(id, 0).expect("generate expanded map");
            let board = &map.board;
            assert!(
                (9 * baseline..=16 * baseline).contains(&board.floor.len()),
                "stage {id} outside requested size"
            );
            assert!(
                board.floor.is_disjoint(&board.cover),
                "overlapping terrain on {id}"
            );
            assert_eq!(
                board.links.len(),
                8,
                "two alternate routes per transition on {id}"
            );
            assert_eq!(
                board.floor,
                reachable(board),
                "unreachable island on stage {id}"
            );
            assert_eq!(
                map.cache.2, 2,
                "objective must require both ascents on {id}"
            );
            for (&p, q) in &board.links {
                assert_eq!(
                    board
                        .links
                        .get(&q.destination)
                        .map(|link| (link.destination, link.kind)),
                    Some((p, q.kind)),
                    "unpaired link on stage {id}"
                );
            }
        }
    }

    #[rstest]
    #[case(-8,-3)]
    #[case(11,-3)]
    fn climb(#[case] x: i32, #[case] y: i32) {
        let mut g = Game::city(1, 0, false).expect("load district");
        let target = Pos(x, y, 1);
        let before = g.battle.unit(0).expect("missing unit").ap;
        g.key(&Key::Named(NamedKey::PageUp)).expect("accept input");
        g.look(target).expect("inspect location");
        assert!(
            !g.visible(Pos(x, y, 0)),
            "lower tile must not intercept clicks"
        );
        g.point(Some((736, 402)));
        assert_eq!(g.hover, Some(target), "pick the upper landing");
        assert_eq!(
            g.battle.unit(0).expect("missing actor").ap,
            before,
            "inspection costs nothing"
        );
        g.click().expect("process click");
        g.click().expect("process click");
        let actor = g.battle.unit(0).expect("missing operative");
        assert_eq!(actor.pos, target, "confirmed ascent ends on the upper deck");
        assert!(actor.ap <= before - 20, "charge at least the link cost");
        g.key(&Key::Named(NamedKey::Enter)).expect("accept input");
        g.key(&Key::Named(NamedKey::PageDown))
            .expect("accept input");
        assert_eq!(g.level, 0, "inspection after skipping the climb");
        g.key(&Key::Named(NamedKey::Home)).expect("accept input");
        assert_eq!(g.level, 1, "home follows the operative upstairs");
    }
}

mod scale {
    //! Picking, camera state and the wider opening composition agree.

    use super::super::*;

    #[rstest::rstest]
    #[case(1, (2160, 1215))]
    #[case(8, (2592, 1458))]
    #[case(9, (2592, 1458))]
    fn zoom_is_a_free_inspection(#[case] id: usize, #[case] area: (u32, u32)) {
        let mut g = Game::city(id, 0, false).expect("load district");
        let actor = g.battle.unit(0).expect("missing operative");
        for size in [area, (1440, 810), area] {
            assert_eq!(
                g.camera.window.size(),
                size,
                "zoom must change the visible neighbourhood"
            );
            let (x, y) = g.screen(actor.pos);
            let scaled =
                |v: i32| -> Result<u32> { Ok((u32::try_from(v)? * 1440).div_euclid(size.0)) };
            g.point(Some((
                scaled(x)
                    .expect("scale position")
                    .try_into()
                    .expect("coordinate fits"),
                scaled(y)
                    .expect("scale position")
                    .try_into()
                    .expect("coordinate fits"),
            )));
            assert_eq!(
                g.hover,
                Some(actor.pos),
                "foot anchor must remain clickable at {size:?}"
            );
            g.key(&Key::Character("z".into())).expect("accept input");
            assert_eq!(
                g.battle.unit(0).map(|u| u.ap),
                Some(actor.ap),
                "zoom spends no AP"
            );
        }
    }
}
