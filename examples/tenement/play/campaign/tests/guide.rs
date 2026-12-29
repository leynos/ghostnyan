//! Follow the printed controls through the campaign, without a window or real saves.

use rstest::rstest;
use winit::keyboard::NamedKey::*;

use super::{Field, Screen, TempDir, buttons, click, home, open};

#[rstest]
fn lou_has_room_for_the_hoist_and_its_labels(home: TempDir) {
    use crate::play::hud::{GOLD, GREEN};

    let mut app = open(&home).expect("campaign");
    buttons(&mut app, &[ArrowDown, Enter]);
    click(&mut app, (200, 773));
    buttons(&mut app, &[PageDown, PageDown, PageDown]);
    assert_eq!(app.focus, 18, "page four opens on Lou");
    let sheet = app.draw(0).expect("watch the crane");
    let labels = image::imageops::crop_imm(&sheet, 1040, 30, 346, 90);
    for ink in [GREEN, GOLD] {
        use image::GenericImageView;
        assert!(
            labels.pixels().filter(|(_, _, p)| p.0 == ink).count() > 30,
            "the size and pose must both sit above the cab, missing {ink:?}"
        );
    }
}

#[rstest]
fn field_guide_has_an_entry_for_every_design(home: TempDir) {
    let mut app = open(&home).expect("campaign");
    buttons(&mut app, &[ArrowDown, Enter]);
    click(&mut app, (200, 773));
    let first = app.draw(0).expect("first entry");
    buttons(&mut app, &[End]);
    assert_eq!(app.focus, 59, "Pip is the final entry");
    let last = app.draw(1).expect("Pip's entry");
    assert!(
        first != last,
        "changing index must also change the printed sheet"
    );
    app.scroll(true);
    assert_eq!(app.focus, 0, "the wheel wraps to Luz");
    buttons(&mut app, &[PageDown]);
    assert_eq!(app.focus, 6, "the same row on page two");
    buttons(&mut app, &[ArrowLeft]);
    assert_eq!(app.focus, 0, "page back to Luz");
    click(&mut app, (100, 940));
    assert!(
        matches!(app.screen, Screen::Title),
        "the guide returns to the title"
    );
    assert_eq!(
        app.profile.progress.cleared(),
        0,
        "browsing cannot unlock a mission"
    );
}

#[rstest]
fn mission_cast_returns_to_the_same_briefing(home: TempDir) {
    let mut app = open(&home).expect("campaign");
    buttons(&mut app, &[Enter, Enter]);
    click(&mut app, (1099, 807));
    let first = app.draw(50).expect("first cast member");
    buttons(&mut app, &[End]);
    assert_eq!(
        app.focus, 3,
        "No Hot Water lists two tenants and two defenders"
    );
    assert!(
        first != app.draw(55).expect("last cast member"),
        "each entry has its own page"
    );
    buttons(&mut app, &[Escape, Home, Enter]);
    let Screen::Sortie(game, Field::Live) = &app.screen else {
        panic!("deploy from the same briefing")
    };
    assert_eq!(game.battle.map.id, 1, "the mission stays selected");
    assert_eq!(
        game.battle.unit(0).expect("Onyx").ap,
        100,
        "inspection costs no AP"
    );
}

/// Compare only the printed figure. A ticking button cannot satisfy this check.
fn figure(app: &mut super::Campaign, tick: usize) -> image::RgbaImage {
    let frame = app.draw(tick).expect("field test");
    image::imageops::crop_imm(&frame, 1040, 208, 326, 319).to_image()
}

#[rstest]
#[case(false)]
#[case(true)]
fn motion_samples_never_start_a_sortie(home: TempDir, #[case] reduced: bool) {
    let mut app = open(&home).expect("campaign");
    buttons(&mut app, &[Enter, Enter]);
    app.profile.options.reduced = reduced;
    click(&mut app, (1099, 807));
    assert_eq!(
        app.animating(),
        !reduced,
        "mission cast follows the motion setting"
    );
    buttons(&mut app, &[End]);
    if !reduced {
        // Input can reach the guide before the new character's first redraw.
        buttons(&mut app, &[Space]);
    }
    let quiet = figure(&mut app, 2);
    assert!(!app.animating(), "let the reader compare still silhouettes");
    click(&mut app, (1210, 860));
    assert_eq!(app.animating(), !reduced, "only full motion runs a clock");
    let start = figure(&mut app, 3);
    assert!(
        start != quiet,
        "show Regular's deployed shield instead of the static plate"
    );
    assert!(
        start == figure(&mut app, 3),
        "one tick has exactly one pose"
    );
    for tick in 4..16 {
        let _ = figure(&mut app, tick);
    }
    let changed = figure(&mut app, 16);
    assert_eq!(start == changed, reduced, "only animate at full motion");
    buttons(&mut app, &[Space]);
    let next = figure(&mut app, 17);
    assert!(
        !app.animating(),
        "a stop or next-pose command leaves the page still"
    );
    assert_eq!(
        next == quiet,
        !reduced,
        "stop restores the original drawing"
    );
    assert!(next != changed, "keyboard control must change the pose");
    buttons(&mut app, &[Escape, Home, Enter]);
    let Screen::Sortie(game, Field::Live) = &app.screen else {
        panic!("the guide must return to a deployable mission")
    };
    assert_eq!(
        game.battle.unit(0).expect("deployed").ap,
        100,
        "watching is free"
    );
}

#[rstest]
#[case::playing(true)]
#[case::stopped(false)]
fn browsing_keeps_the_playback_choice(home: TempDir, #[case] playing: bool) {
    let mut app = open(&home).expect("campaign");
    buttons(&mut app, &[Enter, End, ArrowUp, Enter]);
    assert!(app.animating(), "the full guide opens playing");
    if !playing {
        click(&mut app, (1210, 860));
    }
    let first = figure(&mut app, 1);
    app.scroll(true);
    let next = figure(&mut app, 1);
    assert!(
        first != next,
        "a wheel change replaces the figure even within a tick"
    );
    assert_eq!(app.animating(), playing, "the wheel preserves playback");
    buttons(&mut app, &[PageDown, ArrowRight]);
    click(&mut app, (420, 850));
    let _ = figure(&mut app, 2);
    assert_eq!(app.animating(), playing, "page turns preserve playback");
    click(&mut app, (155, 535));
    assert_eq!(app.focus, 21, "row four on page four selects Regular");
    let shield = figure(&mut app, 2);
    assert_eq!(
        app.animating(),
        playing,
        "clicking a row preserves playback"
    );
    let changed = (3..=16).any(|tick| figure(&mut app, tick) != shield);
    assert_eq!(changed, playing, "only a running figure should move");
}

#[rstest]
fn restarting_after_a_flip_plays_the_new_row(home: TempDir) {
    let mut app = open(&home).expect("campaign");
    buttons(&mut app, &[Enter, End, ArrowUp, Enter, Space, End, Space]);
    let pip = figure(&mut app, 1);
    assert!(
        app.animating(),
        "Space starts Pip after browsing while stopped"
    );
    buttons(&mut app, &[Home]);
    let luz = figure(&mut app, 1);
    assert!(
        pip != luz && app.animating(),
        "Luz takes over the running sample"
    );
    buttons(&mut app, &[Space, Escape, Enter]);
    assert!(app.animating(), "a fresh visit starts playing again");
}

#[rstest]
fn reduced_motion_leaves_poses_on_their_own_row(home: TempDir) {
    let mut app = open(&home).expect("campaign");
    app.profile.options.reduced = true;
    buttons(&mut app, &[Enter, End, ArrowUp, Enter]);
    let first = figure(&mut app, 0);
    buttons(&mut app, &[Space, Space]);
    assert!(
        first != figure(&mut app, 1),
        "Space steps through still poses"
    );
    app.scroll(true);
    let second = figure(&mut app, 1);
    assert!(
        first != second,
        "the new character replaces the manual pose"
    );
    assert!(
        !app.animating(),
        "browsing cannot start reduced-motion playback"
    );
    buttons(&mut app, &[Home]);
    assert!(
        first == figure(&mut app, 2),
        "returning shows the original card"
    );
}
