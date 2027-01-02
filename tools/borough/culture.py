"""Living collections, lost leisure spaces and the stepped corporate court."""

from .site import PropStyle, Site, WallRun, area


def wintergarden():
    """Wind between two ornamental pools beneath open, vine-clad bridges."""
    s = Site(18, "moss", "girder", "brass")
    s.deck(0, "sandstone", (-10, -7, 8, 7), (-13, -1, -9, 2), (7, -1, 14, 2))
    s.deck(0, "pier", (-4, 7, 4, 10))
    s.deck(1, "bronze", (-14, -10, 14, -8), (-14, -7, -10, 9), (11, -7, 14, 10))
    s.deck(
        1, "grating", (-10, -6, 1, -5), (0, -8, 1, -5), (-7, -4, -6, 6), (-9, 6, 10, 7)
    )
    s.deck(2, "moss", (-14, -10, 14, -7), (-14, -6, -11, 10), (12, -6, 14, 10))
    s.deck(2, "bronze", (-11, 8, 12, 9), (8, -7, 11, -3))
    s.flights(((-6, 0), (13, 2)), ((-12, -2), (13, -6)))
    _wintergarden_ponds(s)
    s.deck(0, "harbour", (-8, 7, 9, 9), (-5, 6, -5, 6), (3, 6, 8, 6))
    s.deck(0, "pier", (-1, 6, 0, 10))
    _wintergarden_railings(s)
    for x, y in [
        (-10, 2),
        (-8, 4),
        (-9, 6),
        (10, 4),
        (8, 6),
        (10, 8),
        (-5, 7),
        (-2, 9),
        (3, 8),
        (6, 9),
    ]:
        s.mark("p.lilies", (x, y, 0))
    for z, (back, side) in enumerate(
        [
            ("014250312", "352014"),
            ("241503145", "504132"),
            ("503142051", "120453"),
        ]
    ):
        s.wall_sequence("garden", (-14, -10, z, False), back)
        s.wall_sequence("garden", (-14, -10, z, True), side)
    _wintergarden_planting(s)
    s.shelf(1, (-14, -10, 2, -5), (-14, -5, -10, 6), (9, 6, 11, 7))
    s.shelf(2, (-14, -10, 14, -7))
    s.piers(0, "iron", (-11, -1), (-10, 6), (9, 6), (11, 6))
    _wintergarden_furniture(s)
    return s


def _wintergarden_planting(s):
    """Plant the wintergarden beds and mark the wet paths."""
    s.prop("conservatory", (6, -4, 0), PropStyle(size=(7, 6), height=3, light="warm"))
    for x, y in [(-12, -7), (-7, -6), (0, -8), (12, -5), (-9, 9), (13, 9), (-13, 5)]:
        s.prop("anemone", (x, y, 0), PropStyle(size=(2, 2), height=3))
    s.prop("orchid", (-4, -5, 0), PropStyle(size=(2, 2), height=3))
    for x, y in [
        (-9, 0),
        (2, -5),
        (-6, 6),
        (6, 1),
        (11, 8),
        (-2, 6),
        (-12, -4),
        (2, 6),
        (-4, 0),
    ]:
        s.prop("fern", (x, y, 0), PropStyle(light="warm"))
    for z in (1, 2):
        for x in (-12, -7, 0, 7, 12):
            s.prop("leaves" if x % 2 else "staghorn", (1 if x == 0 else x, -9, z))
            s.mark("p.vine", (x, -8, z))
        s.prop("b.street", (12, 3, z), PropStyle(light="warm"))


def _wintergarden_furniture(s):
    """Place the garden seats, planters and service carts."""
    s.prop("victorian", (0, -5, 0), PropStyle(light="warm"))
    s.prop("victorian", (-10, -5, 0), PropStyle(light="warm"))
    _wintergarden_seating(s)
    s.prop("rose", (-10, -2, 0), PropStyle(size=(2, 2)))
    s.prop("rose", (10, 1, 0), PropStyle(size=(2, 2)))
    for x, y in [
        (-9, -1),
        (-10, 1),
        (-8, 0),
        (-4, -7),
        (2, -4),
        (5, 1),
        (7, 1),
        (-4, 1),
    ]:
        s.prop("staghorn" if y % 2 else "leaves", (x, y, 0))
    _wintergarden_upper(s)


def _wintergarden_upper(s):
    """Fit the upper greenhouse frame and viewing deck."""
    s.prop("leaves", (-3, -4, 0))
    s.prop("flowerlamp", (-5, -2, 0), PropStyle(light="warm"))
    s.prop("flowerlamp", (3, 1, 0), PropStyle(light="warm"))
    for z in (1, 2):
        s.prop("rose", (-13, 3, z), PropStyle(size=(2, 2)))
        s.prop("orchid", (13, -3, z), PropStyle(size=(2, 2)))
        s.prop("flowerlamp", (-13, 7, z), PropStyle(light="warm"))
    s.mark("d.ice", (0, 2, 0))
    for z in (1, 2):
        for x in (-4, 3, 10):
            s.prop("croton", (x, -9, z), PropStyle(size=(2, 1), light="warm"))
        s.prop("palefrond", (-12, 1, z), PropStyle(size=(2, 2)))
    s.prop("palefrond", (-7, 7, 0), PropStyle(size=(2, 2)))
    s.prop("croton", (-2, -5, 0), PropStyle(size=(2, 2)))
    for x, y, z in [(-7, 8, 2), (1, 8, 2), (10, -8, 1)]:
        s.prop("orchidcart", (x, y, z), PropStyle(size=(3, 1), light="warm"))
    for x, y, z in [(10, -6, 2), (-5, -7, 2), (-4, -5, 1)]:
        s.prop("greenhouse", (x, y, z), PropStyle(size=(3, 2), light="warm"))
    for x, y, z in [(-13, -4, 2), (-12, 4, 2), (12, 6, 2), (-11, 2, 1), (10, 7, 1)]:
        s.prop("topiary", (x, y, z))


def museum():
    """Preserve the fossil's floor clearance and the separate crate lift."""
    s = Site(19, "limestone", "white", "stone")
    s.deck(0, "granite", (-5, -9, 7, 5), (-14, 7, 14, 10))
    s.deck(0, "veined", (-4, -8, 6, 4))
    s.mark("d.mosaic", (0, 0, 0))
    s.deck(1, "veined", (-14, -10, 14, -7), (-14, -6, -10, 9), (7, -6, 14, 9))
    s.deck(1, "checker", (-9, 6, 8, 8), (-4, 4, 3, 5))
    s.deck(2, "limestone", (-14, -10, 14, -7), (-14, -6, -10, 6), (10, -6, 14, 6))
    s.deck(2, "grating", (-7, -7, -6, -4), (5, -7, 6, -4), (-6, -5, 5, -4))
    s.deck(1, "veined", (6, -2, 6, -1))
    s.cut(1, (2, 4, 3, 5))
    s.cut(1, (6, 0, 8, 4))
    s.flights(((7, 4), (-10, 1)), ((11, -2), (-12, -6)))
    _museum_shell(s)
    for x in (-10, 6):
        s.prop("alabaster", (x, -5, 0), PropStyle(height=3, light="warm"))
    for x, y in [(-12, 4), (-7, 5), (3, 0), (10, 5), (-4, -8)]:
        s.prop("case", (x, y, 0), PropStyle(light="warm"))
    _museum_gallery(s)
    _museum_upper(s)
    return s


def palace():
    """Face raked red velour stalls and a concave gallery towards one screen."""
    s = Site(20, "carpet", "plinth", "brass")
    s.deck(0, "maple", (-12, -9, 11, -3), (-14, 8, 14, 10))
    s.deck(0, "granite", (-14, -10, -11, 10), (11, -10, 14, 10))
    _palace_upper(s)
    _palace_tickets(s)
    _palace_seats(s)
    _palace_lighting(s)
    return s


VENUES = (wintergarden, museum, palace)


def _museum_shell(s: Site) -> None:
    """Place the museum shell."""
    for z in range(3):
        s.wall("exhibit", (-14, -10, z), WallRun(count=9))
        s.wall("exhibit", (-14, -9, z), WallRun(count=6, side=True))
    for x in (6, 8):
        s.solid(0, (x, 0, x, 3))
        s.openings.add((x, -1, 1))
        s.mark("d.warm", (x, 4, 0))
    s.shelf(1, (6, -3, 10, -1))
    s.prop("goddess", (-6, -1, 0), PropStyle(size=(3, 4), height=3, light="warm"))
    s.prop("cargohoist", (-8, -5, 0), PropStyle(size=(2, 3), height=3))
    s.mark("p.skeleton", (1, -2, 0))
    s.mark("p.suspension", (1, -2, 0))


def _museum_gallery(s: Site) -> None:
    """Place the museum gallery."""
    for z in (1, 2):
        for x in (-12, 12):
            s.prop("portrait", (x, 3, z))
            s.prop("bust", (x, 1, z))
            s.prop("alabaster", (x, -9, z), PropStyle(light="warm"))
        s.prop("case", (0, -8, z))
    s.shelf(1, (-14, -10, 14, -7), (7, -6, 14, -4))
    s.shelf(2, (-14, -10, -10, -7), (5, -7, 6, -4))
    s.piers(0, "alabaster", (-11, -4), (12, -4))
    for x in (-12, 12):
        s.prop("case", (x, -6, 0), PropStyle(light="warm"))
        s.prop("cart", (x, 6, 1), PropStyle(size=(3, 2)))
        s.prop("shroud", (x, 4, 2), PropStyle(height=3, light="ice"))
    s.prop("guardrope", (-7, 2, 0), PropStyle(size=(3, 1)))
    s.prop("guardrope", (-2, -4, 0), PropStyle(size=(3, 1)))
    s.prop("cart", (-8, -3, 0), PropStyle(size=(2, 1)))
    s.mark("d.ice", (-5, -2, 0))
    s.mark("d.warm", (4, 4, 0))


def _museum_upper(s: Site) -> None:
    """Place the museum upper."""
    for z in (1, 2):
        s.prop("drape", (-8, -8, z), PropStyle(size=(2, 1), light="warm"))
        s.prop("antiquity", (9, -9, z), PropStyle(size=(2, 1), light="warm"))
    s.prop("antiquity", (-12, -1, 0), PropStyle(light="warm"))
    s.shelf(1, (-14, -7, -10, 1))
    for x, y, z in [(-13, -5, 2), (-12, -2, 2), (8, -5, 1)]:
        s.prop("sarcophagus", (x, y, z), PropStyle(light="warm"))
    for x, y, z in [(-3, -9, 2), (6, -9, 2), (0, 7, 1)]:
        s.prop("antiquities", (x, y, z), PropStyle(size=(3, 1), light="ice"))
    for x, y, z in [(-6, -7, 1), (5, -8, 1), (13, 5, 2), (-10, 3, 2)]:
        s.prop("pottery", (x, y, z))


def _palace_upper(s: Site) -> None:
    """Place the palace upper."""
    for z in (1, 2):
        s.deck(
            z,
            "carpet",
            (-14, -10, 14, -8),
            (-14, -7, -10, 10),
            (10, -7, 14, 10),
            (-9, 8, 9, 10),
        )
        for x in range(-9, 10):
            y = 8 - z - (x * x // 18)
            s.deck(z, "maple", (x, y, x, 8))
    s.deck(2, "maple", (1, -7, 6, -7))
    s.flights(((10, 2), (-10, 2)), ((-12, -2), (12, -7)))
    s.prop("palace", (-1, -5, 0), PropStyle(size=(9, 3), height=3))
    s.mark("d.warm", (-1, -3, 0))


def _palace_tickets(s: Site) -> None:
    """Place the palace tickets."""
    for z, (back, side) in enumerate(
        [
            ("230310320", "303102"),
            ("301032032", "021320"),
            ("032301203", "203103"),
        ]
    ):
        s.wall_sequence("boxes", (-14, -10, z, False), back)
        s.wall_sequence("boxes", (-14, -10, z, True), side)
    for x in (-10, -7, 5, 8):
        s.prop("seats", (x, 0, 0), PropStyle(size=(3, 2)))
    for x in (-8, 6):
        for y in (2, 4, 6):
            s.prop("rack", (x, y, 0), PropStyle(size=(3, 2)))
    for x in (-10, -7, -4, 2, 5, 8):
        s.prop("rack", (x, 9, 0), PropStyle(size=(3, 2)))
    s.prop("candy", (-8, -9, 0), PropStyle(size=(3, 2), light="warm"))
    s.shelf(1, (-2, 8, 0, 9))
    s.piers(0, "alabaster", (-2, 9), (0, 9))
    s.prop("beamer", (-1, 9, 1), PropStyle(light="ice"))
    s.mark("p.beam", (-1, 9, 1))


def _palace_seats(s: Site) -> None:
    """Place the palace seats."""
    for z in (1, 2):
        for x in (-8, -5, 2, 6, 9):
            s.prop("rack", (x, 9, z), PropStyle(size=(3, 2)))
        s.prop("service", (-13, -8, z))
    s.shelf(
        1, (-14, -10, -10, 6), (-9, -10, -3, -8), (-2, -10, 7, -9), (8, -10, 14, -8)
    )
    s.shelf(2, (-14, -10, -10, -4))
    s.piers(0, "alabaster", (-11, 2), (-11, 5), (11, -4))
    s.prop("ticketwindow", (12, 5, 0), PropStyle(size=(2, 2), light="warm"))
    s.prop("ticketwindow", (-11, -7, 1), PropStyle(size=(2, 2), light="warm"))
    for x in (-10, 9):
        s.prop("aisle", (x, 4, 0), PropStyle(light="warm"))
        s.prop("aisle", (x, -9, 1), PropStyle(light="warm"))
        s.prop("candy", (x, -9, 2), PropStyle(size=(2, 2)))
    s.prop("sweets", (-12, 5, 2))
    s.mark("d.ice", (1, -3, 0))
    s.prop("cinemaarch", (-12, -2, 0), PropStyle(size=(2, 1), light="warm"))


def _palace_lighting(s: Site) -> None:
    """Place the palace lighting."""
    for z in (1, 2):
        for x in (-11, 12):
            s.prop("velvetbox", (x, 3, z), PropStyle(size=(2, 1), light="warm"))
    s.shelf(1, (12, 0, 14, 3), (10, -6, 14, -3))
    s.prop("reelbooth", (-5, -8, 2), PropStyle(size=(3, 2), light="warm"))
    for x, y, z in [(-11, 4, 2), (7, -8, 2), (-6, 7, 1)]:
        s.prop("posterpair", (x, y, z), PropStyle(size=(2, 1), light="warm"))
    for x, y, z in [(11, 2, 2), (10, 1, 2), (-10, -4, 1), (8, 7, 1)]:
        s.prop("popcorn", (x, y, z))


def _wintergarden_ponds(s: Site) -> None:
    """Place the wintergarden ponds."""
    for x, y in area((-12, -9, 13, 10)):
        if ((x + 9) / 2.65) ** 2 + ((y - 4) / 3.8) ** 2 < 1 or ((x - 9) / 3.2) ** 2 + (
            (y - 6) / 3.7
        ) ** 2 < 1:
            s.deck(0, "harbour", (x, y, x, y))


def _wintergarden_railings(s: Site) -> None:
    """Place the wintergarden railings."""
    for x in (-1, 1):
        s.mark("-r.filigree", (x, 7, 0), (1, 3))
    for x, y in [(2, 8), (-3, 7), (6, 7), (-9, 3), (9, 5)]:
        s.mark("glints", (x, y, 0))
        s.mark("d.ice", (x, y, 0))


def _wintergarden_seating(s: Site) -> None:
    """Place the wintergarden seating."""
    for x, y in [
        (-12, 1),
        (-12, 4),
        (-11, 8),
        (12, 3),
        (10, 10),
        (-7, 9),
        (-5, -8),
        (9, -8),
    ]:
        s.prop("monstera" if x % 3 else "staghorn", (x, y, 0))
    for x, y in [(-8, 2), (-7, 5), (-11, 6), (7, 3), (8, 9), (12, 6)]:
        s.prop("fernbank" if y % 2 else "shadefern", (x, y, 0))
