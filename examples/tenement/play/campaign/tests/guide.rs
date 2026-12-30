//! Follow the printed controls through the campaign, without a window or real saves.

use rstest::rstest;
use winit::keyboard::NamedKey::*;

use super::{Campaign, Field, Screen, TempDir, buttons, click, home, open};

/// Read the identity backing the currently painted guide card.
fn selected_id(app: &Campaign) -> usize {
    app.screen
        .guide()
        .expect("open guide")
        .entries
        .get(app.focus)
        .expect("selected entry")
        .id
        .0
}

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
    assert_eq!(selected_id(&app), 1, "opening card identifies Luz");
    buttons(&mut app, &[End]);
    assert_eq!(app.focus, 59, "Pip is the final entry");
    let last = app.draw(1).expect("Pip's entry");
    assert_eq!(selected_id(&app), 60, "final card identifies Pip");
    assert!(
        first != last,
        "changing index must also change the printed sheet"
    );
    app.scroll(true).expect("browse guide");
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
    assert_eq!(
        selected_id(&app),
        41,
        "first mission card identifies Desmond"
    );
    buttons(&mut app, &[End]);
    assert_eq!(
        app.focus, 3,
        "No Hot Water lists two tenants and two defenders"
    );
    assert_eq!(
        selected_id(&app),
        22,
        "last mission card identifies Regular"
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
    app.tick(tick).expect("advance the presentation clock");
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
    app.scroll(true).expect("browse guide");
    let guide = app.screen.guide().expect("open field guide");
    assert_eq!(
        guide
            .sample
            .as_ref()
            .map(|sample| sample.shows(guide.entries.get(app.focus).expect("selected row"))),
        playing.then_some(true),
        "the input command selects the sample before a redraw"
    );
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
    app.scroll(true).expect("browse guide");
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

#[rstest]
fn reduced_motion_resets_each_row_to_its_own_first_pose(home: TempDir) {
    let mut app = open(&home).expect("campaign");
    app.profile.options.reduced = true;
    buttons(&mut app, &[Enter, End, ArrowUp, Enter, Space]);
    let row_zero_step = figure(&mut app, 0);
    app.scroll(true).expect("select next row");
    let row_one_printed = figure(&mut app, 1);

    let mut oracle = open(&home).expect("fresh guide");
    oracle.profile.options.reduced = true;
    buttons(&mut oracle, &[Enter, End, ArrowUp, Enter, ArrowDown]);
    assert_eq!(
        row_one_printed,
        figure(&mut oracle, 1),
        "after redraw, row one shows its own printed figure"
    );
    buttons(&mut app, &[Space]);
    buttons(&mut oracle, &[Space]);
    let row_one_step = figure(&mut app, 2);
    assert_eq!(
        row_one_step,
        figure(&mut oracle, 2),
        "Space after redraw starts row one's own first manual pose"
    );
    assert_ne!(
        row_one_printed, row_one_step,
        "the first pose replaces the printed figure"
    );
    buttons(&mut app, &[Home]);
    buttons(&mut oracle, &[Home]);
    assert_eq!(
        figure(&mut app, 2),
        figure(&mut oracle, 2),
        "returning to row zero resets its manual pose"
    );
    assert_ne!(
        row_zero_step,
        figure(&mut app, 2),
        "row zero does not retain its prior stepped pose"
    );
}

#[rstest]
fn sample_open_failure_preserves_the_selected_row(home: TempDir) {
    use crate::play::cast::{Id, roster};

    let mut app = open(&home).expect("campaign");
    buttons(&mut app, &[Enter, Enter]);
    click(&mut app, (1099, 807));
    let outsider = roster().expect("roster").person(Id(1)).expect("Luz");
    *app.screen
        .guide_mut()
        .expect("mission cast")
        .entries
        .get_mut(1)
        .expect("second entry") = outsider;
    let failure = app.key(&winit::keyboard::Key::Named(ArrowDown));
    assert!(
        failure.is_err(),
        "an actor outside the mission cannot open a sample"
    );
    assert_eq!(app.focus, 0, "failed selection keeps the original focus");
    let group = app.screen.guide().expect("mission cast");
    assert!(
        group
            .sample
            .as_ref()
            .is_some_and(|sample| sample.shows(group.entries.first().expect("first entry"))),
        "failed selection keeps the original sample"
    );
}
