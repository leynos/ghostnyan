"""Cut the night operation against the thirty-frame game clock and radio log."""

from dataclasses import dataclass
from itertools import pairwise

from .stock import SOURCE, Take

ACTION = Take(1, (SOURCE / "tenement.inputs").read_bytes(), 2634, 25, "Won")
FLOORS = Take(1, b"30\n30 up\n30 up\n", 90)
END = 56 * 30


@dataclass(frozen=True)
class Cut:
    """An interval in the master, with an optional half-open camera range."""

    start: int
    stop: int
    kind: str
    take: Take | None
    first: int = 0
    last: int = 0

    def __post_init__(self):
        if self.start < 0 or self.stop <= self.start:
            raise ValueError(f"empty cut {self.kind}")
        if self.take and not 0 <= self.first < self.last <= self.take.frames:
            raise ValueError(f"camera range outside {self.kind}")

    @property
    def duration(self):
        """Number of frames in the edit, including any slow motion."""
        return self.stop - self.start

    def tick(self, frame):
        """Match a local presentation frame to an exact source tick."""
        if not 0 <= frame < self.duration:
            raise ValueError("frame outside cut")
        return self.first + frame * (self.last - self.first) // self.duration

    def at(self, tick):
        """First master frame at or beyond the event, even when slowed."""
        if not self.first <= tick < self.last:
            return None
        span = self.last - self.first
        return self.start + ((tick - self.first) * self.duration + span - 1) // span


def city(stage):
    """Hold a live camera, including weather, lamps and the deployed squads."""
    return Take(stage, b"42\n", 42)


REEL = (
    Cut(0, 119, "opening", None),
    Cut(119, 209, "floors", FLOORS, 0, 90),
    Cut(209, 254, "aim", ACTION, 2, 28),
    Cut(254, 299, "rifle", ACTION, 28, 60),
    Cut(299, 329, "guard", ACTION, 60, 90),
    Cut(329, 419, "rescue", ACTION, 130, 220),
    Cut(419, 494, "second", ACTION, 251, 326),
    Cut(494, 569, "switch", ACTION, 377, 452),
    Cut(569, 599, "survey", city(12), 6, 36),
    Cut(599, 644, "route", ACTION, 512, 557),
    Cut(644, 719, "climb", ACTION, 557, 632),
    Cut(719, 759, "survey", city(9), 2, 42),
    Cut(759, 793, "wait", ACTION, 789, 809),
    Cut(793, 869, "reply", ACTION, 809, 864),
    Cut(869, 929, "ladder", ACTION, 1010, 1070),
    Cut(929, 962, "survey", city(3), 5, 38),
    Cut(962, 995, "survey", city(8), 5, 38),
    Cut(995, 1028, "survey", city(13), 5, 38),
    Cut(1028, 1061, "survey", city(15), 5, 38),
    Cut(1061, 1094, "survey", city(16), 5, 38),
    Cut(1094, 1214, "pickup", ACTION, 1341, 1449),
    Cut(1214, 1274, "down", ACTION, 2306, 2366),
    Cut(1274, 1304, "survey", city(19), 6, 36),
    Cut(1304, 1334, "survey", city(20), 6, 36),
    Cut(1334, 1364, "survey", city(21), 6, 36),
    Cut(1364, 1394, "survey", city(28), 6, 36),
    Cut(1394, 1499, "escape", ACTION, 2484, 2589),
    Cut(1499, 1574, "contact", None),
    Cut(1574, END, "closing", None),
)


def validate(cuts, length):
    """Reject gaps and overlaps before opening any encoder."""
    adjacent = all(a.stop == b.start for a, b in pairwise(cuts))
    if not cuts or not adjacent:
        raise ValueError("incomplete edit")
    if cuts[0].start or cuts[-1].stop != length:
        raise ValueError("incomplete edit")


def markers(cuts, log):
    """Move the game effects to the edit, e.g. the second shot in a reaction."""
    for line in log.splitlines():
        match line.split():
            case [timestamp, "cue", name]:
                yield from cue_times(cuts, int(timestamp), name)


def cue_times(cuts, source, name):
    """A reused camera interval can play a cue more than once."""
    for cut in cuts:
        if cut.take == ACTION and (tick := cut.at(source)) is not None:
            yield tick, name
