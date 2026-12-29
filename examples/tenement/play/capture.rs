//! Film timelines consume real orders and verify the recorded simulation.
use std::io::{Read, Write};

use super::{Game, Key, NamedKey, Pos, battle::Status, matches};
use crate::Result;

fn input(game: &mut Game, token: &str) -> Result<()> {
    match token {
        "click" => game.click()?,
        "ok" => game.key(&Key::Named(NamedKey::Enter))?,
        "end" => game.key(&Key::Named(NamedKey::Space))?,
        "left" | "right" | "cancel" if game.turning().is_some() => {
            let key = match token {
                "left" => NamedKey::ArrowLeft,
                "right" => NamedKey::ArrowRight,
                _ => NamedKey::Escape,
            };
            game.key(&Key::Named(key))?;
        }
        "aim" => game.right_click(),
        "off" => game.hover = None,
        "home" => game.key(&Key::Named(NamedKey::Home))?,
        "up" => game.key(&Key::Named(NamedKey::PageUp))?,
        "down" => game.key(&Key::Named(NamedKey::PageDown))?,
        tile if tile.contains(',') => {
            let mut fields = tile.split(',');
            let mut coord =
                || -> Result<i32> { Ok(fields.next().ok_or("missing coordinate")?.parse()?) };
            let cell = Pos(coord()?, coord()?, coord()?);
            let stage = &game.battle.map;
            let known = stage.board.floor.contains(&cell)
                || stage.cast.at_station(&game.battle.sight(), cell).is_some();
            if fields.next().is_some() || !known {
                return Err(format!("invalid square {tile}").into());
            }
            game.hover = Some(cell);
        }
        key if key.len() == 1 && "1234zqwedapgvhlstu".contains(key) => {
            game.key(&Key::Character(key.into()))?;
        }
        _ => return Err(format!("unknown camera or game input {token}").into()),
    }
    Ok(())
}

/// Export the authored stage-one inputs as native RGBA frames at 12.5 Hz.
pub(crate) fn stage(out: &mut impl Write) -> Result<()> {
    let mut game = Game::start(1, 0, false)?;
    game.battle.record();
    let mut tick = 0usize;
    for line in include_str!("../../../tools/preview/stage.inputs").lines() {
        let mut fields = line.split_whitespace();
        // Each old edit can cut short a gesture, just like Enter in the window.
        if game.playback.playing() {
            game.skip()?;
        }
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
            let sample = (tick * 12).div_euclid(5);
            let previous = game.last_tick.unwrap_or(0);
            for _ in previous + 1..sample {
                game.advance()?;
            }
            out.write_all(game.draw(sample)?.as_raw())?;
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
            game.camera(focus.0);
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
    if trace != super::embedded::inference_trace().as_bytes() {
        return Err("review inference captions against changed trace".into());
    }
    out.flush()?;
    Ok(())
}

/// Fail at the first impossible cut so an invalid timeline cannot look successful.
fn cue(game: &mut Game, line: &str, tick: usize) -> Result<usize> {
    let mut words = line.split_whitespace();
    let count = words
        .next()
        .ok_or("missing frame count")?
        .parse::<usize>()?;
    if count == 0 || count > 5400usize.saturating_sub(tick) {
        return Err("clip must contain 1 to 5400 frames".into());
    }
    for token in words {
        if game.playback.playing() && !matches!(token, "ok" | "off") {
            return Err(format!(
                "at frame {tick}, let the action finish or skip with ok before {token}"
            )
            .into());
        }
        if token == "click" && game.hover.is_none() {
            return Err(format!("at frame {tick}, click requires a target").into());
        }
        if token == "ok"
            && !game.playback.playing()
            && game.confirm.is_none()
            && game.turning().is_none()
        {
            return Err(format!("at frame {tick}, no action to commit or skip").into());
        }
        input(game, token)?;
        if let super::battle::Notice::Denied(reason) = game.battle.notice {
            return Err(format!("order denied at frame {tick}: {reason:?}").into());
        }
    }
    Ok(count)
}

/// Execute a short city input list, e.g. `30 z`. Omit the writer to just check timing.
pub(crate) fn city(
    id: usize,
    seed: u32,
    input_file: impl Read,
    out: Option<&mut dyn Write>,
) -> Result<()> {
    let mut game = Game::city(id, seed, false)?;
    perform(&mut game, input_file, out)
}

/// Inspect a recorded city script, e.g. the withdrawal of a shield's firing options.
pub(crate) fn explain(
    id: usize,
    seed: u32,
    input_file: impl Read,
    out: &mut impl Write,
) -> Result<()> {
    let mut game = Game::city(id, seed, false)?;
    game.battle.inspect_decisions();
    perform(&mut game, input_file, None)?;
    serde_json::to_writer(out, game.battle.decisions())?;
    Ok(())
}

/// Both exports replay the same input on the same thirty-tick clock.
fn perform(game: &mut Game, input_file: impl Read, mut out: Option<&mut dyn Write>) -> Result<()> {
    let mut script = String::new();
    if input_file.take(16_385).read_to_string(&mut script)? > 16_384 {
        return Err("city film input exceeds 16 KiB".into());
    }
    game.battle.record();
    let mut tick = 0usize;
    let mut log = std::io::stderr().lock();
    for raw in script.lines() {
        let line = raw.split('#').next().unwrap_or_default().trim();
        if line.is_empty() {
            continue;
        }
        let count = cue(game, line, tick)?;
        writeln!(
            log,
            "{tick} {line} {:?} {:?}",
            game.battle.notice,
            game.battle
                .unit(game.battle.selected)
                .map(|u| (u.pos, u.ap))
        )?;
        for _ in 0..count {
            if let Some(cue) = game.tick(tick)? {
                writeln!(log, "{tick} cue {cue}")?;
            }
            if let Some(writer) = &mut out {
                writer.write_all(game.draw(tick)?.as_raw())?;
            }
            tick += 1;
        }
    }
    if tick == 0 {
        return Err("empty input".into());
    }
    let tape = game.battle.tape.as_ref().ok_or("missing city tape")?;
    let replay = tape.replay()?;
    writeln!(
        log,
        "{tick} verified {} decisions {:?}",
        tape.len(),
        replay.status
    )?;
    if let Some(writer) = out {
        writer.flush()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    //! Validate the same performance that feeds the two editorial workflows.
    use rstest::rstest;

    use super::*;

    #[test]
    fn scene_reaches_extraction() {
        let mut game = Game::city(1, 0, false).expect("load district");
        game.battle.record();
        let mut tick = 0;
        for line in include_str!("../../../tools/preview/night/tenement.inputs").lines() {
            let count = cue(&mut game, line, tick).expect("advance film script");
            for _ in 0..count {
                game.tick(tick).expect("advance clock");
                tick += 1;
            }
        }
        let tape = game.battle.tape.as_ref().expect("recording missing");
        assert_eq!(tape.len(), 25, "editorial timeline changed");
        assert_eq!(
            tape.replay().expect("replay the recorded orders").status,
            Status::Won,
            "expanded operation must replay to victory"
        );
        assert_eq!(tick, 2634, "changes require a new edit");
    }

    #[rstest]
    #[case("0 z", 0)]
    #[case("2 off", 5399)]
    #[case("5 typo", 0)]
    #[case("20 4,5", 0)]
    #[case("10 4,5,0,1", 0)]
    #[case("10 91,2,0", 0)]
    #[case("1 g g", 0)]
    #[case("1 click", 0)]
    #[case("12 ok", 0)]
    fn invalid_sequence(#[case] line: &str, #[case] tick: usize) {
        let mut game = Game::start(1, 0, false).expect("load test operation");
        assert!(
            cue(&mut game, line, tick).is_err(),
            "invalid instruction accepted at {tick}: {line}"
        );
    }

    #[test]
    fn printed_decisions_match_the_shield_orders() {
        let script = include_bytes!("../../../tools/preview/night/shield.inputs");
        let mut bytes = Vec::new();
        explain(1, 0, script.as_slice(), &mut bytes).expect("explain order");
        let report: Vec<serde_json::Value> =
            serde_json::from_slice(&bytes).expect("decode recorded evidence");
        let shield = report
            .iter()
            .filter(|d| d.get("slot").and_then(serde_json::Value::as_u64) == Some(5))
            .collect::<Vec<_>>();
        let [first, second] = shield.as_slice() else {
            panic!("expected both shield decisions");
        };
        assert_eq!(
            first.pointer("/admitted/shoot"),
            Some(&serde_json::json!(4)),
            "positive control needs four shots"
        );
        assert_eq!(
            second.pointer("/chosen/Report"),
            Some(&serde_json::json!(6)),
            "the loader must receive the report"
        );
        insta::assert_snapshot!(serde_json::to_string_pretty(&second).expect("serialize shield action"), @r#"
        {
          "added": {
            "report": 0,
            "shoot": 0,
            "step": 0,
            "wait": 0
          },
          "admitted": {
            "report": 1,
            "shoot": 0,
            "step": 8,
            "wait": 1
          },
          "chosen": {
            "Report": 6
          },
          "gun": false,
          "proposed": {
            "report": 1,
            "shoot": 4,
            "step": 8,
            "wait": 1
          },
          "removed": {
            "report": 0,
            "shoot": 4,
            "step": 0,
            "wait": 0
          },
          "slot": 5,
          "turn": 2
        }
        "#);
    }

    #[test]
    fn oversized_input_is_rejected_before_rendering() {
        let mut out = Vec::new();
        let bytes = vec![b' '; 16_385];
        let result = city(1, 0, bytes.as_slice(), Some(&mut out));
        assert!(
            result.is_err() && out.is_empty(),
            "oversize input must not write any image data"
        );
    }
}
