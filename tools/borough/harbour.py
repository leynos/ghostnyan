"""Cargo handling, passenger terminal and ocean liner."""

from .services import chain
from .site import PropStyle, Site, WallRun


def stacks():
    """Split the container canyon with one cross-aisle for a suspended load."""
    s = Site(27, "slab", "signal", "night")
    s.deck(0, "harbour", (11, -10, 14, 10))
    s.deck(0, "tread", (7, -10, 10, 10), (-14, 8, 10, 10))
    s.mark("d.stripe", (9, -10, 0), (1, 21))
    s.mark("d.dash", (5, -10, 0), (1, 21))
    s.mark("d.dockside", (-3, 1, 0), (14, 1))
    s.mark("d.landside", (1, -6, 0), (10, 1))
    s.deck(
        1,
        "rust",
        (-14, -10, 10, -7),
        (-14, -6, -9, 10),
        (7, -6, 10, 10),
        (-8, 7, 6, 10),
    )
    s.deck(1, "grating", (-9, -4, -5, 6), (-5, 5, -4, 7), (2, -6, 3, -2))
    s.cut(1, (7, -6, 8, -1))
    s.deck(
        2,
        "tread",
        (-14, -10, 10, -7),
        (-14, -6, -11, 9),
        (-11, 7, 9, 10),
        (8, -6, 10, 7),
    )
    s.deck(2, "rust", (-8, -7, -6, 6))
    s.cut(2, (8, -6, 9, -1))
    s.flights(((-5, 1), (10, 3)), ((-12, -2), (9, -6)))
    _stacks_cargo(s)
    return s


def _stacks_cargo(s):
    """Stack cargo around the open crane aisle."""
    for x, y, name in [
        (-12, -4, "redcargo"),
        (-12, 4, "bluecargo"),
        (-8, -3, "officecargo"),
        (-8, 5, "redcargo"),
        (0, -6, "bluecargo"),
        (9, 6, "redcargo"),
        (-10, -4, "bluecargo"),
        (-10, 4, "sleeping"),
        (-5, 6, "bluecargo"),
    ]:
        s.prop(
            name,
            (x, y, 0),
            PropStyle(
                size=(2, 6), height=3, light="warm" if name == "officecargo" else None
            ),
        )
    s.mark("p.crane@5x9", (5, -2, 0))
    s.mark("p.hook@1x3", (5, -2, 0))
    s.solid(0, (3, 1, 6, 1), height=3)
    s.solid(0, (3, -6, 7, -6), height=3)
    s.solid(0, (5, -3, 5, -1), height=3)
    for level in (1, 2):
        s.cut(level, (3, -6, 7, 1))
    for y in (-9, -4, 1, 9):
        s.prop("bollard", (10, y, 0))
        s.mark("glints", (12, y, 0))
    _stacks_upper(s)


def _stacks_upper(s):
    """Furnish the container walkways and elevated offices."""
    for z in (1, 2):
        s.wall("freight", (-14, -10, z), WallRun(count=7))
        s.prop(
            "bluecargo" if z == 1 else "sleeping",
            (-13, 6 - z, z),
            PropStyle(size=(2, 6)),
        )
        s.prop(
            "sleeping" if z == 1 else "bluecargo", (9, 5 + z, z), PropStyle(size=(2, 6))
        )
        s.prop("service", (-6, 9, z))
    s.shelf(1, (-14, -10, 0, -7), (-14, -6, -9, 8))
    s.shelf(2, (-14, -10, 3, -7))
    s.prop("pallet", (3, -4, 0), PropStyle(size=(2, 2), light="warm"))
    s.prop("pallet", (2, 9, 0), PropStyle(size=(3, 2)))
    s.prop("pallet", (-10, -4, 1), PropStyle(size=(2, 2)))
    s.prop("traffic", (7, 2, 0), PropStyle(size=(2, 1)))
    s.prop("traffic", (-10, 9, 2), PropStyle(size=(2, 1)))
    s.prop("bluecargo", (-8, -1, 1), PropStyle(size=(2, 6)))
    s.prop("officecargo", (-13, -3, 2), PropStyle(size=(2, 6), light="warm"))
    s.mark("d.ice", (1, 2, 0))
    s.mark("d.cinder", (-6, 1, 0))
    for z in (1, 2):
        s.prop("bottle", (-6, -9, z), PropStyle(size=(2, 2), light="warm"))
        s.prop("containerend", (2, 8, z), PropStyle(size=(2, 1)))
    s.prop("containerend", (-10, -9, 0), PropStyle(size=(2, 1)))
    s.shelf(1, (-9, -6, -5, -4))
    for x, y, z in [(3, -8, 2), (-9, -9, 1)]:
        s.prop("slings", (x, y, z), PropStyle(size=(3, 1), light="warm"))
    for x, y, z in [(-7, -7, 2), (-11, 6, 1)]:
        s.prop("forklift", (x, y, z), PropStyle(size=(3, 2), light="warm"))
    for x, y in [(8, -8), (-13, 9)]:
        s.prop("cargooffice", (x, y, 2), PropStyle(size=(3, 2), light="ice"))


def ferry():
    """Link the glass passenger concourse and a separate lower vehicle slip."""
    s = Site(28, "harbour", "girder", "glass")
    s.deck(0, "slab", (-14, -10, 4, 10), (5, 3, 14, 10))
    s.deck(0, "asphalt", (-14, 3, 10, 6), (8, 3, 11, 10))
    s.deck(
        1,
        "terrazzo",
        (-14, -10, 4, -7),
        (-14, -6, -7, 9),
        (-6, -6, 1, -4),
        (-6, 6, 5, 9),
    )
    s.deck(1, "tread", (2, -10, 5, -7), (-6, -4, 6, -3), (6, 6, 10, 9))
    s.deck(2, "granite", (-14, -10, 5, -7), (-14, -6, -9, 10), (-8, 7, 3, 10))
    s.deck(2, "grating", (-8, 4, -2, 6), (4, 7, 10, 10))
    s.flights(((-10, 1), (-9, 4)), ((-11, -2), (-6, -7)))
    s.prop("ferryboat", (9, -3, 0), PropStyle(size=(6, 12), height=3, light="warm"))
    for y in (3, 6):
        s.mark("-d.stripe", (-13, y, 0), (21, 1))
    s.mark("-d.dash", (-13, 4, 0), (21, 1))
    s.mark("d.dash", (9, 3, 0), (1, 8))
    for x in (8, 11):
        s.mark("d.stripe", (x, 3, 0), (1, 8))
    for y in (-6, -3, 0, 8):
        s.prop("bollard", (4, y, 0))
    for x in (-4, 0, 4):
        s.mark("p.lane@4x2", (x, -3, 1))
    s.prop("pergola", (-9, -7, 0), PropStyle(size=(5, 4), height=3, light="warm"))
    s.prop("buoy", (13, -2, 0))
    for x in (-12, -6, 0):
        s.prop("b.street", (x, 7, 0), PropStyle(light="warm"))
    for z in (0, 1, 2):
        s.wall("terminal", (-14, -10, z), WallRun(count=6))
        s.prop("service", (-12, 6, z))
    _ferry_concourse(s)
    return s


def liner():
    """Open the hull to show the shaft, porthole deck and first-class salon."""
    s = Site(29, "harbour", "plinth", "brass")
    s.deck(0, "rust", (-13, -9, 13, 8))
    s.deck(0, "tread", (-12, -3, 13, 5), (-6, 6, 12, 7))
    s.deck(
        1, "pier", (-13, -9, 13, -6), (-13, -5, -7, 8), (8, -5, 13, 8), (-6, 5, 7, 8)
    )
    s.deck(1, "grating", (-7, 0, 9, 1))
    s.deck(2, "maple", (-13, -9, 13, -6), (-13, -5, -9, 7), (7, -5, 13, 8))
    s.deck(2, "carpet", (-8, 3, 6, 8), (-5, -5, 6, 2))
    s.flights(((-8, 4), (8, 2)), ((10, -1), (-11, -6)))
    s.wall("hold", (-13, -9, 0), WallRun(count=8))
    s.wall("salon", (-13, -9, 1), WallRun(count=9))
    s.wall("hold", (-13, -9, 1), WallRun(count=4, side=True))
    s.deck(1, "carpet", (-10, -9, 13, -6), (-13, -6, -9, 0))
    for x in (-8, 1, 9):
        s.prop("banquette", (x, -8, 1), PropStyle(size=(3, 2), light="warm"))
        s.mark("d.warm", (x, -7, 1))
    for x in (-4, 5):
        s.prop("salontable", (x, -7, 1), PropStyle(size=(3, 2), light="warm"))
    s.prop("piano", (-11, -4, 1), PropStyle(size=(2, 2), light="warm"))
    s.prop("settee", (-11, -2, 1), PropStyle(size=(2, 1), light="warm"))
    s.wall("salon", (-13, -9, 2), WallRun(count=9))
    s.wall("salon", (-13, -9, 2), WallRun(count=5, side=True))
    _liner_salons(s)
    _liner_wet_end(s)
    return s


def _liner_salons(s):
    """Fit the ship saloons and engine-side access."""
    s.prop("marine", (1, -5, 0), PropStyle(size=(7, 4), height=3, light="warm"))
    for x in (-11, -5, 7, 11):
        s.prop(
            "piston",
            (-10 if x == -11 else x, -5, 0),
            PropStyle(size=(2, 2), height=3, light="warm"),
        )
        s.prop("gearbox", (x, 6, 0))
    for x in (-11, -5, 2, 8):
        s.mark("glints", (x, 10, -1))
    s.prop("linerstair", (0, -5, 2), PropStyle(size=(6, 5), height=3, light="warm"))
    s.prop("piano", (10, 5, 2), PropStyle(size=(2, 2)))
    for x in (-10, -6, 0, 5):
        s.prop("cabin", (x, 6, 2), PropStyle(size=(2, 2), light="warm"))
    for x in (-11, -6, -1, 4, 9):
        s.prop("b.street", (x, 7, 1), PropStyle(light="warm"))
    s.shelf(1, (-13, -9, 13, -6), (-13, -6, -10, 3))
    s.shelf(2, (-13, -9, 13, -6), (8, -5, 13, 0))
    s.wall("hold", (-13, -9, 0), WallRun(count=5, side=True))
    s.piers(0, "iron", (-10, 0), (10, 0))
    s.piers(1, "alabaster", (-10, 2), (8, 3))
    s.prop("trunk", (-10, 0, 1), PropStyle(size=(2, 1)))
    s.prop("banquette", (-4, 0, 2), PropStyle(size=(3, 2), light="warm"))
    s.prop("banquette", (5, 0, 2), PropStyle(size=(3, 2), light="warm"))
    s.mark("p.chandel", (-2, 3, 2))
    s.mark("d.warm", (0, 0, 2))
    s.prop("pipeelbow", (-8, 6, 0))
    s.prop("valvebank", (-10, 5, 0), PropStyle(size=(2, 1), light="warm"))
    chain(s, "pipe", 0, [(-11, 8), (-4, 8)])
    chain(s, "pipe", 0, [(4, 8), (12, 8)])
    chain(s, "pipe", 0, [(-11, -3), (-11, 3), (-9, 3)])
    chain(s, "pipe", 0, [(12, -3), (12, 3), (11, 3)])


def _liner_wet_end(s):
    """Place the stern machinery and wet cargo."""
    s.mark("d.cinder", (0, -2, 0))
    s.prop("oilpiston", (4, -9, 0), PropStyle(size=(4, 1), light="cinder"))
    s.prop("brassgrate", (-4, -8, 0), PropStyle(size=(3, 2), light="warm"))
    s.prop("steamer", (-4, 0, 1), PropStyle(size=(2, 1)))
    for x in (-7, 7):
        s.prop("salontable", (x, -7, 2), PropStyle(size=(3, 2), light="warm"))
    s.shelf(1, (10, -5, 13, 1))
    for x, y in [(-13, 8), (-12, 8), (-13, 7), (13, 8), (13, 7)]:
        s.cut(0, (x, y, x, y))
        s.cut(1, (x, y, x, y))
        s.cut(2, (x, y, x, y))
    s.channel((-14, 9, 14, 10))
    s.channel((-14, -10, -14, 8))
    s.channel((14, -10, 14, 8))
    for x, y, z in [(-5, -9, 2), (12, 3, 1)]:
        s.prop("chartroom", (x, y, z), PropStyle(size=(3, 1), light="warm"))
    s.prop("fruitbar", (10, -8, 2), PropStyle(size=(3, 2), light="warm"))
    for x, y, z in [(12, 1, 2), (12, 3, 2), (-11, -4, 2), (-4, 7, 1)]:
        s.prop("settee", (x, y, z), PropStyle(size=(2, 1)))


VENUES = (stacks, ferry, liner)


def _ferry_concourse(s):
    """Fit the passenger concourse and its upper waiting areas."""
    s.shelf(1, (-14, -10, 0, -7), (-8, -4, 6, -3))
    s.shelf(2, (-14, -10, -9, -2))
    s.piers(0, "iron", (-7, -3), (0, -3), (3, -3))
    s.prop("fairwall", (13, 4, 0), PropStyle(size=(2, 1)))
    s.prop("bagcage", (-6, 8, 2))
    s.prop("waiting", (-8, -7, 1), PropStyle(size=(3, 1)))
    s.prop("waiting", (-8, 1, 0), PropStyle(size=(3, 1)))
    s.prop("waiting", (-12, 2, 2), PropStyle(size=(3, 1)))
    s.prop("payphone", (-9, 1, 1))
    s.prop("lifebuoy", (4, 7, 0))
    s.prop("lifebuoy", (6, -3, 1))
    s.prop("watchhouse", (-5, 9, 0), PropStyle(size=(2, 2), light="warm"))
    s.mark("d.ice", (2, 5, 0))
    s.mark("glints", (12, 1, 0))
    s.mark("glints", (5, -3, 0))
    s.prop("cleat", (3, 2, 0), PropStyle(light="warm"))
    s.prop("cleat", (13, 5, 0), PropStyle(light="warm"))
    _ferry_waiting(s)


def _ferry_waiting(s):
    """Place benches, ticket desks and luggage beyond the concourse."""
    s.prop("ferrybench", (-12, 0, 1), PropStyle(size=(3, 2), light="ice"))
    s.prop("ferrybench", (-3, -8, 2), PropStyle(size=(3, 2)))
    s.prop("ferrybench", (8, 8, 1), PropStyle(size=(3, 2), light="warm"))
    s.prop("windshelter", (9, 8, 2), PropStyle(size=(3, 1)))
    s.prop("payphone", (-4, 4, 2))
    s.prop("bagcage", (4, 8, 1))
    s.piers(0, "iron", (6, 8), (7, 9))
    s.prop("cleat", (12, 9, 0))
    for x, y, z in [(1, -9, 2), (-8, -9, 2), (-4, -9, 1)]:
        s.prop("ticketing", (x, y, z), PropStyle(size=(3, 2), light="warm"))
    for x, y, z in [(-12, -1, 2), (-4, 7, 2), (-11, 4, 1), (3, 7, 1)]:
        s.prop("luggage", (x, y, z), PropStyle(size=(3, 1)))
    for x, y, z in [(-10, 7, 2), (-12, 2, 1)]:
        s.prop("windshelter", (x, y, z), PropStyle(size=(3, 1), light="ice"))
