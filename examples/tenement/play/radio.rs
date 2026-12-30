//! Keep speech and captions on one clock even with no sound device.

use super::{
    Game,
    audio::{Audio, Sound},
};
use crate::{Result, profile::Options};

#[derive(Clone, Copy)]
pub(super) struct Radio {
    pub options: Options,
    caption: Option<(&'static str, u8)>,
}

impl Radio {
    /// Hold a line across footsteps and shots until the next radio message.
    fn receive(&mut self, cue: Sound) -> bool {
        let Sound::Voice(_, text, ticks) = cue else {
            return true;
        };
        self.caption = self.options.dialogue.subtitles.then_some((text, ticks));
        self.options.dialogue.voice
    }

    /// Retire a line only on a new game tick, e.g. never on a mouse redraw.
    pub(super) fn advance(&mut self) {
        self.caption = self
            .caption
            .and_then(|(line, n)| (n > 1).then(|| (line, n - 1)));
    }
}

impl Game {
    /// Attach the supplied output and queue the opening line at deployment.
    pub(super) fn deploy(&mut self, options: Options, audio: Option<Audio>) -> Result<()> {
        self.audio = audio;
        self.apply(options)?;
        if let Some(device) = &self.audio {
            device.paused(false);
        }
        self.cue("ready")
    }

    /// Apply pause-menu changes, e.g. settle the camera when movement is reduced.
    pub(super) fn apply(&mut self, options: Options) -> Result<()> {
        if let Some(device) = &mut self.audio {
            device.score(options.music)?;
            if !options.dialogue.voice {
                device.silence_voice();
            }
        }
        let caption = if options.dialogue.subtitles {
            self.radio.and_then(|r| r.caption)
        } else {
            None
        };
        self.radio = Some(Radio { options, caption });
        self.feedback.reduced = options.reduced;
        if options.reduced {
            self.skip()?;
        }
        Ok(())
    }

    /// The viewer keeps the original film lighting. The player can suppress it.
    pub(super) fn flashes(&self) -> bool { self.radio.is_none_or(|r| r.options.flashes) }

    /// Read the active radio subtitle, including when no speakers are available.
    pub(super) fn subtitle(&self) -> Option<&'static str> {
        self.radio?.caption.map(|(line, _)| line)
    }

    /// Handle a cue once, for example on the frame where the package changes hands.
    pub(super) fn cue(&mut self, recording: &str) -> Result<()> {
        let name = match recording {
            "clear"
                if self.radio.is_some()
                    && self.battle.living().filter(|(i, _)| *i < 4).count() < 4 =>
            {
                "home"
            }
            _ => recording,
        };
        let Some(cue) = Sound::named(name) else {
            return Ok(());
        };
        let should_play = self.radio.as_mut().is_none_or(|r| r.receive(cue));
        if let Some(device) = self.audio.as_mut().filter(|_| should_play) {
            device.play(cue)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    //! Exercise the four independent speech and subtitle combinations.
    use super::*;

    #[rstest::rstest]
    #[case(true, true)]
    #[case(true, false)]
    #[case(false, true)]
    #[case(false, false)]
    fn campaign_dialogue(#[case] voice: bool, #[case] subtitles: bool) {
        let mut options = Options::default();
        options.dialogue.voice = voice;
        options.dialogue.subtitles = subtitles;
        let mut radio = Radio {
            options,
            caption: None,
        };
        assert_eq!(
            radio.receive(Sound::named("guard").expect("authored cue")),
            voice,
            "route the voice independently"
        );
        assert!(
            radio.receive(Sound::named("boot").expect("authored cue")),
            "disabling speech cannot mute other effects"
        );
        assert_eq!(
            radio.caption.map(|(s, _)| s),
            subtitles.then_some("Covering your move."),
            "retain the line across a sound effect"
        );
        for _ in 0..58 {
            radio.advance();
        }
        assert_eq!(radio.caption, None, "the radio caption must expire");
    }
}
