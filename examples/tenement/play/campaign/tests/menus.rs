//! The player's screen, the buttons that can be pressed and the files must agree.

use rstest::rstest;
use winit::keyboard::NamedKey::*;

use super::{Campaign, Field, Profile, Screen, TempDir, buttons, home, open, type_keys};
use crate::{
    play::{
        Game,
        battle::Status,
        campaign::menu::{Action, ROWS},
        district::venue,
    },
    profile::{Dialogue, Options, STAGES},
};

fn active(app: &Campaign) -> &Game {
    let Screen::Sortie(game, Field::Live) = &app.screen else {
        panic!("expected a deployed squad");
    };
    game
}

fn click(app: &mut Campaign, point: (i32, i32)) {
    assert!(
        !app.click(point).expect("pointer input"),
        "click at {point:?} must keep playing"
    );
}

#[rstest]
fn campaign_settings_are_live_and_persistent(home: TempDir) {
    let mut app = open(&home).expect("fresh profile");
    buttons(&mut app, &[Enter, ArrowDown, ArrowDown, Enter]);
    // Toggle voice with the mouse and the other four with the keyboard.
    click(&mut app, (291, 300));
    buttons(
        &mut app,
        &[
            ArrowDown, ArrowLeft, ArrowDown, ArrowRight, ArrowDown, Enter, ArrowDown, ArrowLeft,
            Escape,
        ],
    );
    let expected = Options {
        dialogue: Dialogue {
            voice: false,
            subtitles: false,
        },
        reduced: true,
        flashes: false,
        music: false,
    };
    assert_eq!(
        app.profile.options, expected,
        "switches must set independent values"
    );
    let mut next = open(&home).expect("second launch");
    assert_eq!(
        next.profile.options, expected,
        "all preferences must survive"
    );
    assert!(
        matches!(next.screen, Screen::Title) && !next.animating(),
        "open on a still cover"
    );
    assert!(
        next.draw(0).expect("cover") == next.draw(1).expect("later cover"),
        "no rain movement"
    );
    buttons(&mut next, &[Enter, Enter]);
    let game = active(&next);
    assert!(
        game.feedback.reduced && !game.flashes(),
        "use saved presentation in a new battle"
    );
    assert_eq!(
        game.subtitle(),
        None,
        "the deployment cue respects subtitles"
    );
}

#[rstest]
fn help_returns_to_the_briefing_before_deployment(home: TempDir) {
    let mut app = open(&home).expect("fresh profile");
    buttons(&mut app, &[Enter, Enter, ArrowDown]);
    let before = app.draw(0).expect("briefing");
    buttons(&mut app, &[Enter]);
    let guide = app.draw(1).expect("controls page");
    assert!(guide != before, "show the guide before deploying");
    buttons(&mut app, &[Enter]);
    let after = app.draw(2).expect("back to briefing");
    assert!(
        before == after,
        "restore the photograph and the controls row"
    );
    buttons(&mut app, &[Home, Enter]);
    assert_eq!(active(&app).battle.turn, 1, "start on the first turn");
}

#[rstest]
fn pause_and_cancel_preserve_the_battle(home: TempDir) {
    let mut app = open(&home).expect("fresh profile");
    buttons(&mut app, &[Enter, Enter, Enter]);
    type_keys(&mut app, "4");
    buttons(&mut app, &[PageUp]);
    let state = active(&app).battle.sight();
    let caption = active(&app).subtitle();
    assert!(
        caption.is_some(),
        "captions do not depend on audio hardware"
    );
    buttons(&mut app, &[Escape, ArrowDown, Enter, Escape]);
    app.draw(600).expect("pause page");
    buttons(&mut app, &[ArrowDown, Enter, ArrowLeft, Escape, Escape]);
    let game = active(&app);
    assert_eq!(
        game.battle.sight(),
        state,
        "pausing and changing options cannot end a turn"
    );
    assert_eq!(game.level, 1, "preserve the inspected floor");
    assert_eq!(game.subtitle(), caption, "the radio clock stops too");
    assert!(
        !game
            .radio
            .expect("campaign settings")
            .options
            .dialogue
            .voice,
        "apply the new voice setting"
    );
    type_keys(&mut app, "r");
    buttons(&mut app, &[Enter, Escape]);
    assert_eq!(
        active(&app).battle.sight(),
        state,
        "default choice cancels restart"
    );
    type_keys(&mut app, "r");
    buttons(&mut app, &[ArrowDown, Enter]);
    assert_eq!(active(&app).level, 0, "restart returns to deployment");
    assert_eq!(active(&app).battle.selected, 0, "restart resets selection");
    assert_eq!(app.profile.progress.cleared(), 0, "restart awards nothing");
}

#[rstest]
fn page_arrows_obey_their_printed_limits(home: TempDir) {
    let mut app = open(&home).expect("player");
    buttons(&mut app, &[Enter, ArrowDown, Enter, ArrowDown]);
    click(&mut app, (572, 854));
    assert_eq!(
        app.focus, 1,
        "inactive previous arrow cannot move within the first page"
    );
    app.scroll(true);
    assert_eq!(app.focus, 2, "wheel selects the next row");
    click(&mut app, (698, 854));
    assert_eq!(app.focus, 2 + ROWS, "click advances one page");
    buttons(&mut app, &[End, ArrowUp]);
    click(&mut app, (698, 854));
    assert_eq!(
        app.focus,
        STAGES - 2,
        "inactive next arrow cannot move within the last page"
    );
    click(&mut app, (100, 760));
    assert!(
        matches!(app.screen, Screen::Archive),
        "the final blank row has no action"
    );
    click(&mut app, (113, 934));
    assert!(
        matches!(app.screen, Screen::Title),
        "Back is a real mouse control"
    );
}

#[rstest]
fn browse_every_illustration_without_unlocking(home: TempDir) {
    let mut app = open(&home).expect("player");
    buttons(&mut app, &[Enter, ArrowDown, Enter]);
    for id in 1..=STAGES {
        let location = venue(id).expect("mission catalogue");
        assert_eq!(app.focus + 1, id, "entry for {}", location.name);
        let page = app
            .draw(id)
            .expect("render mission select with its landmark");
        assert_eq!(
            page.dimensions(),
            crate::play::CANVAS,
            "complete campaign frame"
        );
        buttons(&mut app, &[ArrowDown]);
    }
    assert_eq!(
        app.profile.progress.cleared(),
        0,
        "browsing may not award progress"
    );
    assert!(
        !home.exists("progress.json"),
        "browsing cannot create a save"
    );
    assert!(
        venue(STAGES + 1).is_err(),
        "do not leave playable missions outside the campaign"
    );
}

#[rstest]
fn repaint_does_not_advance_the_campaign_or_finish_an_order(home: TempDir) {
    let mut app = open(&home).expect("fresh profile");
    buttons(&mut app, &[Enter, Enter, Enter]);
    app.panel(Field::Finishing, 0);
    assert!(
        matches!(app.screen, Screen::Sortie(_, Field::Finishing)),
        "precondition requires the pending final frame"
    );
    app.draw(40).expect("paint pending frame");
    assert!(
        matches!(app.screen, Screen::Sortie(_, Field::Finishing)),
        "a repaint cannot finalize the order"
    );
    app.tick(40).expect("advance campaign clock");
    assert!(
        matches!(app.screen, Screen::Sortie(_, Field::Report)),
        "the clock command must open the report"
    );
    let age = app.age;
    let subtitle = match &app.screen {
        Screen::Sortie(game, _) => game.subtitle(),
        _ => None,
    };
    let first = app.draw(41).expect("paint report");
    assert_eq!(
        first,
        app.draw(41).expect("repaint report"),
        "stable report"
    );
    assert_eq!(app.age, age, "repaints cannot age the campaign");
    assert_eq!(app.last, Some(40), "repaints cannot consume clock ticks");
    if let Screen::Sortie(game, _) = &app.screen {
        assert_eq!(game.subtitle(), subtitle, "repaints cannot retire captions");
    }
}

#[rstest]
fn muted_radio_line_is_visible_in_the_report(home: TempDir) {
    let mut app = open(&home).expect("fresh profile");
    buttons(&mut app, &[Enter, Enter, Enter]);
    let quiet = Options {
        dialogue: Dialogue {
            voice: false,
            subtitles: true,
        },
        ..Options::default()
    };
    if let Screen::Sortie(game, _) = &mut app.screen {
        game.apply(quiet).expect("mute speech but retain captions");
        game.cue("guard").expect("queue visible line");
        assert_eq!(
            game.subtitle(),
            Some("Covering your move."),
            "the muted line must be available to print"
        );
    }
    app.panel(Field::Report, 0);
    let captioned = app.draw(6).expect("paint muted caption");
    if let Screen::Sortie(game, _) = &mut app.screen {
        game.apply(Options {
            dialogue: Dialogue {
                subtitles: false,
                ..quiet.dialogue
            },
            ..quiet
        })
        .expect("hide subtitles");
    }
    let silent = app.draw(6).expect("paint without caption");
    let footer = |page| image::imageops::crop_imm(page, 0, 903, 1440, 77).to_image();
    assert_ne!(
        footer(&captioned),
        footer(&silent),
        "a muted spoken line must visibly change the report footer"
    );
}

#[rstest]
fn final_report_stops_at_the_last_operation(home: TempDir) {
    let mut player = Profile::open(home.try_clone(), home.try_clone());
    for id in 1..STAGES {
        player.complete(id);
    }
    let mut app = Campaign::new(player, false).expect("final deployment");
    buttons(&mut app, &[Enter, Enter, Enter]);
    assert_eq!(
        active(&app).battle.map.id,
        STAGES,
        "start on the ocean liner"
    );
    // The extraction scenario covers earning the win. Supply the terminal
    // result here to isolate the special last page and its navigation.
    if let Screen::Sortie(board, _) = &mut app.screen {
        board.battle.status = Status::Won;
    }
    app.after_order();
    assert_eq!(app.profile.progress.next(), None, "no mission 30");
    assert_eq!(
        app.screen.actions(),
        [Action::Archive, Action::Retry, Action::Title],
        "no next button after the finale"
    );
    app.draw(40).expect("final report");
    buttons(&mut app, &[Enter, Escape, Home, Enter, Enter]);
    assert_eq!(
        active(&app).battle.map.id,
        1,
        "replay starts on mission one"
    );
    let reopened = Profile::open(home.try_clone(), home.try_clone());
    assert_eq!(
        reopened.progress.cleared(),
        STAGES,
        "replay keeps all clearances"
    );
}

#[rstest]
fn retry_reuses_the_open_attempt_but_resets_mute(home: TempDir) {
    use crate::play::audio::{Audio, Output, Status as SoundStatus};

    let mut app = open(&home).expect("fresh profile");
    let output = Output::pending();
    app.sound = Some(std::cell::OnceCell::from(output.clone()));
    buttons(&mut app, &[Enter, Enter, Enter]);
    let status = |campaign: &Campaign| active(campaign).audio.as_ref().map(Audio::status);
    assert_eq!(
        status(&app),
        Some(SoundStatus::Starting),
        "the first battle must be playable before an output exists"
    );
    type_keys(&mut app, "m");
    assert_eq!(
        status(&app),
        Some(SoundStatus::Off),
        "mute while connecting"
    );
    type_keys(&mut app, "r");
    buttons(&mut app, &[End, Enter]);
    assert_eq!(
        status(&app),
        Some(SoundStatus::Starting),
        "retry resets battle mute"
    );
    let (mixer, _stream) = rodio::mixer::mixer(
        2.try_into().expect("stereo"),
        48_000.try_into().expect("sample rate"),
    );
    output.publish(Some(mixer));
    app.draw(1).expect("the restarted game must draw");
    assert_eq!(
        status(&app),
        Some(SoundStatus::On),
        "the original output must reach the new battle"
    );
}
