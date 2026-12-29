//! Fixed film timelines. Both consume real orders and verify the final recording.
use std::io::{Read, Write};

use super::{
    Game,
    Key,
    NamedKey,
    Pos,
    battle::{Decision, Status, Tape},
    matches,
};
use crate::Result;

/// Check the film cursor against the active mission.
fn square(game: &Game, tile: &str) -> Result<Pos> {
    let mut fields = tile.split(',');
    let mut coord = || -> Result<i32> { Ok(fields.next().ok_or("missing coordinate")?.parse()?) };
    let cell = Pos(coord()?, coord()?, coord()?);
    if fields.next().is_some() || !selectable_square(game, cell) {
        return Err(format!("invalid square {tile}").into());
    }
    Ok(cell)
}

/// Accept a floor or a currently observed work area as a script target.
fn selectable_square(game: &Game, cell: Pos) -> bool {
    let stage = &game.battle.map;
    stage.board.floor.contains(&cell) || stage.cast.at_station(&game.battle.sight(), cell).is_some()
}

/// Route named keys through the same handlers as the window.
fn named(token: &str, turning: bool) -> Option<NamedKey> {
    match token {
        "ok" => Some(NamedKey::Enter),
        "end" => Some(NamedKey::Space),
        "home" => Some(NamedKey::Home),
        "up" => Some(NamedKey::PageUp),
        "down" => Some(NamedKey::PageDown),
        "left" if turning => Some(NamedKey::ArrowLeft),
        "right" if turning => Some(NamedKey::ArrowRight),
        "cancel" if turning => Some(NamedKey::Escape),
        _ => None,
    }
}

/// Apply one cursor, key or button token.
fn input(game: &mut Game, token: &str) -> Result<()> {
    if let Some(key) = named(token, game.menu().is_some()) {
        return game.key(&Key::Named(key));
    }
    match token {
        "click" => game.click()?,
        "aim" => game.right_click(),
        "off" => game.hover = None,
        tile if tile.contains(',') => game.hover = Some(square(game, tile)?),
        key if key.len() == 1 && "1234zqwedapgvhlstu".contains(key) => {
            game.key(&Key::Character(key.into()))?;
        }
        _ => return Err(format!("unknown camera or game input {token}").into()),
    }
    Ok(())
}

/// Reconcile the output sample rate with the simulation clock.
fn stage_frame(game: &mut Game, out: &mut impl Write, tick: usize) -> Result<()> {
    let sample = (tick * 12).div_euclid(5);
    let previous = game.last_tick.unwrap_or(0);
    for _ in previous + 1..sample {
        game.advance()?;
    }
    game.prepare_frame(sample)?;
    out.write_all(game.draw(sample)?.as_raw())?;
    Ok(())
}

/// Export the authored stage-one inputs as native RGBA frames at 12.5 Hz.
pub(crate) fn stage(out: &mut impl Write, diagnostics: &mut impl Write) -> Result<()> {
    let mut game = Game::start(1, 0, false)?;
    game.battle.record();
    let mut tick = 0_usize;
    for line in include_str!("../../../../tools/preview/stage.inputs").lines() {
        let mut fields = line.split_whitespace();
        let count = fields.next().ok_or("missing duration")?.parse::<usize>()?;
        for token in fields {
            input(&mut game, token)?;
        }
        writeln!(
            diagnostics,
            "{tick} {line} {:?} {:?}",
            game.battle.notice,
            game.battle.unit(game.battle.selected).map(|u| u.ap)
        )?;
        for _ in 0..count {
            stage_frame(&mut game, out, tick)?;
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

/// Format one typed decision for the privileged film diagnostics.
pub(super) fn describe(n: usize, decision: &Decision<'_>, trace: &mut impl Write) -> Result<()> {
    writeln!(
        trace,
        "{n} {:?} {:?} {:?}",
        decision.command, decision.evidence, decision.events
    )?;
    Ok(())
}

/// Present one verified prefix and follow the defender when it acted.
fn present_prefix(game: &mut Game, log: &Tape, n: usize, trace: &mut impl Write) -> Result<()> {
    game.battle = log.through(n)?;
    let decision = (n > 0).then(|| log.decision(n)).transpose()?;
    if let Some(actor) = game.battle.unit(game.battle.selected) {
        let focus = decision
            .as_ref()
            .and_then(|frame| frame.defender_position)
            .unwrap_or(actor.pos);
        game.camera(focus.0);
    }
    if let Some(frame) = decision {
        describe(n, &frame, trace)?;
    }
    Ok(())
}

/// Emit the fixed 18-frame hold for one verified decision.
fn render_prefix(game: &mut Game, out: &mut impl Write) -> Result<()> {
    for tick in 0..18 {
        game.prepare_frame(tick)?;
        out.write_all(game.draw(tick)?.as_raw())?;
    }
    Ok(())
}

/// Print the privileged decision trace, optionally rendering each verified frame.
pub(crate) fn inference(
    out: &mut impl Write,
    diagnostics: &mut impl Write,
    render: bool,
) -> Result<()> {
    let b = matches::run(1, 2)?;
    let log = b.tape.as_ref().ok_or("missing recording")?;
    let mut trace = Vec::new();
    writeln!(trace, "{:?}", b.work)?;
    let mut game = Game::start(1, 2, false)?;
    for n in 0..=log.len() {
        present_prefix(&mut game, log, n, &mut trace)?;
        if render {
            render_prefix(&mut game, out)?;
        }
    }
    diagnostics.write_all(&trace)?;
    if !super::embedded::inference_trace_matches(&trace) {
        return Err("review inference captions against changed trace".into());
    }
    out.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    //! Exercise both film exporters through their byte and diagnostic streams.
    use std::io::{self, Write};

    use super::{inference, stage};

    #[derive(Default)]
    struct CountingWriter {
        bytes: usize,
        writes: usize,
    }

    impl Write for CountingWriter {
        fn write(&mut self, data: &[u8]) -> io::Result<usize> {
            self.bytes += data.len();
            self.writes += 1;
            Ok(data.len())
        }

        fn flush(&mut self) -> io::Result<()> { Ok(()) }
    }

    #[test]
    fn inference_trace_is_verified_without_pixel_output() {
        let mut frames = CountingWriter::default();
        let mut diagnostics = Vec::new();
        inference(&mut frames, &mut diagnostics, false).expect("test fixture inference");
        assert_eq!(frames.bytes, 0, "trace mode must emit no image bytes");
        assert!(
            crate::play::embedded::inference_trace_matches(&diagnostics),
            "decision diagnostics must match the verified caption source"
        );
    }

    #[test]
    #[ignore = "full pixel export is verified with the release reel workflow"]
    fn stage_exports_every_authored_frame() {
        let mut frames = CountingWriter::default();
        let mut diagnostics = Vec::new();
        stage(&mut frames, &mut diagnostics).expect("test fixture stage");
        assert_eq!(
            frames.writes, 625,
            "stage inputs must produce 625 game frames"
        );
        assert_eq!(
            frames.bytes,
            625 * 1440 * 980 * 4,
            "stage must emit full native RGBA frames"
        );
        assert_eq!(
            std::str::from_utf8(&diagnostics)
                .expect("stage diagnostics")
                .lines()
                .count(),
            include_str!("../../../../tools/preview/stage.inputs")
                .lines()
                .count(),
            "each authored input row must have one diagnostic"
        );
    }

    #[test]
    #[ignore = "full pixel export is verified with the release reel workflow"]
    fn inference_exports_all_decision_holds() {
        let mut frames = CountingWriter::default();
        let mut diagnostics = Vec::new();
        inference(&mut frames, &mut diagnostics, true).expect("test fixture inference");
        assert_eq!(frames.writes, 360, "20 prefixes each hold for 18 frames");
        assert_eq!(
            frames.bytes,
            360 * 1440 * 980 * 4,
            "inference must emit full native RGBA frames"
        );
        assert!(
            crate::play::embedded::inference_trace_matches(&diagnostics),
            "pixel and trace exports must describe the same decisions"
        );
    }
}

/// The confirm key can skip playback or commit a preview.
const fn can_confirm(game: &Game) -> bool {
    game.playback.playing() || game.confirm.is_some() || game.menu().is_some()
}

/// Reject an impossible command before it can change the timeline.
fn validate_input(game: &Game, token: &str, tick: usize) -> Result<()> {
    if game.playback.playing() && !matches!(token, "ok" | "off") {
        return Err(format!(
            "at frame {tick}, let the action finish or skip with ok before {token}"
        )
        .into());
    }
    if token == "click" && game.hover.is_none() {
        return Err(format!("at frame {tick}, click requires a target").into());
    }
    let ready = can_confirm(game);
    if token == "ok" && !ready {
        return Err(format!("at frame {tick}, no action to commit or skip").into());
    }
    Ok(())
}

/// Fail at the first impossible cut so an invalid timeline cannot look successful.
fn cue(game: &mut Game, line: &str, tick: usize) -> Result<usize> {
    let mut words = line.split_whitespace();
    let count = words
        .next()
        .ok_or("missing frame count")?
        .parse::<usize>()?;
    if !(1..=5400usize.saturating_sub(tick)).contains(&count) {
        return Err("clip must contain 1 to 5400 frames".into());
    }
    for token in words {
        validate_input(game, token, tick)?;
        input(game, token)?;
        if let super::battle::Notice::Denied(reason) = game.battle.notice {
            return Err(format!("order denied at frame {tick}: {reason:?}").into());
        }
    }
    Ok(count)
}

/// A dry run advances the same clock and reports the same audio cues.
fn city_frame(
    game: &mut Game,
    tick: usize,
    out: &mut Option<&mut dyn Write>,
    log: &mut impl Write,
) -> Result<()> {
    if let Some(cue) = game.tick(tick)? {
        writeln!(log, "{tick} cue {cue}")?;
    }
    if let Some(writer) = out {
        game.prepare_frame(tick)?;
        writer.write_all(game.draw(tick)?.as_raw())?;
    }
    Ok(())
}

/// Bound an input stream even when it has no final newline.
fn read_script(input_file: impl Read) -> Result<String> {
    let mut script = String::new();
    if input_file.take(16_385).read_to_string(&mut script)? > 16_384 {
        return Err("city film input exceeds 16 KiB".into());
    }
    Ok(script)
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
    let script = read_script(input_file)?;
    game.battle.record();
    let mut tick = 0usize;
    let mut log = std::io::stderr().lock();
    for raw in script.lines() {
        let line = raw.split('#').next().unwrap_or_default().trim();
        if line.is_empty() {
            continue;
        }
        let count = logged_cue(game, line, tick, &mut log)?;
        for _ in 0..count {
            city_frame(game, tick, &mut out, &mut log)?;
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

/// Execute and log one city-script command before advancing its frame clock.
fn logged_cue(game: &mut Game, line: &str, tick: usize, log: &mut impl Write) -> Result<usize> {
    let count = cue(game, line, tick)?;
    writeln!(
        log,
        "{tick} {line} {:?} {:?}",
        game.battle.notice,
        game.battle
            .unit(game.battle.selected)
            .map(|u| (u.pos, u.ap))
    )?;
    Ok(count)
}

#[cfg(test)]
mod city_tests;
