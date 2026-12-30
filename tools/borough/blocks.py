"""The opening city's flats, public services and inner courtyards."""

from .services import chain
from .site import FenceRun, PropStyle, Site, WallRun


def tenement():
    """Place the trucks in a fenced street below three cutaway apartment floors."""
    s = Site(1, "asphalt", "girder", "night")
    s.deck(0, "tread", (2, -10, 14, -2), (8, -1, 14, 10))
    s.deck(0, "clinker", (2, -1, 7, 1))
    s.deck(1, "maple", (2, -10, 14, 10), (-14, -10, -9, -3))
    s.deck(1, "grating", (-10, -6, 1, -3), (0, -2, 1, 7), (-14, -2, -12, 6))
    s.deck(2, "rust", (-13, -10, 14, -7), (4, -6, 14, 8))
    s.deck(2, "pier", (6, -6, 14, 3))
    s.deck(2, "grating", (-12, -6, -9, 4))
    s.flights(((-8, 2), (11, -2)), ((9, -2), (-10, -6)))
    for z in range(3):
        s.wall("brickwork", (-13, -10, z), WallRun(count=2))
        s.wall("fire", (-7, -10, z))
        s.wall("brickwork", (-4, -10, z), WallRun(count=2))
        s.wall_sequence("flat", (2, -10, z, False), ("3123", "2310", "1231")[z])
        s.wall("brickwork", (-14, -9, z), WallRun(count=2, side=True))
    for z in (0, 1):
        s.wall("brickwork", (2, -9, z), WallRun(count=3, side=True))
        s.wall_sequence("flat", (8, 1, z, True), ("312", "231")[z])
        s.solid(z, (2, -9, 2, -1), 3)
        s.solid(z, (8, 1, 8, 4), 3)
        s.solid(z, (8, 6, 8, 9), 3)
        for x, y in [(3, -4), (8, 5), (7, 0)]:
            s.mark("d.warm", (x, y, z))
        s.prop("iron", (6, 0, z))
        s.prop("iron", (4, 0, z))
        s.prop("service", (13, 5, z))
    _tenement_furniture(s)
    return s


def _tenement_furniture(s):
    """Furnish the tenement rooms and their upper access."""
    s.prop("riot", (-5, -3, 0), PropStyle(size=(3, 6), height=3, light="cinder"))
    s.prop("riot", (-10, 6, 0), PropStyle(size=(3, 6), height=3, light="cinder"))
    s.fence((-13, 1, 0), FenceRun(count=5))
    s.fence((-5, 1, 0), FenceRun(count=3))
    s.fence((-8, 4, 0), FenceRun(count=7, side=True))
    for x, y in [(-7, 0), (-2, 1), (-7, 7), (6, 9)]:
        s.prop("b.street", (x, y, 0), PropStyle(light="warm"))
    s.prop("trash", (-4, 2, 0))
    s.prop("trash", (5, 9, 0))
    s.prop("dumpster", (-11, -2, 0), PropStyle(size=(2, 2)))
    s.prop("hydrant", (-2, 8, 0))
    s.prop("outerstair", (1, -5, 0), PropStyle(size=(2, 3), height=3))
    s.prop("welder", (11, 3, 0), PropStyle(size=(3, 2)))
    s.prop("gearbox", (5, -4, 0))
    s.prop("pipeelbow", (5, -3, 0))
    chain(s, "pipe", 0, [(5, -5), (5, -7), (11, -7), (11, -5)])
    chain(s, "pipe", 0, [(9, 8), (13, 8), (13, 6)])
    for z in (1, 2):
        s.prop(
            "sofa" if z == 1 else "tenementbed",
            (11, -5, z),
            PropStyle(size=(2, 2), light="warm"),
        )
        s.prop("service", (6, -8, z))
        s.prop(
            "pantry" if z == 1 else "armoire",
            (12, 2, z),
            PropStyle(size=(2, 2) if z == 1 else (3, 1)),
        )
    s.prop("laundry", (4, 8, 1), PropStyle(size=(4, 1)))
    s.prop("trash", (7, 5, 2))
    _tenement_flats(s)


def _tenement_flats(s):
    """Enclose and furnish the upper flats above the service yard."""
    s.wall("brickwork", (14, -7, 0), WallRun(count=2, side=True))
    s.wall("brickwork", (14, 2, 0), WallRun(count=2, side=True))
    s.solid(0, (14, -7, 14, -2), 3)
    s.wall_sequence("flat", (8, -9, 1, True), "13")
    s.solid(1, (8, -9, 8, -4), 3)
    s.prop("tableware", (5, -5, 1), PropStyle(size=(2, 2), light="warm"))
    s.prop("tenementbed", (5, 3, 1), PropStyle(size=(2, 2)))
    s.prop("armoire", (4, -2, 1), PropStyle(size=(1, 2)))
    s.prop("pantry", (6, 0, 2), PropStyle(size=(3, 2)))
    s.prop("tableware", (11, 6, 2), PropStyle(size=(2, 2), light="warm"))
    s.prop("caskets", (-7, 5, 0))
    s.prop("cases", (-11, 2, 0), PropStyle(size=(2, 1)))
    s.shelf(1, (2, -10, 14, -2), (-14, -10, -9, -4))
    s.shelf(2, (4, -10, 14, -7))
    s.piers(0, "iron", (7, -4), (13, -4), (13, -2))
    s.mark("d.ice", (-7, -1, 0))
    s.mark("d.warm", (5, -1, 0))
    s.mark("d.cinder", (-10, 9, 0))
    s.solid(0, (14, 2, 14, 7), 3)
    s.prop("kitchenette", (5, -8, 1), PropStyle(size=(2, 2), light="warm"))
    s.prop("beatup", (6, -5, 1), PropStyle(size=(1, 2)))
    s.prop("tableware", (13, -5, 1), PropStyle(size=(2, 1)))
    s.prop("tenementbed", (12, -8, 1), PropStyle(size=(2, 2)))
    s.prop("service", (13, -9, 1))
    s.prop("sofa", (10, 2, 1), PropStyle(size=(1, 2)))
    s.prop("armoire", (7, 1, 1), PropStyle(size=(2, 1)))
    s.prop("beatup", (4, 5, 1), PropStyle(size=(1, 2)))
    s.prop("tableware", (10, 4, 1), PropStyle(size=(2, 2), light="warm"))
    s.prop("beatup", (11, 4, 1), PropStyle(size=(1, 2)))
    s.prop("extractor", (13, -9, 2), PropStyle(size=(2, 2)))
    s.mark("smoke", (13, -9, 2))
    s.prop("wattle", (0, -4, 1), PropStyle(size=(3, 1)))
    s.prop("workbench", (11, 1, 0), PropStyle(size=(3, 1), light="warm"))
    s.prop("brownstone", (-12, -8, 2), PropStyle(size=(3, 3), light="ice"))
    s.prop("aerialroom", (8, -9, 2), PropStyle(size=(2, 1), light="warm"))
    for x, y, z in [(-6, -8, 2), (-3, -8, 2), (6, 7, 1)]:
        s.prop("vegbox", (x, y, z), PropStyle(size=(2, 1)))


def washday():
    """Hang two narrow concrete crossings above a single enclosed playground."""
    s = Site(2, "slab", "plinth", "night")
    s.deck(0, "clinker", (-9, -7, -2, 1))
    s.deck(0, "moss", (-14, -4, -12, 9), (-7, 8, 8, 10))
    s.deck(1, "slab", (-14, -10, 14, -8), (-14, -7, -10, 10), (6, -7, 14, 9))
    s.deck(1, "lockers", (6, -7, 14, -1))
    s.deck(1, "terrazzo", (-10, -6, 6, -5))
    s.deck(1, "terrazzo", (5, -1, 7, 0))
    s.deck(2, "slab", (-14, -10, 14, -7), (-14, -6, -10, 8), (8, -6, 14, 10))
    s.deck(2, "grating", (-10, 6, 9, 7))
    s.flights(((6, 5), (-10, 4)), ((-12, -2), (12, -6)))
    _laundry_shell(s)
    s.prop("slideunit", (-6, -2, 0), PropStyle(size=(4, 3)))
    s.prop("swings", (-3, -2, 0), PropStyle(size=(2, 4)))
    s.prop("geodesic", (-7, 1, 0), PropStyle(size=(2, 2)))
    s.fence((-9, 2, 0), FenceRun(count=4))
    s.fence((-9, -4, 0), FenceRun(count=5, side=True))
    s.fence((-8, -7, 0), FenceRun(count=5))
    s.prop("b.street", (-4, 1, 0), PropStyle(light="warm"))
    for x, y in [(-13, 4), (-12, -5), (-5, 9), (7, 9), (11, 6)]:
        s.prop("elm", (x, y, 0), PropStyle(size=(2, 2)))
    for x, y, z in [(-13, -4, 1), (-13, 2, 2), (-13, 7, 1)]:
        s.prop("lookout", (x, y, z), PropStyle(size=(1, 3), height=3, light="warm"))
    s.prop("laundryshop", (8, -3, 0), PropStyle(size=(4, 4), light="warm"))
    _washday_roof(s)
    for x, y, z in [(9, 2, 2), (13, 0, 2), (-11, 1, 1)]:
        s.prop("bedlinen", (x, y, z), PropStyle(size=(1, 4)))
    for x, y, z in [(13, 8, 2), (10, 8, 2), (-10, -3, 1)]:
        s.prop("tankbank", (x, y, z), PropStyle(size=(2, 2), light="ice"))
    return s


def mall():
    """Frame the mosaic court with glazed galleries and a working escalator."""
    s = Site(4, "checker", "white", "glass")
    s.deck(0, "veined", (-8, -6, 10, 9))
    s.deck(0, "granite", (-14, 7, 14, 10))
    s.deck(1, "checker", (-14, -10, 14, -5), (-14, -4, -8, 7), (8, -4, 14, 10))
    s.deck(1, "veined", (-7, 6, -3, 8), (4, 7, 7, 10), (-8, -5, -4, -2))
    s.deck(2, "granite", (-14, -10, 14, -7), (-14, -6, -9, 8), (10, -6, 14, 6))
    s.deck(2, "veined", (-10, -9, 10, -7), (-10, -6, -9, 7))
    s.deck(1, "veined", (-5, -5, -3, -4))
    s.cut(1, (-5, -3, -3, 1))
    s.flights(((-4, 1), (11, 6)), ((11, -2), (-12, -6)))
    _mall_shell(s)
    s.mark("d.mosaic", (5, -2, 0))
    s.prop("longfountain", (5, -2, 0), PropStyle(size=(4, 4), height=3, light="ice"))
    for x in (-5, -3):
        s.solid(0, (x, -3, x, 0), 3)
        s.openings.add((x, -4, 1))
    s.shelf(1, (-5, -5, -3, -4))
    s.mark("d.ice", (-4, 1, 0))
    for x, y in [(-8, 2), (2, -1), (10, 1), (7, 2)]:
        s.prop("palm", (x, y, 0), PropStyle(light="warm"))
    s.prop("kiosk", (-5, 7, 0))
    s.prop("kiosk", (3, 8, 0))
    _mall_galleries(s)
    for x in (-8, 2, 7):
        s.mark("d.ice", (x, -6, 0))
        s.mark("d.warm", (x, -4, 0))
    _mall_upper(s)
    return s


def _washday_roof(s: Site) -> None:
    """Place the washday roof."""
    for z in (1, 2):
        s.prop("washers", (11, -9, z), PropStyle(size=(5, 1), light="warm"))
        for u, v in [(-11, 5), (11, 6)]:
            s.prop("laundry", (u, v, z), PropStyle(size=(4, 1)))
        s.prop("service", (-11, -8, z))
    s.prop("laundry", (-6, -5, 1), PropStyle(size=(4, 1)))
    s.prop("canopytree", (13, 4, 1))
    s.shelf(1, (-10, -6, 6, -5), (6, -10, 14, 1), (-14, -10, -10, 5))
    s.shelf(2, (-14, -10, -10, -3))
    s.wall("estate", (5, -6, 0), WallRun(count=2, side=True))
    s.solid(0, (5, -6, 5, -4), 3)
    s.solid(0, (5, -2, 5, -1), 3)
    s.prop("handcart", (8, -3, 1))
    s.prop("handcart", (8, -1, 0))
    s.prop("flowerpot", (-10, 2, 1), PropStyle(size=(1, 2), light="warm"))
    s.prop("flowerpot", (4, -5, 1))
    s.prop("b.street", (2, -2, 0), PropStyle(light="warm"))
    s.prop("washbank", (11, 1, 0), PropStyle(size=(4, 1), light="warm"))
    s.prop("hedge", (-12, 1, 0), PropStyle(size=(2, 2)))
    s.prop("hedge", (-3, 9, 0))
    s.mark("d.ice", (-5, 3, 0))
    s.prop("washbank", (9, -4, 1), PropStyle(size=(4, 1), light="warm"))
    s.prop("washbank", (-4, -9, 2), PropStyle(size=(3, 1), light="warm"))
    s.prop("wattle", (0, 7, 2), PropStyle(size=(4, 1)))
    s.shelf(1, (7, -2, 12, 3))
    s.prop("washroof", (-7, -8, 2), PropStyle(size=(3, 3), light="warm"))


def _mall_galleries(s: Site) -> None:
    """Place the mall galleries."""
    for z in (0, 1, 2):
        s.prop("dummy", (-9, -8, z), PropStyle(size=(2, 1)))
        s.prop("gala", (12, 0, z), PropStyle(size=(2, 1)))
        s.prop("service", (10, -8, z))
    s.shelf(1, (-14, -10, 14, -5), (-10, -5, -4, -2))
    s.shelf(2, (9, -10, 14, -4))
    s.piers(0, "alabaster", (-5, -5), (6, -5))
    s.prop("coinop", (9, 7, 0))
    s.prop("planters", (-5, 6, 0), PropStyle(size=(2, 1)))
    s.prop("planters", (8, 4, 1), PropStyle(size=(1, 2)))
    s.prop("dummy", (3, -7, 1), PropStyle(size=(2, 1), light="warm"))
    s.prop("gala", (8, -7, 1), PropStyle(size=(2, 1), light="warm"))


def _mall_upper(s: Site) -> None:
    """Place the mall upper."""
    for z in (1, 2):
        s.prop("manikins", (1, -9, z), PropStyle(size=(3, 1), light="warm"))
        s.prop("perfume", (-12, -3, z), PropStyle(size=(3, 2), light="neon"))
        s.prop("treeplanter", (12, 4, z), PropStyle(size=(3, 1)))
    s.prop("treeplanter", (4, -8, 0), PropStyle(size=(3, 1)))
    s.prop("perfume", (-11, 5, 0), PropStyle(size=(3, 2), light="warm"))
    s.shelf(1, (11, -5, 14, 5))
    for x, y in [(-13, -1), (-13, 2), (-13, 5)]:
        s.prop("shutters", (x, y, 2), PropStyle(size=(1, 3), light="warm"))
    for x, y, z in [(9, -7, 2), (12, -8, 1), (-7, -8, 1)]:
        s.prop("shoehut", (x, y, z), PropStyle(size=(2, 2), light="ice"))
    for x, y, z in [(12, 2, 2), (12, 3, 2), (-10, 3, 1)]:
        s.prop("kiddycar", (x, y, z), PropStyle(size=(2, 1)))


def _laundry_shell(s: Site) -> None:
    """Place the laundry shell."""
    for z in range(3):
        s.wall("estate", (-14, -10, z), WallRun(count=9))
        s.wall("estate", (-14, -10, z), WallRun(count=6, side=True))
    for x in (-10, 5):
        for y in (-8, 0, 7):
            s.prop("concrete", (x, y, 0), PropStyle(height=3, light="warm"))


def _mall_shell(s: Site) -> None:
    """Place the mall shell."""
    for z in range(3):
        s.wall("boutique", (-14, -10, z), WallRun(count=9))
        s.wall("boutique", (-14, -9, z), WallRun(count=5, side=True))
    for x, y in [(-9, -4), (-9, 3), (9, -4), (9, 4)]:
        s.prop("alabaster", (x, y, 0), PropStyle(height=3, light="warm"))
