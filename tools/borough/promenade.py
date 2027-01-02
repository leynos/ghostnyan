"""Outdoor concourses on the route from the pier to the plaza."""

from .site import FenceRun, PropStyle, Site, WallRun


def pier() -> Site:
    """Punch open water between a Ferris berth, the funhouse and midway."""
    s = Site(21, "harbour", "girder", "night")
    s.deck(
        0, "pier", (-14, -10, 14, -7), (-13, -6, -6, 7), (-5, -6, 7, 8), (8, -6, 14, 1)
    )
    s.channel((8, 2, 11, 5))
    s.channel((-14, 9, 14, 10))
    s.channel((-13, 8, -6, 8))
    s.wall("boardwalk", (8, 2, -1))
    s.wall("boardwalk", (-5, 9, -1), WallRun(count=6))
    for x in (8, 11):
        s.mark("d.ice", (x, 3, -1))
    s.deck(0, "tread", (-11, -2, 14, 1), (6, 6, 13, 8), (12, 2, 13, 6))
    s.deck(
        1, "pier", (-14, -10, 14, -7), (-14, -6, -12, 7), (9, -6, 14, 9), (-11, 7, 9, 9)
    )
    s.deck(1, "grating", (-12, 2, -8, 6), (5, -7, 9, -4))
    s.deck(2, "rust", (-14, -10, 14, -7), (11, -6, 14, 7), (-14, -6, -12, 7))
    s.deck(2, "pier", (-11, 6, 10, 8), (-1, -6, 2, -5))
    s.flights(((6, 1), (-10, 4)), ((-13, -2), (12, -6)))
    s.prop("wheelride", (-7, -3, 0), PropStyle(size=(6, 5), height=3, light="warm"))
    s.prop("funhouse", (0, -5, 0), PropStyle(size=(5, 4), height=3, light="neon"))
    s.wall("boardwalk", (7, -9, 0), WallRun(count=2))
    s.wall("boardwalk", (-10, -10, 1), WallRun(count=5))
    s.wall("boardwalk", (5, -10, 2), WallRun(count=3))
    s.deck(0, "contactplate", (8, -5, 14, 0))
    for x in (8, 14):
        s.mark("d.stripe", (x, -5, 0), (1, 6))
    for y in (-5, 0):
        s.mark("-d.stripe", (8, y, 0), (7, 1))
    for x, y in [(9, -4), (12, -4)]:
        s.prop("bumper", (x, y, 0))
    s.prop("bumpernose", (10, -2, 0))
    s.prop("bumpertail", (13, -1, 0))
    s.prop("-p.bumper", (9, -1, 0))
    s.prop("tickets", (-4, 1, 0), PropStyle(size=(2, 2), light="warm"))
    s.prop("ridehorse", (-11, 6, 0))
    s.prop("carriagehorse", (-6, 5, 0))
    for x in (-12, -8, -4, 0, 4, 8, 12):
        s.mark("glints", (x, 10, -1))
        s.prop("b.street", (x, -8, 1), PropStyle(light="warm"))
        s.prop("caststone", (x, -8, 0), PropStyle(height=3))
    s.prop("bumper", (13, 1, 2))
    s.shelf(1, (-14, -10, 14, -7), (9, -6, 14, -4))
    s.shelf(2, (-14, -10, 14, -7))
    s.fence((7, -6, 0), FenceRun(count=8, style="brass"))
    s.fence((7, -5, 0), FenceRun(count=3, side=True, style="brass"))
    s.fence((9, 1, 0), FenceRun(count=5, style="brass"))
    s.prop("sweets", (-8, 1, 0), PropStyle(size=(2, 1), light="warm"))
    s.prop("roulette", (-1, 8, 0), PropStyle(size=(2, 2), light="neon"))
    s.prop("roulette", (12, -3, 1), PropStyle(size=(3, 2), light="warm"))
    s.prop("fairwall", (5, 8, 0), PropStyle(size=(3, 1)))
    s.prop("tickets", (4, 8, 1), PropStyle(size=(2, 2)))
    s.prop("ridehorse", (-12, 4, 2))
    s.prop("tickets", (0, -8, 2), PropStyle(size=(3, 2), light="warm"))
    s.piers(0, "caststone", (-13, 6), (7, 7), (11, -5))
    s.mark("d.neon", (9, -1, 0))
    s.mark("d.warm", (-5, 3, 0))
    s.mark("d.ice", (1, 3, 0))
    s.prop("carousel", (4, -9, 2), PropStyle(size=(4, 3), light="neon"))
    s.prop("ridebar", (4, 7, 0), PropStyle(size=(2, 1), light="neon"))
    s.prop("ridebar", (-7, 7, 1), PropStyle(size=(2, 1), light="neon"))
    s.shelf(1, (-14, 0, -11, 3))
    for x, y in [(-12, 3), (-12, 1)]:
        s.prop("dodgem", (x, y, 2), PropStyle(size=(2, 2), light="neon"))
    for x, y, z in [(-5, -8, 2), (7, -8, 2), (-10, -8, 1)]:
        s.prop("plush", (x, y, z), PropStyle(size=(3, 2), light="warm"))
    for x, y, z in [(8, 8, 2), (-6, 8, 2), (12, 1, 1)]:
        s.prop("castlehorse", (x, y, z), PropStyle(size=(2, 1)))
    return s


def market() -> Site:
    """Stalls border a chequered trading lane leading to the cooler ramp."""
    s = Site(22, "clinker", "girder", "night")
    s.deck(0, "terrazzo", (-10, -7, 10, 8))
    s.deck(0, "ice", (5, -10, 14, -1))
    s.deck(0, "tread", (-10, 0, -4, 8), (-1, 6, 14, 8))
    s.deck(1, "pier", (-14, -10, 14, -7), (-14, -6, -9, 10), (9, -6, 14, 10))
    s.deck(1, "grating", (-9, 1, -4, 4), (-9, 7, 8, 9), (5, -7, 9, -5))
    s.deck(2, "bronze", (-14, -10, 14, -7), (-14, -6, -12, 8), (10, -6, 14, 8))
    s.deck(2, "tread", (-11, 5, 9, 6))
    s.flights(((-9, 3), (12, 7)), ((12, -2), (-12, -6)))
    for z in (0, 1, 2):
        s.wall("market", (-14, -10, z), WallRun(count=9))
    for x, y in [(-6, -5), (-2, -5), (8, 6)]:
        s.prop("suite", (x, y, 0), PropStyle(size=(4, 2), height=3, light="warm"))
    for x, y in [(-12, -8), (-12, -2), (8, 1), (9, 10)]:
        s.prop("greens", (x, y, 0), PropStyle(size=(2, 2)))
    for x, y in [(12, -8), (8, -8), (-7, 5), (12, 5)]:
        s.prop("fishmonger", (x, y, 0), PropStyle(size=(2, 2), light="ice"))
    for x, y in [(-12, 3), (-8, -9), (2, -9)]:
        s.prop("markettent", (x, y, 0), PropStyle(size=(3, 2), light="warm"))
    s.prop("markettent", (-6, 1, 0), PropStyle(size=(3, 2), light="warm"))
    s.prop("farmrack", (-10, 1, 0), PropStyle(size=(2, 1)))
    s.prop("coldstock", (2, -5, 0), PropStyle(size=(3, 1), light="ice"))
    s.prop("fishmonger", (4, 7, 0), PropStyle(size=(2, 2)))
    s.prop("farmrack", (2, 7, 0), PropStyle(size=(2, 1)))
    s.prop("fishtank", (6, -3, 0), PropStyle(size=(4, 4), height=3, light="ice"))
    s.mark("smoke", (6, -1, 0))
    s.mark("d.ice", (6, 0, 0))
    s.prop("cooler", (11, -5, 0), PropStyle(size=(3, 3), light="ice"))
    for x, y in [(-12, -5), (2, -1), (-7, 8), (-12, 6), (11, 1)]:
        s.prop("greens", (x, y, 0), PropStyle(size=(2, 2)))
    for x in (-10, -5, 0, 5, 10):
        s.prop("produce", (x, 8, 0), PropStyle(size=(2, 1)))
        s.prop("caststone", (x, -8, 0), PropStyle(height=3))
    for x in (-12, 12):
        s.prop("fishmonger", (x, 0, 1), PropStyle(size=(2, 2)))
        s.prop("produce", (x, 3, 2))
        s.prop("service", (x, 9, 1))
    s.shelf(1, (-14, -10, 14, -7), (-14, -7, -9, -2))
    s.shelf(2, (-14, -10, 14, -7))
    s.prop("chiller", (13, -1, 0), PropStyle(size=(2, 2), light="ice"))
    s.prop("chiller", (14, -7, 1), PropStyle(size=(2, 2), light="ice"))
    _stock_market_galleries(s)
    return s


def _stock_market_galleries(s: Site) -> None:
    """Add roof and gallery stock after the lower trading lane is reserved."""
    for x, y in [(-6, -3), (-3, -4), (-4, -1), (6, 4), (10, 6), (-4, 7)]:
        s.prop("lettuce" if x < 0 else "fishcrate", (x, y, 0))
    for x in (-6, 5):
        s.prop("victorian", (x, -7, 0), PropStyle(height=3, light="warm"))
        s.prop(
            "farmrack" if x < 0 else "markettent",
            (x, -8, 1),
            PropStyle(size=(3, 2), light="warm"),
        )
    s.prop("fishcrate", (12, 4, 1))
    s.prop("produce", (5, 5, 2))
    s.prop("greens", (-6, 6, 2), PropStyle(size=(2, 2)))
    s.piers(0, "caststone", (-9, -4), (14, -6))
    s.prop("lobster", (12, -9, 1), PropStyle(size=(3, 1), light="ice"))
    s.prop("lobster", (-7, -9, 2), PropStyle(size=(3, 1), light="ice"))
    s.prop("greenglass", (7, -8, 2), PropStyle(size=(2, 2), light="warm"))
    s.prop("greenglass", (-9, 10, 0), PropStyle(size=(2, 2)))
    s.shelf(1, (11, 5, 14, 7))
    for x, y in [(-6, -7), (9, -8)]:
        s.prop("markettent", (x, y, 2), PropStyle(size=(3, 2), light="warm"))
    for x, y, z in [(12, 6, 2), (4, -7, 1), (-3, -9, 1)]:
        s.prop("coldstock", (x, y, z), PropStyle(size=(3, 1), light="ice"))
    for x, y, z in [(-12, 4, 2), (-12, 1, 2), (0, -9, 2), (8, 7, 1)]:
        s.prop("farmrack", (x, y, z), PropStyle(size=(2, 1)))


def plaza() -> Site:
    """Cross the dark pool on pale stones under the elevated office lobby."""
    s = Site(23, "granite", "white", "glass")
    s.deck(0, "veined", (-14, -10, -5, 10), (-4, 6, 14, 10), (-4, -10, 10, -7))
    s.deck(0, "harbour", (-5, -6, 6, -3), (-3, -2, -3, 1), (2, -2, 3, 1), (7, -2, 8, 1))
    s.deck(0, "limestone", (-5, -4, 6, -4), (0, -6, 0, 0))
    s.mark("d.stone", (0, -6, 0), (1, 7))
    s.mark("d.stone", (-5, -4, 0), (12, 1))
    s.deck(0, "tread", (10, -10, 14, 10))
    s.deck(1, "veined", (-14, -10, 14, -7), (-14, -6, -7, 9), (11, -6, 14, 9))
    s.deck(1, "granite", (-7, 6, 2, 9), (3, 7, 11, 8))
    s.deck(2, "limestone", (-14, -10, 14, -7), (-14, -6, -9, 7), (12, -6, 14, 9))
    s.deck(2, "granite", (-8, 5, -5, 7), (-8, -6, -6, -1))
    s.cut(1, (12, -3, 14, 6))
    s.cut(2, (13, -3, 14, 5))
    s.flights(((-7, 3), (8, 8)), ((-11, -2), (12, -6)))
    for z in (0, 1, 2):
        s.wall_sequence(
            "marble", (-14, -10, z, False), ("0301230", "3010301", "0303010")[z]
        )
        s.wall_sequence("marble", (-14, -9, z, True), ("103030", "030103", "301030")[z])
    s.prop("splash", (-4, -6, 0), PropStyle(size=(4, 3), height=3, light="warm"))
    s.prop("granitepool", (6, -1, 0), PropStyle(size=(4, 4), height=3, light="warm"))
    s.prop("scarlet", (-4, 0, 0), PropStyle(size=(2, 2), height=3))
    s.prop("scarlet", (6, 9, 0), PropStyle(size=(2, 2), height=3))
    s.prop("reflect", (-10, 5, 0), PropStyle(size=(3, 2), height=3, light="warm"))
    s.mark("d.rail", (13, -10, 0), (1, 21))
    s.prop("tram", (13, 0, 0), PropStyle(size=(3, 10), height=3, light="warm"))
    s.prop("canopy", (11, 2, 0), PropStyle(size=(2, 4)))
    for z in (1, 2):
        s.prop("scarlet", (-12, 3, z), PropStyle(light="warm"))
        s.prop("scarlet", (6, -8, z), PropStyle(light="warm"))
        s.prop("service", (11 if z == 1 else 14, 4 if z == 1 else -4, z))
    s.shelf(1, (-14, -10, -7, 3), (-7, -10, 14, -7))
    s.shelf(2, (-14, -10, -9, -5), (12, -8, 14, -7))
    for x, y in [(-9, 1), (-5, 4), (9, 6), (9, -4)]:
        s.prop("marblebox", (x, y, 0), PropStyle(size=(2, 1), light="warm"))
    s.prop("monogram", (-10, -6, 0), PropStyle(size=(2, 2), height=3, light="warm"))
    s.prop("golden", (-5, 6, 0))
    s.prop("golden", (8, 5, 0))
    s.prop("golden", (9, -7, 1))
    s.prop("golden", (-9, -7, 1))
    s.prop("marblebox", (-7, 6, 2), PropStyle(size=(2, 1)))
    s.prop("reflect", (-1, -8, 1), PropStyle(size=(3, 2), light="warm"))
    s.mark("glints", (1, -5, 0))
    s.mark("glints", (3, -3, 0))
    s.mark("d.ice", (-3, -3, 0))
    s.mark("d.ice", (6, -3, 0))
    s.prop("officepod", (-9, -4, 1), PropStyle(size=(2, 2), light="ice"))
    s.prop("officepod", (-7, -9, 2), PropStyle(size=(2, 2), light="warm"))
    s.prop("gatepair", (2, -9, 1), PropStyle(size=(3, 1), light="ice"))
    s.prop("gatepair", (-11, 0, 0), PropStyle(size=(3, 1), light="ice"))
    s.shelf(1, (7, 7, 9, 7))
    for x, y in [(-3, -8), (14, 8)]:
        s.prop("signature", (x, y, 2), PropStyle(size=(2, 2), light="ice"))
    for x, y, z in [(-9, -8, 2), (8, -9, 1), (-12, 5, 1)]:
        s.prop("newsconsole", (x, y, z), PropStyle(size=(2, 2), light="warm"))
    for x, y, z in [(-12, -3, 2), (-11, 3, 2), (-2, 7, 1), (5, -8, 2)]:
        s.prop("redtwig", (x, y, z))
    return s


VENUES = (pier, market, plaza)
