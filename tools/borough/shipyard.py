"""Weather the vehicle ferry and its covered concourse on the district lattice."""

from math import cos, pi, sin
from random import Random

import numpy as np
from PIL import Image

from .helix import glow
from .relief import Relief

INK = "#0e101e"
STEEL = ("#292b36", "#191d2b", "#5d6573")
PAINT = ("#c0602b", "#964225", "#e18445")
RUBBER = ("#10101b", "#0b0c14", "#343844")


def finish(model, source):
    """Use the PixelLab oxide swatch to break up flat paint on a finished hull."""
    with Image.open(source / "rust.png") as tile:
        oxide = np.asarray(tile.convert("L"), float)
    oxide -= oxide.mean()
    rgba = np.asarray(model.image).copy()
    height, width, _ = rgba.shape
    y, x = np.ogrid[:height, :width]
    rng = np.random.default_rng(2811)
    salt = oxide[(y // 3) % 64, (x // 2) % 64] * 0.34 + rng.normal(
        0, 5, size=(height, width)
    )
    if height > 400:
        damp = oxide[((y - x // 2) // 11) % 64, ((y * 2 + x) // 21) % 64]
        salt += damp * 0.33
        shade = 0.82 + 0.17 * np.sin((x + 2 * y) / 143) + 0.055 * np.cos(x / 57)
        windows = rgba[:, :, 0] > 196
        rgba[:, :, :3] = np.clip(
            rgba[:, :, :3] * np.where(windows, 0.94, shade)[:, :, None], 0, 255
        )
    salt[rgba[:, :, 3] == 0] = 0
    rgba[:, :, :3] = np.clip(rgba[:, :, :3] + salt[:, :, None], 0, 255)
    return Image.fromarray(rgba)


def rail(m, span, z, count):
    """Add waist-high steel rails with plated feet, e.g. around the car ramp."""
    start, end = span
    x, y = start
    a, b = end
    for i in range(count + 1):
        u, v = x + (a - x) * i / count, y + (b - y) * i / count
        m.box(STEEL, (u - 0.045, u + 0.045), (v - 0.045, v + 0.045), (z, z + 6))
        m.line(INK, 4, (u, v, z + 4), (u, v, z + 56))
        m.line("#a48770", 1, (u, v, z + 5), (u, v, z + 56))
    for h in (17, 34, 56):
        m.line(INK, 4 if h == 56 else 3, (x, y, z + h), (a, b, z + h))
        m.line(
            "#e7b57e" if h == 56 else "#83553d", 1, (x, y, z + h + 1), (a, b, z + h + 1)
        )


def ring(m, origin, rubber=False):
    """Hang an elliptical tyre or a striped life ring on a vertical bulkhead."""
    x, y, z = origin
    r = 0.47 if rubber else 0.32
    curve = [
        (x + r * cos(i * pi / 24), y, z + 76 * r * sin(i * pi / 24)) for i in range(49)
    ]
    m.line(INK, 19 if rubber else 13, *curve)
    if rubber:
        m.line("#33394a", 10, *curve)
        m.line("#151627", 6, *curve)
        m.line("#71645c", 2, *curve[4:22])
    else:
        m.line("#dc4f2a", 8, *curve)
        for i in range(4, 48, 12):
            m.line("#f5d3a8", 8, *curve[i : i + 5])


def lamp(m, point, warm=True):
    """Cast a warm pool on the metalwork before drawing the glass lens."""
    glow(m.image, m.xy(*point), (238, 124, 33) if warm else (86, 169, 206), 35)
    m.light(point, 5, INK)
    m.light(point, 4, "#ef9939" if warm else "#87dff9")
    m.light(point, 2, "#fff8da")


def _roof(m, x):
    return [
        (x, -cos(i * pi / 10) * 0.99, 117 + 39 * sin(i * pi / 10)) for i in range(11)
    ]


def lane(source):
    """Span four tiles with a translucent arched gangway over a two-wide walk."""
    m = Relief(336, 330, 84)
    rng = Random(2812)
    _lane_walls(m)
    _lane_roof(m, rng)
    m.line(INK, 5, *_roof(m, 2))
    m.line("#717d94", 1, *_roof(m, 2))
    return finish(m, source)


def _lane_walls(m):
    """Set side glazing and mullions before the roof arch."""
    for side in (-0.99, 0.99):
        m.face(
            "#34506850", (-2, side, 4), (2, side, 4), (2, side, 117), (-2, side, 117)
        )
        for i in range(-2, 3):
            m.line(INK, 6, (i, side, 0), (i, side, 118))
            m.line("#698394", 1, (i, side, 0), (i, side, 118))
        for z in (3, 32, 105, 118):
            m.line(INK, 6, (-2, side, z), (2, side, z))
            m.line("#869ca5", 1, (-2, side, z + 2), (2, side, z + 2))


def _lane_roof(m, rng):
    """Tint each roof facet and add its fixed-seed condensation."""
    for i in range(-2, 2):
        a, b = _roof(m, i), _roof(m, i + 1)
        for n, tint in enumerate(
            (
                "536882",
                "627b90",
                "8d9dac",
                "a7b8c4",
                "879eb2",
                "638199",
                "4a687f",
                "37526d",
                "334261",
                "223346",
            )
        ):
            m.face("#" + tint + "a9", a[n], b[n], b[n + 1], a[n + 1])
        m.line(INK, 6, *a)
        m.line("#778896", 2, *a)
        m.line("#adc4d5", 1, a[3], b[3])
        m.line("#a48153", 1, a[8], b[8])
        for _ in range(22):
            x, z = rng.uniform(i, i + 0.85), rng.randrange(46, 103)
            m.line("#accbe563", 1, (x, 0.99, z), (x + 0.11, 0.99, z + 12))
