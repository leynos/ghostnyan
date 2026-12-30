//! Developer-only viewer and headless capture commands.

use std::io::{Read, Write};

use crate::{
    Result,
    Scene,
    play,
    reports,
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
    dispatch(&mut args, std::io::stdin(), &mut std::io::stdout().lock())
}

/// Keep command output and clock measurements at the process boundary.
fn dispatch(
    args: &mut impl ExactSizeIterator<Item = String>,
    input: impl Read,
    out: &mut impl Write,
) -> Result<()> {
    let mode = args.next();
    match mode.as_deref() {
        Some("deck") => play::atlas::deck(
            args.next().ok_or("missing stage")?.parse()?,
            args.next().ok_or("missing floor")?.parse()?,
            out,
        ),
        Some("atlas") => play::atlas::write(
            args.next().ok_or("missing mission")?.parse()?,
            args.next().map_or(Ok(0), |s| s.parse())?,
            out,
        ),
        Some("city-explain") => play::capture::explain(
            args.next().ok_or("missing stage")?.parse()?,
            args.next().ok_or("missing seed")?.parse()?,
            input,
            out,
        ),
        Some(name @ ("city-film" | "city-check")) => play::capture::city(
            args.next().ok_or("missing stage")?.parse()?,
            args.next().ok_or("missing seed")?.parse()?,
            input,
            (name == "city-film").then_some(out as &mut dyn std::io::Write),
        ),
        Some("stage-film") => play::capture::stage(out, &mut std::io::stderr().lock()),
        Some(name @ ("inference-film" | "trace")) => {
            play::capture::inference(out, &mut std::io::stderr().lock(), name == "inference-film")
        }
        Some("trial-series") if args.len() == 1 => {
            play::trials::series(&args.next().ok_or("missing split")?, out)
        }
        Some(
            cmd @ ("trial-set" | "trial-log" | "trial-opener" | "trial-tree" | "trial-prefix"
            | "trial-contact"),
        ) => play::trials::run(cmd, args, out, &mut std::io::stderr().lock()),
        Some("audit") => reports::audit(args.next().map_or(Ok(9), |v| v.parse())?, out),
        Some("audit-policy") => {
            let policy = args.next().ok_or("missing squad policy")?.parse()?;
            let cap = args.next().ok_or("missing decision cap")?.parse()?;
            let limit = args.next().map_or(Ok(9), |value| value.parse())?;
            if args.next().is_some() {
                return Err("extra audit-policy argument".into());
            }
            reports::audit_with(limit, policy, cap, out)
        }
        Some("review") => reports::inspect(args, out),
        Some("replay-check") => play::verify_demo(),
        Some("self-play") => reports::report(
            args.next().map_or(Ok(1), |v| v.parse())?,
            args.next().map_or(Ok(0), |v| v.parse())?,
            out,
        ),
        name => present(name, args),
    }
}

#[cfg(test)]
#[path = "cli_tests.rs"]
mod cli_tests;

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
        name => Presentation::Single(Box::new(layout(name.unwrap_or("tenement"))?)),
    };
    if let Some(path) = args.next() {
        let tick = args.next().map_or(Ok(0), |value| value.parse())?;
        scene.draw(tick, false)?.save(path)?;
        return Ok(());
    }
    window::show(scene)
}
