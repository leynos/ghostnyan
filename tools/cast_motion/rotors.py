"""Animate Hornet's ducted fans, bank into travel and settle onto its skids."""

import math

from PIL import ImageDraw, ImageEnhance

from .paint import point, turn
from .reference import beats
from .stride import TRACKS, Camera
from .wardrobe import source

# Only paint the visible fans. The housing hides the fourth one in profile.
FANS = (
    ((-16, 103), (-25, 84), (5, 70)),
    ((-29, 102), (13, 106), (-19, 78), (27, 83)),
    ((-20, 103), (20, 103), (-24, 78), (25, 78)),
    ((-12, 108), (29, 102), (-25, 83), (19, 77)),
    ((11, 102), (25, 83), (-7, 71)),
    ((-24, 106), (16, 102), (-29, 80), (34, 75)),
    ((-22, 100), (22, 100), (-29, 76), (30, 75)),
    ((-10, 97), (29, 102), (-29, 77), (14, 70)),
)


def blades(picture, view, phase):
    """Counter-rotate the paired fans inside their elliptical rims."""
    draw = ImageDraw.Draw(picture)
    for index, (x, y) in enumerate(FANS[view]):
        angle = (-1 if index % 2 else 1) * phase + index * 1.5
        for i in range(3):
            a = angle + math.tau * i / 3
            u = (x + 8 * math.cos(a), y + 4 * math.sin(a))
            draw.line([point(x, y), point(*u)], fill=(101, 95, 100, 255), width=2)
        u, v = point(x, y)
        draw.ellipse((u - 2, v - 1, u + 1, v + 1), fill=(160, 149, 141, 255))


def bank(action, tick):
    """Translate the rotor clock into pitch, altitude and lateral drift."""
    cycle = tick * math.pi / 6
    if action in TRACKS:
        pitch = -2 if action == "rungs" else -8
        return pitch + 2 * math.sin(cycle), 2 * math.sin(cycle), 0
    if action == "rest":
        return math.cos(cycle) * 1.3, 2.4 * math.sin(cycle), 0
    if action == "down":
        sink = beats("walker").sink[tick]
        return -10 * math.sin(math.pi * sink), 49 * sink, 0
    if action == "fire":
        recoil = beats("walker").lift[tick]
        return 7 * recoil, -3 * recoil, -5 * recoil
    if action == "hurt":
        impact = beats("walker").kick[tick]
        return -14 * impact, 8 * impact, -6 * impact
    if action in ("reach", "radio"):
        return -tick * 1.5, tick * 1.75, 0
    raise ValueError(f"invalid flight cue {action}")


def hover(view, action, tick):
    """Keep the ground pivot at zero even when the body loses power."""
    pose = source("35b", view).copy()
    clock = tick if action != "down" else 10 * (1 - (1 - tick / 10) ** 2)
    blades(pose, view, clock * math.pi / 6)
    if action == "down":
        pose = ImageEnhance.Brightness(pose).enhance(
            1 - 0.48 * beats("walker").sink[tick]
        )
    pitch, drop, drift = bank(action, tick)
    camera = Camera(view)
    offset = (
        round(camera.horizontal * drift),
        round(drop + camera.forward * drift / 2),
    )
    angle = pitch * (camera.horizontal + camera.forward * 0.35)
    return turn(pose, (0, 84), angle, offset)
