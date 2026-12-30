"""Record the game over a pipe and only admit complete, replayed takes."""

from collections.abc import Iterable
from contextlib import contextmanager
from dataclasses import dataclass
from functools import lru_cache
from hashlib import file_digest, sha256
from pathlib import Path
from subprocess import PIPE, Popen, run
from tempfile import TemporaryDirectory
from threading import Timer

from imageio_ffmpeg import get_ffmpeg_exe
from PIL import Image

ROOT = Path(__file__).resolve().parents[3]
SOURCE = Path(__file__).resolve().parent
MEDIA = SOURCE.parent / "media"
FX = ROOT / "examples/tenement/play/sounds"
GAME = ROOT / "target/release/examples/tenement"
SIZE = (1920, 1080)
FPS = 30
NATIVE = (1440, 980)
FF = [get_ffmpeg_exe(), "-hide_banner", "-loglevel", "error", "-nostdin"]


@dataclass(frozen=True)
class Take:
    """One uninterrupted game clock, for example a single 90-frame ascent."""

    stage: int
    commands: bytes
    frames: int
    decisions: int = 0
    status: str = "Live"
    seed: int = 0
    contact: tuple[str, str, int] | None = None

    def command(self, game):
        """Capture a continuous battle or one verified branch, e.g. Indigo's shot."""
        scene = [str(self.stage), str(self.seed)]
        if self.contact is None:
            return [game, "city-film", *scene]
        pack, history, slot = self.contact
        if self.commands or not 1 <= slot <= 4:
            raise ValueError("choose a friendly branch subject without manual orders")
        return [game, "trial-contact", *scene, pack, history, str(slot)]

    def verify(self, record):
        """Reject a cut-short run, a missed command or a different outcome."""
        summary = f"{self.frames} verified {self.decisions} decisions {self.status}"
        if not record or record.splitlines()[-1] != summary:
            raise ValueError(f"expected {summary}, got {record[-240:]!r}")

    def key(self, binary):
        """A new executable, order, stage or seed requires fresh frames."""
        if self.contact is not None:
            payload = "\0".join(self.command(binary)).encode()
        else:
            payload = (
                f"rgb30/{binary}/{self.stage}/{self.seed}/".encode() + self.commands
            )
        return sha256(payload).hexdigest()[:24]


def fingerprint(path):
    """Hash a completed local recording without loading it into memory."""
    with path.open("rb") as stream:
        return file_digest(stream, "sha256").hexdigest()


@contextmanager
def pipe(command, timeout, **options):
    """Bound local encoders, including a blocked read or write on their pipe."""
    with Popen(command, **options) as child:
        watchdog = Timer(timeout, child.kill)
        watchdog.start()
        try:
            yield child
            if child.wait() != 0:
                raise RuntimeError(f"{command[0]} exited with {child.returncode}")
        finally:
            watchdog.cancel()
            if child.poll() is None:
                child.kill()


def record(game, take, folder):
    """Encode the native RGB samples losslessly. Discard both ends on failure."""
    command = take.command(game)
    movie = folder / "capture.mkv"
    source = folder / "commands"
    source.write_bytes(take.commands)
    log = folder / "clock"
    with (
        source.open("rb") as orders,
        log.open("wb") as trace,
        pipe(command, 840, stdin=orders, stdout=PIPE, stderr=trace) as producer,
    ):
        encoded = run(
            FF
            + [
                "-f",
                "rawvideo",
                "-pix_fmt",
                "rgba",
                "-s",
                "1440x980",
                "-r",
                "30",
                "-i",
                "pipe:0",
                "-c:v",
                "libx264rgb",
                "-preset",
                "ultrafast",
                "-qp",
                "0",
                "-threads",
                "5",
                "-pix_fmt",
                "rgb24",
                "-g",
                "30",
                "-progress",
                "pipe:1",
                "-stats_period",
                "10",
                "-fs",
                "6000000000",
                movie,
            ],
            stdin=producer.stdout,
            stdout=PIPE,
            check=True,
            timeout=840,
        )
    take.verify(log.read_text())
    counts = [s for s in encoded.stdout.splitlines() if s.startswith(b"frame=")]
    if not counts or counts[-1] != f"frame={take.frames}".encode():
        raise EOFError(f"expected {take.frames} encoded frames, got {counts[-1:]}")
    (folder / "digest").write_text(fingerprint(movie))


def checked_capture(take, camera, folder):
    """Publish an entire take at once, e.g. after the 25th verified command."""
    folder.mkdir(exist_ok=True, parents=True)
    game, binary = camera
    destination = folder / take.key(binary)
    if not destination.exists():
        with TemporaryDirectory(dir=folder) as work:
            staged = Path(work)
            record(game, take, staged)
            staged.rename(destination)
    clock = (destination / "clock").read_text()
    take.verify(clock)
    movie = destination / "capture.mkv"
    if fingerprint(movie) != (destination / "digest").read_text():
        raise ValueError(f"damaged cache, set aside {destination} and try again")
    return movie, clock


def samples(movie, start, count):
    """Read consecutive RGB frames, e.g. 60 frames from the start of a climb."""
    if start < 0 or count <= 0:
        raise ValueError("a cut needs a non-negative start and positive length")
    command = FF + [
        "-ss",
        f"{start / FPS:.8f}",
        "-threads",
        "3",
        "-i",
        movie,
        "-frames:v",
        str(count),
        "-threads",
        "2",
        "-f",
        "rawvideo",
        "-pix_fmt",
        "rgb24",
        "-",
    ]
    length = NATIVE[0] * NATIVE[1] * 3
    with pipe(command, 240, stdout=PIPE) as decoder:
        for tick in range(start, start + count):
            rgb = decoder.stdout.read(length)
            if len(rgb) != length:
                raise EOFError(f"{movie} ended before frame {tick}")
            yield Image.frombytes("RGB", NATIVE, rgb)


class Rushes:
    """Share captures across shots, e.g. the same reaction at two magnifications."""

    def __init__(self, game, directory):
        self.game = game.resolve(strict=True)
        self.directory = directory
        self.binary = fingerprint(self.game)
        self.capture = lru_cache(maxsize=48)(self._capture)

    def _capture(self, take):
        return checked_capture(take, (self.game, self.binary), self.directory)


def write_frames(
    encoder: Popen[bytes], frames: Iterable[Image.Image], length: int
) -> None:
    """Reject truncated or malformed streams before publication."""
    n = 0
    for n, image in enumerate(frames, 1):
        if n > length or (image.size, image.mode) != (SIZE, "RGB"):
            raise ValueError(f"invalid picture at {n}")
        encoder.stdin.write(image.tobytes())
    encoder.stdin.close()
    if n != length:
        raise EOFError(f"expected {length} frames, got {n}")


def encode(
    movie: Path, audio: tuple[Path, Path], frames: Iterable[Image.Image], length: int
) -> None:
    """Check the edit length before replacing the last complete master."""
    sound, captions = audio
    with TemporaryDirectory(dir=movie.parent) as work:
        part = Path(work) / movie.name
        command = FF + [
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgb24",
            "-s",
            "1920x1080",
            "-r",
            "30",
            "-i",
            "-",
            "-i",
            sound,
            "-i",
            captions,
            "-map",
            "0:v",
            "-map",
            "1:a",
            "-map",
            "2:s",
            "-vf",
            "scale=out_color_matrix=bt709,format=yuv420p",
            "-colorspace",
            "bt709",
            "-color_trc",
            "bt709",
            "-color_primaries",
            "bt709",
            "-c:v",
            "libx264",
            "-preset",
            "fast",
            "-crf",
            "16",
            "-threads",
            "7",
            "-g",
            "60",
            "-c:a",
            "aac",
            "-b:a",
            "224k",
            "-c:s",
            "mov_text",
            "-metadata:s:s:0",
            "language=eng",
            "-movflags",
            "+faststart",
            part,
        ]
        with pipe(command, 1500, stdin=PIPE) as encoder:
            write_frames(encoder, frames, length)
        part.replace(movie)
