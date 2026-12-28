//! One optional device and bounded voice and effect channels.

use std::io::Cursor;

use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink};

pub(super) struct Audio {
    device: Option<(OutputStream, OutputStreamHandle)>,
    effect: Option<Sink>,
    voice: Option<Sink>,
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
            voice: None,
        }
    }
    /// Stop both streams when the player mutes playback.
    pub fn toggle(&mut self) {
        self.muted = !self.muted || self.device.is_none();
        self.voice = None;
        self.effect = None;
    }
    /// Replace only the previous cue of the same class, e.g. a radio reply.
    pub fn play(&mut self, cue: &str) -> crate::Result<()> {
        let Some((_, handle)) = &self.device else {
            return Ok(());
        };
        if self.muted || cue.is_empty() {
            return Ok(());
        }
        let bytes: &[u8] = match cue {
            "ready" => include_bytes!("sounds/ready.mp3"),
            "clear" => include_bytes!("sounds/clear.mp3"),
            "pickup" => include_bytes!("sounds/pickup.mp3"),
            "lost" => include_bytes!("sounds/lost.mp3"),
            "guard" => include_bytes!("sounds/guard.mp3"),
            "boot" => include_bytes!("sounds/boot.wav"),
            "heel" => include_bytes!("sounds/heel.wav"),
            "rung" => include_bytes!("sounds/rung.wav"),
            "shot" => include_bytes!("sounds/shot.wav"),
            "metal" => include_bytes!("sounds/metal.wav"),
            _ => include_bytes!("sounds/select.wav"),
        };
        let sink = Sink::try_new(handle)?;
        sink.append(Decoder::new(Cursor::new(bytes))?);
        if matches!(cue, "shot" | "select" | "metal" | "boot" | "heel" | "rung") {
            self.effect = Some(sink);
        } else {
            self.voice = Some(sink);
        }
        Ok(())
    }
}
