"""Compose Still Here from the native game camera and the four field prints."""

from functools import lru_cache
from pathlib import Path
from subprocess import run
from tempfile import TemporaryDirectory

from film import GOLD, INK, MINT, PAPER, TypeStyle, label, ramp
from PIL import Image, ImageDraw, ImageOps

from .edit import ACTION, END, REEL, validate
from .printwork import (
    BANDS,
    CREW,
    SLATE,
    STEEL,
    bars,
    brand,
    closing,
    headline,
    opening,
    portrait,
    spots,
    stripe,
)
from .sound import Soundtrack, cast, field_radio, mix
from .stock import MEDIA, ROOT, SIZE, encode, samples

# Editorial captions describe the command. Stats and outcomes stay in the HUD.
CARDS = {
    "floors": (0, "NO HOT|WATER", "TENEMENT", "Reach the roof"),
    "aim": (3, "TAKE OUT|THE RIFLE", "COMPONENT", "Surge   /   40 AP"),
    "guard": (3, "HOLD|THE LINE", "RESERVE", "Cover   /   20 AP"),
    "rescue": (0, "GET THEM|OUT", "RESCUE", "Two residents"),
    "switch": (1, "CUT THE|CIRCUIT", "SYSTEMS", "Block reports"),
    "route": (2, "TAKE THE|STAIRS", "ROUTE", "Courtyard to F2"),
    "wait": (3, "WAIT FOR|THE STEP", "REACTION", "20 AP in reserve"),
    "pickup": (2, "LIFT THE|REGISTRY", "RECOVERY", "Roof   /   F3"),
    "escape": (2, "BRING IT|HOME", "EXTRACTION", "Round four"),
}

# The selected crop follows the photographed action, never a replacement actor.
CLOSE = {
    "rifle": ((835, 324), (836, 310), 752, "WEAPON"),
    "second": ((767, 336), (1068, 284), 820, "RESCUE"),
    "climb": ((538, 308), (550, 248), 769, "F1   /   F2"),
    "reply": ((776, 297), (791, 342), 682, "REACTION"),
    "ladder": ((797, 270), (775, 227), 670, "F2   /   F3"),
    "down": ((412, 501), (421, 541), 772, "F2   /   F1"),
}

# Select left or right emphasis around the focal building at the opening zoom.
LENS = {
    12: (829, 1),
    9: (793, -1),
    3: (675, 1),
    8: (752, -1),
    13: (700, 1),
    15: (732, -1),
    16: (707, 1),
    19: (716, -1),
    20: (685, 1),
    21: (833, -1),
    28: (812, 1),
}


@lru_cache(maxsize=1)
def catalogue():
    """Use the same location numbers and titles as the operations screen."""
    path = ROOT / "examples/tenement/play/venues"
    return {
        i: row.split("|")[:2] for i, row in enumerate(path.read_text().splitlines(), 1)
    }


@lru_cache(maxsize=12)
def card(key):
    """Build one cut-in at print resolution, e.g. Silver and the circuit order."""
    actor, words, role, caption = CARDS[key]
    hero, ink = CREW[actor], BANDS[actor]
    im = Image.new("RGB", (480, 1080), INK)
    im.paste(portrait(hero, 474, 659), (6, 0))
    p = ImageDraw.Draw(im)
    p.polygon([(0, 624), (480, 556), (480, 1080), (0, 1080)], SLATE)
    spots(im, (212, 628, 480, 1080), (108, 128, 140, 26))
    p.line((0, 626, 480, 558), ink, 8)
    p.polygon([(0, 553), (258, 530), (244, 623), (0, 646)], ink)
    label(im, (23, 565), hero, TypeStyle(53, INK, limit=196))
    label(im, (29, 682), role, TypeStyle(25, MINT, mono=True, limit=366))
    for j, word in enumerate(words.split("|")):
        headline(
            im, (13, 736 + j * 97), word, TypeStyle(105, GOLD, mono=False, limit=431)
        )
    p.line((30, 952, 448, 952), "#425564", 2)
    label(im, (30, 984), caption, TypeStyle(30, PAPER, mono=True, limit=414))
    bars(im, (394, 677), (3, 9, 27), ink)
    return im


def spread(frame, cut, i):
    """Keep the entire 1,440 by 980 response visible during a command."""
    im = Image.new("RGB", SIZE, SLATE)
    im.paste(frame, (0, 50))
    im.paste(card(cut.kind), (1440, 0))
    label(
        im,
        (30, 12),
        "NEW YORK    /    OPERATION   01",
        TypeStyle(23, STEEL, mono=True, limit=1320),
    )
    label(im, (1140, 12), "GAME CAPTURE", TypeStyle(23, MINT, mono=True, limit=1320))
    bars(im, (1348, 9), (3, 9, 28), GOLD)
    p = ImageDraw.Draw(im)
    p.rectangle((0, 1052, 1440, 1057), "#344655")
    p.rectangle((0, 1052, round(1440 * (cut.start + i) / END), 1057), GOLD)
    return im


def crop(frame, x, y, width):
    """Keep editorial close-ups inside the map, clear of clipped HUD text."""
    h = round(width * 9 / 16)
    left = round(max(0, min(1440 - width, x - width / 2)))
    top = round(max(76, min(745 - h, y - h / 2)))
    detail = frame.crop((left, top, left + width, top + h))
    mode = Image.Resampling.NEAREST if width < 850 else Image.Resampling.BICUBIC
    return detail.resize(SIZE, mode)


def detail(frame, cut, i):
    """A small slate at the bottom leaves room for the actual footfall and impact."""
    a, b, width, name = CLOSE[cut.kind]
    t = ramp(i / cut.duration)
    x, y = [v + (w - v) * t for v, w in zip(a, b, strict=True)]
    im = crop(frame, x, y, width)
    p = ImageDraw.Draw(im, "RGBA")
    p.polygon([(0, 941), (475, 941), (448, 1031), (0, 1031)], (7, 11, 21, 225))
    p.polygon([(0, 941), (122, 941), (99, 1031), (0, 1031)], GOLD)
    brand(im, (25, 955), 62, (INK, GOLD))
    label(im, (137, 958), name, TypeStyle(61, PAPER, limit=287))
    bars(im, (1797, 995), (4, 10, 29), GOLD)
    return im


def survey(frame, stage, t):
    """Hold one site per cut, registering the caption at the same baseline."""
    centre, direction = LENS[stage]
    title, area = catalogue()[stage]
    im = crop(frame, centre + round(96 * (t - 0.5)) * direction, 404, 1152)
    p = ImageDraw.Draw(im, "RGBA")
    p.polygon([(0, 854), (795, 854), (747, 1080), (0, 1080)], (6, 10, 19, 231))
    p.polygon([(0, 854), (211, 854), (163, 1080), (0, 1080)], GOLD)
    label(im, (15, 901), f"{stage:02}", TypeStyle(140, INK, limit=152))
    label(im, (242, 893), area.upper(), TypeStyle(27, MINT, mono=True, limit=470))
    headline(im, (220, 943), title, TypeStyle(81, PAPER, mono=False, limit=494))
    p.line((0, 854, 795, 854), GOLD, 7)
    bars(im, (1797, 995), (4, 10, 29), GOLD)
    return im


def contact_prints(game, out):
    """Generate a final index of native opening frames for all 29 stages."""
    with TemporaryDirectory(dir=out) as raw:
        path = Path(raw) / "view.png"
        for i in range(1, 30):
            run([game, "city", str(i), "0", path, "10"], check=True, timeout=75)
            with Image.open(path) as image:
                crop = image.convert("RGB").crop((0, 76, 1440, 746))
            yield ImageOps.fit(crop, (316, 212), Image.Resampling.LANCZOS)


def wall(images, i):
    """Set twenty-nine small photographs around the cell insignia."""
    im = Image.new("RGB", SIZE, INK)
    for n, image in enumerate(images):
        x, y = (n % 6) * 320, (n // 6) * 216
        drop = round(215 * (1 - ramp((i - n * 0.39) / 8)))
        im.paste(image.crop((0, 0, 316, max(0, 212 - drop))), (x + 2, y + drop + 2))
    brand(im, (1690, 915), 115)
    if i >= 14:
        a = round(1920 * (1 - ramp((i - 14) / 10)))
        p = ImageDraw.Draw(im, "RGBA")
        p.polygon(
            [(a + 294, 455), (a + 1656, 410), (a + 1598, 655), (a + 233, 695)],
            (6, 10, 17, 242),
        )
        p.line((a + 294, 455, a + 1656, 410), GOLD, 7)
        headline(
            im, (a + 355, 490), "29 STAGES", TypeStyle(135, GOLD, mono=False, limit=555)
        )
        headline(
            im,
            (a + 971, 490),
            "87 FLOORS",
            TypeStyle(135, PAPER, mono=False, limit=534),
        )
    return im


def art(cut, i, prints):
    if cut.kind == "opening":
        return opening(i, "NEW YORK   /   03 14", "S T I L L    H E R E")
    if cut.kind == "closing":
        return closing(i, "STILL HERE", "TACTICAL RPG    /    GAME CAPTURE")
    if cut.kind == "contact":
        return wall(prints, i)
    raise ValueError(cut.kind)


def exposed(cut, i, frame):
    if cut.kind in CARDS:
        return spread(frame, cut, i)
    if cut.kind in CLOSE:
        return detail(frame, cut, i)
    if cut.kind == "survey":
        return survey(frame, cut.take.stage, i / cut.duration)
    raise ValueError(cut.kind)


def take_frames(cut, movie):
    """Hold repeated frames without seeking backwards."""
    local = 0
    for tick, frame in enumerate(
        samples(movie, cut.first, cut.last - cut.first), cut.first
    ):
        while local < cut.duration and cut.tick(local) == tick:
            image = exposed(cut, local, frame)
            if cut.kind in (
                "floors",
                "rifle",
                "climb",
                "ladder",
                "pickup",
                "escape",
            ):
                stripe(image, local)
            yield image
            local += 1
    if local != cut.duration:
        raise EOFError(f"missing end of {cut.kind}")


def frames(rushes, prints):
    """Read each camera interval just once and hold the right source on slow beats."""
    for cut in REEL:
        if not cut.take:
            for i in range(cut.duration):
                yield art(cut, i, prints)
            continue
        movie, _ = rushes.capture(cut.take)
        yield from take_frames(cut, movie)


def render(out, rushes):
    """Deliver the trailer, subtitle sidecar and still, e.g. still-here.mp4."""
    validate(REEL, END)
    _, log = rushes.capture(ACTION)
    wave, subs = mix(
        out,
        "still-here",
        END,
        Soundtrack(MEDIA / "score.opus", cast(), field_radio(log), 0.55),
    )
    prints = list(contact_prints(rushes.game, out))
    master = out / "still-here.mp4"
    encode(master, (wave, subs), frames(rushes, prints), END)
    art(REEL[0], 42, []).save(master.with_suffix(".jpg"), quality=92)
