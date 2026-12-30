"""The Missing Shot runs at the game clock. Each caption has its own clock."""

from dataclasses import replace
from textwrap import fill

from .edit import Cut
from .evidence import ALTERNATE, CLIPS, EARLY, FIRST, SECOND, SHIELD, THIRD
from .sound import Cue, Voice
from .stock import FX, MEDIA

TITLE = "missing-shot"
LENGTH = 3360
SCENES = (
    Cut(0, 169, "opening", None),
    Cut(169, 272, "miss", SHIELD, 47, 94),
    Cut(272, 337, "hit", SHIELD, 193, 239),
    Cut(337, 780, "join", None),
    Cut(780, 988, "radio", SHIELD, 297, 396),
    Cut(988, 1310, "steps", SHIELD, 34, 356),
    Cut(1310, 1506, "control", EARLY, 3, 117),
    Cut(1506, 1675, "plans", None),
    Cut(1675, 1994, "tree", None),
    Cut(1994, 2095, "one", CLIPS[FIRST], 0, 23),
    Cut(2095, 2180, "two", CLIPS[SECOND], 0, 23),
    Cut(2180, 2253, "three", CLIPS[THIRD], 0, 36),
    Cut(2253, 2480, "swap", CLIPS[ALTERNATE], 0, 56, hold=59),
    Cut(2480, 2793, "sample", None),
    Cut(2793, 3252, "trade", None),
    Cut(3252, LENGTH, "closing", None),
)

# Each entry is one recording. Interior ticks fall on the spoken clauses.
DIALOGUE = [
    (
        0,
        162,
        [
            (11, "Same corner. Same four targets."),
            (92, "Why doesn't the shield fire again?"),
        ],
    ),
    (
        1,
        326,
        [
            (177, "Watch Indigo. The shield shoots at her, and misses."),
            (278, "She takes out his rifle."),
        ],
    ),
    (
        2,
        557,
        [
            (343, "He can still see the whole squad."),
            (409, "But in DBSP, every shot needs one more fact."),
            (514, "A working gun."),
        ],
    ),
    (
        3,
        774,
        [
            (566, "Take away that fact and four shots disappear."),
            (666, "Eight moves, a call and a chance to wait are still on the table."),
        ],
    ),
    (
        4,
        979,
        [
            (785, "Rust ranks the options."),
            (842, "The shield calls the loader."),
            (902, "The game checks the order, then sends the report."),
        ],
    ),
    (
        5,
        1304,
        [
            (995, "We turned that exchange into a test."),
            (1060, "Given the shield can shoot Indigo."),
            (1123, "When Indigo disables the rifle."),
            (1183, "Then four shots disappear,"),
            (1235, "and the shield reports to the loader."),
        ],
    ),
    (
        6,
        1500,
        [
            (1317, "We play the real battle."),
            (
                1368,
                "If he never had a shot in the first place, that very first check fails.",
            ),
        ],
    ),
    (
        7,
        1667,
        [
            (1514, "Now let the squad play itself."),
            (1571, "Rush the roof. Cover the runner. Or cut the power."),
        ],
    ),
    (
        8,
        1986,
        [
            (1682, "Stateright tries all three plans each round."),
            (1770, "Four rounds give 81 paths."),
            (
                1837,
                "Even if two squads finish on the same square, we keep both histories.",
            ),
        ],
    ),
    (
        9,
        2247,
        [
            (2001, "Give the patrol heavier guns. Rush, then Blackout."),
            (2110, "Two hits leave Indigo with two health."),
            (2191, "Rush again and she goes down."),
        ],
    ),
    (
        10,
        2469,
        [
            (2262, "Rewind one choice. Switch to Cover."),
            (
                2343,
                "Indigo breaks the rifle, patches herself up, and stays in the fight.",
            ),
        ],
    ),
    (
        11,
        2786,
        [
            (
                2486,
                "Across 29 maps we tested eight fresh seeds, three plans and three patrols.",
            ),
            (2655, "2,088 games. Every one a win."),
        ],
    ),
    (
        12,
        3064,
        [
            (2799, "But against heavy patrols, Cover kept the squad intact 224 times."),
            (2970, "Rushing managed just 133."),
        ],
    ),
    (
        14,
        3242,
        [
            (3075, "Cover costs time, though."),
            (3142, "By round four, Rush had 57 more wins."),
        ],
    ),
    (13, 3349, [(3260, "Winning is one thing. Who comes home?")]),
]


def dialogue():
    """Separate long spoken lines into no more than two rows per subtitle."""
    lines = []
    titles = []
    for index, end, sections in DIALOGUE:
        words = " ".join(phrase for _, phrase in sections)
        voice = Voice(sections[0][0], end, words, MEDIA / f"voices/logic{index}.mp3")
        lines.append(voice)
        stops = [tick for tick, _ in sections[1:]] + [end]
        for (start, phrase), stop in zip(sections, stops, strict=True):
            titles.append(replace(voice, start=start, end=stop, words=fill(phrase, 40)))
    return lines, titles


def effects(rushes):
    """Use source shot times even for the two exchanges viewed in slow motion."""
    for cut in SCENES:
        if cut.take is not None:
            _, clock = rushes.capture(cut.take)
            yield from _game_cues(cut, clock)
    yield from _editorial_cues()


def _game_cues(cut, clock):
    """Translate game shot and metal cue clocks into the current cut."""
    for line in clock.splitlines():
        cue = _game_cue(cut, line)
        if cue is not None:
            yield cue


def _game_cue(cut, line):
    """Map one relevant native cue into the film clock."""
    is_metal = cut.kind == "swap" and line.endswith(" cue metal")
    is_shot = line.endswith(" cue shot")
    if not (is_metal or is_shot):
        return None
    frame = cut.at(int(line.split()[0]))
    if frame is None:
        return None
    if is_metal:
        return Cue(frame, FX / "metal.wav", 1.34)
    gain = 0.75 if cut.kind in ("steps", "control") else 1.25
    return Cue(frame, FX / "shot.wav", gain)


def _editorial_cues():
    """Add the fixed print, weather and closing cues after the game cues."""
    for frame in (169, 328, 768, 983, 1305, 1670, 1986, 2246, 2476, 3072, 3247):
        yield Cue(frame, MEDIA / "metal.opus", 1.07, 4.6, 0.72)
    for frame in (
        354,
        372,
        390,
        408,
        510,
        578,
        664,
        851,
        935,
        1055,
        1117,
        1179,
        1230,
        1410,
        1568,
        1599,
        1632,
        1720,
        1755,
        1790,
        1825,
        2301,
        2550,
        2597,
        2644,
        2798,
        2959,
        3123,
    ):
        yield Cue(frame, MEDIA / "select.opus", 0.175, 0, 0.4)
    yield Cue(0, MEDIA / "rain.opus", 0.72, 0, 11.2)
    yield Cue(985, MEDIA / "bell.opus", 0.7)
    yield Cue(1994, MEDIA / "rain.opus", 0.51, 0, 15.8)
    yield Cue(3250, MEDIA / "bell.opus", 0.70)
