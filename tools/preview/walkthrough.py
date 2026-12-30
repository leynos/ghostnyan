#!/usr/bin/env -S uv run --script
# /// script
# requires-python = "==3.14.*"
# dependencies = ["pillow==12.3.0"]
# ///
"""Compose the stage walkthrough and the verified inference reel."""

import sys
from functools import lru_cache
from pathlib import Path
from typing import NamedTuple
from PIL import Image, ImageDraw, ImageOps
from film import TypeStyle, INK, GOLD, MINT, PAPER, RED, SIZE, closing, cover, label, ramp


class TextStyle(NamedTuple):
    size: int = 25
    colour: str = PAPER
    mono: bool = True
    width: int = 400


class Cue(NamedTuple):
    start: int
    number: int
    actor: str
    title: str
    keys: str
    note: str


def text(im, position, word, style=TextStyle()):
    label(im, position, word, TypeStyle(style.size, style.colour, mono=style.mono, limit=style.width))


def gold_screen(im):
    pen = ImageDraw.Draw(im)
    pen.polygon([(0, 0), (480, 0), (480, 380), (0, 440)], GOLD)
    for y in range(0, 415, 10):
        for x in range(0, 480, 10):
            radius = int(4 * (x / 480) ** 2)
            if radius and y < 430 - x / 8:
                pen.ellipse((x - radius, y - radius, x + radius, y + radius), "#ed9d06")
    for i in range(6):
        x = 378 + i * 19
        pen.polygon([(x, 0), (x + 9, 0), (x - 11, 95), (x - 20, 95)], INK)


def portrait(im, actor):
    face = (
        Image.open("examples/tenement/art/close-" + actor.lower() + ".png")
        .crop((0, 0, 192, 192))
        .convert("RGBA")
    )
    face = face.crop(face.getbbox())
    face = ImageOps.contain(face, (396, 365), Image.Resampling.NEAREST)
    im.paste(face, ((480 - face.width) // 2, 453 - face.height), face)


def keycaps(im, keys):
    pen = ImageDraw.Draw(im)
    x = 35
    for key in keys.split():
        width = 26 + len(key) * 16
        pen.rounded_rectangle((x, 892, x + width, 948), 6, fill=PAPER)
        text(im, (x + 13, 907), key, TextStyle(25, INK))
        x += width + 10


@lru_cache(None)
def side(cue):
    im = Image.new("RGB", (480, 1080), "#131b28")
    gold_screen(im)
    text(
        im,
        (24, 52),
        f"GN   /   UNIT   0{['ONYX', 'SILVER', 'COPPER', 'INDIGO'].index(cue.actor) + 1}",
        TextStyle(22, INK),
    )
    text(im, (8, 92), cue.actor, TextStyle(108, "#fff0af", False, 451))
    portrait(im, cue.actor)
    ImageDraw.Draw(im).polygon([(0, 460), (480, 402), (480, 413), (0, 471)], RED)
    text(im, (34, 498), f"0{cue.number}  /  {cue.actor}", TextStyle(26, MINT))
    for j, line in enumerate(cue.title.split("|")):
        text(im, (21, 551 + j * 74), line, TextStyle(77, GOLD, False, 430))
    for j, line in enumerate(cue.note.split("|")):
        text(im, (35, 733 + j * 39), line, TextStyle(26))
    keycaps(im, cue.keys)
    text(im, (35, 1003), "INPUT   /   PLAYBACK", TextStyle(21, "#95a6bd"))
    return im


cues = tuple(Cue(*entry) for entry in [
    (0, 1, "ONYX", "NO HOT|WATER", "1", "Save two residents.|Get the registry.|Reach the exit."),
    (
        30,
        2,
        "INDIGO",
        "PICK THE|TARGET",
        "4 A A P",
        "Switch to Indigo.|Aim at the rifle.|Dial up to surge.",
    ),
    (75, 2, "INDIGO", "TAKE THE|SHOT", "CLICK ENTER", "70% to hit.|40 AP to fire.|35 heat on use."),
    (108, 2, "INDIGO", "RIFLE|DISABLED", "ENTER", "The guard survives.|His rifle takes|43 damage."),
    (135, 3, "INDIGO", "HOLD THE|ANGLE", "G", "Reserve 20 AP for|one shot during|the enemy phase."),
    (170, 4, "ONYX", "FIRST|RESCUE", "1 CLICK ENTER", "Move Onyx onto|the gold diamond.|Cost  16 AP"),
    (253, 4, "ONYX", "SECOND|RESCUE", "CLICK ENTER", "Go around the|boiler and reach|the second tenant."),
    (302, 4, "ONYX", "BOTH|SAFE", "ENTER", "Two residents out.|Onyx still has|50 AP available."),
    (
        331,
        5,
        "SILVER",
        "CUT THE|POWER",
        "2 CLICK ENTER",
        "22 AP to move.|40 AP to switch|off the circuit.",
    ),
    (389, 5, "SILVER", "LOADER|OFFLINE", "ENTER", "The loader stays|on the deck but|cannot fire."),
    (
        417,
        6,
        "COPPER",
        "TAKE THE|STAIRS",
        "3 CLICK ENTER",
        "Reach the registry|on the upper deck.|Cost  32 AP",
    ),
    (485, 6, "COPPER", "REGISTRY|SECURED", "SPACE", "End the phase.|Indigo is still|covering the exit."),
    (517, 7, "COPPER", "REACTION|FIRE", "SPACE", "Indigo fires.|The shield guard|loses 18 HP."),
    (543, 8, "COPPER", "GET BACK|DOWN", "CLICK ENTER", "Follow the route|down the stairs.|Cost  44 AP"),
    (579, 8, "COPPER", "FINAL|STEP", "CLICK ENTER", "One diagonal move|to extraction.|Cost  6 AP"),
    (592, 8, "COPPER", "MISSION|CLEAR", "ENTER", "Registry secured.|Both tenants safe.|Two rounds."),
])


def board(frame, i):
    im = Image.new("RGB", (1920, 1080), INK)
    im.paste(frame, (0, 50))
    cue = next(c for c in reversed(cues) if i >= c.start)
    im.paste(side(cue), (1440, 0))
    p = ImageDraw.Draw(im)
    p.rectangle((0, 0, 1439, 49), "#202b39")
    text(im, (24, 13), "GHOST NYAN    /    GAMEPLAY   02", TextStyle(22, GOLD, True, 600))
    text(im, (1030, 13), "TENEMENT    /    SEED 00", TextStyle(22))
    p.rectangle((0, 1035, 1439, 1041), "#334156")
    p.rectangle((0, 1035, int(i * 1440 / 625), 1041), MINT)
    for k in range(8):
        text(
            im,
            (22 + k * 177, 1050),
            ["BRIEF", "ATTACK", "RESERVE", "RESCUE", "POWER", "PICKUP", "REACT", "EXIT"][k],
            TextStyle(19, GOLD if k == cue.number - 1 else "#8697af"),
        )
    return im


def title(i, end=False):
    t = i / 25
    im = closing(min(0.74, t)) if end else cover(t)
    pen = ImageDraw.Draw(im)
    if end:
        text(im, (920, 591), "NO HOT WATER", TextStyle(61, GOLD, False, 466))
        text(im, (937, 686), "OPERATION 01   /   CLEAR", TextStyle(24, PAPER, True, 470))
    elif t > 0.58:
        pen.polygon([(56, 604), (634, 604), (622, 659), (44, 659)], INK)
        text(im, (72, 620), "02    /    GAMEPLAY     +     NO HOT WATER", TextStyle(22, MINT, True, 530))
    if end and i > 64:
        im = Image.blend(im, Image.new("RGB", SIZE, INK), ramp((i - 64) / 15))
    return im.resize((1920, 1080), Image.Resampling.BILINEAR)


def write(im, send):
    send(im.tobytes())


def frame(source):
    data = source.read(1440 * 980 * 4)
    if len(data) != 1440 * 980 * 4:
        raise EOFError("Missing game frame")
    return Image.frombytes("RGBA", (1440, 980), data).convert("RGB")


def stage(source=None, send=None):
    source = source if source is not None else sys.stdin.buffer
    send = send if send is not None else sys.stdout.buffer.write
    for i in range(70):
        write(title(i), send)
    for i in range(625):
        im = board(frame(source), i)
        write(im, send)
        write(im, send)
    for i in range(80):
        write(title(i, True), send)
    if source.read(1):
        raise ValueError("extra game frames")


# Keep these cuts in lockstep with inference.trace. The Rust exporter checks it.
STEPS = [
    ("DEPLOY", "SELF-PLAY", "SQUAD   /   AUTO", "Two policies. One map.\nNo human commands."),
    ("ONYX", "RESCUE 01", "MOVE   /   16 AP", "Onyx reaches the\nfirst resident."),
    ("ONYX", "RESCUE 02", "MOVE   /   34 AP", "The second rescue\nleaves her beside\nthe rifle guard."),
    (
        "COPPER",
        "PICKUP",
        "MOVE   /   86 AP",
        "Copper takes the\nregistry upstairs.\nThe loader sees her.",
    ),
    ("ONYX", "RESERVE", "HOLD   /   20 AP", "Onyx keeps one shot\nfor the enemy turn."),
    ("SILVER", "RESERVE", "HOLD   /   20 AP", "Silver covers the\nroute home."),
    ("INDIGO", "RESERVE", "HOLD   /   20 AP", "Indigo also holds.\nCopper has only\n14 AP left."),
    (
        "DBSP",
        "INFERENCE",
        "END   /   ROUND 01",
        "Join what each unit\ncan see with what\nits gear can do.",
    ),
    ("MILITIA", "CONTACT", "SIGHT   /   ONYX", "Onyx reacts first.\nThe guard takes 26\nand returns 18."),
    ("SHIELD", "SEARCH", "MEMORY   /   R01", "Copper passed by.\nThe shield checks\nher last position."),
    (
        "LOADER",
        "FIRE",
        "SIGHT   /   COPPER",
        "It hits for 18 and\nremembers the tile\non the upper deck.",
    ),
    ("COPPER", "RETREAT", "MOVE   /   100 AP", "Copper breaks sight.\nOne step short of\nextraction."),
    ("ONYX", "RESERVE", "HOLD   /   20 AP", "Onyx covers the\nsecond withdrawal."),
    ("SILVER", "RESERVE", "HOLD   /   20 AP", "Silver holds again.\nNo target in view\nmeans no shot."),
    ("INDIGO", "RESERVE", "HOLD   /   20 AP", "A reserve expires\nif nobody crosses\nher firing line."),
    (
        "DBSP",
        "UPDATE",
        "END   /   ROUND 02",
        "Retract stale shots.\nKeep dated contacts\nfor investigation.",
    ),
    ("MILITIA", "CONTACT", "SIGHT   /   ONYX", "Another exchange.\nThe guard survives\nwith just 8 HP."),
    ("SHIELD", "SEARCH", "MEMORY   /   R02", "The shield checks\na fresh sighting\non the street."),
    ("LOADER", "SEARCH", "MEMORY   /   R02", "It checks Copper’s\nold tile. She is\nalready downstairs."),
    (
        "COPPER",
        "EXTRACT",
        "MOVE   /   4 AP",
        "Two residents safe.\nRegistry recovered.\nReplay verified.",
    ),
]


def memory(im, tick, x, y):
    """Illustrate the privileged loader step recorded in decisions 10 and 18."""
    strip = Image.open("examples/tenement/art/walker.png").convert("RGBA")
    start = 192 * ((tick // 3) % 4)
    robot = strip.crop((start, 0, start + 192, 192)).resize((134, 134), Image.Resampling.LANCZOS)
    x += round(112 * (1 - min(1, tick / 8)))
    im.paste(robot, (x - 67, y - 134), robot)


def inference_totals(im):
    text(im, (1470, 761), "DBSP   /   MATCH TOTALS", TextStyle(23, MINT))
    for j, (name, value) in enumerate(
        [("CANDIDATES", 27), ("PRUNED", 12), ("EXPANDED", 3), ("REGRET", 0)]
    ):
        text(im, (1472, 815 + j * 53), name, TextStyle(24))
        text(im, (1824, 815 + j * 53), str(value), TextStyle(25, GOLD))


def inference_contact(im, pen, n, tick):
    # Copper passes (14,-1,1) during extraction after pickup at (16,-1,1).
    x, y = (904, 50 + 238) if n == 18 else (1016, 50 + 294)
    radius = 56 + max(0, 6 - tick) * 3
    for sign in (-1, 1):
        pen.line((x + sign * radius, y, x, y - 28, x - sign * radius, y), GOLD, 3)
        pen.line((x + sign * radius, y, x, y + 28, x - sign * radius, y), GOLD, 3)
    if n == 18:
        memory(im, tick, x, y)
    pen.line((x - 48, y, x - 115, y + 78, x - 352, y + 78), GOLD, 3)
    pen.rectangle((x - 352, y + 79, x - 110, y + 121), INK)
    text(im, (x - 339, y + 89), "LAST SEEN   R02" if n == 18 else "CONTACT   R01", TextStyle(21, GOLD))


def inference_frame(raw, n, tick, step):
    actor, title, tag, note = step
    im = Image.new("RGB", (1920, 1080), INK)
    im.paste(raw, (0, 50))
    pen = ImageDraw.Draw(im, "RGBA")
    colour = RED if actor in ("MILITIA", "SHIELD", "LOADER") else MINT
    pen.rectangle((1440, 0, 1919, 1079), "#192330")
    pen.polygon([(1440, 0), (1920, 0), (1920, 296), (1440, 352)], colour)
    text(im, (1470, 35), f"DECISION  {n:02} / 19", TextStyle(24, INK))
    text(im, (1463, 92), actor, TextStyle(100, INK, False, 420))
    text(im, (1468, 228), tag, TextStyle(25, INK))
    text(im, (1464, 388), title, TextStyle(77, GOLD, False, 422))
    for j, line in enumerate(note.splitlines()):
        text(im, (1472, 529 + 43 * j), line, TextStyle(29, PAPER, True, 424))
    inference_totals(im)
    text(im, (25, 12), "GHOST NYAN    /    INFERENCE + SELF-PLAY", TextStyle(23, GOLD, True, 900))
    text(im, (1074, 12), "TRACE   /   SEED 02", TextStyle(22, MINT))
    pen.rectangle((0, 1035, round(1440 * (18 * n + tick + 1) / 360), 1041), colour)
    text(
        im, (20, 1050),
        "01    NO HOT WATER      /      OBSERVER LOG      /      REPLAY CHECKED AT EVERY ORDER",
        TextStyle(19, PAPER, True, 1400),
    )
    if n in (10, 18):
        inference_contact(im, pen, n, tick)
    return im


def inference(source=None, send=None):
    source = source if source is not None else sys.stdin.buffer
    send = send if send is not None else sys.stdout.buffer.write
    for n, step in enumerate(STEPS):
        for tick in range(18):
            im = inference_frame(frame(source), n, tick, step)
            for _ in range(3):
                write(im, send)
    if source.read(1):
        raise ValueError("extra game frames")


if __name__ == "__main__":
    {"stage": stage, "inference": inference}[sys.argv[1]]()
