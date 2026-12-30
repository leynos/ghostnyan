"""Render The Missing Shot using the evidence collected by the run itself."""

from itertools import repeat

from PIL import Image

from . import choices, inference, results
from .edit import Cut, retimed, validate
from .evidence import CLIPS, THIRD, evidence, require
from .plates import duel, header, opening
from .printwork import closing, stripe
from .sound import Soundtrack, mix
from .still import contact_prints
from .stock import MEDIA, encode, fingerprint
from .timeline import LENGTH, SCENES, TITLE, dialogue, effects

SECTIONS = (
    (337, "01   /   THE EXCHANGE", "GAME CAPTURE    /    SEED 00"),
    (780, "02   /   INCREMENTAL JOIN", "DBSP    /    SHIELD"),
    (988, "03   /   CHOOSE AN ORDER", "RUST    /    BEVY"),
    (1506, "04   /   BEHAVIOURAL TEST", "BEVY    /    TENEMENT"),
    (1675, "05   /   SQUAD PLANS", "SELF-PLAY    /    ORDERS"),
    (1994, "06   /   STATERIGHT", "TENEMENT / HEAVY / SEED 00"),
    (2480, "07   /   ONE CHOICE", "TENEMENT / HEAVY / SEED 00"),
    (2793, "08   /   FIXED STRATEGIES", "SELF-PLAY    /    29 MAPS"),
    (3252, "09   /   THE TRADE-OFF", "HEAVY    /    SHOT POWER 45"),
)


def opposite(i):
    """Match shot 7 in Rush to shot 9 in Cover, then show the full fall."""
    return min(35, max(0, 7 + (i - 86) // 4))


def comparison(rushes, cut):
    """The simultaneous cut on the left has its own native clock."""
    if cut.kind != "swap":
        return repeat(None, cut.duration)
    take = CLIPS[THIRD]
    other = Cut(cut.start, cut.stop, "down", take, 0, take.frames)
    return (frame for _, frame in retimed(rushes, other, opposite))


def spread(info, prints, cut, clock):
    """Paint one view, e.g. a visit graph coloured by actual terminal state."""
    i, frame, _ = clock
    kind = cut.kind
    if kind in ("opening", "miss", "hit", "closing"):
        return _game_spread(cut, i, frame)
    if kind in ("join", "radio", "steps", "control"):
        return _inference_spread(info.case, kind, i, frame)
    return _trial_spread(info, prints, cut, clock)


def _game_spread(cut, i, frame):
    """Show native impacts between the printed opening and close."""
    kind = cut.kind
    if kind == "opening":
        return opening(i)
    if kind in ("miss", "hit"):
        return duel(frame, kind, i, cut.tick(i))
    return closing(i, "WHO COMES HOME?", "THE MISSING SHOT    /    FIELD FILE   02")


def _inference_spread(case, kind, i, frame):
    """Show the join, ranked radio choice or behavioural scenario."""
    if kind == "join":
        return inference.join(case, i)
    if kind == "radio":
        return inference.radio(frame, case, i)
    return inference.scenario(frame, case, i, kind == "control")


def _trial_spread(info, prints, cut, clock):
    """Show policies, visit histories and measured holdout trade-offs."""
    i, frame, other = clock
    kind = cut.kind
    if kind == "plans":
        return choices.strategies(i)
    if kind == "tree":
        return choices.tree(info.nodes, i)
    if kind in ("one", "two", "three"):
        return choices.rush(frame, kind, cut.tick(i))
    if kind == "swap":
        return choices.swap(frame, other, i)
    if kind == "sample":
        return results.population(prints, info.scores, i)
    if kind == "trade":
        return results.trade(info.scores, i)
    raise ValueError(kind)


def frames(info, prints, rushes):
    """Keep the editorial headings out of the game and monitor each interval."""
    for cut in SCENES:
        alternate = comparison(rushes, cut)
        for (i, frame), other in zip(retimed(rushes, cut), alternate, strict=True):
            tick = cut.start + i
            image = spread(info, prints, cut, (i, frame, other))
            if cut.kind not in ("opening", "closing"):
                _, left, right = next(row for row in SECTIONS if tick < row[0])
                header(image, left, right, tick / LENGTH)
            if cut.kind in (
                "miss",
                "join",
                "steps",
                "plans",
                "one",
                "swap",
                "sample",
                "closing",
            ):
                stripe(image, i)
            yield image


def render(out, rushes):
    """Build the explainer from fresh reports. Keep the master outside Git."""
    validate(SCENES, LENGTH)
    info = evidence(out, rushes)
    lines, titles = dialogue()
    track = Soundtrack(MEDIA / "decoder.opus", lines, effects(rushes), 0.36, titles)
    wave, subs = mix(out, TITLE, LENGTH, track)
    prints = [
        im.resize((231, 151), Image.Resampling.LANCZOS)
        for im in contact_prints(rushes.game, out)
    ]
    require(
        len(prints) == 29 and fingerprint(rushes.game) == rushes.binary,
        "map or game changed during capture",
    )
    master = out / (TITLE + ".mp4")
    encode(master, (wave, subs), frames(info, prints, rushes), LENGTH)
    opening(87).save(master.with_suffix(".jpg"), quality=93)
