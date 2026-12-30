"""Paint small, transparent details projected onto the same plane as the paving."""

from math import cos, pi, sin
from random import Random

from .inlays import Inlay
from .wear import VARIANTS

INK = "#080d18ae"
GLINT = "#bcd4cc8e"


def scatter(rng, count, spread=0.26):
    """Draw from a local cluster instead of evenly distributing marks."""
    a, b = rng.uniform(-0.2, 0.2), rng.uniform(-0.2, 0.2)
    for _ in range(count):
        yield a + rng.gauss(0, spread), b + rng.gauss(0, spread)


def polygon(x, y, a, b):
    return [(x - a, y - b), (x + a, y - b), (x + a, y + b), (x - a, y + b)]


def fracture(art, rng):
    """Follow a centre fracture with a few displaced hairline branches."""
    slope = rng.uniform(-0.45, 0.45)
    prev = None
    for i in range(-9, 10):
        x = i / 12
        y = x * slope + sin(i * 0.8) * 0.074 + rng.uniform(-0.06, 0.06)
        if prev:
            a, b = prev
            art.line("#cac7a858", 1, (a + 0.012, b + 0.012), (x + 0.012, y + 0.012))
            art.line(INK, 1 + (abs(i) < 4), (a, b), (x, y))
        if rng.random() < 0.24:
            turn = rng.choice([1, -1])
            art.line(
                "#0f13268b",
                1,
                (x, y),
                (x + 0.05, y + 0.11 * turn),
                (x - 0.08, y + 0.28 * turn),
            )
        prev = x, y


def paper(art, rng):
    """Make a cluster of dropped forms, folded corners and thermal receipts."""
    for x, y in scatter(rng, rng.randrange(2, 5)):
        a, b = rng.uniform(0.03, 0.117), rng.uniform(0.065, 0.152)
        c = rng.choice(["#d1a471ae", "#f3ecd2c2", "#8fb2b4a6", "#c36b4690"])
        art.poly(INK, *polygon(x + 0.018, y + 0.018, a, b))
        art.poly(
            c,
            (x - a, y - b),
            (x + a, y - b * 0.9),
            (x + a, y + b * 0.5),
            (x + a * 0.4, y + b),
            (x - a, y + b),
        )
        art.line(
            "#39293c80", 1, (x - a * 0.6, y - b * 0.45), (x + a * 0.7, y - b * 0.45)
        )
        art.line("#f9ecce95", 1, (x + a, y + b * 0.5), (x + a * 0.4, y + b))


def leaves(art, rng):
    """Scatter curled angular leaves with cold undersides and warm tips."""
    for x, y in scatter(rng, 18, 0.31):
        a, b = rng.uniform(-0.09, 0.09), rng.uniform(0.028, 0.076)
        art.line(
            "#101a1e9f", 3, (x - a + 0.01, y - b + 0.018), (x + a + 0.015, y + b + 0.04)
        )
        art.poly(
            rng.choice(["#977235bb", "#d8893ab0", "#826531d9", "#b2563789"]),
            (x - a, y - b),
            (x - b * 0.57, y + a * 0.65),
            (x + a, y + b),
            (x + b * 0.56, y - a * 0.4),
        )
        art.line("#fed88480", 1, (x, y), (x + a, y + b))


def tuft(art, rng):
    """Grow weeds from an expansion joint in a disused courtyard."""
    for x, y in scatter(rng, 4):
        u, v = art.point(x, y)
        for _ in range(16):
            dx, dy = rng.randint(-9, 9), rng.randint(2, 13)
            colour = rng.choice(["#2b4029d0", "#78804ba0", "#94a150be", "#151f16de"])
            art.pen.line(
                (u, v, u + dx * 0.48, v - dy * 0.66, u + dx, v - dy), colour, 1
            )


def _slick(art, rng, axes, inks):
    """Layer an uneven oil or water film and a broken leading edge."""
    a, b = axes
    body, lip = inks
    wave = rng.uniform(0, 5)
    points = []
    for i in range(68):
        t = i * 2 * pi / 68
        r = (
            0.78
            + 0.07 * sin(t * 7 + wave)
            + 0.14 * cos(t * 4)
            + rng.uniform(-0.06, 0.06)
        )
        points.append((a * r * cos(t), b * r * sin(t)))
    art.poly(body, *points)
    for i in range(1, 20, 5):
        art.line(lip, 1, *points[i : i + 4])


def water(art, rng):
    """Break a reflected strip of sky and a nearby sodium light into ripples."""
    a, b = rng.uniform(0.45, 1), rng.uniform(0.43, 0.81)
    _slick(art, rng, (a, b), ("#040b1dc9", "#84afb7a8"))
    _slick(art, rng, (a * 0.91, b * 0.94), ("#2043669b", "#2e688da8"))
    for i in range(22):
        x, y = art.point(
            rng.uniform(-a * 0.35, a * 0.35), rng.uniform(-b * 0.49, b * 0.49)
        )
        art.pen.line((x - 4, y, x + rng.randint(2, 10), y), "#92def34c", 1)
        if i < 7:
            v = art.image.height // 2 + 2 * i - 8
            art.pen.line((106 + i % 3, v, 113 + i % 2, v), "#ffbd6879", 1)


def grease(art, rng):
    _slick(art, rng, (0.74, 0.68), ("#06091ac8", "#515c76ad"))
    _slick(art, rng, (0.41, 0.58), ("#17122e9e", "#8fa96e87"))
    for x, y in scatter(rng, 25, 0.38):
        u, v = art.point(x, y)
        art.pen.ellipse((u - 2, v - 1, u + 2, v + 1), INK)


def splashes(art, rng):
    for x, y in scatter(rng, 28):
        u, v = art.point(x, y)
        size = rng.choice([1, 1, 3, 4, 8])
        art.pen.ellipse((u - size, v - size / 2, u + size, v + size / 2), "#0b294865")
        art.pen.line((u - size * 0.72, v, u - 1, v + size / 3), "#d6fff698", 1)


def scrape(art, rng):
    for x, y in scatter(rng, 15, 0.12):
        length = rng.uniform(0.08, 0.48)
        art.line(
            rng.choice([INK, GLINT, "#98695187"]), 1, (x, y), (x + length, y - 0.04)
        )


def dust(art, rng):
    for x, y in scatter(rng, 62, 0.27):
        u, v = art.point(x, y)
        c = rng.choice([INK, "#434a4788", "#bb997272"])
        art.pen.line((u, v, u + rng.randrange(1, 4), v + 1), c)


def rust(art, rng):
    for x, y in scatter(rng, 67, 0.18):
        a = rng.uniform(0.02, 0.12)
        art.poly(
            rng.choice(["#98491c59", "#872a127d", "#52251e78", "#a3642c59"]),
            *polygon(x, y, a, a * 0.53),
        )


def bolts(art, rng):
    for x, y in scatter(rng, 6):
        u, v = art.point(x, y)
        art.pen.ellipse((u - 2, v - 1, u + 3, v + 2), INK)
        art.pen.line((u - 2, v - 1, u + 2, v - 1), GLINT)
        art.pen.line((u, v + 1, u + 3, v + 3), "#191719ac", 2)


def patch(art, rng):
    """Seat a replacement slab on the exact 2:1 joint lines."""
    art.poly(
        rng.choice(["#7d798733", "#221e2563", "#100e1852"]),
        *polygon(0, 0, 0.495, 0.495),
    )
    art.line("#bbad8a51", 1, (-0.49, 0.49), (-0.49, -0.49), (0.49, -0.49))
    dust(art, rng)


def inset(art, rng):
    patch(art, rng)
    art.line("#c1b3984a", 1, *polygon(0, 0, 0.416, 0.416), (-0.416, -0.416))
    art.poly("#8c886643", *polygon(0, 0, 0.127, 0.127))


def drain(art, rng):
    x, y = rng.choice([-0.16, 0, 0.14]), rng.choice([-0.14, 0.1, 0.16])
    art.poly("#706859a8", *polygon(x, y, 0.23, 0.27))
    art.poly("#070b15fa", *polygon(x, y, 0.2, 0.23))
    for i in range(-3, 4):
        art.line("#4c5561ed", 3, (x + i * 0.053, y - 0.21), (x + i * 0.053, y + 0.21))
        art.line("#a899879e", 1, (x + i * 0.053, y - 0.21), (x + i * 0.053, y + 0.21))
    bolts(art, rng)


def lead(art, rng):
    """Curl one grounded power cable from the back of its supporting cell."""
    a = rng.uniform(0.17, 0.29)
    path = [(-0.5, 0.02), (-0.3, -0.02), (-0.25, -0.17)]
    for i in range(77):
        t = i * 0.116
        path.append(
            (
                0.04 - 0.27 * cos(t) + 0.13 * sin(t * 0.66),
                a * sin(t) - 0.16 + 0.32 * i / 76,
            )
        )
    path.extend([(0.46, 0.23), (0.61, 0.17), (0.73, 0.27)])
    art.line("#050711ac", 6, *path)
    art.line("#241b24", 4, *path)
    art.line(rng.choice(["#c98944bf", "#758598bd", "#ac4d37da"]), 1, *path)
    art.line("#101429", 6, (0.67, 0.22), path[-1])
    art.line("#db9c57", 2, (0.71, 0.22), path[-1])


def build(output):
    """Bake each trace on its own 2 × 2 transparent sheet."""
    for draw in (
        fracture,
        paper,
        leaves,
        tuft,
        water,
        grease,
        splashes,
        scrape,
        dust,
        rust,
        bolts,
        patch,
        inset,
        drain,
        lead,
    ):
        for variant in range(VARIANTS):
            art = Inlay(2)
            draw(art, Random(f"{draw.__name__}/{variant}"))
            art.image.save(output / f"d.{draw.__name__}{variant}.png")
