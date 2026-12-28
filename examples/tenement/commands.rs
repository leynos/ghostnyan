//! Developer-only viewer and headless capture commands.

use std::io::Read;

use crate::{
    Result,
    Scene,
    play,
    stream,
    tour,
    window::{self, Presentation},
};

/// Select a layout, e.g. `raid`, or read a bounded custom map from standard input.
pub(crate) fn layout(name: &str) -> Result<Scene> {
    match name {
        "tenement" => Scene::parse(include_str!("tenement.map")),
        "yard" => Scene::parse(include_str!("yard.map")),
        "infiltration" => Scene::parse(include_str!("infiltration.map")),
        "raid" => Scene::parse(include_str!("raid.map")),
        "service" => Scene::parse(include_str!("service.map")),
        "-" => {
            let mut map = String::new();
            std::io::stdin().take(65537).read_to_string(&mut map)?;
            if map.len() > 65536 {
                return Err("map exceeds 64 KiB".into());
            }
            Scene::parse(&map)
        }
        _ => {
            let (_, map) = tour::LOCATIONS
                .iter()
                .find(|(key, _)| *key == name)
                .ok_or_else(|| {
                    format!("unknown location {name}, use demo for the five-location tour")
                })?;
            Scene::parse(map)
        }
    }
}

/// Run the requested developer tool, for example the offline replay check.
pub(crate) fn run() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let mode = args.next();
    match mode.as_deref() {
        Some("deck") => play::atlas::deck(
            args.next().ok_or("missing stage")?.parse()?,
            args.next().ok_or("missing floor")?.parse()?,
            &mut std::io::stdout().lock(),
        ),
        Some("atlas") => play::atlas::write(
            args.next().ok_or("missing mission")?.parse()?,
            args.next().map_or(Ok(0), |s| s.parse())?,
            &mut std::io::stdout().lock(),
        ),
        Some("city-explain") => play::capture::explain(
            args.next().ok_or("missing stage")?.parse()?,
            args.next().ok_or("missing seed")?.parse()?,
            std::io::stdin().lock(),
            &mut std::io::stdout().lock(),
        ),
        Some(name @ ("city-film" | "city-check")) => play::capture::city(
            args.next().ok_or("missing stage")?.parse()?,
            args.next().ok_or("missing seed")?.parse()?,
            std::io::stdin().lock(),
            (name == "city-film")
                .then_some(&mut std::io::stdout().lock() as &mut dyn std::io::Write),
        ),
        Some("stage-film") => play::capture::stage(&mut std::io::stdout().lock()),
        Some(name @ ("inference-film" | "trace")) => {
            play::capture::inference(&mut std::io::stdout().lock(), name == "inference-film")
        }
        Some("trial-series") if args.len() == 1 => play::trials::series(
            &args.next().ok_or("missing split")?,
            &mut std::io::stdout().lock(),
        ),
        Some(
            cmd @ ("trial-set" | "trial-log" | "trial-opener" | "trial-tree" | "trial-prefix"
            | "trial-contact"),
        ) => play::trials::run(cmd, args, &mut std::io::stdout().lock()),
        Some("audit") => play::matches::audit(args.next().map_or(Ok(9), |v| v.parse())?),
        Some("review") => {
            let id = args.next().ok_or("missing mission")?.parse()?;
            let seed = args.next().ok_or("missing seed")?.parse()?;
            let decision = args.next().ok_or("missing decision")?.parse()?;
            let path = args.next().ok_or("missing output path")?;
            play::matches::review(id, seed, decision)?
                .draw(0)?
                .save(path)?;
            Ok(())
        }
        Some("replay-check") => play::verify_demo(),
        Some("self-play") => play::matches::report(
            args.next().map_or(Ok(1), |v| v.parse())?,
            args.next().map_or(Ok(0), |v| v.parse())?,
        ),
        name => present(name, args),
    }
}

/// Run an interactive viewer or export a requested frame.
fn present(command: Option<&str>, mut args: impl ExactSizeIterator<Item = String>) -> Result<()> {
    let mut scene = match command {
        Some(mode @ ("play" | "city" | "voxels")) => {
            let id = args.next().map_or(Ok(1), |v| v.parse())?;
            let seed = args.next().map_or(Ok(0), |v| v.parse())?;
            if mode == "voxels" {
                return play::export(id, seed);
            }
            let start = if mode == "city" {
                play::Game::city
            } else {
                play::Game::start
            };
            Presentation::Game(Box::new(start(id, seed, args.len() == 0)?))
        }
        Some("trial-play") => Presentation::Game(Box::new(play::trials::viewer(&mut args)?)),
        Some("trial-resume") => Presentation::Game(Box::new(play::trials::resume(&mut args)?)),
        Some("frames") => {
            let name = args.next().ok_or("frames needs a district name")?;
            return stream::shot(&layout(&name)?, &mut std::io::stdout().lock());
        }
        Some("sheet") => {
            let path = args.next().ok_or("sheet needs an output PNG path")?;
            tour::Tour::load()?.sheet()?.save(path)?;
            return Ok(());
        }
        Some("demo") => Presentation::Demo(tour::Tour::load()?),
        name => Presentation::Single(layout(name.unwrap_or("tenement"))?),
    };
    if let Some(path) = args.next() {
        let tick = args.next().map_or(Ok(0), |value| value.parse())?;
        scene.draw(tick, false)?.save(path)?;
        return Ok(());
    }
    window::show(scene)
}
