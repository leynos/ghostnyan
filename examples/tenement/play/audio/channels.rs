//! Four fixed mixer inputs with one replaceable recording per input.

use std::{
    num::{NonZeroU16, NonZeroU32},
    sync::{
        Arc,
        Mutex,
        MutexGuard,
        PoisonError,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

use rodio::{Source, mixer::Mixer, source::UniformSourceIterator};

const STALE_CUE: Duration = Duration::from_millis(300);
const STALLED_OUTPUT: Duration = Duration::from_secs(1);
const HEARTBEAT_INTERVAL: Duration = Duration::from_millis(100);
const CHANNELS: NonZeroU16 = NonZeroU16::MIN.saturating_add(1);
const RATE: NonZeroU32 = NonZeroU32::MIN.saturating_add(47_999);

type Recording = Box<dyn Source + Send>;

struct Heartbeat {
    #[cfg(test)]
    mixer_time: std::sync::OnceLock<Instant>,
    polled: Mutex<Instant>,
}

impl Heartbeat {
    const fn new(now: Instant) -> Self {
        Self {
            #[cfg(test)]
            mixer_time: std::sync::OnceLock::new(),
            polled: Mutex::new(now),
        }
    }

    fn record(&self, now: Instant) {
        *self.polled.lock().unwrap_or_else(PoisonError::into_inner) = now;
    }

    fn responsive(&self, now: Instant) -> bool {
        now.saturating_duration_since(*self.polled.lock().unwrap_or_else(PoisonError::into_inner))
            <= STALLED_OUTPUT
    }
}

struct Cue {
    recording: Recording,
    expires: Option<Instant>,
}

enum Change {
    Clear,
    Play(Cue),
}

impl Change {
    fn new(recording: Option<Recording>, now: Instant, transient: bool) -> Self {
        let expires = transient.then_some(now + STALE_CUE);
        recording.map_or(Self::Clear, |source| {
            Self::Play(Cue {
                recording: source,
                expires,
            })
        })
    }
}

#[derive(Default)]
struct Slot {
    replacement: Mutex<Option<Change>>,
    changed: AtomicBool,
    paused: AtomicBool,
    pause_clock: Mutex<PauseClock>,
    pause_generation: AtomicU64,
}

#[derive(Default)]
struct PauseClock {
    started: Option<Instant>,
    elapsed: Duration,
}

impl Slot {
    fn replace(&self, change: Change, disabled: &AtomicBool) {
        let mut pending = self.lock_replacement();
        if disabled.load(Ordering::Acquire) && matches!(change, Change::Play(_)) {
            return;
        }
        *pending = Some(change);
        self.changed.store(true, Ordering::Release);
    }

    fn lock_replacement(&self) -> MutexGuard<'_, Option<Change>> {
        self.replacement
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn pause_at(&self, paused: bool, now: Instant) {
        let mut clock = self
            .pause_clock
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if paused {
            if clock.started.is_none() {
                clock.started = Some(now);
            }
        } else if let Some(started) = clock.started.take() {
            clock.elapsed += now.saturating_duration_since(started);
            self.pause_generation.fetch_add(1, Ordering::Release);
        }
        self.paused.store(paused, Ordering::Release);
    }

    #[cfg(test)]
    fn pending(&self) -> usize { usize::from(self.lock_replacement().is_some()) }
}

struct Active {
    recording: UniformSourceIterator<Recording>,
    expires: Option<Instant>,
    transient: bool,
    last_sample: Instant,
}

impl Active {
    fn new(cue: Cue, now: Instant) -> Option<Self> {
        if cue.expires.is_some_and(|expires| now >= expires) {
            return None;
        }
        Some(Self {
            recording: UniformSourceIterator::new(cue.recording, CHANNELS, RATE),
            expires: cue.expires,
            transient: cue.expires.is_some(),
            last_sample: now,
        })
    }

    fn is_stale(&self, now: Instant) -> bool {
        self.expires.is_some_and(|expires| now >= expires)
            || self.transient && now.duration_since(self.last_sample) >= STALE_CUE
    }
}

struct SlotSource {
    slot: Arc<Slot>,
    heartbeat: Arc<Heartbeat>,
    last_heartbeat: Instant,
    active: Option<Active>,
    observed_pause_generation: u64,
    observed_pause_elapsed: Duration,
}

impl SlotSource {
    fn new(slot: Arc<Slot>, heartbeat: Arc<Heartbeat>) -> Self {
        Self {
            slot,
            heartbeat,
            last_heartbeat: Instant::now(),
            active: None,
            observed_pause_generation: 0,
            observed_pause_elapsed: Duration::ZERO,
        }
    }

    fn account_resume(&mut self) {
        let generation = self.slot.pause_generation.load(Ordering::Acquire);
        if generation == self.observed_pause_generation {
            return;
        }
        let clock = self
            .slot
            .pause_clock
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let pause = clock.elapsed.saturating_sub(self.observed_pause_elapsed);
        if let Some(active) = self.active.as_mut().filter(|cue| cue.expires.is_none()) {
            active.last_sample += pause;
        }
        self.observed_pause_elapsed = clock.elapsed;
        self.observed_pause_generation = generation;
    }

    fn accept_replacement(&mut self, now: Instant) {
        if !self.slot.changed.swap(false, Ordering::Acquire) {
            return;
        }
        if let Some(change) = self.slot.lock_replacement().take() {
            self.active = match change {
                Change::Clear => None,
                Change::Play(cue) => Active::new(cue, now),
            };
        }
    }

    fn next_at(&mut self, now: Instant) -> f32 {
        if now.saturating_duration_since(self.last_heartbeat) >= HEARTBEAT_INTERVAL {
            self.heartbeat.record(now);
            self.last_heartbeat = now;
        }
        self.accept_replacement(now);
        self.play_at(now)
    }

    fn play_at(&mut self, now: Instant) -> f32 {
        if self.slot.paused.load(Ordering::Acquire) {
            return 0.0;
        }
        // Observe the resume generation after the unpaused Release store.
        self.account_resume();
        let Some(active) = &mut self.active else {
            return 0.0;
        };
        if active.is_stale(now) {
            self.active = None;
            return 0.0;
        }
        active.last_sample = now;
        active.expires = None;
        if let Some(sample) = active.recording.next() {
            sample
        } else {
            self.active = None;
            0.0
        }
    }
}

impl Iterator for SlotSource {
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        #[cfg(test)]
        let now = self
            .heartbeat
            .mixer_time
            .get()
            .copied()
            .unwrap_or_else(Instant::now);
        #[cfg(not(test))]
        let now = Instant::now();
        Some(self.next_at(now))
    }
}

impl Source for SlotSource {
    fn current_span_len(&self) -> Option<usize> { None }

    fn channels(&self) -> NonZeroU16 { CHANNELS }

    fn sample_rate(&self) -> NonZeroU32 { RATE }

    fn total_duration(&self) -> Option<Duration> { None }
}

/// Fixed channels share the native mixer's lifetime across missions.
pub(super) struct Channels {
    heartbeat: Arc<Heartbeat>,
    music: Arc<Slot>,
    voice: Arc<Slot>,
    door: Arc<Slot>,
    effect: Arc<Slot>,
    disabled: AtomicBool,
}

impl Channels {
    /// Register exactly four sources even if the device never polls again.
    pub(super) fn new(mixer: &Mixer) -> Self {
        let slots = Self {
            heartbeat: Arc::new(Heartbeat::new(Instant::now())),
            music: Arc::default(),
            voice: Arc::default(),
            door: Arc::default(),
            effect: Arc::default(),
            disabled: AtomicBool::new(false),
        };
        for slot in [&slots.music, &slots.voice, &slots.door, &slots.effect] {
            mixer.add(SlotSource::new(
                Arc::clone(slot),
                Arc::clone(&slots.heartbeat),
            ));
        }
        slots
    }

    pub(super) fn music(&self, recording: Option<Recording>, now: Instant) {
        self.music
            .replace(Change::new(recording, now, false), &self.disabled);
    }

    pub(super) fn voice(&self, recording: Option<Recording>, now: Instant) {
        self.voice
            .replace(Change::new(recording, now, true), &self.disabled);
    }

    pub(super) fn door(&self, recording: Option<Recording>, now: Instant) {
        self.door
            .replace(Change::new(recording, now, true), &self.disabled);
    }

    pub(super) fn effect(&self, recording: Option<Recording>, now: Instant) {
        self.effect
            .replace(Change::new(recording, now, true), &self.disabled);
    }

    pub(super) fn pause(&self, paused: bool, now: Instant) {
        if !paused {
            self.heartbeat.record(now);
        }
        for slot in [&self.music, &self.voice, &self.door, &self.effect] {
            slot.pause_at(paused, now);
        }
    }

    pub(super) fn responsive(&self, now: Instant) -> bool { self.heartbeat.responsive(now) }

    /// Freeze the registered sources at a later instant without polling them.
    #[cfg(test)]
    pub(super) fn freeze_mixer_time(&self, now: Instant) {
        self.heartbeat
            .mixer_time
            .set(now)
            .expect("set the mixer clock once");
    }

    pub(super) fn clear(&self, now: Instant) {
        self.music(None, now);
        self.voice(None, now);
        self.door(None, now);
        self.effect(None, now);
    }

    pub(super) fn disable(&self, now: Instant) {
        self.disabled.store(true, Ordering::Release);
        self.clear(now);
    }

    #[cfg(test)]
    pub(super) fn pending(&self) -> usize {
        [&self.music, &self.voice, &self.door, &self.effect]
            .into_iter()
            .map(|slot| slot.pending())
            .sum()
    }
}

#[cfg(test)]
#[path = "channels/tests.rs"]
mod tests;
