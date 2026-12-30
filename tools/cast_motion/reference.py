"""Measure existing PixelLab gestures and use the MakeHuman joint proportions."""

from dataclasses import dataclass
from functools import cache

import numpy as np
from choreograph import PAGES, SIDE, TARGET
from PIL import Image


@dataclass(frozen=True)
class Beats:
    """A measured contact clock shared across the eight views of a loadout."""

    spring: tuple
    climb: tuple
    lift: tuple
    kick: tuple
    sink: tuple
    advance: float


def series(role, action, row=0):
    """Track the crown, head centre and boot spread in an approved action."""
    with Image.open(TARGET / f"{role}-{action}.png") as sheet:
        alpha = np.asarray(sheet.getchannel("A"))
    crown, centre, span = [], [], []
    y = row * SIDE
    for index in range(PAGES[action]):
        x = index * SIDE
        v, u = np.where(alpha[y : y + SIDE, x : x + SIDE] > 128)
        top = v.min()
        feet = u[v > v.max() - 24]
        crown.append(float(top))
        centre.append(float(u[v < top + 25].mean()))
        span.append(float(np.ptp(feet)))
    return np.array(crown), np.array(centre), np.array(span)


def smooth(values):
    """Reduce single-frame noise without adding delay to a closed loop."""
    return tuple((np.roll(values, 1) + 2 * values + np.roll(values, -1)) / 4)


def envelope(values, span):
    """Keep the measured attack and return while registering both end poses."""
    motion = values - np.linspace(values[0], values[-1], len(values))
    return tuple(abs(motion / max(1, np.abs(motion).max())) * span)


@cache
def beats(role):
    """Share measured beats between all takes built from the same discipline."""
    head, _, feet = series(role, "pace")
    stairs, _, _ = series(role, "links")
    _, recoil, _ = series(role, "shoot")
    _, flinch, _ = series(role, "flinch")
    down, _, _ = series(role, "down")
    drop = np.maximum.accumulate(down - down[0])
    drop = np.convolve(np.pad(drop, 1, mode="edge"), [0.25, 0.5, 0.25], mode="valid")
    return Beats(
        smooth(head - head.min()),
        smooth(stairs - stairs.mean()),
        envelope(recoil, 1),
        envelope(flinch, 1),
        tuple((drop - drop[0]) / (drop[-1] - drop[0])),
        float(np.ptp(feet)),
    )


def measure_skeleton(data):
    """Measure a MakeHuman Core rest skeleton exported as head and tail pairs."""
    start = lambda joint: np.asarray(data[joint + ".L"][0])
    hip, knee, heel, toe = map(start, ("upperleg01", "lowerleg01", "foot", "toe1-2"))
    thigh = np.linalg.norm(hip - knee)
    leg = thigh + np.linalg.norm(knee - heel)
    return round(float(thigh / leg), 5), round(float((toe[2] - heel[2]) / leg), 5)
