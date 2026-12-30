//! Shared pixels window for the campaign, tactical viewer and scene workshop.

mod mouse;
#[cfg(target_os = "linux")]
mod wayland;
#[cfg(target_os = "linux")]
mod x11;

use std::{
    error::Error,
    sync::Arc,
    time::{Duration, Instant},
};

use pixels::{Pixels, SurfaceTexture};
use winit::{
    application::ApplicationHandler,
    dpi::{PhysicalPosition, PhysicalSize},
    event::{ElementState, MouseButton, WindowEvent},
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
    fn point(&mut self, point: Option<(i32, i32)>) -> Result<()> {
        match self {
            Self::Campaign(c) => c.pointer(point)?,
            Self::Game(g) => g.point(point),
            _ => (),
        }
        Ok(())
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
        self.draw_at(tick, paused, play::logical_time(tick))
    }

    /// Use wall time for interactive marker travel without changing the film clock.
    fn draw_at(
        &mut self,
        tick: usize,
        paused: bool,
        elapsed: Duration,
    ) -> Result<image::RgbaImage> {
        match self {
            Self::Single(scene) => Ok(scene.draw(tick)),
            Self::Game(g) => {
                g.prepare_at(tick, elapsed)?;
                g.draw(tick)
            }
            Self::Campaign(c) => c.draw(tick),
            Self::Demo(tour) => tour.draw(tick, paused),
        }
    }

    /// Advance campaign commands on the window clock, not on repaint requests.
    fn tick(&mut self, tick: usize, elapsed: Duration) -> Result<()> {
        if let Self::Campaign(campaign) = self {
            campaign.tick_at(tick, elapsed)?;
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
    #[cfg(target_os = "linux")]
    release: x11::WheelRelease,
    pointer: Option<(i32, i32)>,
    display: Option<(Arc<Window>, Pixels<'static>)>,
    error: Option<Box<dyn Error>>,
    tick: usize,
    next: Instant,
    started: Instant,
    paused: bool,
}

enum InputOutcome {
    Ignored,
    Redraw,
    Exit,
}

/// Convert a scaled window position to the game's native image pixels.
fn pointer_position(pixels: &Pixels<'_>, position: PhysicalPosition<f64>) -> Option<(i32, i32)> {
    pixels
        .window_pos_to_pixel(position.cast::<f32>().into())
        .ok()
        .and_then(|(x, y)| Some((i32::try_from(x).ok()?, i32::try_from(y).ok()?)))
}

impl Viewer {
    /// Create the GPU surface after the event loop becomes active.
    fn open(&mut self, events: &ActiveEventLoop) -> Result<()> {
        self.scene.tick(self.tick, self.started.elapsed())?;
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
        #[cfg(target_os = "linux")]
        if self.release.duplicates(event) {
            return Ok(());
        }
        let Some((window, pixels)) = &mut self.display else {
            return Ok(());
        };
        match event {
            WindowEvent::CloseRequested => events.exit(),
            WindowEvent::Resized(size) if size.width > 0 && size.height > 0 => {
                pixels.resize_surface(size.width, size.height)?;
                self.pointer = None;
                self.scene.point(None)?;
                window.request_redraw();
            }
            WindowEvent::RedrawRequested => {
                let image = self
                    .scene
                    .draw_at(self.tick, self.paused, self.started.elapsed())?;
                pixels.frame_mut().copy_from_slice(image.as_raw());
                pixels.render()?;
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.pointer = pointer_position(pixels, *position);
                self.scene.point(self.pointer)?;
                window.request_redraw();
            }
            WindowEvent::CursorLeft { .. }
            | WindowEvent::Focused(false)
            | WindowEvent::Resized(_) => {
                self.pointer = None;
                self.scene.point(None)?;
                window.request_redraw();
            }
            WindowEvent::MouseWheel { delta, phase, .. } => {
                self.scene.scroll(delta, *phase)?;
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
                scene.gestures(*button, *state, pointer)?;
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
    #[cfg(target_os = "linux")]
    fn device_event(
        &mut self,
        events: &ActiveEventLoop,
        id: winit::event::DeviceId,
        event: winit::event::DeviceEvent,
    ) {
        use winit::platform::x11::ActiveEventLoopExtX11;

        if events.is_x11() {
            self.release.observe(id, &event);
        }
    }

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
            if let Err(error) = self.scene.tick(self.tick, self.started.elapsed()) {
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
        #[cfg(target_os = "linux")]
        release: x11::WheelRelease::default(),
        pointer: None,
        display: None,
        error: None,
        tick: 0,
        next: Instant::now(),
        started: Instant::now(),
        paused: false,
    };
    let mut desktop = EventLoop::builder();
    #[cfg(target_os = "linux")]
    select_backend(
        &mut desktop,
        |key| mockable::Env::string(&mockable::DefaultEnv, key),
        wayland::standard_wslg_socket,
    );
    desktop.build()?.run_app(&mut viewer)?;
    viewer.error.map_or(Ok(()), Err)
}

#[cfg(test)]
mod mouse_tests;

/// Apply the socket policy to the builder that will own the window.
#[cfg(target_os = "linux")]
fn select_backend(
    desktop: &mut winit::event_loop::EventLoopBuilder<()>,
    read: impl Fn(&str) -> Option<String>,
    is_standard: impl Fn(&std::path::Path) -> bool,
) {
    use winit::platform::x11::EventLoopBuilderExtX11;

    if wayland::wslg_prefers_x11(read, is_standard) {
        desktop.with_x11();
    }
}

#[cfg(all(test, target_os = "linux"))]
#[test]
#[ignore = "requires the private X server from make test-campaign-window"]
fn forced_x11_builds_with_an_unreachable_wayland_display() {
    use winit::platform::x11::{EventLoopBuilderExtX11, EventLoopExtX11};

    let mut desktop = EventLoop::builder();
    desktop.with_any_thread(true);
    select_backend(
        &mut desktop,
        |key| match key {
            "DISPLAY" | "WSL_DISTRO_NAME" => Some("fixture".into()),
            "WAYLAND_DISPLAY" => Some("/nonexistent/wayland-0".into()),
            _ => None,
        },
        |socket| socket == std::path::Path::new("/nonexistent/wayland-0"),
    );
    let events = desktop.build().expect("connect to private X server");
    assert!(events.is_x11(), "the selected backend must actually be X11");
}
