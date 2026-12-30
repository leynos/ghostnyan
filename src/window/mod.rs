//! Shared pixels window for the campaign, tactical viewer and scene workshop.

#[cfg(target_os = "linux")]
use std::path::{Path, PathBuf};
use std::{
    error::Error,
    sync::Arc,
    time::{Duration, Instant},
};

use pixels::{Pixels, SurfaceTexture};
use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{Key, NamedKey},
    window::{Window, WindowId},
};

use crate::{Result, Scene, play, play::campaign::Campaign, tour};

pub(crate) enum Presentation {
    Single(Box<Scene>),
    Demo(tour::Tour),
    Game(Box<play::Game>),
    Campaign(Box<Campaign>),
}

impl Presentation {
    /// Convert surface coordinates once, accounting for letterboxing at any aspect.
    fn point(&mut self, point: Option<(i32, i32)>) {
        match self {
            Self::Campaign(c) => c.pointer(point),
            Self::Game(g) => g.point(point),
            _ => (),
        }
    }

    fn click(&mut self, point: (i32, i32), paused: &mut bool) -> Result<bool> {
        match self {
            Self::Campaign(c) => return c.click(point),
            Self::Game(g) => g.click()?,
            Self::Demo(tour) => {
                let pointer = winit::dpi::PhysicalPosition::<i32>::from(point).cast();
                if let Some(action) = tour::hit(pointer, PhysicalSize::from(tour::CANVAS)) {
                    tour.apply(action, paused);
                }
            }
            Self::Single(_) => (),
        }
        Ok(false)
    }

    /// Route battlefield gestures only to a live map.
    fn gestures(&mut self, button: MouseButton, state: ElementState, at: Option<(i32, i32)>) {
        let live = match self {
            Self::Game(game) => Some(game.as_mut()),
            Self::Campaign(app) => app.live_mut(),
            _ => None,
        };
        let Some(game) = live else {
            return;
        };
        match (button, state) {
            (MouseButton::Middle, ElementState::Pressed) => game.middle(at),
            (MouseButton::Middle, ElementState::Released) => game.middle(None),
            (MouseButton::Right, ElementState::Pressed) if matches!(at, Some((_, 76..748))) => {
                game.right_click();
            }
            _ => (),
        }
    }

    /// Read vertical wheel travel once, ignoring sideways trackpad gestures.
    fn wheel(&mut self, delta: &MouseScrollDelta) {
        let vertical = match delta {
            MouseScrollDelta::LineDelta(_, v) => v.partial_cmp(&0.0),
            MouseScrollDelta::PixelDelta(p) => p.y.partial_cmp(&0.0),
        };
        if let Self::Campaign(app) = self
            && let Some(direction) = vertical.filter(|order| !order.is_eq())
        {
            app.scroll(direction.is_lt());
        }
    }

    /// Keep the workshop shortcuts outside the campaign input path.
    fn keyboard(&mut self, key: &Key, paused: &mut bool) -> Result<bool> {
        match (self, key) {
            (Self::Campaign(app), _) => return app.key(key),
            (Self::Game(game), _) if game.capturing() => game.key(key)?,
            (_, Key::Named(NamedKey::Escape)) => return Ok(true),
            (Self::Game(game), _) => game.key(key)?,
            (_, Key::Named(NamedKey::Space)) => *paused = !*paused,
            (Self::Demo(tour), _) => {
                if let Some(action) = tour.key(key) {
                    tour.apply(action, paused);
                }
            }
            _ => (),
        }
        Ok(false)
    }

    /// Export the same scene and controls that the window presents.
    pub(crate) fn draw(&mut self, tick: usize, paused: bool) -> Result<image::RgbaImage> {
        match self {
            Self::Single(scene) => Ok(scene.draw(tick)),
            Self::Game(g) => {
                g.prepare_frame(tick)?;
                g.draw(tick)
            }
            Self::Campaign(c) => c.draw(tick),
            Self::Demo(tour) => tour.draw(tick, paused),
        }
    }

    /// Advance campaign commands on the window clock, not on repaint requests.
    fn tick(&mut self, tick: usize) -> Result<()> {
        if let Self::Campaign(campaign) = self {
            campaign.tick(tick)?;
        }
        Ok(())
    }

    /// Keep the embedded maps at native scale and reserve a footer in demo mode.
    fn dimensions(&self) -> (u32, u32) {
        match self {
            Self::Single(scene) => scene.dimensions(),
            Self::Game(_) | Self::Campaign(_) => play::CANVAS,
            Self::Demo(_) => tour::CANVAS,
        }
    }

    /// All five districts advance on the same clock.
    const fn interval(&self) -> u64 {
        match self {
            Self::Single(scene) => scene.interval(),
            Self::Demo(_) => 80,
            Self::Game(_) | Self::Campaign(_) => 33,
        }
    }
}

struct Viewer {
    scene: Presentation,
    pointer: Option<(i32, i32)>,
    display: Option<(Arc<Window>, Pixels<'static>)>,
    error: Option<Box<dyn Error>>,
    tick: usize,
    next: Instant,
    paused: bool,
}

enum InputOutcome {
    Ignored,
    Redraw,
    Exit,
}

impl Viewer {
    /// Create the GPU surface after the event loop becomes active.
    fn open(&mut self, events: &ActiveEventLoop) -> Result<()> {
        self.scene.tick(self.tick)?;
        let (width, height) = self.scene.dimensions();
        let (title, initial) = match &self.scene {
            Presentation::Single(_) => (
                "Ghost Nyan",
                PhysicalSize::new(width.min(1080), height.min(608)),
            ),
            Presentation::Campaign(_) => ("Ghost Nyan", PhysicalSize::new(1152, 784)),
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
        window.request_redraw();
        self.display = Some((window, pixels));
        Ok(())
    }

    /// Forward drawable window changes to pixels.
    fn handle(&mut self, events: &ActiveEventLoop, event: &WindowEvent) -> Result<()> {
        let Some((window, pixels)) = &mut self.display else {
            return Ok(());
        };
        match event {
            WindowEvent::CloseRequested => events.exit(),
            WindowEvent::Resized(size) if size.width > 0 && size.height > 0 => {
                pixels.resize_surface(size.width, size.height)?;
                self.pointer = None;
                self.scene.point(None);
                window.request_redraw();
            }
            WindowEvent::RedrawRequested => {
                pixels
                    .frame_mut()
                    .copy_from_slice(self.scene.draw(self.tick, self.paused)?.as_raw());
                pixels.render()?;
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.pointer = pixels
                    .window_pos_to_pixel(position.cast::<f32>().into())
                    .ok()
                    .and_then(|(x, y)| Some((i32::try_from(x).ok()?, i32::try_from(y).ok()?)));
                self.scene.point(self.pointer);
                window.request_redraw();
            }
            WindowEvent::CursorLeft { .. }
            | WindowEvent::Focused(false)
            | WindowEvent::Resized(_) => {
                self.pointer = None;
                self.scene.point(None);
                window.request_redraw();
            }
            WindowEvent::MouseWheel { delta, .. } => {
                self.scene.wheel(delta);
                window.request_redraw();
            }
            _ => match Self::control(&mut self.scene, self.pointer, &mut self.paused, event)? {
                InputOutcome::Ignored => (),
                InputOutcome::Redraw => window.request_redraw(),
                InputOutcome::Exit => {
                    events.exit();
                    window.request_redraw();
                }
            },
        }
        Ok(())
    }

    /// Dispatch orders without making the paint and pointer branches conditional.
    fn control(
        scene: &mut Presentation,
        pointer: Option<(i32, i32)>,
        paused: &mut bool,
        event: &WindowEvent,
    ) -> Result<InputOutcome> {
        match event {
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                if let Some(point) = pointer
                    && scene.click(point, paused)?
                {
                    return Ok(InputOutcome::Exit);
                }
                Ok(InputOutcome::Redraw)
            }
            WindowEvent::MouseInput { state, button, .. } => {
                scene.gestures(*button, *state, pointer);
                Ok(InputOutcome::Redraw)
            }
            WindowEvent::KeyboardInput { event: key, .. }
                if key.state == ElementState::Pressed && !key.repeat =>
            {
                Ok(if scene.keyboard(&key.logical_key, paused)? {
                    InputOutcome::Exit
                } else {
                    InputOutcome::Redraw
                })
            }
            _ => Ok(InputOutcome::Ignored),
        }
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
        if self.paused || matches!(&self.scene,Presentation::Campaign(c) if !c.animating()) {
            events.set_control_flow(ControlFlow::Wait);
            return;
        }
        let now = Instant::now();
        if now >= self.next {
            self.tick = self.tick.wrapping_add(1);
            self.next = now + Duration::from_millis(self.scene.interval());
            if let Err(error) = self.scene.tick(self.tick) {
                self.error = Some(error);
                events.exit();
                return;
            }
            if let Some((window, _)) = &self.display {
                window.request_redraw();
            }
        }
        events.set_control_flow(ControlFlow::WaitUntil(self.next));
    }
}

/// Drive a live presentation, for example the five-location tour.
pub(crate) fn show(scene: Presentation) -> Result<()> {
    let mut viewer = Viewer {
        scene,
        pointer: None,
        display: None,
        error: None,
        tick: 0,
        next: Instant::now(),
        paused: false,
    };
    let mut desktop = EventLoop::builder();
    #[cfg(target_os = "linux")]
    if wslg_prefers_x11(
        |key| mockable::Env::string(&mockable::DefaultEnv, key),
        standard_wslg_socket,
    ) {
        use winit::platform::x11::EventLoopBuilderExtX11;

        desktop.with_x11();
    }
    desktop.build()?.run_app(&mut viewer)?;
    viewer.error.map_or(Ok(()), Err)
}

/// `XWayland` avoids a reported Weston crash with native windows on `WSLg` (#28).
#[cfg(target_os = "linux")]
fn wslg_prefers_x11(
    read: impl Fn(&str) -> Option<String>,
    is_standard_socket: impl Fn(&Path) -> bool,
) -> bool {
    if read("GHOSTNYAN_NATIVE_WAYLAND").as_deref() == Some("1") {
        return false;
    }
    if !has_wslg_x11(&read) {
        return false;
    }
    selected_wayland_socket(&read).is_some_and(|socket| is_standard_socket(&socket))
}

/// Require both `WSLg` and an X server without a deliberately inherited socket.
#[cfg(target_os = "linux")]
fn has_wslg_x11(read: &impl Fn(&str) -> Option<String>) -> bool {
    let present = |key| read(key).is_some_and(|value| !value.is_empty());
    let under_wsl = present("WSL_DISTRO_NAME") || present("WSL_INTEROP");
    if !under_wsl {
        return false;
    }
    if !present("DISPLAY") {
        return false;
    }
    !present("WAYLAND_SOCKET")
}

/// Resolve the selected compositor against the configured runtime directory.
#[cfg(target_os = "linux")]
fn selected_wayland_socket(read: &impl Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let display = read("WAYLAND_DISPLAY").filter(|name| !name.is_empty())?;
    if Path::new(&display).is_absolute() {
        return Some(display.into());
    }
    read("XDG_RUNTIME_DIR")
        .filter(|runtime| !runtime.is_empty())
        .map(|runtime| Path::new(&runtime).join(display))
}

#[cfg(target_os = "linux")]
fn standard_wslg_socket(socket: &Path) -> bool {
    same_socket(socket, Path::new("/mnt/wslg/runtime-dir/wayland-0"))
}

#[cfg(target_os = "linux")]
fn same_socket(socket: &Path, standard: &Path) -> bool {
    let Ok(canonical) = std::fs::canonicalize(standard) else {
        return false;
    };
    std::fs::canonicalize(socket).is_ok_and(|candidate| candidate == canonical)
}
#[cfg(all(test, target_os = "linux"))]
mod tests;
