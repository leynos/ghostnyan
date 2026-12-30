//! Use a real software mixer and a held device, without opening speakers.

use std::{
    sync::mpsc::{SyncSender, sync_channel},
    time::{Duration, Instant},
};

use proptest::prelude::*;
use rodio::mixer::{MixerSource, mixer};
use rstest::rstest;

use super::{Audio, Output, Sound, Status};

const LIMIT: Duration = Duration::from_secs(3);

/// Observe device teardown even if the session ended during startup.
struct Device(SyncSender<()>);

impl Drop for Device {
    fn drop(&mut self) { let _observed = self.0.try_send(()); }
}

/// Signal after the worker has published a terminal device error.
struct OpenFailure(SyncSender<()>);

impl std::fmt::Display for OpenFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("test device unavailable")
    }
}

impl std::fmt::Debug for OpenFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("OpenFailure")
    }
}

impl std::error::Error for OpenFailure {}

impl Drop for OpenFailure {
    fn drop(&mut self) { let _observed = self.0.try_send(()); }
}

#[rstest]
fn leaving_during_startup_releases_the_late_device() {
    let (entered, starting) = sync_channel(1);
    let (release, gate) = sync_channel(1);
    let (closed, done) = sync_channel(1);
    let output = Output::start(move || {
        entered.send(())?;
        gate.recv_timeout(LIMIT)?;
        let (mixer, _) = stereo();
        Ok((mixer, Device(closed)))
    });
    starting.recv_timeout(LIMIT).expect("device open began");
    assert!(output.waiting(), "the worker must still be inside open");
    let mut game = Audio::new(output.clone());
    game.score(true);
    game.play(cue("ready")).expect("radio cue");
    game.update(Instant::now()).expect("first frame");
    assert_eq!(
        game.status(),
        Status::Starting,
        "the indicator must distinguish waiting for a device from mute"
    );
    drop(game);
    drop(output);
    release
        .send(())
        .expect("the window must return before setup");
    done.recv_timeout(LIMIT)
        .expect("release late device off the window thread");
}

fn stereo() -> (rodio::mixer::Mixer, MixerSource) {
    mixer(
        2.try_into().expect("stereo"),
        48_000.try_into().expect("master rate"),
    )
}

fn cue(name: &str) -> Sound { Sound::named(name).expect("known recording") }

/// The device clocks both stereo channels even when an idle mixer yields None.
fn audible(samples: &mut MixerSource) -> bool {
    // Half a second of stereo covers the complete 400 ms score fade.
    (0..48_000)
        .filter_map(|_| samples.next())
        .any(|s| s.abs() > 0.002)
}

#[rstest]
#[case::fresh("ready", 299, true)]
#[case::boundary("ready", 300, false)]
#[case::stale("ready", 1_000, false)]
#[case::door("open", 0, false)]
#[case::effect("tread", 0, false)]
fn only_recent_speech_can_cross_startup(
    #[case] name: &str,
    #[case] delay_ms: u64,
    #[case] expected: bool,
) {
    let output = Output::pending();
    let mut game = Audio::new(output.clone());
    let now = Instant::now();
    game.play_at(cue(name), now).expect("cue before device");
    let (mixer, mut samples) = stereo();
    output.publish(Some(mixer));
    game.update(now + Duration::from_millis(delay_ms))
        .expect("first audio frame");
    assert_eq!(
        audible(&mut samples),
        expected,
        "cue {name} at {delay_ms} ms"
    );
}

#[rstest]
#[case::mute("mute")]
#[case::pause("pause")]
#[case::disable_voice("voice")]
#[case::leave("leave")]
fn discarded_speech_never_leaks_into_a_later_frame(#[case] action: &str) {
    let output = Output::pending();
    let mut game = Audio::new(output.clone());
    let now = Instant::now();
    game.play_at(cue("ready"), now).expect("initial speech");
    match action {
        "mute" => {
            game.toggle();
            game.toggle();
        }
        "pause" => {
            game.paused(true);
            game.paused(false);
        }
        "voice" => game.silence_voice(),
        _ => game = Audio::new(output.clone()),
    }
    let (mixer, mut samples) = stereo();
    output.publish(Some(mixer));
    game.update(now).expect("audio frame");
    assert!(!audible(&mut samples), "stale speech after {action}");
    game.play(cue("guard")).expect("current radio line");
    assert!(
        audible(&mut samples),
        "new radio lines must work after {action}"
    );
}

#[rstest]
fn failed_device_keeps_the_game_silent() {
    let output = Output::pending();
    let mut game = Audio::new(output.clone());
    game.score(true);
    game.play(cue("ready")).expect("queue voice");
    output.publish(None);
    game.update(Instant::now())
        .expect("failed device still permits a frame");
    game.toggle();
    game.toggle();
    assert_eq!(
        game.status(),
        Status::Off,
        "mute cannot resurrect a failed device"
    );
    assert!(
        !output.waiting(),
        "permanent failure ends the opening attempt"
    );
}

#[test]
fn failed_worker_open_publishes_terminal_silence() {
    let (finished, completion) = sync_channel(1);
    let output = Output::start(move || -> crate::Result<(rodio::mixer::Mixer, ())> {
        Err(Box::new(OpenFailure(finished)))
    });
    let mut game = Audio::new(output.clone());
    game.score(true);
    game.play(cue("ready")).expect("queue voice");
    completion
        .recv_timeout(LIMIT)
        .expect("worker must finish the failed open");
    assert!(!output.waiting(), "failed opener must publish completion");
    assert!(output.channels().is_none(), "failed opener has no channels");
    game.update(Instant::now())
        .expect("failed device still permits a frame");
    assert_eq!(game.status(), Status::Off, "ribbon reports silent output");
}

#[test]
fn terminal_error_after_success_turns_sound_off() {
    let output = Output::pending();
    let mut game = Audio::new(output.clone());
    let (mixer, mut samples) = stereo();
    output.publish(Some(mixer));
    assert_eq!(game.status(), Status::On, "the published device is live");
    game.play(cue("guard")).expect("queue current radio line");
    output.fail();
    assert_eq!(
        game.status(),
        Status::Off,
        "terminal stream errors disable sound"
    );
    game.play(cue("guard"))
        .expect("failed sound stays optional");
    assert!(
        !audible(&mut samples),
        "a recovered poll must not play stale speech"
    );
}

#[test]
fn silent_consumer_stall_turns_indicator_off_until_polling_resumes() {
    let output = Output::pending();
    let game = Audio::new(output.clone());
    let (mixer, mut samples) = stereo();
    output.publish(Some(mixer));
    let _initial_sample = samples.next();
    let now = Instant::now();
    assert_eq!(
        game.status_at(now),
        Status::On,
        "recent mixer poll is healthy"
    );
    let stalled_at = now + Duration::from_secs(2);
    assert_eq!(
        game.status_at(stalled_at),
        Status::Off,
        "a stopped consumer cannot continue reporting connected sound"
    );
    output
        .channels()
        .expect("published channels")
        .freeze_mixer_time(stalled_at);
    assert_eq!(
        game.status_at(stalled_at),
        Status::Off,
        "clock alone cannot recover audio"
    );
    assert_eq!(
        samples.by_ref().take(8).count(),
        8,
        "poll four stereo frames"
    );
    assert_eq!(
        game.status_at(stalled_at),
        Status::On,
        "a later mixer poll restores the indicator after a stall"
    );
    assert_eq!(
        game.status_at(stalled_at + Duration::from_secs(2)),
        Status::Off,
        "another silent stall switches the indicator off again"
    );
}

#[test]
fn deliberate_pause_is_silent_until_resume_starts_its_grace_period() {
    let output = Output::pending();
    let mut game = Audio::new(output.clone());
    let (mixer, mut samples) = stereo();
    output.publish(Some(mixer));
    let _initial_sample = samples.next();
    game.paused(true);
    assert_eq!(
        game.status(),
        Status::Off,
        "a deliberate menu pause is silent"
    );
    game.paused(false);
    assert_eq!(
        game.status(),
        Status::On,
        "resume allows a fresh polling grace period"
    );
}

#[test]
fn held_mixer_keeps_only_one_cue_per_channel() {
    let output = Output::pending();
    let mut game = Audio::new(output.clone());
    let (mixer, mut samples) = stereo();
    output.publish(Some(mixer));
    for _ in 0..256 {
        game.play(cue("tread")).expect("replace footstep");
        game.play(cue("open")).expect("replace door");
        game.play(cue("guard")).expect("replace radio line");
    }
    assert_eq!(
        output.channels().expect("published channels").pending(),
        3,
        "held output retains only one cue in each transient channel"
    );
    game.stop_effects();
    game.silence_voice();
    assert!(!audible(&mut samples), "cancelled cues cannot start late");
    game.play(cue("guard")).expect("fresh radio line");
    assert!(
        audible(&mut samples),
        "new cues work after held output resumes"
    );
}

#[test]
fn stale_post_open_cue_cannot_start_after_a_stall() {
    let output = Output::pending();
    let mut game = Audio::new(output.clone());
    let (mixer, mut samples) = stereo();
    output.publish(Some(mixer));
    game.play_at(
        cue("tread"),
        Instant::now()
            .checked_sub(Duration::from_secs(1))
            .expect("clock has one second of history"),
    )
    .expect("queue stale footstep");
    assert!(
        !audible(&mut samples),
        "expired post-open footstep stays silent"
    );
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn pending_speech_respects_expiry_and_cancellation(
        delay_ms in 0_u64..=600,
        action in 0_u8..=4,
    ) {
        let output = Output::pending();
        let mut game = Audio::new(output.clone());
        let now = Instant::now();
        game.play_at(cue("ready"), now).expect("queue speech");
        match action {
            1 => { game.toggle(); game.toggle(); }
            2 => { game.paused(true); game.paused(false); }
            3 => game.silence_voice(),
            4 => game = Audio::new(output.clone()),
            _ => {}
        }
        let (mixer, mut samples) = stereo();
        output.publish(Some(mixer));
        game.update(now + Duration::from_millis(delay_ms))
            .expect("first audio frame");
        let expected = action == 0 && delay_ms < 300;
        prop_assert_eq!(audible(&mut samples), expected);
    }
}

#[rstest]
fn music_waits_for_a_live_session_and_respects_a_late_change() {
    let output = Output::pending();
    let mut game = Audio::new(output.clone());
    game.score(true);
    game.paused(true);
    let (mixer, mut samples) = stereo();
    output.publish(Some(mixer));
    game.update(Instant::now()).expect("connect during pause");
    assert!(!audible(&mut samples), "no score should leak into the menu");
    game.score(false);
    game.paused(false);
    game.update(Instant::now()).expect("resume without music");
    assert!(!audible(&mut samples), "use the most recent choice");
    game.score(true);
    game.update(Instant::now()).expect("live score");
    assert!(
        audible(&mut samples),
        "a late device must still play the score"
    );
}

#[rstest]
fn a_new_reply_replaces_the_pending_line() {
    let output = Output::pending();
    let mut game = Audio::new(output.clone());
    let (mixer, samples) = stereo();
    let now = Instant::now();
    game.play_at(cue("ready"), now).expect("first line");
    game.play_at(cue("guard"), now).expect("second line");
    output.publish(Some(mixer));
    game.update(now).expect("attach current reply");
    let reference = Output::pending();
    let mut current = Audio::new(reference.clone());
    let (reference_mixer, expected_samples) = stereo();
    reference.publish(Some(reference_mixer));
    current.play(cue("guard")).expect("current guard recording");
    let actual: Vec<_> = samples.take(12_000).map(f32::to_bits).collect();
    assert_eq!(actual.len(), 12_000, "must hear the new line");
    let expected: Vec<_> = expected_samples.take(12_000).map(f32::to_bits).collect();
    assert_eq!(
        actual, expected,
        "the reply must contain only the second recording"
    );
}
