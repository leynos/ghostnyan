//! Exercise workshop mission changes through the game controller and software mixer.

use std::time::Instant;

use rodio::mixer::{MixerSource, mixer};
use rstest::rstest;

use super::super::{
    Game,
    audio::{Audio, Output, Sound, Status},
};

fn stereo() -> (rodio::mixer::Mixer, MixerSource) {
    mixer(
        2.try_into().expect("stereo"),
        48_000.try_into().expect("master rate"),
    )
}

fn audible(samples: &mut MixerSource) -> bool {
    (0..48_000)
        .filter_map(|_| samples.next())
        .any(|sample| sample.abs() > 0.002)
}

#[rstest]
#[case::retry(1, 0, "guard", true)]
#[case::next_seed(1, 1, "guard", false)]
#[case::next_mission(2, 0, "open", true)]
fn mission_change_discards_previous_cues(
    #[case] id: usize,
    #[case] seed: u32,
    #[case] cue: &str,
    #[case] active: bool,
) {
    let mut game = Game::start(1, 0, false).expect("workshop mission");
    let output = Output::pending();
    game.audio = Some(Audio::new(output.clone()));
    let (mixer, mut samples) = stereo();
    let mut pending_mixer = Some(mixer);
    if active {
        output.publish(pending_mixer.take());
    }
    let sound = Sound::named(cue).expect("authored cue");
    game.audio
        .as_mut()
        .expect("sound enabled")
        .play(sound)
        .expect("queue cue");
    if active {
        assert!(audible(&mut samples), "{cue} must be active before restart");
    } else {
        assert_eq!(
            game.audio.as_ref().expect("sound enabled").status(),
            Status::Starting,
            "{cue} must still await device startup"
        );
    }
    game.restart(id, seed).expect("change workshop deployment");
    if !active {
        output.publish(pending_mixer.take());
        game.audio
            .as_mut()
            .expect("sound enabled")
            .update(Instant::now())
            .expect("first ready frame");
    }
    assert!(
        !audible(&mut samples),
        "old {cue} must not enter mission {id}:{seed}"
    );
}
