//! Animated Ghost Nyan environment viewer and deterministic PNG exporter.

mod catalogue;
mod district;
mod play;
mod reports;
mod scene;
mod stream;
mod tour;

use std::{
    error::Error,
    io::{Read, Write},
    sync::Arc,
    time::{Duration, Instant},
};

use pixels::{Pixels, SurfaceTexture};
use scene::Scene;
use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::{ElementState, MouseButton, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{Key, NamedKey},
    window::{Window, WindowId},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

enum Presentation {
    Single(Scene),
    Demo(tour::Tour),
    Game(Box<play::Game>),
}

impl Presentation {
    /// Preserve pause and the shared tick when switching scenes.
    fn keyboard(&mut self, key: &Key, events: &ActiveEventLoop, paused: &mut bool) {
        match key {
            Key::Named(NamedKey::Escape) => events.exit(),
            Key::Named(NamedKey::Space) => *paused = !*paused,
            other => {
                if let Self::Demo(tour) = self
                    && let Some(action) = tour.key(other)
                {
                    tour.apply(action, paused);
                }
            }
        }
    }

    /// Export the same scene and controls that the window presents.
    fn draw(&mut self, tick: usize, paused: bool) -> Result<image::RgbaImage> {
        match self {
            Self::Single(scene) => Ok(scene.draw(tick)),
            Self::Game(g) => {
                g.prepare_frame(tick)?;
                g.draw(tick)
            }
            Self::Demo(tour) => tour.draw(tick, paused),
        }
    }

    /// Keep the embedded maps at native scale and reserve a footer in demo mode.
    fn dimensions(&self) -> (u32, u32) {
        match self {
            Self::Single(scene) => scene.dimensions(),
            Self::Game(_) => play::CANVAS,
            Self::Demo(_) => tour::CANVAS,
        }
    }

    /// All five districts advance on the same clock.
    const fn interval(&self) -> u64 {
        match self {
            Self::Single(scene) => scene.interval(),
            Self::Demo(_) | Self::Game(_) => 80,
        }
    }
}

struct Viewer {
    scene: Presentation,
    pointer: Option<winit::dpi::PhysicalPosition<u32>>,
    display: Option<(Arc<Window>, Pixels<'static>)>,
    error: Option<Box<dyn Error>>,
    tick: usize,
    next: Instant,
    paused: bool,
}

impl Viewer {
    /// Create the GPU surface after the event loop becomes active.
    fn open(&mut self, events: &ActiveEventLoop) -> Result<()> {
        let (width, height) = self.scene.dimensions();
        let (title, initial) = match &self.scene {
            Presentation::Single(_) => (
                "Ghost Nyan",
                PhysicalSize::new(width.min(1080), height.min(608)),
            ),
            Presentation::Game(_) => (
                "Ghost Nyan  /  Vacant Possession",
                PhysicalSize::new(1152, 784),
            ),
            Presentation::Demo(_) => (
                "Ghost Nyan  /  Locations     ← →  Switch     1–5  Select     Space  Pause",
                PhysicalSize::new(1152, 712),
            ),
        };
        let attrs = Window::default_attributes()
            .with_title(title)
            .with_inner_size(initial);
        let window = Arc::new(events.create_window(attrs)?);
        let size = window.inner_size();
        let surface = SurfaceTexture::new(size.width, size.height, Arc::clone(&window));
        let mut pixels = Pixels::new(width, height, surface)?;
        pixels.set_scaling_mode(pixels::ScalingMode::Fill);
        pixels.resize_surface(size.width, size.height)?;
        self.display = Some((window, pixels));
        Ok(())
    }

    /// Forward drawable window changes to pixels.
    fn handle(&mut self, events: &ActiveEventLoop, event: &WindowEvent) -> Result<()> {
        if self.display.is_none() {
            return Ok(());
        }
        match event {
            WindowEvent::CloseRequested => events.exit(),
            WindowEvent::Resized(size) if size.width > 0 && size.height > 0 => {
                self.resize(*size)?;
            }
            WindowEvent::RedrawRequested => self.redraw()?,
            WindowEvent::CursorMoved { position, .. } => self.move_pointer(*position),
            WindowEvent::CursorLeft { .. } => self.pointer = None,
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => self.left_click()?,
            WindowEvent::KeyboardInput { event: key, .. }
                if key.state == ElementState::Pressed && !key.repeat =>
            {
                self.key_press(&key.logical_key, events)?;
            }
            _ => {}
        }
        Ok(())
    }

    /// Keep the GPU surface aligned with a nonempty window size.
    fn resize(&mut self, size: PhysicalSize<u32>) -> Result<()> {
        if let Some((_, pixels)) = &mut self.display {
            pixels.resize_surface(size.width, size.height)?;
        }
        Ok(())
    }

    /// Present the scene on the current clock tick.
    fn redraw(&mut self) -> Result<()> {
        if let Some((_, pixels)) = &mut self.display {
            pixels
                .frame_mut()
                .copy_from_slice(self.scene.draw(self.tick, self.paused)?.as_raw());
            pixels.render()?;
        }
        Ok(())
    }

    /// Track the pointer using the window's current physical scale.
    fn move_pointer(&mut self, position: winit::dpi::PhysicalPosition<f64>) {
        self.pointer = Some(position.cast());
        if let Some((window, _)) = &self.display
            && let Presentation::Game(game) = &mut self.scene
        {
            game.pointer(position.cast(), window.inner_size());
            window.request_redraw();
        }
    }

    /// Route a left click to the active presentation.
    fn left_click(&mut self) -> Result<()> {
        if let Presentation::Game(game) = &mut self.scene
            && let Some((window, _)) = &self.display
        {
            game.click()?;
            window.request_redraw();
        }
        let hit = match (&self.scene, self.pointer, &self.display) {
            (Presentation::Demo(_), Some(pointer), Some((window, _))) => {
                tour::hit(pointer, window.inner_size())
            }
            _ => None,
        };
        if let (Presentation::Demo(tour), Some(action), Some((window, _))) =
            (&mut self.scene, hit, &self.display)
        {
            tour.apply(action, &mut self.paused);
            window.request_redraw();
        }
        Ok(())
    }

    /// Apply game commands directly, retaining Escape for the presentation.
    fn key_press(&mut self, key: &Key, events: &ActiveEventLoop) -> Result<()> {
        if let Presentation::Game(game) = &mut self.scene
            && *key != Key::Named(NamedKey::Escape)
        {
            game.key(key)?;
        } else {
            self.scene.keyboard(key, events, &mut self.paused);
        }
        if let Some((window, _)) = &self.display {
            window.request_redraw();
        }
        Ok(())
    }
}

impl ApplicationHandler for Viewer {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if let Err(error) = self.open(events) {
            self.error = Some(error);
            events.exit();
        }
    }
    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        if let Err(error) = self.handle(events, &event) {
            self.error = Some(error);
            events.exit();
        }
    }
    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        if self.paused {
            events.set_control_flow(ControlFlow::Wait);
            return;
        }
        let now = Instant::now();
        if now >= self.next {
            self.tick = self.tick.wrapping_add(1);
            self.next = now + Duration::from_millis(self.scene.interval());
            if let Some((window, _)) = &self.display {
                window.request_redraw();
            }
        }
        events.set_control_flow(ControlFlow::WaitUntil(self.next));
    }
}

/// Select a bundled layout or read a bounded custom map from standard input.
fn layout(name: &str) -> Result<Scene> {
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

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    dispatch(&mut args, &mut std::io::stdout().lock())
}

/// Keep command output and clock measurements at the process boundary.
fn dispatch(args: &mut impl ExactSizeIterator<Item = String>, out: &mut impl Write) -> Result<()> {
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
        Some("stage-film") => play::capture::stage(out, &mut std::io::stderr().lock()),
        Some(name @ ("inference-film" | "trace")) => {
            play::capture::inference(out, &mut std::io::stderr().lock(), name == "inference-film")
        }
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
        Some("review") => {
            let id = args.next().ok_or("missing mission")?.parse()?;
            let seed = args.next().ok_or("missing seed")?.parse()?;
            let decision = args.next().ok_or("missing decision")?.parse()?;
            let path = args.next().ok_or("missing output path")?;
            let hold = args.next().map_or(Ok(0), |value| value.parse())?;
            let budget = args.next().map_or(Ok(9), |value| value.parse())?;
            let policy = args
                .next()
                .map_or(Ok(play::matches::SquadPolicy::Cover), |value| value.parse())?;
            let decision_cap = args
                .next()
                .map_or(Ok(play::matches::DEFAULT_DECISION_CAP), |value| {
                    value.parse()
                })?;
            if args.next().is_some() {
                return Err("extra review argument".into());
            }
            let (mut game, summary, selected) = play::matches::review(
                (id, seed),
                decision,
                play::matches::AuditOptions {
                    hold,
                    defender_limit: budget,
                    policy,
                    decision_cap,
                },
            )?;
            game.prepare_frame(0)?;
            game.draw(0)?.save(path)?;
            reports::review(&summary, selected.as_ref(), out)
        }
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
mod cli_tests {
    //! Check the headless replay command at the example's dispatch boundary.

    use super::dispatch;

    #[test]
    fn replay_check_exits_successfully() {
        dispatch(
            &mut [String::from("replay-check")].into_iter(),
            &mut Vec::new(),
        )
        .expect("the replay-check command should complete without a display");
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
    let mut viewer = Viewer {
        scene,
        pointer: None,
        display: None,
        error: None,
        tick: 0,
        next: Instant::now(),
        paused: false,
    };
    EventLoop::new()?.run_app(&mut viewer)?;
    viewer.error.map_or(Ok(()), Err)
}
