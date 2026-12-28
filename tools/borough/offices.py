"""Postal processing, the court records office and the telephone exchange."""

from .services import chain
from .site import Site


def post():
    """Separate parcel and pedestrian routes with a serpentine sorting belt."""
    s = Site(5, "slab", "signal", "brass")
    s.deck(0, "tread", (5, -10, 14, 10), (-14, -10, -9, 10))
    s.deck(0, "grating", (-7, -10, 2, -5))
    s.deck(0, "corral", (6, -2, 9, -2), (7, 9, 10, 9))
    s.deck(1, "tread", (-14, -10, 14, -7), (-14, -6, -9, 8), (11, -6, 14, 9))
    s.deck(1, "grating", (-9, -9, -4, -5), (0, -7, 11, -6), (-9, 6, -5, 7))
    s.deck(2, "rust", (-14, -10, 14, -7), (-14, -6, -11, 9), (12, -6, 14, 9))
    s.deck(2, "grating", (-10, 8, 11, 9))
    s.flights(((-8, 0), (12, 2)), ((12, -2), (-11, -6)))
    for z in range(3):
        s.wall(z, "dispatch", -14, -10, 9)
    s.wall(0, "dispatch", -14, -9, 6, side=True)
    s.prop("hut", -6, -5, size=(3, 3), height=3, light="warm")
    s.prop("caps", 8, -5, size=(4, 7), height=3, light="warm")
    s.prop("baskets", 9, 6, size=(4, 7), height=3, light="warm")
    path = [
        (4, -8),
        (0, -8),
        (0, -4),
        (3, -4),
        (3, 0),
        (-4, 0),
        (-4, 1),
        (-1, 1),
        (-1, 3),
        (-6, 3),
        (-6, 7),
        (6, 7),
    ]
    chain(s, "belt", 0, path, parcels=True)
    for x, y in [(-10, -6), (-10, -3), (-10, 1), (-8, 5), (-8, 8), (6, 4), (13, -4)]:
        s.prop("postbag", x, y, size=(2, 2))
    s.mark("d.hatch", -5, 6, 0, 10)
    s.mark("d.hatch", -8, -2, 0, 4)
    for x in (-12, 12):
        s.prop("service", x, 7, 1)
        for y in (-4, 3, 6):
            s.prop("postbag", x + 1, y, 2)
    s.shelf(1, (-14, -10, 3, -7), (4, -10, 14, -9), (12, -8, 14, -7), (-9, -8, -4, -5))
    s.shelf(2, (10, -10, 14, -4))
    s.piers(0, "iron", (-11, -5), (-4, -6), (5, -7), (11, -7))
    s.prop("conveyorbox", 4, -7, size=(2, 1))
    s.prop("mailbag", 5, 5)
    s.prop("mailbag", -7, 6)
    s.prop("parcel", -5, 5)
    s.prop("parcel", 11, -5)
    s.prop("station", -5, -6, 1, (3, 2), light="warm")
    s.prop("postbag", 5, -8, 1, (3, 1))
    s.prop("postbag", -5, -8, 2, (2, 1))
    s.mark("d.ice", 2, 4)
    s.mark("d.warm", -4, -3)
    s.prop("mailtote", -12, 6, size=(2, 2))
    s.prop("mailtote", -12, -7, size=(2, 2))
    for z in (1, 2):
        s.prop("postsort", 1, -8, z, (4, 1), light="warm")
        s.prop("pigeon", -12, -8, z, (3, 1))
    s.prop("postsort", -12, 2, size=(3, 1), light="warm")
    for x, y in [(6, -8), (-3, -8)]:
        s.prop("gauging", x, y, 2, (3, 2), light="ice")
    for x, y, z in [(10, -8, 2), (-12, 0, 1), (11, 2, 1), (0, -9, 2)]:
        s.prop("bluecages", x, y, z, (1, 2))
    for x, y in [(12, 5), (-12, 2)]:
        s.prop("bagrack", x, y, 2, (1, 3), light="warm")
    return s


def court():
    """Build a trial chamber on one side of a gaol and a monumental stair."""
    s = Site(6, "limestone", "white", "stone")
    s.deck(0, "checker", (-7, -6, 7, 8))
    s.deck(0, "slab", (11, -10, 14, 10))
    s.deck(1, "maple", (-14, -10, 14, -7), (-14, -6, -9, 7), (11, -6, 14, 10))
    s.terrace("maple", (2, -10, 10, -2), "cells")
    s.deck(2, "carpet", (-14, -10, 14, -7), (-14, -6, -9, 9), (11, -6, 14, 9))
    s.deck(2, "maple", (-9, -9, 10, -7), (-8, 7, 10, 9))
    s.flights(((5, 3), (-9, 4)), ((-11, -2), (13, -6)))
    s.wall(0, "cells", -14, -10, 5)
    s.wall(0, "cells", -14, -9, 5, side=True)
    for z in (1, 2):
        s.wall(z, "court", -14, -10, 9, pattern="302030210" if z == 1 else "030203032")
        s.wall(
            z, "court", -14, -9, 5, side=True, pattern="20302" if z == 1 else "03023"
        )
    s.prop("court", 0, -4, size=(3, 3), height=3, light="warm")
    s.mark("d.bronze", 0, -4)
    s.solid(0, (6, -1, 6, 2))
    s.mark("a.stone", 6, 2)
    s.openings.add((6, -2, 1))
    for x in (-9, 8):
        s.prop("alabaster", x, -1, height=3, light="warm")
    for x in (-11, -5, 3, 7):
        s.prop("b.street", x, 7, light="warm")
    # The terrace's right-hand face backs the holding cell.
    s.room(0, (11, -10, 13, -2))
    s.wall(0, "cells", 11, -10, pattern="2")
    s.mark("door.cells1", 11, -1)
    for y, bay in [(-10, 3), (-7, 2), (-4, 0)]:
        s.mark(f"-cut.cells{bay}", 14, y)
    s.prop("service", 13, -9)
    s.mark("d.warm", 12, -3)
    s.prop("archive", -12, 4, 1, (3, 3), height=3, light="warm")
    s.prop("archive", 12, 7, 1, (3, 3), height=3, light="warm")
    s.prop("benchdesk", 6, -8, 1, (3, 1), light="warm")
    for y in (-6, -4, -2):
        for x in (3, 9):
            s.prop("pew", x, y, 1, (3, 1))
    for x in (-11, -5, 1, 8):
        s.prop("law", x, -9, 2)
    s.prop("service", 12, 5, 2)
    s.prop("flags", 4, -8, 1)
    s.prop("flags", 8, -8, 1)
    s.prop("records", -6, 4)
    s.prop("records", 7, -4, 1)
    s.prop("statuary", 9, 2, light="warm")
    s.cut(1, (-10, -6, -9, -5))
    s.prop("portico", -6, -4, size=(5, 1), height=3, light="warm")
    s.shelf(1, (-14, -10, -9, -3), (-9, -10, 1, -7), (-11, -3, -9, 3))
    s.shelf(2, (11, -10, 14, 3))
    s.mark("d.warm", 5, 3)
    s.mark("d.ice", -4, -1)
    for z in (1, 2):
        for x in (-8, -2):
            s.prop("lawbox", x, -9, z, (2, 1), light="warm")
    s.prop("flagsuit", -10, -7, 1)
    s.prop("flagsuit", 10, -7, 1)
    s.piers(0, "alabaster", (-11, 1), (-11, 5))
    for x, y, z in [(-10, -8, 2), (-7, -8, 2), (-4, -8, 2), (6, -9, 2), (11, -9, 1)]:
        s.prop("archivist", x, y, z, (2, 1))
    for x, y, z in [(12, 3, 2), (-11, 1, 1)]:
        s.prop("courtdesk", x, y, z, (2, 2), light="warm")
    for x, y, z in [(-12, 1, 2), (-12, 3, 2), (-12, 5, 2), (12, 1, 1), (12, 3, 1)]:
        s.prop("justicebench", x, y, z, (2, 1))
    return s


def exchange():
    """Wrap control booths and cable galleries around the battery trenches."""
    s = Site(7, "tread", "girder", "brass")
    s.deck(0, "grating", (-10, -8, -8, 8), (5, -8, 7, 8), (-7, -8, 4, -6))
    s.deck(0, "maple", (-6, -6, 4, 6))
    s.deck(1, "maple", (-14, -10, 14, -7), (-14, -6, -9, 8), (9, -6, 14, 10))
    s.deck(1, "grating", (-9, 3, -4, 4), (-5, -7, -4, 4), (5, -6, 9, -3))
    s.deck(2, "tread", (-14, -10, 14, -7), (-14, -6, -11, 8), (10, -6, 14, 10))
    s.deck(2, "grating", (-10, 6, 10, 7), (0, -6, 1, 5))
    s.flights(((6, 2), (-9, 1)), ((-12, -2), (12, -6)))
    for z in range(3):
        s.wall(z, "relay", -14, -10, 9)
        s.wall(z, "relay", -14, -9, 5, side=True)
    for x in (-10, -6, -2, 2):
        s.prop("instruments", x, -5, size=(3, 2), height=3, light="warm")
    for x, key in [
        (-7, "cablerack"),
        (-4, "instruments"),
        (1, "cablerack"),
        (4, "instruments"),
        (10, "cablerack"),
    ]:
        s.prop(key, x, -1, size=(3, 2), height=3, light="warm")
    for x in (-6, 1, 4):
        s.prop("switchboard", x, 2, size=(2, 1), height=3)
        s.mark("p.loom@1x3", x, 0)
    s.prop("monitorwall", -7, -3, size=(3, 1), light="ice")
    s.prop("monitorwall", 4, -3, size=(3, 1), light="ice")
    for x in (-10, -6, -2, 2, 6, 10):
        s.prop("battery" if x % 3 else "yellowbox", x, 8, size=(3, 2))
        if x in (-10, 10):
            s.prop("spool", x, -8, 1, size=(2, 2))
    s.prop("monitor", -6, 4, size=(2, 2), light="ice")
    s.prop("monitor", 9, 4, size=(2, 2), light="ice")
    for z in (1, 2):
        for x in (-12, 12):
            s.prop("monitor", x, 0, z, (2, 1))
            s.prop("service", x, 5, z)
    s.shelf(1, (-14, -10, -9, 4), (-9, -10, 12, -7))
    s.shelf(2, (-14, -10, 14, -7))
    s.piers(0, "iron", (-10, -2), (-8, -7), (4, -8))
    for x in (-12, 12):
        s.prop(
            "switchboard",
            x + (2 if x < 0 else 0),
            -4,
            1,
            (1, 2),
            height=3,
            light="warm",
        )
        s.prop("yellowbox", x, 3, 2, (2, 2), height=3)
        s.prop("cablebin", x, 2, size=(2, 1))
    for x in (-9, -1, 5, 9):
        s.prop("cablebin", x, 9)
        s.mark("d.warm", x, 6)
    s.prop("yellowbox", -5, 6, size=(2, 1))
    s.prop("yellowbox", 7, 6, size=(2, 1))
    s.mark("d.ice", 0, -3)
    chain(s, "pipe", 1, [(-9, -9), (-6, -9), (-6, -8), (7, -8), (7, -7)])
    s.prop("commchair", -4, -5, 1, (2, 2), light="ice")
    s.prop("commchair", -5, -8, 2, (3, 1), light="ice")
    for x in (-8, 0, 7):
        s.prop("webbing", x, -8, 2, (2, 2))
    s.prop("webbing", -12, 5, size=(2, 2))
    for x, y, z in [(-11, 7, 2), (11, -3, 1), (-13, -3, 2)]:
        s.prop("coppercoil", x, y, z, (2, 2), light="warm")
    for x, y, z in [(10, -9, 2), (-12, 1, 1), (2, -9, 2)]:
        s.prop("monitorwall", x, y, z, (3, 1), light="ice")
    for x, y, z in [(11, 5, 2), (-12, -7, 1)]:
        s.prop("testbed", x, y, z, (2, 2), light="warm")
    return s


VENUES = (post, court, exchange)
