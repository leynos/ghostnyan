"""Medical access, the underground interchange and the municipal sluice."""

from .services import chain
from .site import FenceRun, PropStyle, Site, WallRun, area


def _diversion_surfaces(s):
    """Place the separated medical floors before their vertical links."""
    s.deck(0, "granite", (-14, -10, -4, 10))
    s.deck(0, "asphalt", (-13, -8, -5, 2))
    s.deck(0, "terrazzo", (-2, 3, 14, 6))
    s.deck(0, "faience", (2, -10, 12, 2))
    s.deck(1, "slab", (-14, -10, 14, -7), (-14, -6, -11, 9), (6, -6, 14, 9))
    s.deck(1, "faience", (2, -7, 13, 1))
    s.deck(1, "grating", (-10, 5, 5, 6))
    s.deck(2, "asphalt", (-14, -10, 14, -7), (-14, -6, -4, 5))
    s.deck(1, "faience", (-13, -9, -6, -3))
    s.deck(2, "tread", (10, -6, 14, 5), (-11, 5, 10, 6))


def _diversion_theatres(s):
    """Fit identical treatment equipment to both occupied levels."""
    for z in (0, 1):
        s.wall("ward", (1, -10, z), WallRun(count=4))
        s.wall("ward", (-14, -10, z), WallRun(count=5))
        s.prop("surgeon", (6, -4, z), PropStyle(size=(3, 2), light="ice"))
        s.mark("p.theatre", (6, -4, z))
        s.prop("gurney", (3, -1, z), PropStyle(size=(2, 1)))
        s.prop("service", (12, 4, z), PropStyle())
        s.prop("surgeon", (12, -6, z), PropStyle(size=(2, 2)))
        s.mark("p.theatre", (12, -6, z))


def _diversion_curtains(s):
    """Mark the door and window faces beside each treatment curtain."""
    for z in (0, 1):
        s.prop("curtain", (8, -2, z), PropStyle(size=(2, 2)))
        s.prop("curtain", (4, -5, z), PropStyle(size=(2, 2)))
        s.wall_sequence("ward", (2, -10, z, True), ("20", "12")[z])
        s.mark("-door.ward3" if z == 0 else "-w.ward0", (2, -4, z))
        s.mark("d.ice", (6, -2, z))
        s.prop("handcart", (10, -7, z), PropStyle())
        s.mark("-d.redline", (0, 3, z), (13, 1))


def diversion():
    """Run a theatre strip along the roof garden opposite the landing pad."""
    s = Site(10, "lockers", "white", "glass")
    _diversion_surfaces(s)
    s.flights(((6, 5), (-11, 5)), ((10, -2), (-13, 1)))
    _diversion_theatres(s)
    for x, y in [(-11, -7), (-5, 3), (-4, -6)]:
        s.prop("b.street", (x, y, 0), PropStyle(light="cinder"))
    s.prop("ambulance", (-8, -1, 0), PropStyle(size=(4, 6), light="cinder"))
    s.prop("gurney", (-2, 0, 0), PropStyle(size=(2, 1)))
    s.prop("rotor", (-7, -3, 2), PropStyle(size=(5, 5), height=3))
    s.mark("d.pad", (-7, -3, 2))
    s.prop("sock", (-11, -4, 2), PropStyle())
    s.prop("service", (10, 3, 2), PropStyle())
    s.fence((-13, 9, 0), FenceRun(count=6))
    s.fence((4, 9, 0), FenceRun(count=7))
    for x in (0, 9):
        s.mark("d.white", (x, -9, 0), (1, 18))
    s.prop("triage", (11, 2, 0), PropStyle(size=(3, 2), light="warm"))
    _diversion_curtains(s)
    s.room(0, (2, -10, 10, -2))
    s.mark("-door.ward3", (11, -10, 0))
    s.wall_sequence("ward", (11, -7, 0, True), "02")
    for x, bay in [(2, 2), (5, 1), (8, 0)]:
        s.mark(f"cut.ward{bay}", (x, -1, 0))
    s.prop("triage", (10, 3, 1), PropStyle(size=(2, 2), light="ice"))
    s.prop("gurney", (0, 5, 1), PropStyle(size=(2, 1)))
    s.shelf(1, (-14, -10, -6, -4), (1, -10, 14, -7))
    s.shelf(2, (-14, -10, -4, -7))
    s.prop("bedwire", (-9, -6, 1), PropStyle(size=(3, 2), light="ice"))
    s.prop("curtain", (-12, -5, 1), PropStyle(size=(2, 2)))
    s.prop("medlock", (-7, -9, 1), PropStyle(size=(2, 1)))
    s.piers(0, "concrete", (-12, -3), (-6, -5), (9, 0))
    s.piers(1, "concrete", (-12, -3), (-6, -5))
    for z in (0, 1):
        s.prop("bedwire", (13, -2, z), PropStyle(size=(3, 2), light="ice"))
        s.prop("respirator", (11, -4, z), PropStyle())
    s.prop("chillerfan", (-5, -9, 2), PropStyle(size=(3, 2)))
    s.shelf(1, (-14, 1, -11, 5))
    s.prop("airbridge", (-3, -7, 2), PropStyle(size=(3, 2), light="cinder"))
    for x, y, z in [(5, -8, 2), (11, 3, 2), (9, -5, 1), (-11, -7, 1)]:
        s.prop("trauma", (x, y, z), PropStyle(size=(1, 2)))
    for x, y, z in [(11, -8, 2), (8, -8, 2), (5, 1, 1)]:
        s.prop("medlock", (x, y, z), PropStyle(size=(2, 1), light="ice"))
    return s


def garage():
    """Carve two offset oval openings through successive parking ramps."""
    s = Site(11, "asphalt", "signal", "brass")
    _carve_garage_well(s)
    s.flights(((9, 4), (-12, 5)), ((-13, -2), (11, -6)))
    _park_garage(s)
    return s


def _carve_garage_well(s: Site) -> None:
    """Reserve the well and its descending lane before adding links."""
    s.deck(0, "slab", (-14, -10, 14, -6), (7, -5, 14, 10), (-14, -5, -10, 10))
    _carve_garage_decks(s)
    _reserve_garage_ground(s)
    s.mark("i.helix", (-7, -3, 0))


def _carve_garage_decks(s: Site) -> None:
    """Cut the oval opening through the upper parking decks."""
    for z, offset in [(1, -2), (2, 3)]:
        s.deck(z, "slab", (-14, -10, 14, 10))
        for x, y in area((-14, -10, 14, 10)):
            r = ((x - offset) / 9.1) ** 2 + (y / 6.4) ** 2
            if r < 1 or abs(x) + abs(y) > 20:
                s.cut(z, (x, y, x, y))
            elif r < 1.38:
                s.deck(z, "asphalt", (x, y, x, y))


def _reserve_garage_ground(s: Site) -> None:
    """Keep the descending lane outside the playable parking decks."""
    for x, y in area((-12, -8, -3, 2)):
        if (x + 7) ** 2 + (y + 3) ** 2 < 25:
            s.cut(0, (x, y, x, y))
            s.curves.add((x, y))


def _park_garage(s: Site) -> None:
    """Populate the three decks after the ramps and shafts are clear."""
    for z in range(3):
        s.wall("parking", (-10, -10, z), WallRun(count=7))
        for x in (-9, -5, -1, 3, 7):
            s.mark("d.stripe", (x, -10, z), (1, 4))
            s.mark("d.stripe", (x, 7, z), (1, 4))
    for key, x, y, z in [
        ("sedan", 1, 9, 0),
        ("coupe", 1, -8, 0),
        ("pickup", 5, 9, 0),
        ("coupe", -7, -8, 1),
        ("sedan", -7, 9, 1),
        ("taxicab", 1, -8, 1),
        ("carwreck", -8, -9, 2),
        ("coupe", 5, 9, 2),
    ]:
        size = (4, 2) if key == "carwreck" else (2, 3 if z else 4)
        s.prop(key, (x, y, z), PropStyle(size=size, light="cinder"))
    s.prop("taxicab", (-3, -9, 0), PropStyle(size=(2, 3), light="warm"))
    for x, y in [(-12, -5), (-9, 3), (-3, -6), (9, -6), (8, 7), (12, 1)]:
        s.prop("piles", (x, y, 0), PropStyle(height=3, light="warm"))
    s.mark("d.cinder", (-4, 1, 0))
    s.prop("shed", (3, -3, 0), PropStyle(size=(3, 3), light="warm"))
    s.prop("boomgate", (2, -1, 0), PropStyle(size=(2, 1)))
    s.prop("meter", (4, -1, 0), PropStyle())
    s.prop("booth", (-12, 1, 1), PropStyle(size=(2, 2)))
    s.prop("coupe", (12, 2, 1), PropStyle(size=(2, 4), light="cinder"))
    s.prop("taxicab", (-10, 0, 2), PropStyle(size=(3, 2)))
    s.prop("meter", (8, -7, 2), PropStyle())
    s.shelf(1, (-14, -10, -10, -8), (0, -10, 14, -7), (-14, -6, -13, 2))
    s.shelf(2, (-14, -10, 14, -7), (11, -7, 14, -7))
    _stock_garage_upper(s)


def _stock_garage_upper_part1(s: Site) -> None:
    """Compose one consecutive section of the _stock_garage_upper venue."""
    """Place small vehicles and work gear on the cutaway decks."""
    for z in (0, 1, 2):
        if z != 1:
            s.prop(
                "saloon" if z == 0 else "sedan",
                (5, -9 if z == 2 else -8, z),
                PropStyle(size=(2, 3) if z == 2 else (2, 4), light="cinder"),
            )
        if z != 2:
            s.prop("moto", (1 if z else -8, 9 if z else 8, z), PropStyle(size=(2, 1), light="warm"))
        for x in (-9, 1 if z == 2 else 3):
            s.prop("hazardpost", (x, -8 if x < 0 and z == 0 else -7, z), PropStyle())
    s.prop("moto", (6, 2, 0), PropStyle(size=(2, 2)))
    s.mark("d.warm", (4, -1, 0))
    s.mark("d.ice", (0, 5, 0))
    s.mark("d.cinder", (-4, 0, 0))
    s.piers(1, "caststone", (-11, 1), (-9, 6), (3, 9))


def _stock_garage_upper_part2(s: Site) -> None:
    """Compose one consecutive section of the _stock_garage_upper venue."""
    s.prop("sedan", (12, 8, 0), PropStyle(size=(4, 2), light="cinder"))
    s.prop("pickup", (11, 7, 1), PropStyle(size=(4, 2)))
    s.prop("sedan", (-10, 4, 2), PropStyle(size=(4, 2)))
    s.shelf(1, (-14, 3, -11, 5))
    for x, y, z in [(13, 3, 2), (-4, -8, 1)]:
        s.prop(
            "toll", (x + 1 if z == 1 else x, y, z), PropStyle(size=(2, 2), light="warm")
        )
    for x, y, z in [(-3, -8, 2), (13, -4, 1)]:
        s.prop("carwreck", (x, y, z), PropStyle(size=(3, 2), light="cinder"))
    for x, y, z in [(0, 7, 2), (-11, -2, 1), (9, -8, 2)]:
        s.prop("roadwork", (x, y, z), PropStyle(size=(2, 1)))


def _stock_garage_upper(s: Site) -> None:
    _stock_garage_upper_part1(s)
    _stock_garage_upper_part2(s)


def _local_part1(s: Site) -> None:
    """Compose one consecutive section of the local venue."""
    s.deck(0, "harbour", (6, -10, 9, 10))
    s.deck(0, "ballast", (-12, -10, -9, 10))
    s.deck(0, "sandstone", (5, -10, 5, 10), (-8, -10, -8, 10))
    s.deck(0, "tread", (6, 6, 9, 8))
    s.deck(1, "lockers", (-14, -10, 14, -7), (-14, -6, -7, 10), (11, -6, 14, 10))
    s.deck(1, "tread", (-7, -6, 11, -5), (-7, 6, 11, 7))
    s.deck(2, "slab", (-14, -10, 14, -7), (11, -6, 14, 9), (-14, -6, -9, 9))
    s.deck(2, "grating", (-8, 7, 10, 9))
    s.flights(((-7, 4), (14, -3)), ((12, -2), (-10, -6)))
    for x in (-11, 8):
        s.mark("d.rail", (x, -10, 0), (1, 21))


def _local_part2(s: Site) -> None:
    """Compose one consecutive section of the local venue."""
    s.mark("d.stripe", (5, -10, 0), (1, 21))
    s.mark("d.stripe", (-8, -10, 0), (1, 21))
    s.mark("d.shadow5", (8, -1, 0))
    s.prop("carriage", (8, -1, 0), PropStyle(size=(3, 10), height=3, light="warm"))
    s.fence((2, -4, 0), FenceRun(count=4, style="brass"))
    s.fence((-2, -3, 0), FenceRun(count=2, style="brass"))
    s.wall("platform", (-14, -10, 0), WallRun(count=6))
    s.wall("platform", (-14, -9, 0), WallRun(count=6, side=True))
    s.wall("platform", (-14, -10, 1), WallRun(count=9))
    s.wall("platform", (-13, -10, 2), WallRun(count=9))


def _local_part3(s: Site) -> None:
    """Compose one consecutive section of the local venue."""
    _local_tile_posts(s)
    _local_service_arcade(s)
    s.shelf(1, (-14, -10, -7, -1), (-7, -10, 5, -5), (12, -10, 14, -5))
    s.shelf(2, (-14, -10, 14, -7))
    s.piers(0, "tile", (-5, -5), (1, -5))
    _stock_local_platform(s)


def _local_tile_posts(s: Site) -> None:
    """Set out station columns and ground-floor service furniture."""
    for x in (-6, 3):
        for y in (-7, -1, 9):
            s.prop("tile", (x, y, 0), PropStyle(height=3, light="warm"))
    s.prop("turnstile", (-4, -3, 0), PropStyle(size=(3, 1)))
    s.prop("turnstile", (0, -4, 0), PropStyle(size=(3, 1)))
    s.prop("mapbox", (-5, -1, 0), PropStyle(size=(1, 2), light="ice"))
    s.prop("news", (-6, 8, 0), PropStyle(size=(3, 1)))


def _local_service_arcade(s: Site) -> None:
    """Fit the upper-level arcade with turnstiles and service desks."""
    for z in (1, 2):
        s.prop("mapbox", (0, -8, z), PropStyle(size=(1, 2)))
        for x in (-12, 12):
            s.prop("turnstile", (x, 4, z), PropStyle(size=(3, 1)))
            s.prop("service", (x, -8, z), PropStyle())


def local():
    """Keep one flooded track between a mosaic platform and the service arcade."""
    s = Site(12, "terrazzo", "plinth", "night")
    _local_part1(s)
    _local_part2(s)
    _local_part3(s)
    return s


def _stock_local_platform(s: Site) -> None:
    """Fit passenger furniture after both route levels are connected."""
    for y in (-5, -2, 1):
        s.mark("d.warm", (6, y, 0))
    s.prop("vendor", (-6, -5, 0), PropStyle())
    s.prop("newsbench", (3, 7, 0), PropStyle(size=(3, 1)))
    s.prop("payphone", (-8, 6, 0), PropStyle())
    s.prop("newsbench", (10, -8, 1), PropStyle(size=(3, 1)))
    s.prop("newsbench", (-7, -8, 2), PropStyle(size=(3, 1)))
    s.prop("vendor", (-3, -8, 1), PropStyle())
    s.prop("news", (-9, 6, 1), PropStyle(size=(2, 1)))
    s.mark("d.ice", (0, -1, 0))
    s.prop("paybox", (-12, -4, 1), PropStyle(size=(2, 2), light="warm"))
    s.prop("exits", (-4, -6, 1), PropStyle(size=(3, 1), light="ice"))
    s.prop("newsstand", (-12, 1, 2), PropStyle(size=(3, 1), light="warm"))
    s.prop("paybox", (1, -6, 0), PropStyle(size=(2, 1)))
    for x, y, z in [(2, -8, 2), (-5, -8, 1)]:
        s.prop("turnoffice", (x, y, z), PropStyle(size=(3, 2), light="warm"))
    for x, y, z in [(-5, -9, 2), (-9, -8, 1), (12, 1, 2), (0, 8, 2)]:
        s.prop("tabloid", (x, y, z), PropStyle(size=(2, 1)))
    for x, y in [(10, -9), (6, -9), (-11, -9)]:
        s.prop("subwayfan", (x, y, 2), PropStyle(size=(3, 1), light="ice"))


def _highwater_part1(s: Site) -> None:
    """Compose one consecutive section of the highwater venue."""
    s.trusses.update((x, 10) for x in range(-8, 0))
    s.trusses.update((-1, y) for y in range(6, 10))
    s.deck(0, "slab", (-14, -10, 14, -6), (-14, -5, -9, 10), (10, -5, 14, 10))
    s.channel((-8, 6, 10, 10))
    s.deck(0, "grating", (-8, 10, -1, 10), (-2, 6, -1, 9))
    s.deck(1, "bronze", (-14, -10, 14, -7), (-14, -6, -10, 8), (11, -6, 14, 8))
    s.deck(1, "grating", (-10, 7, 11, 8), (-9, -7, -8, -3))
    s.deck(2, "clinker", (-14, -10, 14, -7), (-14, -6, -10, 7), (11, -6, 14, 7))
    s.deck(2, "tread", (-9, -9, 9, -7), (-9, 6, 10, 7))
    s.flights(((-8, 2), (11, 5)), ((12, -2), (-12, -6)))
    for z in range(3):
        s.wall("waterworks", (-14, -10, z), WallRun(count=9))
        s.wall("waterworks", (-14, -9, z), WallRun(count=5, side=True))
    s.prop("gaswheel", (-5, -3, 0), PropStyle(size=(5, 4), height=3, light="warm"))
    s.prop("stagepress", (5, -4, 0), PropStyle(size=(5, 4), height=3, light="warm"))
    s.prop("hose", (8, -1, 0), PropStyle(light="warm"))


def _highwater_part2(s: Site) -> None:
    """Compose one consecutive section of the highwater venue."""
    s.prop("hose", (-5, 0, 0), PropStyle(light="warm"))
    chain(s, "pipe", 0, [(-5, -1), (-7, -1), (-7, 0)])
    chain(s, "pipe", 0, [(9, -1), (10, -1), (10, -5), (8, -5)])
    for x in (-7, -4, 1, 4, 7):
        s.wall("sluice", (x - 1, 6, -1), WallRun())
        if x != -4:
            s.mark("p.torrent", (x, 7, -1))
            s.mark("d.ice", (x, 8, -1))
            s.mark("glints", (x, 7, -1))
        s.mark("r.brass", (x - 1, 6, 0), (3, 1))
    s.mark("r.brass", (-8, 11, 0), (8, 1))
    s.mark("-r.brass", (0, 6, 0), (1, 5))
    s.wall("waterworks", (-8, 6, -1), WallRun(count=2, side=True))
    for x, y in [(-10, 3), (10, 3), (-10, -7), (11, -7)]:
        s.prop("iron", (x, y, 0), PropStyle(height=3))
    chain(s, "pipe", 0, [(-13, -5), (-13, 5), (-10, 5)])
    chain(s, "pipe", 0, [(12, 8), (13, 8), (13, -5)])
    for z in (1, 2):
        s.prop("gearbox", (-12, 1, z), PropStyle(size=(2, 1)))
        s.prop("service", (12, 1, z), PropStyle())
    s.shelf(1, (-14, -10, 14, -7), (-9, -7, -8, -3))
    s.shelf(2, (-14, -10, -10, -7))
    s.piers(0, "iron", (-10, 6), (11, 7))
    s.prop("victorian", (9, 3, 0), PropStyle(light="warm"))


def _highwater_part3(s: Site) -> None:
    """Compose one consecutive section of the highwater venue."""
    s.prop("victorian", (-9, 3, 0), PropStyle(light="warm"))
    s.prop("redboiler", (10, -7, 0), PropStyle(size=(2, 2), height=3, light="cinder"))
    s.prop("valvebank", (-12, -8, 1), PropStyle(size=(3, 1)))
    s.prop("valvebank", (12, -8, 2), PropStyle(size=(3, 1)))
    s.prop("victorian", (11, 6, 1), PropStyle(light="warm"))
    s.mark("d.warm", (2, 0, 0))
    s.prop("escapement", (-8, -6, 0), PropStyle(size=(2, 2), height=3, light="warm"))
    s.prop("flywheel", (9, -8, 1), PropStyle(size=(2, 2), light="warm"))
    s.prop("escapement", (3, -9, 1), PropStyle(size=(3, 2), height=3, light="warm"))
    s.prop("flywheel", (4, 6, 2), PropStyle(size=(3, 1), light="warm"))
    s.shelf(1, (11, -7, 14, 4))
    for x, y, z in [(-12, 0, 2), (12, 0, 2), (-6, -8, 1)]:
        s.prop("patentpump", (x, y, z), PropStyle(size=(2, 2), light="warm"))
    for x, y, z in [(7, -9, 2), (-8, -9, 2), (0, -9, 1)]:
        s.prop("sluicedesk", (x, y, z), PropStyle(size=(3, 1), light="warm"))
    for x, y, z in [(-10, 6, 2), (8, 7, 2), (10, 7, 1), (-13, -6, 2)]:
        s.prop("links", (x, y, z), PropStyle())


def highwater():
    """Two banks of pumps face the race, with a narrow beam over the falls."""
    s = Site(13, "rust", "girder", "brass")
    _highwater_part1(s)
    _highwater_part2(s)
    _highwater_part3(s)
    return s


VENUES = (diversion, garage, local, highwater)
