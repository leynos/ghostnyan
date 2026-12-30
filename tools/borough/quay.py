"""The outer railway district, stadium and commercial waterfront."""

from . import track
from .site import FenceRun, PropStyle, Site, WallRun, area


def junction() -> Site:
    """Distinguish three tracks, points, an isolated substation and a signal gantry."""
    s = Site(24, "ballast", "signal", "night")
    s.deck(0, "tread", (-14, -10, -10, 10), (8, -10, 14, 10))
    s.deck(0, "slab", (-9, 4, 7, 6), (-9, -4, 7, -3))
    s.deck(
        1,
        "grating",
        (-14, -10, 14, -7),
        (-14, -6, -10, 8),
        (10, -6, 14, 10),
        (-9, 4, 10, 5),
    )
    s.deck(1, "rust", (4, -7, 14, -5))
    s.deck(2, "rust", (-14, -10, 14, -7), (-14, -6, -12, 9), (11, -6, 14, 10))
    s.deck(2, "tread", (-11, 7, 10, 8))
    s.flights(((6, 0), (-10, 4)), ((-12, -2), (12, -6)))
    _junction_tracks(s)
    s.prop("-p.depot", (-7, -1, 0), PropStyle(size=(3, 12), height=3, light="warm"))
    s.prop("traction", (11, -5, 0), PropStyle(size=(6, 6), height=3, light="ice"))
    s.prop("relay", (10, 1, 0), PropStyle(size=(2, 2), height=3, light="ice"))
    s.prop("relay", (13, 1, 0), PropStyle(size=(2, 2), light="ice"))
    s.fence((7, -9, 0), FenceRun(count=7, side=True))
    s.fence((9, 3, 0), FenceRun(count=6))
    s.mark("p.railmast", (10, -8, 1))
    for x in (-5, 5):
        s.prop("signaltower", (x, -6, 0), PropStyle(light="cinder"))
    s.prop("coupler", (3, 8, 0), PropStyle(size=(3, 3)))
    s.prop("coupler", (-2, 8, 0), PropStyle(size=(3, 3)))
    _junction_upper(s)
    _junction_signals(s)
    return s


def bascule() -> Site:
    """Cut opposing piers out of the river and leave a service bypass astern."""
    s = Site(25, "harbour", "girder", "night")
    s.deck(0, "slab", (-14, -2, 14, 10), (-14, -10, 14, -8))
    s.deck(0, "rust", (-9, 0, -4, 10), (4, 0, 8, 10), (-11, -10, 9, -9))
    s.channel((-14, -9, 14, -3))
    s.wall("bascule", (-14, -9, -1), WallRun(count=9))
    s.deck(0, "rust", (-13, -9, -10, -9), (-2, -9, 1, -9), (9, -9, 14, -9))
    _mark_bascule_water(s)
    s.deck(0, "grating", (-13, -9, -11, -2), (0, -5, 1, -3), (12, -9, 14, -2))
    s.deck(
        1, "tread", (-14, -10, 14, -8), (-14, -7, -6, 6), (0, -7, 4, 8), (10, -7, 14, 9)
    )
    s.deck(1, "rust", (-7, 3, 2, 4))
    s.deck(
        2,
        "grating",
        (-14, -10, 14, -7),
        (-14, -6, -10, 5),
        (-4, -7, 4, 1),
        (11, -6, 14, 8),
    )
    s.cut(
        1,
        (-11, -1, -9, 1),
        (10, -1, 11, 1),
        (-8, -6, -6, -3),
        (2, -6, 4, -3),
        (0, -6, 0, -5),
    )
    s.cut(2, (-4, -6, 4, -3))
    s.deck(2, "grating", (-3, -6, -2, 0))
    s.flights(((1, 1), (-11, 5)), ((-12, -2), (12, -6)))
    _bascule_towers(s)
    s.prop("raised", (-6, -1, 0), PropStyle(size=(3, 3), height=3))
    s.solid(0, (5, -2, 7, 0), 3)
    s.mark("p.drawarm@3x9", (6, -4, 0))
    for x in (-9, -5, 0, 4, 9):
        s.mark("glints", (x, -5, -1))
    for x in (-4, -1, 8):
        s.prop("b.street", (x, 3, 0), PropStyle(light="cinder"))
    _bascule_upper(s)
    return s


def _mark_bascule_water(s: Site) -> None:
    """Carry wake and light across the water below the open bridge."""
    for x in range(-11, 14, 2):
        s.mark("d.wake", (x, -8, -1))
        s.mark("d.ice", (x, -8, -1))


def _fit_bascule_quays(s: Site) -> None:
    """Place the quayside controls and cargo around the raised span."""
    s.prop("watchhouse", (0, -9, 0), PropStyle(size=(3, 2), light="warm"))
    s.prop("watchhouse", (12, 6, 1), PropStyle(size=(2, 2), light="warm"))
    s.prop("castiron", (-10, -9, 0), PropStyle(height=3))
    s.prop("castiron", (9, -9, 0), PropStyle(height=3))
    s.mark("d.ice", (3, -5, -1))
    s.mark("d.ice", (-4, -5, -1))
    s.prop("sleeper", (-9, 6, 0), PropStyle(size=(2, 1)))
    s.prop("fairwall", (10, 7, 0), PropStyle(size=(2, 1)))
    for x in (-9, 9):
        s.prop("control", (x, -9, 2), PropStyle(size=(2, 1), light="warm"))
    s.prop("stoneabutment", (-12, -6, 0), PropStyle(size=(2, 2)))
    s.prop("stoneabutment", (13, -5, 0), PropStyle(size=(2, 2)))
    s.shelf(1, (-14, 3, -11, 4))
    for x, y, z in [(-9, -7, 2), (-12, 0, 2), (11, 3, 1)]:
        s.prop("winchgear", (x, y, z), PropStyle(size=(2, 2), light="warm"))
    for x, y in [(6, -8), (12, 5)]:
        s.prop("bridgebox", (x, y, 2), PropStyle(size=(3, 2), light="warm"))
    for x, y, z in [(-12, 6, 1), (9, -8, 1), (0, -8, 2)]:
        s.prop("weights", (x, y, z), PropStyle(size=(2, 2)))


def stadium() -> Site:
    """Fill the bend with four full-width lanes below the spectator rake."""
    s = Site(26, "slab", "white", "glass")
    for x, y in area((-14, -10, 14, 10)):
        s.deck(0, track.surface(x, y), (x, y, x, y))
    s.mark("d.arc", (0, 0, 0))
    s.mark("d.track", (0, 0, 0))
    s.deck(
        1,
        "slab",
        (-14, -10, 14, -7),
        (-14, -6, -11, 9),
        (8, -6, 14, 10),
        (-12, 8, 8, 9),
    )
    s.deck(1, "tread", (6, -6, 7, -1), (-10, -6, -6, -4), (4, -7, 7, -4))
    s.deck(2, "slab", (-14, -10, 14, -7), (-14, -6, -11, 5), (10, -6, 14, 10))
    s.deck(2, "tread", (6, -6, 9, 9), (-12, 5, -8, 7))
    s.cut(1, (7, 0, 9, 4))
    s.flights(((8, 4), (-11, 5)), ((12, -2), (-11, -6)))
    _stadium_shell(s)
    s.wall("stadium", (2, -10, 2), WallRun(count=4))
    _stadium_seating(s)
    s.prop("scoreboard", (-4, -9, 2), PropStyle(size=(4, 2), height=3, light="cinder"))
    s.prop("dugout", (-6, -7, 0), PropStyle(size=(4, 2), light="warm"))
    s.prop("referee", (-8, -8, 2))
    s.prop("pressbox", (9, -6, 1), PropStyle(size=(3, 2), light="warm"))
    s.prop("ballrack", (8, -4, 1), PropStyle(size=(2, 1)))
    _stock_stadium_stands(s)
    return s


def _stock_stadium_stands(s: Site) -> None:
    """Fill the near stand after the track and terraces are placed."""
    s.prop("hurdles", (-4, 4, 0), PropStyle(size=(3, 1)))
    s.prop("hurdles", (-4, 6, 0), PropStyle(size=(3, 1)))
    s.prop("ballrack", (-5, -1, 0))
    for x in (-10, -4, 3, 10):
        s.mark("d.ice", (x, -4, 0))
        s.mark("d.ice", (x, 6, 0))
    s.shelf(1, (10, -10, 14, -8), (5, -9, 10, -3), (-13, -10, -11, 4))
    s.shelf(2, (6, -10, 14, 10), (-13, -10, -11, 5))
    for x, y, z in [(-12, 3, 2), (12, 0, 1)]:
        s.prop("jersey", (x, y, z), PropStyle(size=(2, 2), light="warm"))
    for x, y, z in [(-10, -8, 2), (4, -8, 2), (-12, -4, 1)]:
        s.prop("beerbar", (x, y, z), PropStyle(size=(3, 1), light="warm"))
    for x, y, z in [(-11, 6, 2), (6, 5, 2), (2, 8, 1)]:
        s.prop("copycam", (x, y, z))


VENUES = (junction, bascule, stadium)


def _junction_upper(s: Site) -> None:
    """Place the junction upper."""
    for z in (1, 2):
        s.wall("substation", (5, -10, z), WallRun(count=3))
        s.prop("service", (13, 5, z))
    s.prop("signaltower", (-13, 5, 1), PropStyle(light="cinder"))
    s.shelf(1, (-14, -10, -9, -7), (7, -10, 14, -8))
    s.shelf(2, (-14, -10, 14, -8))
    s.piers(0, "iron", (-11, 3), (9, 4))
    s.prop("subgate", (8, 1, 0), PropStyle(size=(1, 3), height=2))
    s.prop("transformer", (11, 5, 0), PropStyle(size=(3, 2), height=3, light="ice"))
    s.prop("transformer", (12, -8, 2), PropStyle(size=(2, 2), height=3, light="ice"))
    s.prop("sleeper", (-5, 8, 0), PropStyle(size=(2, 1)))
    s.prop("sleeper", (1, 9, 0), PropStyle(size=(2, 1)))
    s.prop("buffers", (-7, 9, 0))
    s.prop("b.street", (-12, 3, 0), PropStyle(light="warm"))
    s.prop("b.street", (8, 4, 0), PropStyle(light="warm"))
    s.mark("d.cinder", (-7, 4, 0))
    s.mark("d.ice", (4, 1, 0))
    s.mark("d.warm", (-4, -1, 0))
    s.prop("subpower", (-12, -6, 0), PropStyle(size=(3, 3), light="ice"))
    s.prop("railtrolley", (-2, -8, 0), PropStyle(size=(3, 3), light="warm"))
    s.prop("subpower", (8, -8, 2), PropStyle(size=(3, 2), light="ice"))
    s.prop("subpower", (13, 2, 1), PropStyle(size=(2, 2), light="ice"))
    s.shelf(1, (-14, 0, -10, 3))


def _bascule_upper(s: Site) -> None:
    """Place the bascule upper."""
    for z in (1, 2):
        s.wall("bascule", (-13, -10, z), WallRun(count=3))
        s.prop("service", (13, 3, z))
        s.prop("winch", (-12, 3, z), PropStyle(size=(2, 2)))
    s.shelf(1, (-14, -10, -11, -8), (11, -10, 14, -8))
    for x in (-9, -4, 4, 10):
        s.mark("d.cinder", (x, -6, -1))
        s.mark("d.warm", (x, -8, 0))
        s.mark("d.cinder", (x, -2, 0))
    for x in (-8, -6, 5, 7):
        s.mark("r.brass", (x, -9, 0))
    s.shelf(2, (-14, -10, 14, -8))
    _fit_bascule_quays(s)


def _junction_tracks(s: Site) -> None:
    """Place the junction tracks."""
    for x in (-7, -2, 3):
        s.mark("d.rail", (x, -10, 0), (1, 21))
    for x in (-2, 3):
        s.mark("d.crossing", (x, 4, 0), (1, 3))
    s.mark("d.points", (0, -5, 0))
    for x in (-9, 6):
        s.mark("d.stripe", (x, -10, 0), (1, 21))


def _junction_signals(s: Site) -> None:
    """Place the junction signals."""
    for x, y, z in [(-6, -8, 2), (-2, -8, 2), (12, -3, 1)]:
        s.prop("breakers", (x, y, z), PropStyle(size=(3, 2), light="ice"))
    for x, y, z in [(11, 8, 2), (-9, -8, 1)]:
        s.prop("shunthouse", (x, y, z), PropStyle(size=(3, 2), light="warm"))
    for x, y, z in [(-12, 1, 2), (5, 8, 2), (-3, 5, 1), (13, -1, 2)]:
        s.prop("spares", (x, y, z), PropStyle(size=(2, 1)))


def _bascule_towers(s: Site) -> None:
    """Place the bascule towers."""
    for x in (-7, 6):
        s.mark("d.rail", (x, -10, 0))
        s.mark("d.rail", (x, -1, 0), (1, 12))
    for x in (-10, 10):
        s.prop("tower", (x, 0, 0), PropStyle(size=(3, 3), height=3, light="warm"))
        s.prop(
            "counterweight",
            (x + 2, 0, 0),
            PropStyle(size=(1, 2), height=3, light="warm"),
        )
    for x, y in [(-9, 3), (-3, 0), (10, 4)]:
        s.prop("winch", (x, y, 0), PropStyle(size=(3, 2), height=3, light="warm"))


def _stadium_shell(s: Site) -> None:
    """Place the stadium shell."""
    for x in (7, 9):
        s.solid(0, (x, 0, x, 3))
        s.mark("a.concrete", (x, 3, 0))
        s.openings.add((x, -1, 1))
    s.mark("n.silver", (9, 3, 0))
    for z in (0, 1):
        s.wall("stadium", (-14, -10, z), WallRun(count=9))


def _stadium_seating(s: Site) -> None:
    """Place the stadium seating."""
    for y in (-3, 2, 9):
        s.prop("redbank", (13, y, 0), PropStyle(size=(3, 4)))
    for y in (-7, -3, 2, 7):
        s.prop("bluebank", (8, y, 2), PropStyle(size=(3, 4)))
    for x in (-9, -4):
        s.prop("-p.sideline", (x, -9, 1), PropStyle(size=(4, 2)))
    s.prop("home", (-8, 1, 0), PropStyle(size=(1, 5), height=3))
    for x, y in [(-12, -6), (-12, 9), (9, 10)]:
        s.prop("floodlight", (x, y, 0), PropStyle(height=3, light="ice"))
