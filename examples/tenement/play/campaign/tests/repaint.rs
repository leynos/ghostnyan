//! Repaints query the prepared frame and never replay an audio cue.

use std::{cell::RefCell, rc::Rc};

use winit::keyboard::NamedKey::Enter;

use super::{Campaign, Field, Screen, TempDir, buttons, home, open};
use crate::play::{
    audio::{Audio, AudioEvent},
    battle::{Action, Event, Notice, Status, Utility},
};

fn deployed(home: &TempDir) -> (Campaign, Rc<RefCell<Vec<AudioEvent>>>) {
    let mut app = open(home).expect("fresh campaign");
    buttons(&mut app, &[Enter, Enter]);
    let events = Rc::new(RefCell::new(Vec::new()));
    app.deploy_with(Some(Audio::probe(Rc::clone(&events))))
        .expect("deploy with recording output");
    (app, events)
}

#[rstest::rstest]
fn live_repaints_do_not_advance_poses_or_repeat_effects(home: TempDir) {
    let (mut app, audio) = deployed(&home);
    let Screen::Sortie(game, Field::Live) = &mut app.screen else {
        panic!("expected live field");
    };
    let sight = game.battle.sight();
    game.playback.schedule(
        vec![Event {
            sight,
            action: Action::Handle(0, Notice::Use(Utility::Heal)),
        }],
        &game.battle.map.board.partitions,
        false,
    );
    let first_pose = game.playback.sample();
    let before = audio.borrow().clone();
    assert_eq!(
        app.draw(0).expect("first repaint"),
        app.draw(0).expect("same repaint"),
        "live redraw must repeat one frame"
    );
    assert_eq!(
        audio.borrow().as_slice(),
        before,
        "repaint cannot submit an effect"
    );
    let Screen::Sortie(current, Field::Live) = &app.screen else {
        panic!("expected live field")
    };
    assert_eq!(
        current.playback.sample(),
        first_pose,
        "repaint cannot consume a pose"
    );

    for tick in 0..=7 {
        app.tick(tick).expect("advance one presentation tick");
    }
    let submitted = audio.borrow().clone();
    assert_eq!(
        submitted
            .iter()
            .filter(|event| **event == AudioEvent::Effect)
            .count(),
        1,
        "the medical effect plays once"
    );
    app.draw(7).expect("paint after cue");
    app.draw(7).expect("paint same cue again");
    app.tick(7).expect("duplicate tick");
    assert_eq!(
        audio.borrow().as_slice(),
        submitted,
        "repaint and duplicate tick cannot replay the cue"
    );
}

#[rstest::rstest]
fn finishing_repaints_preserve_the_final_voice_and_report_transition(home: TempDir) {
    let (mut app, audio) = deployed(&home);
    let Screen::Sortie(game, Field::Live) = &mut app.screen else {
        panic!("expected live field")
    };
    game.playback.finish();
    game.battle.status = Status::Won;
    game.playback
        .settle_order(&game.battle.sight(), Notice::Win);
    app.panel(Field::Finishing, 0);
    let before = audio.borrow().clone();
    app.draw(30).expect("first terminal repaint");
    app.draw(30).expect("second terminal repaint");
    assert_eq!(
        audio.borrow().as_slice(),
        before,
        "finishing repaints cannot queue the voice"
    );
    assert!(
        matches!(app.screen, Screen::Sortie(_, Field::Finishing)),
        "finishing survives repaint"
    );

    app.tick(30).expect("present terminal cue");
    let submitted = audio.borrow().clone();
    assert_eq!(
        submitted
            .iter()
            .filter(|event| matches!(event, AudioEvent::Voice(_)))
            .count(),
        2,
        "opening and terminal lines each submit once"
    );
    app.draw(30).expect("terminal repaint");
    app.tick(30).expect("duplicate terminal tick");
    assert_eq!(
        audio.borrow().as_slice(),
        submitted,
        "the terminal voice is not replayed"
    );
    app.tick(31).expect("finish playback");
    assert!(
        matches!(app.screen, Screen::Sortie(_, Field::Report)),
        "the next tick opens the report"
    );
}
