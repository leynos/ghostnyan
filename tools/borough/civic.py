"""Places to gather, from the public baths to the pavilion above the coach park."""

from .services import chain
from .site import FenceRun, PropStyle, Site, WallRun


def baths():
    """Sink the tiled racing lanes between bleachers and a boiler inspection aisle."""
    s = Site(3, "terrazzo", "white", "brass")
    s.deck(0, "faience", (-7, -6, 6, 9))
    s.deck(0, "tread", (8, -10, 14, 10))
    s.deck(1, "lockers", (-14, -10, 14, -6), (-14, -5, -7, 10), (7, -5, 14, 10))
    s.deck(2, "limestone", (-14, -10, 13, -7), (-14, -6, -10, 8), (10, -6, 13, 4))
    s.deck(2, "grating", (-9, -8, 9, -7))
    s.cut(1, (4, -6, 8, -2), (8, 1, 10, 5))
    s.flights(((7, 5), (-7, 1)), ((11, -2), (-14, -6)))
    _bath_lanes(s)
    _baths_pool_fittings(s)
    _baths_upper(s)
    return s


def _bath_lanes(s):
    """Bound the pool and mark each racing lane before placing fittings."""
    for y in range(-5, 10):
        s.solid(0, (-8, y, -8, y), 3)
        s.mark("-w.bath", (-7, y, 0))
    for x in range(-7, 7):
        lane = x in (-5, -2, 1, 4)
        s.solid(0, (x, -7, x, -7), 3)
        s.mark("w.turn" if lane else "w.bath", (x, -6, 0))
        if lane:
            s.mark("d.lane", (x, -6, 0), (1, 15))
            s.mark("d.tee", (x, -5, 0))
            if x != 4:
                s.prop("podium", (x, -6, 1))


def _baths_upper(s):
    """Build the tiled walls around the upper bathing deck."""
    for z in range(3):
        s.wall("lido", (-14, -10, z), WallRun(count=9))
        s.wall("lido", (-14, -10, z), WallRun(count=3, side=True))
        s.wall("lavatory", (-14, -1, z), WallRun(count=1, side=True))
        s.wall("lido", (-14, 2, z), WallRun(count=2, side=True))
    _baths_balconies(s)


def _baths_balconies(s):
    """Fit the balconies with benches, lockers and drain details."""
    for x in (-13, -8, -1, 6, 12):
        s.prop("alabaster", (x, -9, 2))
    s.shelf(1, (-14, -10, -7, 8), (-7, -10, 3, -6), (7, -2, 12, 0))
    s.shelf(2, (-14, -10, -10, -7))
    s.piers(0, "tile", (8, -1), (10, 0))
    s.prop("locker", (10, 8, 0))
    s.prop("handcart", (12, 3, 1))
    s.prop("handcart", (-10, -7, 1))
    for x in (-6, -3, 0, 3):
        s.mark("d.ice", (x, -4, 0))
    for y in (-4, 1, 6):
        s.mark("d.warm", (-6, y, 0))
        s.mark("d.ice", (3, y + 1, 0))
    s.prop("tilesink", (-11, 4, 1), PropStyle(size=(2, 2)))
    _baths_fittings(s)


def _baths_fittings(s):
    """Stock the upper balconies and join their service pipes."""
    for x in (-9, -3, 2):
        s.prop("poolbench", (x, -8, 2), PropStyle(size=(3, 1)))
        s.prop("bathbanner", (x, -9, 1), PropStyle(light="warm"))
    for y in (-4, 2, 8):
        s.prop("bathbanner", (-9, y, 1), PropStyle(light="warm"))
    s.prop("resin", (13, 4, 0))
    chain(s, "pipe", 0, [(10, -4), (10, -1), (11, -1)])
    chain(s, "pipe", 0, [(10, 2), (9, 2), (9, 7)])
    s.prop("pipeelbow", (10, 6, 0))
    for x, y, z in [(-12, -7, 2), (-6, -8, 2), (12, -8, 1)]:
        s.prop("spa", (x, y, z), PropStyle(size=(3, 2), light="warm"))
    for x, y, z in [(-10, 4, 2), (11, 4, 1), (2, -8, 1)]:
        s.prop("rescuehook", (x, y, z))
    for x, y, z in [(-11, 6, 1), (-4, -9, 2)]:
        s.prop("diveseat", (x, y, z), PropStyle(size=(1, 2), light="ice"))


def soundcheck():
    """Put the truss on a raised stage beside a rain-filled nine-cell bowl."""
    s = Site(8, "asphalt", "girder", "night")
    s.deck(0, "slab", (-13, -6, -7, 6), (3, -1, 13, 9))
    s.deck(1, "tread", (-14, -10, 14, -7), (-14, -6, -10, 9), (10, -6, 14, -2))
    s.terrace("tread", (-5, -8, 3, -3), "tags", "theatreback", "wildstyle")
    s.deck(1, "grating", (-10, 5, 0, 6), (-4, -7, -3, 6))
    s.deck(2, "grating", (-13, -10, 14, -7), (-13, -6, -10, 9), (12, -6, 14, 2))
    s.deck(2, "tread", (-14, -10, -8, -7), (-9, 5, -3, 7), (8, -7, 11, -5))
    s.flights(((2, 2), (-11, 5)), ((-12, -2), (12, -6)))
    s.prop("bandstand", (-1, -6, 1), PropStyle(size=(7, 6), height=3, light="neon"))
    _soundcheck_bowl_and_rig(s)
    return s


def pavilion():
    """Frame one suspended beomjong with timber posts and an open stone landing."""
    s = Site(9, "asphalt", "plinth", "stone")
    s.deck(0, "sandstone", (2, -9, 12, 7))
    s.deck(1, "sandstone", (-13, -10, 14, -6), (-13, -5, -9, 7), (11, -5, 14, 9))
    s.terrace("granite", (3, -7, 11, 1), "monolith")
    s.deck(
        2,
        "sandstone",
        (-13, -10, 14, -8),
        (-13, -7, 14, -7),
        (-13, -6, -9, 6),
        (12, -6, 14, 9),
    )
    s.cut(2, (3, -7, 11, -7))
    s.deck(2, "sandstone", (3, -7, 4, -7))
    s.flights(((7, 6), (-12, 6)), ((-11, -2), (13, -6)))
    _pavilion_bell_and_yard(s)
    _pavilion_roof_and_garden(s)
    return s


def _soundcheck_bowl_and_rig(s):
    """Lay out the skate bowl, stage lighting and upper rig."""
    for x in (-5, 3):
        s.prop("stack", (x, -3, 1), PropStyle(light="neon"))
    s.prop("quarterpipe", (-9, -4, 0), PropStyle(size=(4, 4), height=3))
    s.prop("decker", (-10, 0, 0), PropStyle(size=(4, 4), height=3))
    s.prop("kicker", (-9, 4, 0), PropStyle(size=(3, 2)))
    s.prop("tag", (-5, -1, 0), PropStyle(size=(3, 1)))
    s.prop("b.street", (-13, 8, 0), PropStyle(light="warm"))
    s.piers(0, "iron", (-3, 1))
    s.prop("deckrail", (-9, 8, 0), PropStyle(size=(2, 2)))
    s.prop("rockbin", (-5, 6, 0))
    s.prop("service", (-12, 6, 0))
    for x, y in [(-2, 0), (3, -1), (6, -1)]:
        s.mark("d.neon", (x, y, 0))
    for x in range(-1, 2):
        for y in range(-1, 2):
            s.mark(f"d.bowl{x + 1}{y + 1}", (8 + 3 * x, 4 + 3 * y, 0))
    for y, x, u in [
        (1, 7, 10),
        (2, 6, 11),
        (3, 5, 11),
        (4, 5, 11),
        (5, 5, 11),
        (6, 5, 10),
        (7, 6, 9),
    ]:
        s.solid(0, (x, y, u, y), 1)
    s.mark("d.footlights", (-1, -3, 1))
    s.mark("d.neon", (-1, 4, 0))
    s.mark("d.warm", (1, 2, 0))
    s.mark("d.warm", (3, 2, 0))
    s.fence((-14, -10, 0), FenceRun(count=29))
    s.fence((-14, -9, 0), FenceRun(count=20, side=True))
    s.fence((14, -9, 0), FenceRun(count=20, side=True))
    for x in (-10, -5):
        s.prop("iron", (x, -9, 0), PropStyle(height=3))
        s.prop("iron", (x, -9, 1), PropStyle(height=3))
    _soundcheck_upper(s)


def _pavilion_roof_and_garden(s):
    """Build the pavilion roof, gardens and devotional fixtures."""
    for z in (1, 2):
        s.wall("pavilion", (-12, -10, z), WallRun(count=5))
        s.wall("pavilion", (3, -10, z), WallRun(count=3))
        for x in (-11, -5, 1, 7, 12):
            s.prop("lantern", (x, -9, z), PropStyle(light="warm"))
    _pavilion_garden(s)


def _soundcheck_upper(s):
    """Fit the upper music venue and lighting rig."""
    s.wall("venue", (-12, -10, 2), WallRun(count=2))
    s.shelf(1, (-14, -10, -10, 2), (-10, -10, 14, -7))
    s.shelf(2, (-14, -10, -10, -2), (-14, -1, -12, 4))
    s.prop("spotlight", (8, -4, 0), PropStyle(size=(2, 2), height=3, light="neon"))
    s.prop("spotlight", (-6, -4, 0), PropStyle(size=(2, 2), height=3, light="neon"))
    s.prop("stagekey", (8, -8, 2), PropStyle(size=(3, 2), light="neon"))
    s.prop("stack", (10, -8, 2))
    s.prop("stack", (4, -8, 2))
    s.prop("kicker", (-12, 1, 2), PropStyle(size=(3, 2)))
    s.prop("cases", (-12, 1, 1), PropStyle(size=(2, 1)))
    s.mark("d.neon", (9, 3, 0))
    s.mark("d.ice", (5, 1, 0))
    s.mark("d.neon", (-5, 2, 0))
    s.prop("ampbay", (-6, -8, 2), PropStyle(size=(2, 1), light="neon"))
    s.prop("rockbin", (-7, -8, 1), PropStyle(size=(3, 1)))
    s.prop("actionbike", (12, 0, 0), PropStyle(size=(2, 1)))
    s.shelf(1, (-14, 1, -10, 5), (-11, 5, -8, 6))
    s.piers(0, "iron", (-13, 3))
    for x, y in [(-7, -9), (13, -8)]:
        s.prop("backline", (x, y, 2), PropStyle(size=(2, 1), light="neon"))
    for x, y, z in [(-12, 6, 2), (-13, -5, 1)]:
        s.prop("vert", (x, y, z), PropStyle(size=(1, 3)))
    s.prop("mixdesk", (-11, -8, 2), PropStyle(size=(3, 1), light="neon"))


def _pavilion_garden(s):
    """Plant the courtyard and add shrine details."""
    s.shelf(1, (-13, -10, -9, -8), (5, -10, 13, -8))
    s.shelf(2, (-13, -10, -9, -3))
    for x, y in [(3, 10), (13, 10), (13, -4)]:
        s.prop("pine", (x, y, 0), PropStyle(size=(2, 2), height=3))
    for x, y in [(-7, 7), (-5, 6), (-3, 8), (11, 7), (11, 4)]:
        s.prop("hedge", (x, y, 0), PropStyle(size=(2, 2)))
    for z in (1, 2):
        s.prop("pine", (-10, 2 if z == 1 else 6, z), PropStyle(size=(2, 2)))
        s.prop("hedge", (13, 3, z), PropStyle(size=(2, 2)))
    s.mark("d.warm", (8, 0, 1))
    s.mark("d.warm", (7, -3, 1))
    s.mark("d.warm", (9, 6, 0))
    s.mark("d.ice", (-4, 3, 0))
    s.mark("d.ice", (-5, -1, 0))
    s.mark("smoke", (-2, -7, 0))
    s.prop("cove", (-13, 4, 1))
    s.prop("ritual", (7, -6, 1), PropStyle(size=(3, 1), light="warm"))
    s.prop("coaches", (-4, -2, 0), PropStyle(size=(2, 1)))
    for x in (-7, 8):
        s.prop("prayer", (x, -9, 2), PropStyle(light="warm"))
    s.openings.update([(3, 1, 1), (4, 1, 1)])
    for x, y in [(-3, -8), (10, -9)]:
        s.prop("shrine", (x, y, 2), PropStyle(size=(3, 3), light="warm"))
    for x, y, z in [(-9, -8, 2), (0, -8, 2), (10, -9, 1)]:
        s.prop("paperprayer", (x, y, z), PropStyle(size=(3, 1)))
    for x, y, z in [(-13, 6, 1), (12, 6, 1), (-12, -2, 2), (12, 6, 2)]:
        s.prop("haetae", (x, y, z), PropStyle(light="warm"))


def _baths_pool_fittings(s):
    """Place the pool equipment, floor markings and service machinery."""
    s.prop("springboard", (6, -5, 0), PropStyle(size=(3, 3), height=3, light="warm"))
    s.mark("d.wash", (1, -2, 0))
    s.mark("w.bath", (-8, -6, 0))
    s.mark("-w.bath", (-7, -6, 0))
    s.prop("champion", (3, -6, 0), PropStyle(height=3, light="warm"))
    for x, y in [(-5, 7), (3, -4), (-7, -2), (-7, 6)]:
        s.mark("d.warm", (x, y, 0))
    for y in (-3, 5):
        s.prop("poolladder", (-7, y, 1))
        s.openings.add((-7, y, 1))
    for i, (x, y) in enumerate(
        [(-7, -4), (-6, -3), (-7, 2), (-6, 6), (6, 1), (6, 3), (5, 7), (-4, -6)]
    ):
        s.mark(f"d.{('fracture', 'water', 'splashes')[i % 3]}{i % 4}", (x, y, 0))
    s.mark("litter", (-5, 1, 0))
    s.mark("litter", (1, 7, 0))
    s.prop("caskets", (5, 8, 0))
    s.prop("cases", (-6, 4, 0), PropStyle(size=(2, 1)))
    _baths_service_aisle(s)


def _pavilion_bell_and_yard(s):
    """Suspend the bronze bell and furnish the stone landing."""
    s.mark("d.bronze", (7, -3, 1))
    s.prop("bellmetal", (7, -3, 1), PropStyle(size=(3, 3), height=3, light="warm"))
    s.mark("p.pagodaroof", (7, -3, 1))
    s.prop("drum", (9, -4, 1))
    s.mark("p.cables", (9, -4, 1))
    for x, y in [(4, -6), (4, -1), (10, -1), (9, -6)]:
        s.prop("carving", (x, y, 1), PropStyle(height=3))
    for x in (5, 9):
        s.prop("votive", (x, 1, 1), PropStyle(light="warm"))
        s.prop("cove", (x, 5, 0), PropStyle(light="warm"))
    for x in (6, 8):
        s.solid(0, (x, 2, x, 5))
        s.mark("a.stone", (x, 5, 0))
        s.openings.add((x, 1, 1))
    _pavilion_motor_yard(s)


def _pavilion_motor_yard(s):
    """Park the service vehicles and place the courtyard edge."""
    for x in (-11, -7):
        s.prop("motorway", (x, -3, 0), PropStyle(size=(3, 7), height=3, light="warm"))
    s.prop("chopper", (-2, -7, 0), PropStyle(size=(5, 4), height=2))
    s.mark("sparks", (-3, -6, 0))
    s.mark("smoke", (-1, -7, 0))
    s.mark("d.cinder", (-4, -5, 0))
    s.prop("cases", (-3, 0, 0), PropStyle(size=(2, 1)))
    s.prop("caskets", (2, 3, 0))
    s.fence((-9, 5, 0), FenceRun(count=2, side=True))
    s.fence((-8, 2, 0), FenceRun(count=3))
    for x, y in [(-13, 9), (13, 7), (-1, 9), (-6, 10), (13, 1)]:
        s.prop("fir", (x, y, 0), PropStyle(size=(2, 2)))


def _baths_service_aisle(s):
    """Fit the boiler inspection aisle and adjacent benches."""
    for x in (-11, 10):
        s.prop("service", (x, 5, 0))
    for y in (-5, 1, 7):
        s.prop("welder", (12, y, 0), PropStyle(size=(2, 2)))
        s.prop("gearbox", (10, y, 0), PropStyle(light="warm"))
        s.prop("benchbank", (-11, y + 1, 1), PropStyle(size=(4, 2)))
