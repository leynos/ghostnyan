//! Exercise real menu events, without a video driver or player files.

use cap_tempfile::{ambient_authority, utf8::TempDir};
use rstest::{fixture, rstest};
use winit::keyboard::{
    Key,
    NamedKey::{self, *},
};

use super::{Campaign, Field, Screen};
use crate::{Result, profile::Profile};

#[fixture]
fn home() -> TempDir { TempDir::new(ambient_authority()).expect("isolated player directory") }

fn open(home: &TempDir) -> Result<Campaign> {
    Campaign::new(Profile::open(home.try_clone(), home.try_clone()), false)
}

fn click(app: &mut Campaign, point: (i32, i32)) {
    assert!(
        !app.click(point).expect("pointer input"),
        "click at {point:?} must keep playing"
    );
}

fn press(game: &mut Campaign, key: &Key) {
    assert!(
        !game.key(key).expect("valid input"),
        "{key:?} must keep playing"
    );
}

fn buttons(game: &mut Campaign, keys: &[NamedKey]) {
    for &key in keys {
        press(game, &Key::Named(key));
    }
}

fn type_keys(game: &mut Campaign, keys: &str) {
    for ch in keys.chars() {
        press(game, &Key::Character(ch.to_string().into()));
    }
}

#[rstest]
fn warning_is_still_and_opt_out_survives(home: TempDir) {
    let mut app = open(&home).expect("open fixture");
    assert!(
        matches!(app.screen, Screen::Warning),
        "warning precedes the title"
    );
    let a = app.draw(0).expect("render test frame");
    assert!(
        a == app.draw(81).expect("draw later warning"),
        "no animation before choosing a flash setting"
    );
    buttons(&mut app, &[ArrowDown, Enter]);
    assert!(matches!(app.screen, Screen::Title), "opt-out goes to title");
    let title = app.draw(0).expect("render title");
    assert_eq!(
        a.get_pixel(100, 110).0,
        crate::play::hud::GOLD,
        "warning must show the hazard stripe"
    );
    let masthead = |frame: &image::RgbaImage| {
        image::imageops::crop_imm(frame, 96, 54, 368, 48)
            .to_image()
            .pixels()
            .filter(|ink| ink.0 == crate::play::hud::RED)
            .count()
    };
    assert!(
        masthead(&title) > 8000,
        "show the New York masthead behind the lettering"
    );
    assert_eq!(
        masthead(&a),
        0,
        "the masthead must stay off the warning page"
    );
    let reopened = open(&home).expect("open fixture");
    assert!(
        matches!(reopened.screen, Screen::Title),
        "skip warning for disabled effects"
    );
    assert!(
        !reopened.profile.options.flashes,
        "remember the immediate opt-out"
    );
}

#[rstest]
fn keep_flashes_on_prompts_each_launch(home: TempDir) {
    let mut app = open(&home).expect("open fixture");
    buttons(&mut app, &[Enter]);
    assert!(matches!(app.screen, Screen::Title), "continue to title");
    assert!(app.profile.options.flashes, "continuing retains flashes");
    assert!(
        matches!(open(&home).expect("launch again").screen, Screen::Warning),
        "repeat enabled warning each launch"
    );
}

#[rstest]
fn archive_cannot_skip_missions(home: TempDir) {
    let mut app = open(&home).expect("open fixture");
    buttons(&mut app, &[Enter, ArrowDown, Enter, ArrowDown, Enter]);
    assert!(
        matches!(app.screen, Screen::Archive),
        "a locked row cannot deploy"
    );
    buttons(&mut app, &[ArrowUp, Enter]);
    assert!(
        matches!(app.screen, Screen::Sortie(_, Field::Briefing(_))),
        "mission one briefing is available"
    );
    buttons(&mut app, &[Enter]);
    for key in [
        Key::Named(ArrowLeft),
        Key::Named(ArrowRight),
        Key::Character("n".into()),
    ] {
        press(&mut app, &key);
    }
    let Screen::Sortie(game, Field::Live) = &app.screen else {
        panic!("expected live mission");
    };
    assert_eq!(
        (game.battle.map.id, game.battle.map.seed),
        (1, 0),
        "workshop keys cannot unlock other deployments"
    );
    assert!(game.battle.map.expanded, "campaign uses full districts");
}

mod effects;
mod guide;
mod guide_property;
mod journey;
mod menus;
mod repaint;
mod saves;
