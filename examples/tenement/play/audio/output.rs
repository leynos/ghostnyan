//! Keep one native audio stream on its own thread for the life of the window.
//! A session holds a lease and receives only the device-independent mixer.

use std::{
    convert::Infallible,
    sync::{
        Arc,
        OnceLock,
        atomic::{AtomicBool, Ordering},
        mpsc::{Receiver, SyncSender, sync_channel},
    },
    thread,
};

use rodio::{DeviceSinkBuilder, MixerDeviceSink, mixer::Mixer};

use super::channels::Channels;
use crate::Result;

struct Live {
    channels: Channels,
}

type Published = OnceLock<Option<Live>>;

/// Cloning the output for a new mission shares the outstanding open attempt.
/// For example, a retry while ALSA waits cannot start another device thread.
#[derive(Clone)]
pub(in crate::play) struct Output {
    ready: Arc<Published>,
    healthy: Arc<AtomicBool>,
    _lease: SyncSender<Infallible>,
}

/// Open the chosen device only. A second host probe can start another
/// authentication handshake while the first one is still waiting.
fn native(healthy: Arc<AtomicBool>, ready: Arc<Published>) -> Result<(Mixer, MixerDeviceSink)> {
    let mut stream = DeviceSinkBuilder::from_default_device()?
        .with_error_callback(move |error| {
            mark_failed(&ready, &healthy, &error);
        })
        .open_sink_or_fallback()?;
    stream.log_on_drop(false);
    Ok((stream.mixer().clone(), stream))
}

/// Keep device errors observable without terminating a mission.
fn mark_failed(ready: &Published, healthy: &AtomicBool, error: &dyn std::fmt::Display) {
    healthy.store(false, Ordering::Release);
    if let Some(Some(live)) = ready.get() {
        live.channels.disable(std::time::Instant::now());
    }
    tracing::warn!(target: "ghostnyan::audio", state = "unavailable", error = %error, "audio output");
}

fn failed(ready: &Published, healthy: &AtomicBool, error: &dyn std::fmt::Display) {
    mark_failed(ready, healthy, error);
    let _published = ready.set(None);
}

/// The native object never crosses a thread boundary, even during teardown.
fn serve<D>(
    ready: &Arc<Published>,
    healthy: &Arc<AtomicBool>,
    released: &Receiver<Infallible>,
    open: impl FnOnce(Arc<AtomicBool>, Arc<Published>) -> Result<(Mixer, D)>,
) {
    tracing::info!(target: "ghostnyan::audio", state = "opening", "audio output");
    match open(Arc::clone(healthy), Arc::clone(ready)) {
        Ok((mixer, device)) => publish(ready, released, &mixer, device),
        Err(error) => failed(ready, healthy, &error),
    }
}

/// Publish the mixer before waiting for the final session to release it.
fn publish<D>(ready: &Published, released: &Receiver<Infallible>, mixer: &Mixer, device: D) {
    let channels = Channels::new(mixer);
    let _published = ready.set(Some(Live { channels }));
    tracing::info!(target: "ghostnyan::audio", state = "ready", "audio output");
    let _last_lease_dropped = released.recv();
    drop(device);
}

impl Output {
    /// Begin opening once, for example on the first deployment in a campaign.
    pub(in crate::play) fn open() -> Self { Self::start_with(native) }

    /// Create a cancellation channel that can only signal disconnection.
    fn pair() -> (Self, Receiver<Infallible>) {
        let (lease, released) = sync_channel(0);
        let output = Self {
            ready: Arc::default(),
            healthy: Arc::new(AtomicBool::new(true)),
            _lease: lease,
        };
        (output, released)
    }

    /// Run the supplied opener off the window thread, e.g. a held test device.
    #[cfg(test)]
    pub(super) fn start<D>(open: impl FnOnce() -> Result<(Mixer, D)> + Send + 'static) -> Self {
        Self::start_with(move |_, _| open())
    }

    fn start_with<D>(
        open: impl FnOnce(Arc<AtomicBool>, Arc<Published>) -> Result<(Mixer, D)> + Send + 'static,
    ) -> Self {
        let (output, released) = Self::pair();
        let ready = Arc::clone(&output.ready);
        let healthy = Arc::clone(&output.healthy);
        if let Err(error) = thread::Builder::new()
            .name("ghostnyan-audio".into())
            .spawn(move || serve(&ready, &healthy, &released, open))
        {
            failed(&output.ready, &output.healthy, &error);
        }
        output
    }

    /// A delayed result can still accept a short-lived radio line.
    pub(super) fn waiting(&self) -> bool { self.ready.get().is_none() }

    /// Read without waiting, e.g. a stalled device yields a silent frame.
    pub(super) fn channels(&self) -> Option<&Channels> {
        if !self.healthy.load(Ordering::Acquire) {
            return None;
        }
        Some(&self.ready.get()?.as_ref()?.channels)
    }

    pub(super) fn clear(&self) {
        if let Some(Some(live)) = self.ready.get() {
            live.channels.clear(std::time::Instant::now());
        }
    }

    /// Hold the device until a campaign test publishes a result.
    #[cfg(test)]
    pub(in crate::play) fn pending() -> Self { Self::pair().0 }

    /// Finish the held test device, e.g. after a restart while opening.
    #[cfg(test)]
    pub(in crate::play) fn publish(&self, result: Option<Mixer>) {
        let published = result.map(|mixer| Live {
            channels: Channels::new(&mixer),
        });
        assert!(
            self.ready.set(published).is_ok(),
            "a device must finish opening only once"
        );
    }

    /// Reproduce a terminal stream callback after a successful open.
    #[cfg(test)]
    pub(in crate::play) fn fail(&self) {
        mark_failed(&self.ready, &self.healthy, &"test stream failure");
    }
}

#[cfg(test)]
mod tests {
    //! Exercise the process subscriber with an actual audio failure event.

    use std::{
        io::Write,
        sync::{Arc, Mutex, PoisonError},
    };

    use super::Output;

    struct Capture(Arc<Mutex<Vec<u8>>>);

    impl Write for Capture {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
    }

    #[test]
    fn audio_failure_reaches_the_application_subscriber() {
        let collected = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&collected);
        let subscriber = crate::diagnostics::subscriber(move || Capture(Arc::clone(&sink)));
        tracing::subscriber::with_default(subscriber, || {
            Output::pending().fail();
            tracing::warn!(target: "foreign_dependency", "excluded dependency event");
        });
        let guard = collected.lock().unwrap_or_else(PoisonError::into_inner);
        let text = String::from_utf8_lossy(&guard);
        assert!(
            text.contains("state=\"unavailable\""),
            "audio failure state reaches stderr path: {text}"
        );
        assert!(
            text.contains("test stream failure"),
            "audio failure context reaches stderr path: {text}"
        );
        assert!(
            !text.contains("excluded dependency event"),
            "dependency events remain filtered: {text}"
        );
    }
}
