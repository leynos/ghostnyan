//! A player can extract, close the window and find both choices still available.
//! Drive the same visible targets as the trailer using only campaign input.

use rstest_bdd_harness_bevy::{BevyAttributePolicy, BevyHarness, BevyScenario};
use rstest_bdd_macros::{given, scenario, then, when};
use winit::keyboard::NamedKey::*;

use super::{Campaign, Field, Profile, Screen, TempDir, buttons, home, open, type_keys};
use crate::play::{battle::Status, board::Pos};

struct Player {
    game: Campaign,
    root: TempDir,
}

/// Check picking separately, so a lost click cannot be mistaken for a failed attack.
fn order(game: &mut Campaign, xy: (i32, i32), target: Pos) {
    game.pointer(Some(xy)).expect("select a map point");
    let Screen::Sortie(board, Field::Live) = &game.screen else {
        panic!("not in play");
    };
    assert_eq!(
        board.hover,
        Some(target),
        "visible square at {xy:?}, camera ({},{},{})",
        board.pan,
        board.row,
        board.level
    );
    assert!(
        !game.click(xy).expect("click the projected tile"),
        "a click must keep the window open"
    );
    buttons(game, &[Enter]);
}

fn rescue(game: &mut Campaign) {
    type_keys(game, "4zaap");
    order(game, (904, 318), Pos(4, 2, 0));
    type_keys(game, "g1");
    buttons(game, &[Home]);
    order(game, (680, 262), Pos(-5, 2, 0));
    order(game, (1072, 234), Pos(-2, -2, 0));
    type_keys(game, "2");
    buttons(game, &[Home]);
    order(game, (960, 290), Pos(0, 1, 0));
}

fn fetch_registry(game: &mut Campaign) {
    type_keys(game, "3");
    buttons(game, &[Home, PageUp]);
    type_keys(game, "wwww");
    order(game, (624, 402), Pos(-8, -3, 1));
    type_keys(game, "4");
    buttons(game, &[Home, Space]);
    type_keys(game, "3");
    buttons(game, &[Home, PageUp]);
    order(game, (848, 234), Pos(-10, -7, 2));
    order(game, (1240, 430), Pos(-3, -7, 2));
    buttons(game, &[Home]);
    order(game, (1128, 598), Pos(4, -7, 2));
}

fn extract(game: &mut Campaign) {
    buttons(game, &[Space, Home]);
    type_keys(game, "qqqwww");
    order(game, (624, 346), Pos(-10, -7, 2));
    buttons(game, &[Home, PageDown]);
    order(game, (624, 570), Pos(-8, -3, 1));
    buttons(game, &[Space, Home, PageDown]);
    order(game, (456, 542), Pos(-8, 2, 0));
    buttons(game, &[Home]);
    type_keys(game, "f");
    order(game, (848, 626), Pos(-3, 5, 0));
    let Screen::Sortie(board, Field::Finishing) = &game.screen else {
        panic!("expected the final walk to be playing");
    };
    assert_eq!(
        board.battle.status,
        Status::Won,
        "the real terminal result must be a win"
    );
}

#[given("a new campaign")]
fn new_campaign(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    let root = home();
    let mut game = open(&root).expect("a fresh profile");
    buttons(&mut game, &[Enter, Enter, Enter]);
    type_keys(&mut game, "f");
    scenario.with_world(|world| world.insert_non_send(Player { game, root }));
}

#[when("the squad wins No Hot Water and the game reopens")]
fn win(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|world| {
        let mut player = world.non_send_mut::<Player>();
        rescue(&mut player.game);
        fetch_registry(&mut player.game);
        extract(&mut player.game);
        let disk = Profile::open(player.root.try_clone(), player.root.try_clone());
        assert_eq!(
            disk.progress.cleared(),
            1,
            "save before the final animation ends"
        );
        buttons(&mut player.game, &[Enter]);
        let Screen::Sortie(board, Field::Report) = &player.game.screen else {
            panic!("skipping playback must open the debrief");
        };
        assert!(
            board.subtitle().is_some(),
            "carry the final radio line into the report"
        );
        player.game = open(&player.root).expect("reopen after extraction");
    });
}

#[then("No Hot Water can be replayed and Wash Day is available")]
fn replay(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|world| {
        let mut player = world.non_send_mut::<Player>();
        let game = &mut player.game;
        buttons(game, &[Enter, Enter, Enter]);
        assert_eq!(mission(game), 2, "Continue must launch Wash Day");
        buttons(game, &[Escape, End, Enter, ArrowDown, Enter]);
        buttons(game, &[ArrowDown, Enter, Home, Enter, Enter]);
        assert_eq!(mission(game), 1, "Mission Select must replay No Hot Water");
        assert_eq!(
            game.profile.progress.next(),
            Some(2),
            "a replay cannot revoke progress"
        );
    });
}

fn mission(game: &Campaign) -> usize {
    if let Screen::Sortie(board, Field::Live) = &game.screen {
        board.battle.map.id
    } else {
        panic!("expected a live mission")
    }
}

#[when("the squad runs out of time in No Hot Water")]
fn lose(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|world| {
        let mut player = world.non_send_mut::<Player>();
        let game = &mut player.game;
        for _ in 0..10 {
            if !matches!(game.screen, Screen::Sortie(_, Field::Live)) {
                break;
            }
            buttons(game, &[Space]);
        }
        let Screen::Sortie(board, Field::Report) = &game.screen else {
            panic!("defeat must open the report");
        };
        assert_eq!(
            board.battle.turn, 11,
            "the squad must survive until the deadline"
        );
        assert_eq!(
            board.battle.status,
            Status::Lost,
            "no extraction in ten rounds"
        );
    });
}

#[then("only No Hot Water is available")]
fn locked(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|world| {
        let mut player = world.non_send_mut::<Player>();
        assert_eq!(
            player.game.profile.progress.cleared(),
            0,
            "no in-memory award"
        );
        buttons(&mut player.game, &[Enter]);
        assert_eq!(mission(&player.game), 1, "retry mission one");
        let saved = Profile::open(player.root.try_clone(), player.root.try_clone());
        assert_eq!(
            saved.progress.next(),
            Some(1),
            "never persist a defeat as a victory"
        );
    });
}

#[scenario(path="examples/tenement/play/campaign.feature",index=0,harness=BevyHarness,attributes=BevyAttributePolicy)]
fn campaign_win() {}

#[scenario(path="examples/tenement/play/campaign.feature",index=1,harness=BevyHarness,attributes=BevyAttributePolicy)]
fn campaign_loss() {}
