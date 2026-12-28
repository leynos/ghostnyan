//! Verify both the paint and the command outcome, even without an audio device.

use image::RgbaImage;
use rstest::rstest;

use crate::{
    Scene,
    district::Ambient,
    play::{
        Game,
        board::Pos,
        motion::{Clip, Frame},
    },
    profile::Options,
};

fn shot(game: &mut Game) -> Frame {
    game.battle.select(3);
    game.execute(Pos(4, 2, 0))
        .expect("target the visible guard");
    while game.playback.playing() {
        if game.playback.next() == Some("shot") {
            return game
                .playback
                .current
                .expect("a sound must belong to a frame");
        }
    }
    panic!("shot must be visible on the film clock");
}

fn cast(game: &Game, frame: &Frame) -> RgbaImage {
    let mut page = RgbaImage::new(1440, 810);
    game.paint_cast(&mut page, frame)
        .expect("render the shooting pose");
    page
}

fn overlay(game: &Game, frame: &Frame) -> RgbaImage {
    let page = game
        .hud
        .draw(game, RgbaImage::new(1440, 810), frame)
        .expect("draw combat feedback");
    image::imageops::crop_imm(&page, 0, 76, 1440, 672).to_image()
}

#[test]
fn disabling_strobes_removes_the_drawn_and_painted_bursts() {
    let mut game = Game::start(1, 0, false).expect("tenement");
    game.deploy(Options::default(), false).expect("deploy");
    let frame = shot(&mut game);
    assert_eq!(
        frame.pose(3).map(|p| p.clip),
        Some(Clip::Fire),
        "test an authored muzzle flash"
    );
    let state = game.battle.sight();
    let bare = Frame {
        accent: None,
        ..frame
    };
    let flash = cast(&game, &frame);
    let bright = overlay(&game, &frame);
    assert!(
        bright != overlay(&game, &bare),
        "precondition requires visible tracer"
    );
    let steady = Options {
        flashes: false,
        ..Options::default()
    };
    game.apply(steady).expect("change flash option");
    assert!(
        game.playback.playing(),
        "changing flashes must preserve the shot in progress"
    );
    assert!(
        flash != cast(&game, &frame),
        "tracer removal alone leaves the muzzle flash"
    );
    assert!(
        overlay(&game, &frame) == overlay(&game, &bare),
        "keep the health bars without impact light"
    );
    assert_eq!(
        state,
        game.battle.sight(),
        "changing a visual setting cannot resolve a second shot"
    );
    game.apply(Options::default()).expect("enable flashes");
    assert!(
        bright == overlay(&game, &frame),
        "re-enable visible impact art"
    );
}

#[rstest]
#[case("glints", false)]
#[case("-glints", false)]
#[case("sparks", false)]
#[case("pulse", false)]
#[case("p.torrent", true)]
fn scene_lighting(#[case] effect: &str, #[case] still_moves: bool) {
    let scene =
        Scene::parse(&format!("@district dry\n{effect} 0 0 0")).expect("single ambient effect");
    let render = |tick, flashes| {
        scene
            .window(Ambient { tick, flashes }, (0, 0), (1440, 810))
            .expect("paint the active deck")
    };
    assert!(
        render(0, true) != render(8, true),
        "fixture must animate {effect}"
    );
    assert_eq!(
        render(0, false) != render(8, false),
        still_moves,
        "lighting switch must preserve moving water and remove {effect} if bright"
    );
}

#[rstest]
#[case(true)]
#[case(false)]
fn reduced_motion_settles_the_camera_and_keeps_the_order(#[case] flashes: bool) {
    let mut game = Game::city(1, 0, false).expect("tenement");
    game.deploy(
        Options {
            flashes,
            ..Options::default()
        },
        false,
    )
    .expect("deploy");
    game.draw(0).expect("starting view");
    game.execute(Pos(-5, 2, 0)).expect("order first rescue");
    assert!(
        game.playback.playing(),
        "ordinary moves need presentation time"
    );
    let settled = game.battle.sight();
    game.apply(Options {
        reduced: true,
        flashes,
        ..Options::default()
    })
    .expect("reduce motion during the walk");
    assert!(
        !game.playback.playing() && !game.camera.panning(),
        "the whole movement must settle"
    );
    assert_eq!(game.flashes(), flashes, "motion cannot override lighting");
    assert_eq!(game.battle.sight(), settled, "same AP, position and rescue");
    assert!(
        game.draw(2).expect("static frame") == game.draw(49).expect("later frame"),
        "no animated scene or pose on reduced motion"
    );
}

#[rstest]
#[case(true)]
#[case(false)]
fn skip_preserves_unsent_dialogue(#[case] reduce: bool) {
    use winit::keyboard::{Key, NamedKey};

    let mut game = Game::start(1, 0, false).expect("tenement");
    game.deploy(Options::default(), false).expect("deploy");
    game.key(&Key::Character("g".into())).expect("reserve");
    assert!(
        game.playback.playing(),
        "the guard pose should still be queued"
    );
    assert_ne!(
        game.subtitle(),
        Some("Covering your move."),
        "speech has yet to play"
    );
    if reduce {
        game.apply(Options {
            reduced: true,
            ..Options::default()
        })
        .expect("reduce motion");
    } else {
        game.key(&Key::Named(NamedKey::Enter))
            .expect("skip playback");
    }
    assert_eq!(
        game.subtitle(),
        Some("Covering your move."),
        "skipping the pose keeps its radio line"
    );
    assert!(
        !game.playback.playing(),
        "the skipped pose should have finished"
    );
}
