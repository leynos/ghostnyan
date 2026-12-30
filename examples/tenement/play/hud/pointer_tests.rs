//! Inspect the live street through the same pointer, framebuffer and click as the window.

use image::RgbaImage;
use rstest::rstest;
use rstest_bdd_harness_bevy::{BevyAttributePolicy, BevyHarness, BevyScenario};
use rstest_bdd_macros::{given, scenario, then, when};

use super::{Game, Order, PAPER, signals::Feedback};
use crate::play::{Pos, motion::Point};

/// Survey pixels measured in the opening frame of No Hot Water.
const WEST: Point = (342, 566);
const EAST: Point = (790, 566);
const GOAL: Pos = Pos(2, 2, 0);
const TICK: usize = 4;

/// Match the window's prepare and paint sequence without advancing a second tick.
fn present(game: &mut Game) -> RgbaImage {
    game.prepare_frame(TICK).expect("prepare pointer preview");
    game.draw(TICK).expect("draw prepared frame")
}

/// An opaque centre, clear of the thin rim, the gold trail and the actors.
fn centre(screen: &RgbaImage, (x, y): Point) -> bool {
    let col = u32::try_from(x).expect("visible column");
    let row = u32::try_from(y).expect("visible row");
    screen.get_pixel(col, row).0 == PAPER
}

#[given("a live street with two distant walkable squares")]
fn street(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    let mut game = Game::city(1, 0, false).expect("open No Hot Water");
    game.point(Some(WEST));
    let first = present(&mut game);
    assert_eq!(game.hover, Some(Pos(-4, 8, 0)), "western paving");
    assert!(centre(&first, WEST), "a full centre mark must be visible");
    assert!(!centre(&first, EAST), "the goal must start unmarked");
    assert!(
        matches!(game.feedback.preview, Some((_, Order::Walk(_)))),
        "affordable start"
    );
    assert!(
        matches!(game.battle.preview(GOAL), Order::Walk(_)),
        "affordable goal"
    );
    scenario.with_world(|w| w.insert_non_send(game));
}

/// Include an intermediate square to detect a queue of old destinations.
fn sweep(game: &mut Game) -> RgbaImage {
    game.point(Some((379, 585)));
    game.point(Some(EAST));
    present(game)
}

#[when("the pointer sweeps between them before the next tick")]
fn across(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|w| {
        let image = sweep(&mut w.non_send_mut::<Game>());
        w.insert_non_send(image);
    });
}

#[then("the marker and price refer to the last square without spending AP")]
fn on_target(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|w| {
        let image = w.non_send::<RgbaImage>();
        assert!(
            centre(image, EAST),
            "the centre must mark the current tile on this redraw"
        );
        assert!(!centre(image, WEST), "the old dot must leave the street");
        let mut game = w.non_send_mut::<Game>();
        let Some((p, Order::Walk(route))) = &game.feedback.preview else {
            panic!("missing walking preview");
        };
        assert_eq!(
            (*p, route.ap),
            (GOAL, 20),
            "inspect the new route and its cost"
        );
        assert!(
            game.feedback
                .trails
                .iter()
                .any(|&(_, end, weight)| end == GOAL && weight > 0),
            "the gold route must already reach its goal"
        );
        game.click().expect("pin the route");
        assert_eq!(game.confirm, Some(GOAL), "pin the exact marked destination");
        assert_eq!(
            game.battle.unit(0).expect("Onyx").ap,
            100,
            "preview is free"
        );
    });
}

#[when("the pointer leaves the map after a sweep")]
fn leave(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|w| {
        let mut game = w.non_send_mut::<Game>();
        sweep(&mut game);
        game.point(None);
        present(&mut game);
    });
}

#[then("the target marker and actionable preview are absent")]
fn cleared(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|w| {
        let mut game = w.non_send_mut::<Game>();
        assert_eq!(
            game.feedback.focus, None,
            "no previous rim to glide from on re-entry"
        );
        assert_eq!(game.feedback.preview, None, "no price outside the board");
        assert!(
            game.feedback.trails.is_empty(),
            "no route to an absent tile"
        );
        game.click().expect("click off the board");
        assert_eq!(game.confirm, None, "no command can be pinned");
    });
}

#[scenario(path="examples/tenement/play/pointer.feature",index=0,harness=BevyHarness,attributes=BevyAttributePolicy)]
fn pointer_crosses_the_street() {}

#[scenario(path="examples/tenement/play/pointer.feature",index=1,harness=BevyHarness,attributes=BevyAttributePolicy)]
fn pointer_leaves_the_street() {}

#[rstest]
#[case((-140, 42), (736, 400))]
#[case((912, 601), (312, 601))]
#[case((144, 635), (144, 74))]
fn pointer_rim_arrives_after_one_more_tick(#[case] from: Point, #[case] to: Point) {
    let mut motion = Feedback::default();
    motion.track(Some(from));
    motion.track(Some(to));
    let rim = motion.focus.expect("the last input should have a rim");
    assert_ne!(rim, to, "full motion retains a glide");
    assert!(
        (rim.0 - to.0).abs() <= 28 && (rim.1 - to.1).abs() <= 14,
        "the rim at {rim:?} must already be close to {to:?}"
    );
    motion.track(Some(to));
    assert_eq!(motion.focus, Some(to), "stop on the new target");
}

#[rstest]
#[case::full(false)]
#[case::reduced(true)]
fn pointer_keeps_the_shot_on_the_target(#[case] reduced: bool) {
    let mut game = Game::start(1, 0, false).expect("open the practice street");
    game.battle.select(3);
    game.feedback.reduced = reduced;
    let opponent = Pos(4, 2, 0);
    let (x, y) = game.screen(opponent);
    game.point(Some((400, 458)));
    let previous = present(&mut game);
    let corner = (
        u32::try_from(x - 41).expect("visible left"),
        u32::try_from(y - 91).expect("visible top"),
    );
    assert_ne!(
        previous.get_pixel(corner.0, corner.1).0,
        super::RED,
        "the shot must not be framed before inspection"
    );
    game.point(Some((x, y)));
    let aimed = present(&mut game);
    assert!(
        matches!(game.feedback.preview, Some((p, Order::Shoot { .. })) if p == opponent),
        "this must be a legal shot"
    );
    assert_eq!(
        aimed.get_pixel(corner.0, corner.1).0,
        super::RED,
        "red brackets must frame the actor even while the ground rim moves"
    );
    let frozen = present(&mut game);
    assert!(
        frozen.as_raw() == aimed.as_raw(),
        "a redraw must not move the reticle twice"
    );
    if reduced {
        assert_eq!(
            game.feedback.focus,
            Some(opponent.screen(0)),
            "reduced motion skips the rim glide"
        );
    }
}

proptest::proptest! {
    #[test]
    fn pointer_changes_direction_without_overshoot(
        points in proptest::collection::vec((-3000..3000_i32,-1800..1800_i32),2..40)
    ) {
        let mut motion = Feedback::default();
        for target in points {
            let previous = motion.focus.unwrap_or(target);
            motion.track(Some(target));
            let next = motion.focus.expect("the current square must be marked");
            for (old, actual, goal, budget) in [
                (previous.0, next.0, target.0, 28), (previous.1, next.1, target.1, 14)
            ] {
                proptest::prop_assert!((old.min(goal)..=old.max(goal)).contains(&actual));
                proptest::prop_assert!((goal-actual).abs() <= budget);
            }
        }
    }
}

#[rstest]
#[case(true)]
#[case(false)]
fn inspect_an_alternative_without_losing_the_pin(#[case] enter: bool) {
    use winit::keyboard::{Key, NamedKey};
    let mut game = Game::city(1, 0, false).expect("open No Hot Water");
    let west = Pos(-4, 8, 0);
    game.point(Some(WEST));
    present(&mut game);
    game.click().expect("pin western route");
    assert_eq!(game.confirm, Some(west), "western pin required");
    assert!(centre(&sweep(&mut game), EAST), "pointer wins on same tick");
    game.point(None);
    assert!(centre(&present(&mut game), WEST), "restore pinned preview");
    assert!(centre(&sweep(&mut game), EAST), "re-entry follows mouse");
    assert!(
        matches!(&game.feedback.preview, Some((GOAL, Order::Walk(route))) if route.ap == 20),
        "price eastern walk"
    );
    if enter {
        game.key(&Key::Named(NamedKey::Enter)).expect("commit pin");
        assert_eq!(
            game.battle.unit(0).expect("Onyx").pos,
            west,
            "Enter walks west"
        );
    } else {
        game.click().expect("move pin");
        assert_eq!(game.confirm, Some(GOAL), "click pins east");
        assert_eq!(
            game.battle.unit(0).expect("Onyx").ap,
            100,
            "pinning is free"
        );
    }
}
