//! Keep one native audio stream on its own thread for the life of the window.
//! A session holds a lease and receives only the device-independent mixer.

use std::{
    convert::Infallible,
    io::Write,
    sync::{
        Arc,
        OnceLock,
        mpsc::{Receiver, SyncSender, sync_channel},
    },
    thread,
};

use rodio::{DeviceSinkBuilder, MixerDeviceSink, mixer::Mixer};

use crate::Result;

type Published = OnceLock<Option<Mixer>>;

/// Cloning the output for a new mission shares the outstanding open attempt.
/// For example, a retry while ALSA waits cannot start another device thread.
#[derive(Clone)]
pub(in crate::play) struct Output {
    ready: Arc<Published>,
    _lease: SyncSender<Infallible>,
}

/// Open the chosen device only. A second host probe can start another
/// authentication handshake while the first one is still waiting.
fn native() -> Result<(Mixer, MixerDeviceSink)> {
    let mut stream = DeviceSinkBuilder::from_default_device()?.open_sink_or_fallback()?;
    stream.log_on_drop(false);
    Ok((stream.mixer().clone(), stream))
}

/// Keep device errors observable without terminating a mission.
fn failed(ready: &Published, error: &dyn std::fmt::Display) {
    let _published = ready.set(None);
    let _diagnostic = writeln!(std::io::stderr(), "Audio unavailable: {error}");
}

/// The native object never crosses a thread boundary, even during teardown.
fn serve<D>(
    ready: &Published,
    released: &Receiver<Infallible>,
    open: impl FnOnce() -> Result<(Mixer, D)>,
) {
    match open() {
        Ok((mixer, device)) => {
            let _published = ready.set(Some(mixer));
            let _last_lease_dropped = released.recv();
            drop(device);
        }
        Err(error) => failed(ready, &error),
    }
}

impl Output {
    /// Begin opening once, for example on the first deployment in a campaign.
    pub(in crate::play) fn open() -> Self { Self::start(native) }

    /// Create a cancellation channel that can only signal disconnection.
    fn pair() -> (Self, Receiver<Infallible>) {
        let (lease, released) = sync_channel(0);
        let output = Self {
            ready: Arc::default(),
            _lease: lease,
        };
        (output, released)
    }

    /// Run the supplied opener off the window thread, e.g. a held test device.
    pub(super) fn start<D>(open: impl FnOnce() -> Result<(Mixer, D)> + Send + 'static) -> Self {
        let (output, released) = Self::pair();
        let ready = Arc::clone(&output.ready);
        if let Err(error) = thread::Builder::new()
            .name("ghostnyan-audio".into())
            .spawn(move || serve(&ready, &released, open))
        {
            failed(&output.ready, &error);
        }
        output
    }

    /// A delayed result can still accept a short-lived radio line.
    pub(super) fn waiting(&self) -> bool { self.ready.get().is_none() }

    /// Read without waiting, e.g. a stalled device yields a silent frame.
    pub(super) fn mixer(&self) -> Option<&Mixer> { self.ready.get()?.as_ref() }

    /// Hold the device until a campaign test publishes a result.
    #[cfg(test)]
    pub(in crate::play) fn pending() -> Self { Self::pair().0 }

    /// Finish the held test device, e.g. after a restart while opening.
    #[cfg(test)]
    pub(in crate::play) fn publish(&self, result: Option<Mixer>) {
        assert!(
            self.ready.set(result).is_ok(),
            "a device must finish opening only once"
        );
    }
}
