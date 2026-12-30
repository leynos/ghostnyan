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
