//! Animated Ghost Nyan environment viewer and deterministic PNG exporter.

mod catalogue;
mod district;
mod scene;

use std::{
    error::Error,
    io::Read,
    sync::Arc,
    time::{Duration, Instant},
};

use pixels::{Pixels, SurfaceTexture};
use scene::Scene;
use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::{ElementState, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{Key, NamedKey},
    window::{Window, WindowId},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

struct Viewer {
    scene: Scene,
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
        let attrs = Window::default_attributes()
            .with_title("Ghost Nyan  /  No Hot Water")
            .with_inner_size(PhysicalSize::new(width.min(1080), height.min(608)));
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
        let Some((_, pixels)) = &mut self.display else {
            return Ok(());
        };
        match event {
            WindowEvent::CloseRequested => events.exit(),
            WindowEvent::Resized(size) if size.width > 0 && size.height > 0 => {
                pixels.resize_surface(size.width, size.height)?;
            }
            WindowEvent::RedrawRequested => {
                pixels
                    .frame_mut()
                    .copy_from_slice(self.scene.draw(self.tick).as_raw());
                pixels.render()?;
            }
            WindowEvent::KeyboardInput { event: key, .. }
                if key.state == ElementState::Pressed && !key.repeat =>
            {
                match key.logical_key {
                    Key::Named(NamedKey::Escape) => events.exit(),
                    Key::Named(NamedKey::Space) => self.paused = !self.paused,
                    _ => {}
                }
            }
            _ => {}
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
        _ => Err("expected tenement, yard, infiltration, raid, service or -".into()),
    }
}

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let scene = layout(args.next().as_deref().unwrap_or("tenement"))?;
    if let Some(path) = args.next() {
        let tick = args.next().map_or(Ok(0), |value| value.parse())?;
        scene.draw(tick).save(path)?;
        return Ok(());
    }
    let mut viewer = Viewer {
        scene,
        display: None,
        error: None,
        tick: 0,
        next: Instant::now(),
        paused: false,
    };
    EventLoop::new()?.run_app(&mut viewer)?;
    viewer.error.map_or(Ok(()), Err)
}
