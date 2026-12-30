//! Check retention while the consumer is deliberately never polled.

use std::sync::atomic::{AtomicUsize, Ordering};

use rodio::mixer::mixer;

use super::*;

struct Tracked(Arc<AtomicUsize>);

impl Drop for Tracked {
    fn drop(&mut self) { self.0.fetch_add(1, Ordering::Relaxed); }
}

impl Iterator for Tracked {
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> { Some(0.25) }
}

impl Source for Tracked {
    fn current_span_len(&self) -> Option<usize> { None }

    fn channels(&self) -> NonZeroU16 { CHANNELS }

    fn sample_rate(&self) -> NonZeroU32 { RATE }

    fn total_duration(&self) -> Option<Duration> { None }
}

#[test]
fn replacing_without_polling_drops_every_superseded_recording() {
    let (mixer, _held_consumer) = mixer(CHANNELS, RATE);
    let channels = Channels::new(&mixer);
    let dropped = Arc::new(AtomicUsize::new(0));
    for _ in 0..1_000 {
        channels.effect(
            Some(Box::new(Tracked(Arc::clone(&dropped)))),
            Instant::now(),
        );
    }
    assert_eq!(channels.pending(), 1, "only the last cue remains queued");
    assert_eq!(
        dropped.load(Ordering::Relaxed),
        999,
        "all replaced recordings must be released before polling"
    );
    channels.effect(None, Instant::now());
    assert_eq!(
        dropped.load(Ordering::Relaxed),
        1_000,
        "cancellation frees the last cue"
    );
}

fn playing_effect() -> (Channels, SlotSource, Instant) {
    let (mixer, _held_consumer) = mixer(CHANNELS, RATE);
    let channels = Channels::new(&mixer);
    let mut source = SlotSource::new(
        Arc::clone(&channels.effect),
        Arc::clone(&channels.heartbeat),
    );
    let start = Instant::now();
    channels.effect(
        Some(Box::new(Tracked(Arc::new(AtomicUsize::new(0))))),
        start,
    );
    assert_eq!(source.next_at(start), 0.25, "cue must begin before pause");
    (channels, source, start)
}

#[rstest::rstest]
#[case::mixer_keeps_polling(true)]
#[case::mixer_stops_polling(false)]
fn active_transient_resumes_after_long_menu_pause(#[case] polls_while_paused: bool) {
    let (channels, mut source, start) = playing_effect();
    channels.pause(true, start + Duration::from_millis(100));
    if polls_while_paused {
        assert_eq!(
            source.next_at(start + Duration::from_secs(1)),
            0.0,
            "paused output must remain silent"
        );
    }
    channels.pause(false, start + Duration::from_secs(2));
    assert_eq!(
        source.next_at(start + Duration::from_millis(2_100)),
        0.25,
        "a two-second menu pause must not consume an active cue"
    );
    assert_eq!(
        source.next_at(start + Duration::from_millis(2_400)),
        0.0,
        "an unpaused 300 ms output stall must still expire a cue"
    );
}

#[test]
fn pause_does_not_revive_a_cue_stale_before_menu_entry() {
    let (channels, mut source, start) = playing_effect();
    channels.pause(true, start + Duration::from_millis(400));
    channels.pause(false, start + Duration::from_secs(2));
    assert_eq!(
        source.next_at(start + Duration::from_secs(2)),
        0.0,
        "the 400 ms stall before pause must still expire the cue"
    );
}

#[test]
fn poll_that_observed_old_generation_rechecks_after_resume() {
    let (channels, mut source, start) = playing_effect();
    channels.pause(true, start + Duration::from_millis(100));
    source.account_resume();
    channels.pause(false, start + Duration::from_secs(2));
    assert_eq!(
        source.play_at(start + Duration::from_secs(2)),
        0.25,
        "a poll spanning resume must use the newly published pause duration"
    );
}
