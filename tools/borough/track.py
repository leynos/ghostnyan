"""One end of a wet running track. Use identical radii for voxels and paint."""

from math import cos, pi, sin

INNER = 10.5
LANES = 4
LANE = 1.22
OUTER = INNER + LANE * LANES
CX, CY = -10, 1


def surface(x, y):
    """Classify a voxel centre, e.g. (2, 1) is on the running surface."""
    distance = max(0, x - CX) ** 2 + (y - CY) ** 2
    if distance < INNER * INNER:
        return "moss"
    return "redtrack" if distance < OUTER * OUTER else "slab"


def markings(art):
    """Join straight painted lines to arcs, including the staggered start."""
    for lane in range(LANES + 1):
        r = INNER + LANE * lane
        arc = [
            (CX + r * cos(i * pi / 256), CY + r * sin(i * pi / 256))
            for i in range(-128, 129)
        ]
        art.line("#ede2c2b4", 3, (-15, CY - r), *arc, (-15, CY + r))
        if lane < LANES:
            angle = -0.26 + lane * 0.18
            ends = [(CX + s * cos(angle), CY + s * sin(angle)) for s in (r, r + LANE)]
            art.line("#f2efdfcb", 4, *ends)
    art.line("#e2e3cab9", 3, (-8, -8), (-8, 9))
    art.line("#e2e3cab9", 3, (-14, -4), (-5, -4), (-5, 6), (-14, 6))


def finish(source, output):
    """Correct only the slivers where the true curve crosses a paving diamond."""
    import numpy as np
    from PIL import Image

    from .surfaces import swatch

    ink = np.zeros((1456, 2912, 4), dtype=np.uint8)
    v, u = np.ogrid[-728:728, -1456:1456]
    x, y = ((2 * v + u + 1.5) / 112, (2 * v - u + 0.5) / 112)

    def distance(a, b):
        return np.maximum(0, a - CX) ** 2 + (b - CY) ** 2

    radius = distance(x, y)
    grid = distance(np.rint(x), np.rint(y))
    boundary = ((radius < INNER**2) != (grid < INNER**2)) | (
        (radius < OUTER**2) != (grid < OUTER**2)
    )
    for key, lo, hi in [
        ("moss", 0, INNER),
        ("redtrack", INNER, OUTER),
        ("slab", OUTER, 100),
    ]:
        mask = boundary & (radius >= lo**2) & (radius < hi**2)
        texture = swatch(source, key)
        a, b = (
            (np.floor((coord[mask] + 0.5) * 64).astype(int) % 256) for coord in (y, x)
        )
        ink[mask, :3] = np.clip(texture[a, b], 5, 248)
        ink[mask, 3] = 255
    Image.fromarray(ink).save(output / "d.arc.png")
