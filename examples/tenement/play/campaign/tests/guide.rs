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
    buttons(&mut app, &[Space]);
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
    buttons(&mut app, &[End]);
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
fn changing_rows_releases_the_previous_sample(home: TempDir) {
    let mut app = open(&home).expect("campaign");
    buttons(&mut app, &[Enter, End, ArrowUp, Enter, Space]);
    assert!(
        app.animating(),
        "start a sample from the title's full guide"
    );
    let _ = figure(&mut app, 1);
    app.scroll(true);
    let next = figure(&mut app, 1);
    assert!(
        !app.animating(),
        "a wheel event between ticks must stop the previous sample"
    );
    assert!(
        next == figure(&mut app, 2),
        "the new row starts with a still figure"
    );
    buttons(&mut app, &[Space, PageDown]);
    let _ = figure(&mut app, 3);
    assert!(
        !app.animating(),
        "changing pages must also drop the previous sample"
    );
}
