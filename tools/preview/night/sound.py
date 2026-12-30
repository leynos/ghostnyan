"""Align the game sounds with their visible frames and duck the score under speech."""

from collections.abc import Iterable
from dataclasses import dataclass
from pathlib import Path
from subprocess import run

from .stock import FF, FPS, FX, MEDIA

CHANNELS = "aresample=48000,aformat=channel_layouts=stereo"


@dataclass(frozen=True)
class Voice:
    """Keep a take beside its caption and the first and last subtitled frames."""

    start: int
    end: int
    words: str
    file: Path


@dataclass(frozen=True)
class Cue:
    """A sound effect at a specific frame, with source trim in seconds."""

    frame: int
    file: Path
    gain: float = 1.0
    start: float = 0.0
    length: float = 0.0

    def chain(self):
        """Set the clock back to zero after a trim, then apply a short release."""
        cut = ""
        if self.length:
            cut = (
                f"atrim=start={self.start}:duration={self.length},asetpts=PTS-STARTPTS,"
                f"afade=t=out:st={max(0, self.length - 0.08)}:d=0.08,"
            )
        return f"{cut}{CHANNELS},volume={self.gain},{delay(self.frame)}"


@dataclass(frozen=True)
class Soundtrack:
    """The score, dialogue and effects for one film mix.

    Attributes
    ----------
    music : Path
        Background recording.
    voices : list[Voice]
        Timed dialogue that ducks the music.
    effects : Iterable[Cue]
        Game and editorial effects, consumed once.
    level : float
        Linear music gain before ducking. One preserves the source level.
    subtitles : list[Voice] or None
        Alternative caption script. None uses the dialogue.
    """

    music: Path
    voices: list[Voice]
    effects: Iterable[Cue]
    level: float
    subtitles: list[Voice] | None = None


def millis(frames):
    return round(1000 * frames / FPS)


def delay(frame):
    return f"adelay={millis(frame)}:all=1"


def stamp(frames):
    minutes, rest = divmod(millis(frames), 60000)
    seconds, ms = divmod(rest, 1000)
    return f"00:{minutes:02}:{seconds:02},{ms:03}"


def captions(voices, frames):
    """Emit an English SRT, rejecting a line that runs beyond the cut."""
    output = []
    previous = 0
    for i, item in enumerate(voices, 1):
        if not previous <= item.start < item.end <= frames or not item.words.strip():
            raise ValueError(f"bad caption {i}")
        times = f"{stamp(item.start)} --> {stamp(item.end)}"
        output.append(f"{i}\n{times}\n{item.words}\n\n")
        previous = item.end
    return "".join(output)


def _bus(names, pad):
    return "".join(names) + f"amix=inputs={len(names)}:normalize=0,{pad}"


def mix(folder: Path, title: str, frames: int, track: Soundtrack) -> tuple[Path, Path]:
    """Mix one score with dialogue and effects.

    Parameters
    ----------
    folder : Path
        Existing output directory.
    title : str
        File stem for the soundtrack and captions.
    frames : int
        Total length on the film clock.
    track : Soundtrack
        Source recordings, gain and optional caption overrides.

    Returns
    -------
    tuple[Path, Path]
        Mixed WAV followed by the SRT sidecar.

    Raises
    ------
    ValueError
        A caption or effect falls outside the film.
    """
    duration = frames / FPS
    caption = folder / (title + ".srt")
    caption.write_text(
        captions(track.voices if track.subtitles is None else track.subtitles, frames)
    )
    wave = folder / (title + ".wav")
    fx = sorted(track.effects, key=lambda c: c.frame)
    command = FF + ["-y", "-filter_complex_threads", "4", "-i", track.music]
    filters = []
    names = []
    pad = f"apad=whole_dur={duration},atrim=duration={duration}"
    for i, line in enumerate(track.voices, 1):
        command.extend(["-i", line.file])
        names.append(f"[v{i}]")
        filters.append(
            f"[{i}:a]highpass=f=94,acompressor=threshold=0.071:ratio=2.6:attack=5:release=130,"
            f"loudnorm=I=-16:TP=-2:LRA=7,{CHANNELS},asetpts=N/SR/TB,{delay(line.start)}[v{i}]"
        )
    filters.append(
        _bus(names, f"apad=whole_dur={duration}") + ",asplit[voice][control]"
    )
    filters.append(
        f"[0:a]{CHANNELS},volume={track.level},afade=t=out:st={duration - 1.5}:d=1.5[bed]"
    )
    filters.append(
        "[bed][control]sidechaincompress=threshold=0.033:ratio=3:attack=8:release=300[duck]"
    )
    final = ["[duck]", "[voice]"]
    for i, cue in enumerate(fx, len(track.voices) + 1):
        if not 0 <= cue.frame < frames:
            raise ValueError(f"effect outside film: {cue}")
        command.extend(["-i", cue.file])
        filters.append(f"[{i}:a]{cue.chain()}[s{i}]")
        final.append(f"[s{i}]")
    filters.append(
        _bus(final, pad)
        + f",alimiter=limit=0.89:latency=1:level=0,afade=t=out:st={duration - 0.32}:d=0.32[out]"
    )
    run(
        command + ["-filter_complex", ";".join(filters), "-map", "[out]", wave],
        check=True,
        timeout=150,
    )
    return wave, caption


def field_radio(log):
    """Place the retimed first-floor shot, steps, ladder and printed cuts."""
    from .edit import REEL, markers

    volumes = {
        "shot": 1.55,
        "boot": 1.78,
        "heel": 1.54,
        "metal": 2.4,
        "rung": 1.8,
        "tread": 1.62,
        "riser": 1.7,
        "open": 1.6,
        "close": 1.25,
    }
    for frame, effect in markers(REEL, log):
        if effect in volumes:
            yield Cue(frame, FX / f"{effect}.wav", volumes[effect])
        else:
            # The spoken confirmation is replaced by the corresponding radio line.
            yield Cue(frame, FX / "select.wav", 0.36, 0, 0.6)
    for frame in [119, 149, 179, 209, 494, 719, 929, 1094, 1394, 1499]:
        yield Cue(frame, MEDIA / "select.opus", 0.29, 0, 0.48)
    for frame in [116, 253, 641, 868, 1271, 1571]:
        yield Cue(frame, MEDIA / "metal.opus", 1.65, 4.6, 0.76)
    yield Cue(0, MEDIA / "rain.opus", 1.65, 0, 8.95)
    yield Cue(697, MEDIA / "bell.opus", 1.2)
    yield Cue(995, MEDIA / "furnace.opus", 0.92, 0, 3.72)
    yield Cue(1389, MEDIA / "rain.opus", 1.37, 0, 9.68)
    yield Cue(1574, MEDIA / "bell.opus", 0.96)


def cast():
    """Pair the nine field recordings and the original sign-off with the edit."""
    takes = [
        (12, 83, "They took the names off our doors."),
        (111, 193, "Helios has the registry.\nIt's up on the roof."),
        (203, 294, "Indigo, hit his rifle.\nKeep twenty in reserve."),
        (319, 414, "Two tenants still inside.\nOnyx, get them out."),
        (487, 544, "Silver, cut their comms."),
        (580, 667, "Copper, take the stairs.\nI'll cover the landing."),
        (766, 848, "Wait for him to move. Now!"),
        (1144, 1262, "I've got it. The whole block,\non one little chip."),
        (1382, 1496, "Every flat. Every family. Every name."),
    ]
    return [
        Voice(a, b, text, MEDIA / f"voices/still-{i}.mp3")
        for i, (a, b, text) in enumerate(takes)
    ] + [Voice(1605, 1655, "Tell them we're still here.", MEDIA / "line7.mp3")]
