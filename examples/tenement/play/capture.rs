//! Fixed film timelines. Both consume real orders and verify the final recording.
use std::io::Write;

use super::{Game, Key, NamedKey, Pos, battle::Status, matches};
use crate::Result;

fn input(game: &mut Game, token: &str) -> Result<()> {
    match token {
        "click" => game.click()?,
        "ok" => game.key(&Key::Named(NamedKey::Enter))?,
        "end" => game.key(&Key::Named(NamedKey::Space))?,
        "off" => game.hover = None,
        tile if tile.contains(',') => {
            let mut fields = tile.split(',');
            let mut coord =
                || -> Result<i32> { Ok(fields.next().ok_or("missing coordinate")?.parse()?) };
            game.hover = Some(Pos(coord()?, coord()?, coord()?));
        }
        key => game.key(&Key::Character(key.into()))?,
    }
    Ok(())
}

/// Export the authored stage-one inputs as native RGBA frames at 12.5 Hz.
pub(crate) fn stage(out: &mut impl Write) -> Result<()> {
    let mut game = Game::start(1, 0, false)?;
    game.battle.record();
    let mut tick = 0;
    for line in include_str!("../../../tools/preview/stage.inputs").lines() {
        let mut fields = line.split_whitespace();
        let count = fields.next().ok_or("missing duration")?.parse::<usize>()?;
        for token in fields {
            input(&mut game, token)?;
        }
        writeln!(
            std::io::stderr().lock(),
            "{tick} {line} {:?} {:?}",
            game.battle.notice,
            game.battle.unit(game.battle.selected).map(|u| u.ap)
        )?;
        for _ in 0..count {
            out.write_all(game.draw(tick)?.as_raw())?;
            tick += 1;
        }
    }
    let tape = game.battle.tape.ok_or("missing recording")?;
    if tape.replay()?.status != Status::Won || tick != 625 {
        return Err("stage script diverged".into());
    }
    out.flush()?;
    Ok(())
}

/// Print the privileged decision trace, optionally rendering each verified frame.
pub(crate) fn inference(out: &mut impl Write, render: bool) -> Result<()> {
    let b = matches::run(1, 2)?;
    let log = b.tape.as_ref().ok_or("missing recording")?;
    let mut trace = Vec::new();
    writeln!(trace, "{:?}", b.work)?;
    let mut game = Game::start(1, 2, false)?;
    for n in 0..=log.len() {
        game.battle = log.through(n)?;
        if let Some(actor) = game.battle.unit(game.battle.selected) {
            let focus = log.focus(n).unwrap_or(actor.pos);
            game.camera(focus.0)?;
        }
        if n > 0 {
            log.describe(n, &mut trace)?;
        }
        if render {
            for tick in 0..18 {
                out.write_all(game.draw(tick)?.as_raw())?;
            }
        }
    }
    std::io::stderr().lock().write_all(&trace)?;
    if trace != include_bytes!("../../../tools/preview/inference.trace") {
        return Err("review inference captions against changed trace".into());
    }
    out.flush()?;
    Ok(())
}
