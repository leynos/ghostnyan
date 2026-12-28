"""Register the parts of a landmark that rise above a 192 px slab."""

from dataclasses import dataclass


@dataclass(frozen=True)
class Crown:
    """Horizontal reach and height above the floor, e.g. a narrow flue on a boiler."""

    span: tuple[int, int]
    height: int


# An image's bounding box includes its receding floor. Survey the upper mass
# separately: a machine arm can sweep above a narrower plinth or vice versa.
CROWNS = {
    "bellmetal": Crown((2, 2), 345),
    "carving": Crown((1, 1), 413),
    "cargohoist": Crown((1, 2), 698),
    "cooler": Crown((2, 2), 206),
    "court": Crown((2, 2), 404),
    "gaswheel": Crown((3, 2), 218),
    "goddess": Crown((1, 2), 403),
    "palace": Crown((9, 1), 399),
    "piston": Crown((1, 1), 217),
    "sphere": Crown((1, 1), 211),
    "spotlight": Crown((1, 1), 211),
    "springboard": Crown((2, 3), 356),
    "stagepress": Crown((3, 2), 217),
    "anemone": Crown((2, 2), 314),
    "bandstand": Crown((7, 6), 299),
    "canopytree": Crown((1, 1), 235),
    "caps": Crown((3, 5), 262),
    "conservatory": Crown((4, 4), 457),
    "crusher": Crown((2, 2), 268),
    "ferryboat": Crown((4, 10), 434),
    "fishtank": Crown((3, 3), 201),
    "flare": Crown((1, 1), 704),
    "floodlight": Crown((1, 1), 341),
    "funhouse": Crown((5, 4), 302),
    "gasholder": Crown((6, 6), 480),
    "grapple": Crown((3, 2), 306),
    "monogram": Crown((1, 1), 214),
    "palm": Crown((1, 1), 247),
    "pine": Crown((1, 1), 252),
    "plant": Crown((2, 2), 291),
    "portico": Crown((5, 1), 264),
    "raised": Crown((1, 1), 226),
    "redboiler": Crown((1, 1), 247),
    "rig": Crown((3, 2), 302),
    "signaltower": Crown((1, 1), 388),
    "slideunit": Crown((2, 1), 219),
    "spout": Crown((3, 3), 268),
    "tower": Crown((3, 3), 204),
    "verticaltank": Crown((2, 2), 216),
    "wheelride": Crown((5, 2), 573),
}


def crowns(name, z):
    """Yield upper reservations before cutaway selection, e.g. a two-floor palm."""
    item = CROWNS.get(name)
    if item:
        for floor in range(z + 1, 3):
            height = item.height - 192 * (floor - z)
            if height > 0:
                yield floor, item.span, min(3, (height + 47) // 48)
