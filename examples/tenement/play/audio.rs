//! One optional device and bounded voice, door and effect channels.

use std::{io::Cursor, time::Duration};

use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink, Source};

const SCORE: &[u8] = include_bytes!("sounds/rent-strike.mp3");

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
                include_bytes!("../../../tools/preview/media/line7.mp3"),
                "Tell them we're still here.",
                74,
            ),
            "ready" => Self::Voice(
                include_bytes!("sounds/ready.mp3"),
                "We're in. Find the package and get everyone home.",
                107,
            ),
            "clear" => Self::Voice(
                include_bytes!("sounds/clear.mp3"),
                "Everybody's out. Good work.",
                75,
            ),
            "pickup" => Self::Voice(
                include_bytes!("sounds/pickup.mp3"),
                "Package secure. Heading for extraction.",
                85,
            ),
            "lost" => Self::Voice(
                include_bytes!("sounds/lost.mp3"),
                "We've lost the window. Fall back.",
                80,
            ),
            "guard" => Self::Voice(
                include_bytes!("sounds/guard.mp3"),
                "Covering your move.",
                58,
            ),
            "boot" => Self::Effect(include_bytes!("sounds/boot.wav")),
            "heel" => Self::Effect(include_bytes!("sounds/heel.wav")),
            "open" => Self::Door(include_bytes!("sounds/open.wav")),
            "close" => Self::Door(include_bytes!("sounds/close.wav")),
            "tread" => Self::Effect(include_bytes!("sounds/tread.wav")),
            "riser" => Self::Effect(include_bytes!("sounds/riser.wav")),
            "rung" => Self::Effect(include_bytes!("sounds/rung.wav")),
            "shot" => Self::Effect(include_bytes!("sounds/shot.wav")),
            "metal" => Self::Effect(include_bytes!("sounds/metal.wav")),
            "select" => Self::Effect(include_bytes!("sounds/select.wav")),
            _ => return None,
        })
    }
}

pub(super) struct Audio {
    device: Option<(OutputStream, OutputStreamHandle)>,
    door: Option<Sink>,
    effect: Option<Sink>,
    voice: Option<Sink>,
    music: Option<Sink>,
    pub muted: bool,
}

impl Audio {
    /// Keep the game available on machines without audio hardware.
    pub fn open() -> Self {
        let device = OutputStream::try_default().ok();
        Self {
            muted: device.is_none(),
            device,
            effect: None,
            door: None,
            voice: None,
            music: None,
        }
    }
    /// Stop active streams when the player mutes playback.
    pub fn toggle(&mut self) {
        self.muted = !self.muted || self.device.is_none();
        self.voice = None;
        self.stop_effects();
        self.paused(false);
    }

    /// Prepare one quiet loop at deployment or on demand in Options. Start it
    /// paused so enabling the setting in a menu cannot leak a burst of audio.
    pub(super) fn score(&mut self, enabled: bool) -> crate::Result<()> {
        if !enabled {
            self.music = None;
        } else if self.music.is_none()
            && let Some((_, handle)) = &self.device
        {
            let sink = Sink::try_new(handle)?;
            sink.pause();
            sink.set_volume(0.16);
            let looped = Decoder::new_looped(Cursor::new(SCORE))?;
            sink.append(looped.fade_in(Duration::from_millis(400)));
            self.music = Some(sink);
        }
        Ok(())
    }
    /// Stop movement sounds immediately, e.g. when skipping the rest of a walk.
    pub(super) fn stop_effects(&mut self) {
        self.door = None;
        self.effect = None;
    }
    /// Silence a radio line without cutting off a footfall.
    pub(super) fn silence_voice(&mut self) { self.voice = None; }

    /// Freeze the active cues while the player's menu is open.
    pub(super) fn paused(&self, paused: bool) {
        for sink in self
            .voice
            .iter()
            .chain(&self.effect)
            .chain(&self.door)
            .chain(&self.music)
        {
            if paused || self.muted {
                sink.pause();
            } else {
                sink.play();
            }
        }
    }

    /// Replace only the previous cue of the same class, e.g. a radio reply.
    pub fn play(&mut self, cue: Sound) -> crate::Result<()> {
        let Some((_, handle)) = &self.device else {
            return Ok(());
        };
        if self.muted {
            return Ok(());
        }
        let (bytes, channel) = match cue {
            Sound::Voice(sample, ..) => (sample, &mut self.voice),
            Sound::Door(sample) => (sample, &mut self.door),
            Sound::Effect(sample) => (sample, &mut self.effect),
        };
        let sink = Sink::try_new(handle)?;
        sink.append(Decoder::new(Cursor::new(bytes))?);
        *channel = Some(sink);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    //! Decode the same dialogue that plays during the mission, without speakers.
    use rodio::Source;

    use super::{Cursor, Decoder, Sound};

    #[rstest::rstest]
    fn campaign_captions_cover_the_recording(
        #[values("home", "ready", "clear", "pickup", "lost", "guard")] cue: &str,
    ) {
        let Some(Sound::Voice(sample, subtitle, ticks)) = Sound::named(cue) else {
            panic!("expected {cue} to be voiced");
        };
        let line = Decoder::new(Cursor::new(sample)).expect("valid radio recording");
        let rate = u64::from(line.sample_rate()) * u64::from(line.channels());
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
        let mut looped = Decoder::new_looped(Cursor::new(super::SCORE)).expect("embedded score");
        assert_eq!(
            (looped.sample_rate(), looped.channels()),
            (48_000, 2),
            "mastering format"
        );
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
