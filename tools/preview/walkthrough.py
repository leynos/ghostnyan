#!/usr/bin/env -S uv run --script
# /// script
# requires-python = "==3.14.*"
# dependencies = ["pillow==12.3.0"]
# ///
"""Compose the stage walkthrough and the verified inference reel."""

import sys
from functools import lru_cache
from pathlib import Path
from PIL import Image, ImageDraw, ImageOps
from film import INK, GOLD, MINT, PAPER, RED, SIZE, closing, cover, label, ramp


def text(im, x, y, word, size=25, col=PAPER, mono=True, width=400):
    label(im, (x, y), word, size, col, mono=mono, limit=width)


@lru_cache(None)
def side(num, actor, title, keys, note):
    im = Image.new("RGB", (480, 1080), "#131b28")
    p = ImageDraw.Draw(im)
    p.polygon([(0, 0), (480, 0), (480, 380), (0, 440)], GOLD)
    for y in range(0, 415, 10):
        for x in range(0, 480, 10):
            r = int(4 * (x / 480) ** 2)
            if r and y < 430 - x / 8:
                p.ellipse((x - r, y - r, x + r, y + r), "#ed9d06")
    for i in range(6):
        x = 378 + i * 19
        p.polygon([(x, 0), (x + 9, 0), (x - 11, 95), (x - 20, 95)], INK)
    text(
        im, 24, 52, f"GN   /   UNIT   0{['ONYX', 'SILVER', 'COPPER', 'INDIGO'].index(actor) + 1}", 22, INK
    )
    text(im, 8, 92, actor, 108, "#fff0af", False, 451)
    a = (
        Image.open("examples/tenement/art/close-" + actor.lower() + ".png")
        .crop((0, 0, 192, 192))
        .convert("RGBA")
    )
    a = a.crop(a.getbbox())
    a = ImageOps.contain(a, (396, 365), Image.Resampling.NEAREST)
    im.paste(a, ((480 - a.width) // 2, 453 - a.height), a)
    p.polygon([(0, 460), (480, 402), (480, 413), (0, 471)], RED)
    text(im, 34, 498, f"0{num}  /  {actor}", 26, MINT)
    for j, line in enumerate(title.split("|")):
        text(im, 21, 551 + j * 74, line, 77, GOLD, False, 430)
    for j, line in enumerate(note.split("|")):
        text(im, 35, 733 + j * 39, line, 26)
    x = 35
    for k in keys.split():
        w = 26 + len(k) * 16
        p.rounded_rectangle((x, 892, x + w, 948), 6, fill=PAPER)
        text(im, x + 13, 907, k, 25, INK)
        x += w + 10
    text(im, 35, 1003, "INPUT   /   PLAYBACK", 21, "#95a6bd")
    return im


cues = [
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
]


def board(frame, i):
    im = Image.new("RGB", (1920, 1080), INK)
    im.paste(frame, (0, 50))
    cue = next(c for c in reversed(cues) if i >= c[0])
    im.paste(side(*cue[1:]), (1440, 0))
    p = ImageDraw.Draw(im)
    p.rectangle((0, 0, 1439, 49), "#202b39")
    text(im, 24, 13, "GHOST NYAN    /    GAMEPLAY   02", 22, GOLD, True, 600)
    text(im, 1030, 13, "TENEMENT    /    SEED 00", 22, PAPER)
    p.rectangle((0, 1035, 1439, 1041), "#334156")
    p.rectangle((0, 1035, int(i * 1440 / 625), 1041), MINT)
    for k in range(8):
        text(
            im,
            22 + k * 177,
            1050,
            ["BRIEF", "ATTACK", "RESERVE", "RESCUE", "POWER", "PICKUP", "REACT", "EXIT"][k],
            19,
            GOLD if k == cue[1] - 1 else "#8697af",
        )
    return im


def title(i, end=False):
    t = i / 25
    im = closing(min(0.74, t)) if end else cover(t)
    pen = ImageDraw.Draw(im)
    if end:
        text(im, 920, 591, "NO HOT WATER", 61, GOLD, False, 466)
        text(im, 937, 686, "OPERATION 01   /   CLEAR", 24, PAPER, True, 470)
    elif t > 0.58:
        pen.polygon([(56, 604), (634, 604), (622, 659), (44, 659)], INK)
        text(im, 72, 620, "02    /    GAMEPLAY     +     NO HOT WATER", 22, MINT, True, 530)
    if end and i > 64:
        im = Image.blend(im, Image.new("RGB", SIZE, INK), ramp((i - 64) / 15))
    return im.resize((1920, 1080), Image.Resampling.BILINEAR)


def write(im):
    sys.stdout.buffer.write(im.tobytes())


def frame():
    data = sys.stdin.buffer.read(1440 * 980 * 4)
    if len(data) != 1440 * 980 * 4:
        raise EOFError("Missing game frame")
    return Image.frombytes("RGBA", (1440, 980), data).convert("RGB")


def stage():
    for i in range(70):
        write(title(i))
    for i in range(625):
        im = board(frame(), i)
        write(im)
        write(im)
    for i in range(80):
        write(title(i, True))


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
    ("SHIELD", "WAIT", "NO CONTACT", "No sighting.\nNo report.\nThe shield holds."),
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
    ("SHIELD", "SUPPORT", "ALLY   /   8 HP", "The shield moves\ntowards the wounded\nrifle guard."),
    ("LOADER", "SEARCH", "MEMORY   /   R01", "It checks Copper’s\nold tile. She is\nalready downstairs."),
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
    foot = y - round(56 * (1 - min(1, tick / 8)))
    im.paste(robot, (x - 67, foot - 134), robot)


def inference():
    for n, (actor, title, tag, note) in enumerate(STEPS):
        for tick in range(18):
            im = Image.new("RGB", (1920, 1080), INK)
            im.paste(frame(), (0, 50))
            pen = ImageDraw.Draw(im, "RGBA")
            colour = RED if actor in ("MILITIA", "SHIELD", "LOADER") else MINT
            pen.rectangle((1440, 0, 1919, 1079), "#192330")
            pen.polygon([(1440, 0), (1920, 0), (1920, 296), (1440, 352)], colour)
            text(im, 1470, 35, f"DECISION  {n:02} / 19", 24, INK)
            text(im, 1463, 92, actor, 100, INK, False, 420)
            text(im, 1468, 228, tag, 25, INK)
            text(im, 1464, 388, title, 77, GOLD, False, 422)
            for j, line in enumerate(note.splitlines()):
                text(im, 1472, 529 + 43 * j, line, 29, PAPER, True, 424)
            text(im, 1470, 761, "DBSP   /   MATCH TOTALS", 23, MINT)
            for j, (name, v) in enumerate(
                [("CANDIDATES", 33), ("PRUNED", 14), ("EXPANDED", 3), ("REGRET", 0)]
            ):
                text(im, 1472, 815 + j * 53, name, 24)
                text(im, 1824, 815 + j * 53, str(v), 25, GOLD)
            text(im, 25, 12, "GHOST NYAN    /    INFERENCE + SELF-PLAY", 23, GOLD, True, 900)
            text(im, 1074, 12, "TRACE   /   SEED 02", 22, MINT)
            pen.rectangle((0, 1035, round(1440 * (18 * n + tick + 1) / 360), 1041), colour)
            text(
                im,
                20,
                1050,
                "01    NO HOT WATER      /      OBSERVER LOG      /      REPLAY CHECKED AT EVERY ORDER",
                19,
                PAPER,
                True,
                1400,
            )
            if n in (10, 18):
                # Project the recorded contact at (16,-1,1) in the right wing.
                x, y = 1016, 50 + 294
                r = 56 + max(0, 6 - tick) * 3
                for sign in (-1, 1):
                    pen.line((x + sign * r, y, x, y - 28, x - sign * r, y), GOLD, 3)
                    pen.line((x + sign * r, y, x, y + 28, x - sign * r, y), GOLD, 3)
                if n == 18:
                    memory(im, tick, x, y)
                pen.line((x - 48, y, x - 115, y + 78, x - 352, y + 78), GOLD, 3)
                pen.rectangle((x - 352, y + 79, x - 110, y + 121), INK)
                text(im, x - 339, y + 89, "LAST SEEN   R01" if n == 18 else "CONTACT   R01", 21, GOLD)
            for _ in range(3):
                write(im)
    if sys.stdin.buffer.read(1):
        raise ValueError("extra game frames")


if __name__ == "__main__":
    {"stage": stage, "inference": inference}[sys.argv[1]]()
