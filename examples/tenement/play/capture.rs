//! Fixed film timelines. Both consume real orders and verify the final recording.
use std::io::Write;

use super::{
    Game,
    Key,
    NamedKey,
    Pos,
    battle::{Decision, Status, Tape},
    matches,
};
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
pub(crate) fn stage(out: &mut impl Write, diagnostics: &mut impl Write) -> Result<()> {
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
            diagnostics,
            "{tick} {line} {:?} {:?}",
            game.battle.notice,
            game.battle.unit(game.battle.selected).map(|u| u.ap)
        )?;
        for _ in 0..count {
            game.prepare_frame(tick)?;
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

/// Format one typed decision for the privileged film diagnostics.
fn describe(n: usize, decision: &Decision<'_>, trace: &mut impl Write) -> Result<()> {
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
        game.camera(focus.0)?;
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
    if trace != include_bytes!("../../../tools/preview/inference.trace") {
        return Err("review inference captions against changed trace".into());
    }
    out.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    //! Exercise both film exporters through their byte and diagnostic streams.
    use std::io::{self, Write};

    use super::{Result, inference, stage};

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
    fn inference_trace_is_verified_without_pixel_output() -> Result<()> {
        let mut frames = CountingWriter::default();
        let mut diagnostics = Vec::new();
        inference(&mut frames, &mut diagnostics, false)?;
        assert_eq!(frames.bytes, 0, "trace mode must emit no image bytes");
        assert_eq!(
            diagnostics,
            include_bytes!("../../../tools/preview/inference.trace"),
            "decision diagnostics must match the verified caption source"
        );
        Ok(())
    }

    #[test]
    #[ignore = "full pixel export is verified with the release reel workflow"]
    fn stage_exports_every_authored_frame() -> Result<()> {
        let mut frames = CountingWriter::default();
        let mut diagnostics = Vec::new();
        stage(&mut frames, &mut diagnostics)?;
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
            diagnostics.iter().filter(|&&byte| byte == b'\n').count(),
            include_str!("../../../tools/preview/stage.inputs")
                .lines()
                .count(),
            "each authored input row must have one diagnostic"
        );
        Ok(())
    }

    #[test]
    #[ignore = "full pixel export is verified with the release reel workflow"]
    fn inference_exports_all_decision_holds() -> Result<()> {
        let mut frames = CountingWriter::default();
        let mut diagnostics = Vec::new();
        inference(&mut frames, &mut diagnostics, true)?;
        assert_eq!(frames.writes, 360, "20 prefixes each hold for 18 frames");
        assert_eq!(
            frames.bytes,
            360 * 1440 * 980 * 4,
            "inference must emit full native RGBA frames"
        );
        assert_eq!(
            diagnostics,
            include_bytes!("../../../tools/preview/inference.trace"),
            "pixel and trace exports must describe the same decisions"
        );
        Ok(())
    }
}
