//! Use a real software mixer and a held device, without opening speakers.

use std::{
    sync::mpsc::{SyncSender, sync_channel},
    time::{Duration, Instant},
};

use rodio::mixer::{MixerSource, mixer};
use rstest::rstest;

use super::{Audio, Output, Sound, Status};

const LIMIT: Duration = Duration::from_secs(3);

/// Observe device teardown even if the session ended during startup.
struct Device(SyncSender<()>);

impl Drop for Device {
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
    let (reference, expected) = stereo();
    let _guard = rodio::play(
        &reference,
        std::io::Cursor::new(include_bytes!("../sounds/guard.mp3")),
    )
    .expect("raw guard recording");
    let actual: Vec<_> = samples.take(12_000).map(f32::to_bits).collect();
    assert_eq!(actual.len(), 12_000, "must hear the new line");
    assert!(
        actual
            .into_iter()
            .eq(expected.take(12_000).map(f32::to_bits)),
        "the reply must contain only the second recording"
    );
}
