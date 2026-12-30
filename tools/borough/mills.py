"""Three stages of heavy industry and the oil yard downstream."""

from .services import chain, manifold
from .site import FenceRun, PropStyle, Site, WallRun, area


def _gasworks_holder_ring(s: Site) -> None:
    """Place gasworks holder ring elements."""
    s.deck(0, "clinker", (3, -10, 14, 9))
    s.deck(0, "tread", (-14, -10, 1, 4))
    s.deck(1, "tread", (4, -10, 14, 10), (0, -10, 3, -7))
    s.deck(2, "rust", (1, -10, 14, -7), (9, -6, 14, 8))
    for z in (1, 2):
        for x, y in area((-14, -10, 1, 5)):
            r = (x + 7) ** 2 + (y + 3) ** 2
            if 24 <= r <= 63:
                s.deck(z, "grating", (x, y, x, y))
        s.deck(z, "grating", (-2, -8, 3, -7), (-3, 0, 10, 1))
    s.flights(((7, 6), (-2, 1)), ((11, -2), (-13, -2)))


def _gasworks_plant(s: Site) -> None:
    """Place gasworks plant elements."""
    s.prop("gasholder", (-7, -3, 0), PropStyle(size=(8, 8), height=3, light="warm"))
    s.wall("gas", (3, -10, 0), WallRun(count=4))
    s.wall("gas", (3, -10, 1), WallRun(count=4))
    s.wall("gas", (3, -10, 2), WallRun(count=4))
    for x, y in [(5, -6), (10, -4), (11, 5)]:
        s.prop("sphere", (x, y, 0), PropStyle(size=(3, 3), height=3, light="warm"))
    for x in (5, 9):
        s.prop("verticaltank", (x, -4, 1), PropStyle(size=(2, 2)))
    for x in (-12, -8, -4, 5):
        s.prop("iron", (x, 2, 0), PropStyle(height=3))
        s.prop("b.street", (x, 9, 0), PropStyle(light="warm"))
    chain(s, "pipe", 0, [(-13, -7), (-13, 8), (12, 8), (12, 7)])
    chain(s, "pipe", 1, [(6, 8), (13, 8), (13, -8), (6, -8)])
    s.prop("service", (11, 3, 2), PropStyle())
    s.shelf(1, (-14, -10, -4, -6), (-14, -6, -12, 2), (4, -10, 14, -4), (5, -3, 9, 1))
    s.shelf(2, (3, -10, 14, -7))
    s.shelf(1, (-12, 0, -3, 4), (-3, 0, 3, 0))
    for x, y in [(-12, 1), (-8, 3), (-4, 2), (-1, 0)]:
        s.mark("d.warm", (x, y, 1))
    s.wall("gas", (8, -6, 0), WallRun(count=2, side=True))
    s.prop("redboiler", (12, 0, 0), PropStyle(size=(3, 3), height=3, light="cinder"))
    s.prop("valvebank", (-6, 7, 0), PropStyle(size=(2, 2), light="warm"))
    s.prop("valvebank", (9, 4, 1), PropStyle(size=(2, 2)))
    s.prop("workbench", (12, 0, 2), PropStyle(size=(3, 2), light="warm"))
    s.prop("pipeelbow", (5, 5, 0), PropStyle())
    s.piers(0, "iron", (-12, -3), (-8, -8), (4, 1), (9, -1))
    s.mark("d.ice", (-6, 0, 0))
    s.mark("d.warm", (-1, 2, 0))


def _gasworks_overhang(s: Site) -> None:
    """Place gasworks overhang elements."""
    overhang = [(5, -3), (5, -2), (9, -2), (9, -3)]
    manifold(s, 1, overhang)
    s.prop("gasrail", (6, -7, 1), PropStyle(size=(3, 1), light="warm"))
    s.prop("airlock", (12, 4, 1), PropStyle(size=(2, 1), light="warm"))
    s.prop("airlock", (-13, -7, 2), PropStyle(light="cinder"))
    s.prop("furnacebank", (12, -8, 2), PropStyle(size=(3, 2), light="cinder"))
    for x, y, z in [(-3, -8, 2), (11, 2, 1)]:
        s.prop("pipehut", (x, y, z), PropStyle(size=(3, 3), light="cinder"))
    for x, y, z in [(10, -8, 2), (8, -8, 2), (-6, -9, 1)]:
        s.prop("oxygenbank", (x, y, z), PropStyle(size=(2, 1)))
    for x, y in [(-12, 0), (-12, 2), (11, 5)]:
        s.prop("reductor", (x, y, 2), PropStyle(size=(2, 2), light="warm"))


def gasworks():
    """Run high walkways around the holder and out to a brick turbine house."""
    s = Site(14, "slab", "girder", "brass")
    _gasworks_holder_ring(s)
    _gasworks_plant(s)
    _gasworks_overhang(s)
    return s


def _scrapyard_layout(s: Site) -> None:
    """Place scrapyard layout elements."""
    s.deck(0, "slab", (-10, -7, 14, 8))
    s.deck(0, "rust", (-13, -9, -8, 10), (6, -10, 13, -2))
    s.deck(1, "grating", (-14, -10, 14, -7), (-14, -6, -11, 9), (11, -6, 14, 8))
    s.deck(1, "tread", (-10, 5, -7, 9), (9, -6, 11, -4))
    s.deck(2, "rust", (-14, -10, 14, -7), (-14, -6, -12, 8), (10, -6, 14, 7))
    s.deck(2, "tread", (-11, 7, 10, 8))
    s.cut(1, (11, -2, 11, 3))
    s.flights(((9, 1), (-11, 8)), ((-12, -2), (12, -6)))
    s.wall("scrapyard", (-13, -10, 0), WallRun(count=9))
    s.wall("scrapyard", (-13, -10, 1), WallRun(count=9))
    s.fence((-14, -9, 0), FenceRun(count=18, side=True))
    s.prop("grapple", (-7, -4, 0), PropStyle(size=(5, 4), height=3, light="warm"))
    s.prop("grapple", (5, -3, 0), PropStyle(size=(4, 4), height=3, light="warm"))
    s.prop("crusher", (13, -3, 0), PropStyle(size=(4, 4), height=3, light="warm"))
    s.mark("d.hatch", (5, 6, 0), (5, 1))
    chain(
        s,
        "belt",
        0,
        [
            (-4, -8),
            (-4, -4),
            (2, -4),
            (2, 0),
            (-7, 0),
            (-7, 4),
            (-5, 4),
            (-5, 7),
            (9, 7),
        ],
    )


def _scrapyard_conveyor(s: Site) -> None:
    """Scatter belt debris beside the compactors and wrecks."""
    _belt_debris(s)
    _scrapyard_compactors(s)


def _belt_debris(s: Site) -> None:
    """Place loose scrap only where a belt cell supports it."""
    debris = ("slag", "scrapcan", "scrapframe", "slag")
    for i, (key, x, y, z, _, _) in enumerate(tuple(s.pieces)):
        if key.startswith("b.belt") and i % 7 != 0:
            s.mark("p." + debris[(x + y) % 4], (x, y, z))


def _scrapyard_compactors(s: Site) -> None:
    """Set the heavy equipment around the sorting route."""
    _ground_compactors(s)
    for y in (-6, -2, 2):
        s.prop("wreck", (-12, y, 0), PropStyle(size=(2, 3)))
    _upper_compactors(s)


def _ground_compactors(s: Site) -> None:
    """Line the ground-level belt with paired compactors."""
    for x in (11, 13):
        for y in (4, 6, 9):
            s.prop("compactor", (x, y, 0), PropStyle(size=(2, 2)))


def _upper_compactors(s: Site) -> None:
    """Fit service access and compactors to both upper decks."""
    for z in (1, 2):
        for x in (-13, 13):
            s.prop("service", (x, 0, z), PropStyle())
        s.prop("compactor", (10, -8, z), PropStyle(size=(2, 2)))


def _scrapyard_inventory(s: Site) -> None:
    """Place scrapyard inventory elements."""
    s.shelf(1, (-14, -10, -1, -7), (-11, 6, -7, 9), (-13, 5, -11, 6))
    s.shelf(2, (-14, -10, -12, 4), (8, -10, 14, -7))
    s.piers(0, "iron", (-11, 6), (-8, 5), (-9, -8), (8, -8))
    s.prop("conveyorbox", (-6, 2, 0), PropStyle())
    s.prop("locker", (8, 9, 0), PropStyle())
    s.prop("wreck", (-9, 6, 1), PropStyle(size=(3, 2)))
    s.prop("workbench", (-8, -9, 2), PropStyle(size=(3, 1), light="warm"))
    s.prop("crucible", (13, 8, 1), PropStyle(size=(2, 2)))
    for x, y in [(-8, -1), (-4, 2), (6, 0), (6, 6)]:
        s.mark("d.cinder", (x, y, 0))
    for z in (1, 2):
        s.prop("scrapbed", (-4, -8, z), PropStyle(size=(3, 2), light="warm"))
        s.prop("crushed", (12, 5, z), PropStyle(size=(2, 2)))
    s.prop("crushed", (-9, 2, 0), PropStyle(size=(2, 2)))
    s.prop("crushed", (4, 9, 0), PropStyle(size=(2, 2)))
    s.prop("sandbag", (-7, -9, 0), PropStyle(size=(3, 1)))
    s.prop("crushercab", (4, -8, 2), PropStyle(size=(3, 2), light="warm"))
    for x, y, z in [(-12, 3, 2), (-12, 6, 2), (11, 3, 2), (-6, -8, 1), (7, -8, 1)]:
        s.prop("steelbale", (x, y, z), PropStyle(size=(2, 2)))
    for x, y, z in [(-10, -9, 2), (8, -9, 2), (12, 3, 1), (-12, 0, 1)]:
        s.prop("wheelstack", (x, y, z), PropStyle())


def scrapyard():
    """Follow scrap around dog-legs under two grabs to the baler and stacks."""
    s = Site(15, "ballast", "signal", "night")
    _scrapyard_layout(s)
    _scrapyard_conveyor(s)
    _scrapyard_inventory(s)
    return s


def _foundry_part1(s: Site) -> None:
    """Compose one consecutive section of the foundry venue."""
    s.deck(0, "clinker", (-8, -8, 7, 0))
    s.deck(0, "rust", (-14, 6, 14, 10), (8, -9, 14, 5))
    s.deck(0, "grating", (-14, -9, -9, 6))
    s.deck(0, "corral", (-4, 0, 8, 0), (-4, -2, 8, -2))
    s.deck(1, "tread", (-14, -10, 14, -8), (-14, -7, -8, 9), (8, -7, 14, 10))
    s.deck(1, "grating", (-8, 6, 8, 7), (-5, -8, -4, 5), (4, -8, 5, -4))
    s.deck(2, "grating", (-14, -10, 14, -7), (-14, -6, -12, 8), (9, -6, 14, 10))
    s.deck(2, "rust", (-11, -8, -8, 7), (-7, 3, 8, 4))
    s.flights(((-8, 3), (10, 4)), ((11, -2), (-12, -6)))
    for z in (0, 1):
        s.wall("forge", (-14, -10, z), WallRun(count=9))
        s.wall("forge", (-14, -9, z), WallRun(count=6, side=True))
    for x in (-4, 3):
        s.prop("crossbeam", (x, -8, 0), PropStyle(size=(7, 1), height=3, light="warm"))
    s.solid(0, (0, -6, 3, -3), 3)


def _foundry_part2(s: Site) -> None:
    """Compose one consecutive section of the foundry venue."""
    s.mark("p.cauldron", (2, -1, 0))
    for x in range(-3, 9):
        s.solid(0, (x, -1, x, -1), 1)
        s.mark("b.pour", (x, -1, 0))
        if x % 2 == 0:
            s.mark("d.cinder", (x, 0, 0))
    s.mark("sparks", (2, -1, 0))
    s.mark("d.cinder", (2, -1, 0))
    for x in (-11, -6, 6, 12):
        s.prop("iron", (x, -3, 0), PropStyle(height=3))
        s.prop("iron", (x if x != 12 else 10, 6, 0), PropStyle(height=3))
        s.prop("coils", (x, 8, 0), PropStyle(size=(3, 2)))
    s.prop("crucible", (8, -6, 0), PropStyle(size=(3, 2), light="cinder"))
    s.prop("crucible", (-6, -5, 0), PropStyle(size=(2, 2), light="cinder"))
    for z in (1, 2):
        s.prop("coils", (11, 6, z), PropStyle(size=(2, 2)))
        s.prop("service", (-13, 1, z), PropStyle())
    chain(s, "pipe", 0, [(13, 3), (13, -8), (8, -8)])
    s.shelf(1, (-14, -10, -8, 2), (-7, -10, 14, -8), (10, -6, 14, 3))
    s.shelf(2, (-14, -10, 14, -7))
    s.piers(0, "iron", (-10, 1), (10, 0), (9, 3))


def _foundry_part3(s: Site) -> None:
    """Compose one consecutive section of the foundry venue."""
    s.prop("locker", (-10, 3, 0), PropStyle())
    s.prop("workbench", (12, 1, 1), PropStyle(size=(3, 2), light="warm"))
    s.prop("crucible", (-10, 4, 2), PropStyle(size=(2, 2), light="cinder"))
    s.mark("d.ice", (-7, 2, 0))
    s.mark("d.cinder", (1, -3, 0))
    s.mark("d.cinder", (4, -2, 0))
    for z in (1, 2):
        s.prop("furnacebank", (-10, -8, z), PropStyle(size=(3, 2), light="cinder"))
        s.prop("steelline", (6, -8, z), PropStyle(size=(3, 1), light="warm"))
    s.prop("ladlebowl", (-12, -6, 0), PropStyle(size=(3, 2), light="cinder"))
    s.prop("steelline", (-1, 8, 0), PropStyle(size=(4, 2), light="warm"))
    for x, y, z in [(12, 4, 2), (-12, 3, 1)]:
        s.prop("uppercrucible", (x, y, z), PropStyle(size=(2, 2), light="cinder"))
    for x, y, z in [(-4, -9, 2), (-12, 0, 2), (9, -9, 1)]:
        s.prop("anvilbench", (x, y, z), PropStyle(size=(3, 1), light="warm"))
    for x, y, z in [(12, -8, 2), (1, -8, 2), (-6, -9, 1), (-4, 7, 1)]:
        s.prop("ironstock", (x, y, z), PropStyle(size=(3, 1)))


def foundry():
    """Pour a hanging ladle into the casting run under the inspection galleries."""
    s = Site(16, "tread", "signal", "brass")
    _foundry_part1(s)
    _foundry_part2(s)
    _foundry_part3(s)
    return s


def oilfield():
    """Keep wells in the open. Pipe the output past a fenced tank farm."""
    s = Site(17, "asphalt", "girder", "night")
    s.deck(0, "oil", (-14, -10, -2, 0), (-11, 5, 1, 10))
    s.deck(0, "rust", (7, -10, 14, 10))
    s.deck(1, "rust", (-14, -10, 14, -8), (-14, -7, -12, 9), (7, -7, 14, 10))
    s.deck(1, "grating", (-11, 6, 8, 7), (-7, 4, -6, 5), (3, -8, 6, -5))
    s.deck(2, "tread", (-14, -10, 14, -7), (9, -6, 14, 10), (-14, -6, -12, 7))
    s.deck(2, "grating", (-11, 7, 9, 8))
    s.flights(((7, 4), (-13, 6)), ((13, -2), (-12, -6)))
    s.prop("rig", (-6, -4, 0), PropStyle(size=(6, 5), height=3, light="warm"))
    s.prop("rig", (-10, 3, 0), PropStyle(size=(5, 4), height=3, light="warm"))
    s.prop("flare", (0, -7, 0), PropStyle(size=(2, 2), height=3, light="cinder"))
    s.prop("plant", (5, -5, 0), PropStyle(size=(4, 4), height=3, light="warm"))
    s.prop("spout", (11, -5, 0), PropStyle(size=(4, 4), height=3, light="warm"))
    chain(s, "pipe", 0, [(3, -8), (2, -8), (2, -1), (5, -1), (5, 0)])
    chain(s, "pipe", 0, [(-6, 0), (-6, 7), (7, 7), (7, 6), (9, 6), (9, 5), (13, 5)])
    s.fence((3, -2, 0), FenceRun(count=3))
    s.fence((9, -2, 0), FenceRun(count=6))
    s.fence((-13, 9, 0), FenceRun(count=15))
    s.fence((5, 9, 0), FenceRun(count=9))
    for x, y in [(-4, 0), (9, 0), (-11, -3), (10, 6)]:
        s.prop("b.street", (x, y, 0), PropStyle(light="warm"))
    for x, y in [(-12, -7), (-9, 6), (-4, 6), (13, 4)]:
        s.prop("barrel", (x, y, 0), PropStyle(size=(2, 2)))
    for z in (1, 2):
        s.wall("oilfield", (8, -10, z), WallRun(count=2))
        s.prop("service", (10, 2, z), PropStyle())
        s.prop("verticaltank", (12, 6 if z == 1 else 9, z), PropStyle(size=(2, 2)))
    s.prop("station", (11, 1, 0), PropStyle(size=(3, 3), height=3, light="warm"))
    s.shelf(1, (-14, -10, -11, -8), (7, -8, 14, -8), (-14, 1, -13, 5))
    s.shelf(2, (7, -10, 14, -7), (-14, -10, -12, 3))
    s.piers(0, "iron", (-11, -8), (-4, -8), (7, -3), (14, -4))
    s.wall("oilfield", (9, -1, 0), WallRun(count=2))
    s.prop("workbench", (10, 3, 0), PropStyle(size=(3, 1), light="warm"))
    s.prop("pipeelbow", (-6, -1, 0), PropStyle(light="warm"))
    s.prop("valvebank", (12, 7, 0), PropStyle(size=(2, 2)))
    s.prop("valvebank", (9, -4, 1), PropStyle(size=(2, 1)))
    s.prop("pipeelbow", (9, -8, 2), PropStyle())
    s.mark("d.cinder", (-3, -4, 0))
    s.mark("d.ice", (-8, 3, 0))
    for z in (1, 2):
        s.prop("oilcrate", (-4, -9, z), PropStyle(size=(3, 2), light="warm"))
        s.prop("autumn", (12, -8, z), PropStyle(light="cinder"))
    s.prop("sandbag", (-4, 8, 0), PropStyle(size=(3, 1)))
    s.prop("oilcrate", (-10, 7, 0), PropStyle(size=(3, 1)))
    s.prop("autumn", (-12, -2, 0), PropStyle(height=3, light="cinder"))
    for x, y in [(12, 0), (10, -4)]:
        s.prop("distiller", (x, y, 2), PropStyle(size=(2, 2), light="cinder"))
    for x, y, z in [(-8, -9, 2), (-8, -9, 1), (10, 5, 2)]:
        s.prop("oilpanel", (x, y, z), PropStyle(size=(2, 1), light="warm"))
    for x, y, z in [(0, -9, 2), (5, -9, 2), (-6, 7, 1)]:
        s.prop("mudstack", (x, y, z), PropStyle(size=(3, 1)))
    return s


VENUES = (gasworks, scrapyard, foundry, oilfield)
