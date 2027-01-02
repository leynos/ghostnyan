"""Sequence venue-specific elevation strips in three-cell Voxel Forge bays."""

from random import Random

# Each strip has four interchangeable bays. Register a row here once, then use
# its family name in Site.wall. Isolated PixelLab panels remain available.
SHEETS = {
    "home": ("brickwork", "flat", "lido", "ward"),
    "street": ("estate", "boutique", "parking", "platform"),
    "foundry": ("dispatch", "relay", "scrapyard", "forge"),
    "velvet": ("court", "exhibit", "boxes", "salon"),
    "utility": ("waterworks", "gas", "oilfield", "substation"),
    "gardens": ("garden", "boardwalk", "market", "marble"),
    "harbour": ("bascule", "stadium", "freight", "terminal"),
    "landings": ("pavilion", "venue", "hold", "cells"),
}
FAMILIES = {key for sheet in SHEETS.values() for key in sheet}
# Pair two quieter panels with a rarer illuminated or damaged one. The fourth
# panel is a focal point such as a door. Avoid placing two focal points together.
ORDER = {
    "brickwork": (0, 2, 3, 1),
    "flat": (3, 0, 2, 1),
    "lido": (0, 3, 2, 1),
    "ward": (0, 2, 1, 3),
    "estate": (0, 3, 2, 1),
    "boutique": (2, 0, 1, 3),
    "parking": (0, 2, 3, 1),
    "platform": (0, 3, 2, 1),
    "dispatch": (0, 3, 2, 1),
    "relay": (2, 0, 1, 3),
    "scrapyard": (0, 2, 1, 3),
    "forge": (0, 3, 2, 1),
    "court": (0, 3, 2, 1),
    "exhibit": (0, 2, 3, 1),
    "boxes": (0, 3, 2, 1),
    "salon": (0, 1, 3, 2),
    "waterworks": (0, 2, 1, 3),
    "gas": (0, 2, 3, 1),
    "oilfield": (0, 2, 1, 3),
    "substation": (0, 3, 2, 1),
    "garden": (0, 1, 2, 3),
    "boardwalk": (0, 3, 2, 1),
    "market": (0, 3, 2, 1),
    "marble": (0, 2, 3, 1),
    "bascule": (0, 3, 2, 1),
    "stadium": (0, 3, 2, 1),
    "freight": (0, 3, 2, 1),
    "terminal": (0, 1, 3, 2),
    "pavilion": (0, 2, 3, 1),
    "venue": (0, 2, 3, 1),
    "hold": (0, 1, 2, 3),
    "cells": (0, 2, 3, 1),
}


def _positions(count, rng):
    """Space features unevenly and alternate plain surfaces through the gaps."""
    quiet = rng.randrange(2)
    next_light = rng.randrange(min(3, count))
    for index in range(count):
        if index == next_light:
            yield 2
            next_light += rng.randint(3, 5)
        else:
            yield quiet
            quiet = 1 - quiet


def course(name, placement, count, previous):
    """Compose a wall run while varying neighbours across bays and floors."""
    if count < 1:
        raise ValueError("empty elevation")
    if name not in FAMILIES:
        return [name] * count
    origin, side = placement
    rng = Random(f"{name}/{origin}/{int(side)}")
    choices = _choices(count, rng)
    return _panels(name, placement, previous, choices)


def patterned(name, count, pattern):
    """Reject unregistered manual elevations before committing any panels."""
    if count < 1:
        raise ValueError("empty elevation")
    choices = "012345" if name == "garden" else "0123"
    valid = name in FAMILIES and len(pattern) == count and set(pattern) <= set(choices)
    if not valid:
        raise ValueError(f"invalid {name} wall sequence: {pattern}")
    return [name + mark for mark in pattern]


def _choices(count, rng):
    """Reserve one focal bay after drawing the original quiet/light sequence."""
    choices = (
        list(_positions(count, rng)) if count > 2 else rng.sample([0, 1, 2], count)
    )
    if count > 2:
        points = [i for i, v in enumerate(choices) if v == 2]
        choices[rng.choice(points)] = 3
    return choices


def _panels(name, placement, previous, choices):
    """Avoid repeated panes against neighbouring levels and prior bays."""
    origin, side = placement
    x, y, z = origin
    dx, dy = (0, 3) if side else (3, 0)
    panels = []
    before = previous.get((x - dx, y - dy, z, side))
    for choice in choices:
        below = previous.get((x, y, z - 1, side))
        above = previous.get((x, y, z + 1, side))
        order = (choice, 0, 1, 2, 3)
        candidates = (f"{name}{ORDER[name][n]}" for n in order)
        panel = next(key for key in candidates if key not in (before, below, above))
        panels.append(panel)
        before = panel
        x += dx
        y += dy
    return panels
