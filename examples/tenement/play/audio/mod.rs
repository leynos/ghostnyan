//! One optional device and bounded voice, door and effect channels.

mod output;
#[cfg(test)]
mod tests;

use std::{
    io::Cursor,
    time::{Duration, Instant},
};

pub(super) use output::Output;
use rodio::{Decoder, Player, Source};

const SCORE: &[u8] = include_bytes!("../sounds/rent-strike.mp3");
const MAX_RADIO_DELAY: Duration = Duration::from_millis(300);

/// The ribbon distinguishes a pending connection from a deliberate mute.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Status {
    Starting,
    On,
    Off,
}

/// Each spoken sample owns its transcript and reading time in 30 Hz ticks.
#[derive(Clone, Copy)]
pub(super) enum Sound {
    Voice(&'static [u8], &'static str, u8),
    Door(&'static [u8]),
    Effect(&'static [u8]),
}

impl Sound {
    /// Look up one authored cue, e.g. "guard" supplies the covering-fire reply.
    pub(super) fn named(cue: &str) -> Option<Self> {
        Some(match cue {
            "home" => Self::Voice(
                include_bytes!("../../../../tools/preview/media/line7.mp3"),
                "Tell them we're still here.",
                74,
            ),
            "ready" => Self::Voice(
                include_bytes!("../sounds/ready.mp3"),
                "We're in. Find the package and get everyone home.",
                107,
            ),
            "clear" => Self::Voice(
                include_bytes!("../sounds/clear.mp3"),
                "Everybody's out. Good work.",
                75,
            ),
            "pickup" => Self::Voice(
                include_bytes!("../sounds/pickup.mp3"),
                "Package secure. Heading for extraction.",
                85,
            ),
            "lost" => Self::Voice(
                include_bytes!("../sounds/lost.mp3"),
                "We've lost the window. Fall back.",
                80,
            ),
            "guard" => Self::Voice(
                include_bytes!("../sounds/guard.mp3"),
                "Covering your move.",
                58,
            ),
            "boot" => Self::Effect(include_bytes!("../sounds/boot.wav")),
            "heel" => Self::Effect(include_bytes!("../sounds/heel.wav")),
            "open" => Self::Door(include_bytes!("../sounds/open.wav")),
            "close" => Self::Door(include_bytes!("../sounds/close.wav")),
            "tread" => Self::Effect(include_bytes!("../sounds/tread.wav")),
            "riser" => Self::Effect(include_bytes!("../sounds/riser.wav")),
            "rung" => Self::Effect(include_bytes!("../sounds/rung.wav")),
            "shot" => Self::Effect(include_bytes!("../sounds/shot.wav")),
            "metal" => Self::Effect(include_bytes!("../sounds/metal.wav")),
            "select" => Self::Effect(include_bytes!("../sounds/select.wav")),
            _ => return None,
        })
    }
}

/// A disabled or starting score has no player to pause or tear down.
enum Score {
    Off,
    Requested,
    Playing(Player),
}

/// Each mission owns its channels, including any unplayed radio line.
pub(super) struct Audio {
    output: Output,
    door: Option<Player>,
    effect: Option<Player>,
    voice: Option<Player>,
    pending: Option<(Sound, Instant)>,
    music: Score,
    muted: bool,
    paused: bool,
}

impl Audio {
    /// Start a fresh session on a shared device, for example after a retry.
    pub(super) const fn new(output: Output) -> Self {
        Self {
            output,
            door: None,
            effect: None,
            voice: None,
            pending: None,
            music: Score::Off,
            muted: false,
            paused: false,
        }
    }

    /// Report output availability, e.g. a failed device stays off after M.
    pub(super) fn status(&self) -> Status {
        if self.muted || self.paused {
            Status::Off
        } else if self.output.waiting() {
            Status::Starting
        } else if self.output.mixer().is_some() {
            Status::On
        } else {
            Status::Off
        }
    }

    /// Stop transient cues and keep the score position when toggling M.
    pub(super) fn toggle(&mut self) {
        self.muted = !self.muted;
        self.silence_voice();
        self.stop_effects();
        self.sync_players();
    }

    /// Apply a music preference. Enabling it in a menu waits for a live frame.
    pub(super) fn score(&mut self, enabled: bool) {
        if !enabled {
            self.music = Score::Off;
        } else if matches!(self.music, Score::Off) {
            self.music = Score::Requested;
        }
    }

    /// Stop movement sounds immediately, e.g. when skipping the rest of a walk.
    pub(super) fn stop_effects(&mut self) {
        self.door = None;
        self.effect = None;
    }

    /// Disabling speech also discards a line waiting for its first sample.
    pub(super) fn silence_voice(&mut self) {
        self.voice = None;
        self.pending = None;
    }

    /// Freeze playing cues and cancel unstarted speech on entry to a menu.
    pub(super) fn paused(&mut self, paused: bool) {
        self.paused = paused;
        if paused {
            self.pending = None;
        }
        self.sync_players();
    }

    /// Keep mute and pause independent even across option changes.
    fn sync_players(&self) {
        let music = match &self.music {
            Score::Playing(player) => Some(player),
            _ => None,
        };
        for player in self
            .voice
            .iter()
            .chain(&self.effect)
            .chain(&self.door)
            .chain(music)
        {
            if self.paused || self.muted {
                player.pause();
            } else {
                player.play();
            }
        }
    }

    /// Attach current sounds on the first live frame with a mixer.
    pub(super) fn update(&mut self, now: Instant) -> crate::Result<()> {
        if self.pending.is_some_and(|(_, expires)| now >= expires) {
            self.pending = None;
        }
        if self.paused || self.muted {
            return Ok(());
        }
        let Some(mixer) = self.output.mixer() else {
            return Ok(());
        };
        if matches!(self.music, Score::Requested) {
            let source = Decoder::new_looped(Cursor::new(SCORE))?;
            let player = Player::connect_new(mixer);
            player.set_volume(0.16);
            player.append(source.fade_in(Duration::from_millis(400)));
            self.music = Score::Playing(player);
        }
        if let Some((cue, _)) = self.pending.take() {
            self.play_at(cue, now)?;
        }
        Ok(())
    }

    /// Replace only the previous cue of the same class, e.g. a radio reply.
    pub(super) fn play(&mut self, cue: Sound) -> crate::Result<()> {
        self.play_at(cue, Instant::now())
    }

    /// Only radio has a grace period. A late footfall would be out of step.
    fn play_at(&mut self, cue: Sound, now: Instant) -> crate::Result<()> {
        if self.muted || self.paused {
            return Ok(());
        }
        if matches!(cue, Sound::Voice(..)) {
            self.pending = None;
            if self.output.waiting() {
                self.pending = Some((cue, now + MAX_RADIO_DELAY));
                return Ok(());
            }
        }
        let Some(mixer) = self.output.mixer() else {
            return Ok(());
        };
        let (bytes, channel) = match cue {
            Sound::Voice(sample, ..) => (sample, &mut self.voice),
            Sound::Door(sample) => (sample, &mut self.door),
            Sound::Effect(sample) => (sample, &mut self.effect),
        };
        *channel = Some(rodio::play(mixer, Cursor::new(bytes))?);
        Ok(())
    }
}

#[cfg(test)]
mod recordings {
    //! Decode the same dialogue that plays during the mission, without speakers.
    use rodio::{Source, cpal::Sample};

    use super::{Cursor, Decoder, Sound};

    #[rstest::rstest]
    fn campaign_captions_cover_the_recording(
        #[values("home", "ready", "clear", "pickup", "lost", "guard")] cue: &str,
    ) {
        let Some(Sound::Voice(sample, subtitle, ticks)) = Sound::named(cue) else {
            panic!("expected {cue} to be voiced");
        };
        let line = Decoder::new(Cursor::new(sample)).expect("valid radio recording");
        let rate = u64::from(line.sample_rate().get()) * u64::from(line.channels().get());
        let samples = u64::try_from(line.count()).expect("sample count");
        assert!(
            samples > 0 && !subtitle.is_empty(),
            "{cue} needs both an audible line and a transcript"
        );
        assert!(
            samples * 30 <= rate * u64::from(ticks),
            "caption for {cue} must last at least as long as the recording"
        );
    }

    #[test]
    fn door_tails_do_not_compete_with_boot_contacts() {
        let mut heard = std::collections::BTreeSet::new();
        for name in ["open", "close", "boot", "heel", "tread", "riser", "rung"] {
            let cue = Sound::named(name).expect("movement sound");
            let bytes = match cue {
                Sound::Door(sample) if matches!(name, "open" | "close") => sample,
                Sound::Effect(sample) if !matches!(name, "open" | "close") => sample,
                _ => panic!("{name} is in the wrong mixer channel"),
            };
            let samples = Decoder::new(Cursor::new(bytes))
                .expect("decodable effect")
                .map(i16::from_sample)
                .collect::<Vec<_>>();
            assert!(
                samples.iter().any(|s| s.unsigned_abs() > 500),
                "{name} must be audible"
            );
            assert!(heard.insert(samples), "duplicate recording for {name}");
        }
    }

    #[test]
    fn music_returns_to_the_first_sample_after_32_bars() {
        let decoded = Decoder::new_looped(Cursor::new(super::SCORE)).expect("embedded score");
        assert_eq!(
            (decoded.sample_rate().get(), decoded.channels().get()),
            (48_000, 2),
            "mastering format"
        );
        let mut looped = decoded.map(i16::from_sample);
        let first: Vec<_> = looped.by_ref().take(512).collect();
        assert!(
            first.iter().any(|s| s.unsigned_abs() > 100),
            "no silent run-in"
        );
        let count = 4_388_571 * 2;
        let last = looped
            .by_ref()
            .skip(count - first.len() - 2)
            .take(2)
            .collect::<Vec<_>>();
        assert!(
            last.iter().zip(&first).all(|(a, b)| a.abs_diff(*b) < 512),
            "no step at the seam: {last:?}"
        );
        let restart: Vec<_> = looped.take(first.len()).collect();
        assert_eq!(
            first, restart,
            "the same decoder path must honour gapless trimming"
        );
    }
}
