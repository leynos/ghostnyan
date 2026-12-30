"""Fit the ferry's ramp and enclosed boarding bridge to the two quay heights."""

from random import Random

from .booking import ticketing
from .shipyard import INK, PAINT, RUBBER, STEEL, Relief, finish, lamp, lane, rail, ring

WINDOW = ("#2b3643", "#5d5751", "#47464a", "#995939", "#e89041", "#eeaf68")
BLUE = ("#10202e", "#293b4c", "#395168", "#3e4850", "#202939", "#112431")


def _glass(m, p, q, glazing):
    """Glaze one vertical window along either visible elevation."""
    low, high, shade = glazing
    x, y = p
    dx, dy = q[0] - x, q[1] - y

    def at(t, z):
        return x + t * dx, y + t * dy, z

    m.face(shade, at(0, low), at(1, low), at(1, high), at(0, high))
    m.face(
        "#a4a196" if shade in WINDOW[-2:] else "#566474",
        at(0.04, low + 5),
        at(0.04, low + 23),
        at(0.48, high - 5),
        at(0.7, high - 5),
    )
    m.line("#776453", 4, at(0, low - 2), at(1, low - 2), at(1, high))
    m.line(INK, 5, at(0, low), at(0, high), at(1, high), at(1, low), at(0, low))
    m.line(
        "#d79f65" if shade in WINDOW else "#738590", 1, at(0, low - 4), at(1, low - 4)
    )
    m.line("#1b2028", 2, at(0, high - 10), at(1, high - 10))


def _hold(m):
    """Open the front of the vehicle deck, with tyres and glowing ceiling strips."""
    _hold_shell(m)
    _hold_grit(m)
    _hold_fittings(m)
    _hold_cargo(m)


def _hold_shell(m):
    """Build the ship hold hull and deck edge."""
    m.box(STEEL, (-2.85, 2.85), (-5.94, 5.96), (0, 14))
    for i in range(-5, 6):
        m.line("#161822", 2, (-2.8, i, 14), (2.8, i, 14))
    for x in (-2.15, 0, 2.15):
        m.line("#171921", 8, (x, -0.5, 15), (x, 5.9, 15))
        m.line("#c89149", 4, (x, -0.5, 15), (x, 5.9, 15))
    m.box(RUBBER, (-2.85, 2.85), (-5.94, -0.32), (14, 190))
    m.box(STEEL, (-2.81, -2.25), (-0.32, 3.35), (14, 186))


def _hold_grit(m):
    """Weather the exposed hold floor and walls."""
    rng = Random(4017)
    for _ in range(520):
        x, y = rng.uniform(-2.12, 2.12), rng.uniform(1, 5.85)
        m.line(
            rng.choice(("#313341", "#3e4147", "#878689")),
            1,
            (x, y, 14),
            (x - 0.115, y, 14),
        )


def _hold_fittings(m):
    """Fit the hold bulkheads and pipework."""
    for j in range(6):
        y = 5.54 + 0.07 * j
        m.line("#222332", 2, (-2.21, y, 15), (2.21, y, 15))
    for x in (-1.95, 0, 1.95):
        m.line("#696466", 4, (x, -0.32, 16), (x, -0.32, 177))
        lamp(m, (x, -0.31, 144))
    for a in range(-9, 10):
        m.line("#373748", 1, (a * 0.214, -0.31, 22), (a * 0.214, -0.31, 126))
    for z in (53, 110, 157):
        m.line("#865436", 5, (-2.25, -0.32, z), (-2.25, 3.28, z))
    for y in (0.3, 1.5, 2.66):
        m.line("#b8633a", 7, (-2.25, y, 20), (-2.25, y, 179))
        m.line("#ffaf57", 2, (-2.25, y, 21), (-2.25, y, 173))
        lamp(m, (-2.25, y, 154))


def _hold_cargo(m):
    """Place crates and freight in the hold."""
    for x, y in [(-1.64, 0.84), (-1.64, 1.99), (-1.56, 0.85)]:
        z = 76 if x > -1.6 else 15
        m.box(
            ("#483f3b", "#554f49", "#877668"),
            (x - 0.5, x + 0.5),
            (y - 0.45, y + 0.45),
            (z, z + 60),
        )
        for t in (-0.33, 0.33):
            m.line(
                INK,
                5,
                (x + t, y + 0.45, z),
                (x + t, y + 0.45, z + 60),
                (x + t, y - 0.45, z + 60),
            )
        m.line("#e2cd96", 8, (x + 0.51, y - 0.3, z + 39), (x + 0.51, y - 0.07, z + 39))


def _portal(m):
    """Place the lower roll-on aperture, corner gussets, handrails and fenders."""
    for s in (-1, 1):
        a, b = sorted((s * 2.23, s * 2.86))
        m.box(PAINT, (a, b), (2.75, 3.49), (14, 192))
        m.box(PAINT, (a, b), (3.49, 5.84), (14, 45))
        m.line("#fcac6a", 2, (a, 3.49, 45), (a, 3.49, 190), (b, 3.49, 190))
        arch = [(s * 1.72, 3.49, 173), (s * 2.05, 3.49, 165), (s * 2.23, 3.49, 146)]
        m.face(PAINT[0], *arch, (s * 2.25, 3.49, 179), (s * 1.72, 3.49, 179))
        m.line("#3d2125", 5, *arch, (s * 2.23, 3.49, 18))
        m.line("#feb168", 1, *arch, (s * 2.23, 3.49, 18))
        m.box(RUBBER, (a, b), (5.82, 5.92), (7, 51))
        rail(m, ((s * 2.72, 3.56), (s * 2.72, 5.78)), 45, 3)
        for x in (a + 0.14, b - 0.14):
            m.line("#542b28", 2, (x, 3.49, 48), (x, 3.49, 183))
        ring(m, (s * 2.53, 3.51, 120))
        lamp(m, (s * 2.49, 3.51, 70))
    _portal_fenders(m)
    m.box(PAINT, (-2.86, 2.86), (-5.94, 3.49), (174, 192))
    for x in (-1.17, 1.17):
        lamp(m, (x, 3.5, 177))
        m.line("#fff2bf", 4, (x - 0.33, 3.5, 177), (x + 0.33, 3.5, 177))
    m.line("#161525", 8, (-2.86, 3.51, 189), (2.86, 3.51, 189))


def _portal_fenders(m):
    """Fit the portal fenders beside the quay."""
    for s in (-1, 1):
        for y in (3.94, 4.82, 5.38):
            x = s * 2.44
            m.box(RUBBER, (x - 0.08, x + 0.08), (y - 0.11, y + 0.11), (45, 62))
            m.box(STEEL, (x - 0.1, x + 0.1), (y - 0.13, y + 0.13), (62, 66))


def _broadside(m, rng):
    """Register a single row of full-height glazing along each occupied level."""
    m.box(PAINT, (2.22, 2.86), (-5.94, 3.48), (10, 191))
    for i in range(9):
        y = i - 5.76
        _glass(m, (2.86, y + 0.85), (2.86, y), (61, 135, rng.choice(WINDOW)))
        m.line("#532528", 1, (2.86, y - 0.07, 19), (2.86, y - 0.07, 175))
        for z in (23, 37, 144, 165):
            m.light((2.86, y - 0.02, z), 1, "#e0874a")
    for _ in range(140):
        y, z = rng.uniform(-5.9, 3.49), rng.choice([60, 161, 51, 33])
        m.line(
            rng.choice(["#6f3329", "#b9532c", "#462229"]),
            rng.randrange(1, 4),
            (2.86, y, z),
            (2.86, y, z - rng.randrange(3, 19)),
        )
    for h in (19, 38, 168, 190):
        m.line(INK, 6, (2.86, -5.94, h), (2.86, 3.49, h))
        m.line("#c4774c", 1, (2.86, -5.94, h + 3), (2.86, 3.49, h + 3))
    for y in (-5.76, -2.77, 0.25, 3.26):
        m.box(RUBBER, (2.86, 2.96), (y - 0.12, y + 0.12), (0, 61))
        m.line("#465061", 2, (2.96, y, 2), (2.96, y, 60))
    m.box(RUBBER, (2.83, 2.94), (3.49, 5.87), (1, 33))
    m.line("#535561", 3, (2.96, 3.49, 30), (2.96, 5.87, 30))
    m.line("#ddd0aa", 4, (-2.19, 5.97, 13), (2.19, 5.97, 13))


def _bridge(m, rng):
    """Seat a pilothouse behind the observation deck with a full-size crew door."""
    rail(m, ((-2.8, 1.99), (-2.8, 3.45)), 192, 2)
    rail(m, ((-2.8, 3.45), (2.8, 3.45)), 192, 7)
    m.box(("#abafa7", "#828182", "#c6c3b0"), (-2.31, 2.31), (-5.67, 1.99), (192, 332))
    for i in range(5):
        x = i * 0.89 - 2.19
        _glass(m, (x, 1.99), (x + 0.82, 1.99), (243, 316, BLUE[i]))
        m.line("#343d4e", 2, (x + 0.2, 1.99, 247), (x + 0.41, 1.99, 300))
    for i in range(8):
        y = i * 0.92 - 5.54
        if i == 5:
            m.box(STEEL, (2.31, 2.36), (y, y + 0.85), (193, 318))
            _glass(m, (2.37, y + 0.72), (2.37, y + 0.13), (258, 309, "#efae57"))
            m.line("#d3b679", 4, (2.38, y + 0.1, 244), (2.38, y + 0.31, 244))
        else:
            _glass(
                m, (2.31, y + 0.83), (2.31, y), (247, 316, rng.choice(WINDOW + BLUE))
            )
        for _ in range(4):
            sy = y + rng.uniform(0.04, 0.8)
            m.line("#81554b", 1, (2.31, sy, 239), (2.31, sy, rng.randrange(195, 230)))
    for h in (200, 211, 323):
        m.line("#66372e", 6, (-2.31, 1.99, h), (2.31, 1.99, h), (2.31, -5.67, h))
    m.box(STEEL, (-2.42, 2.42), (-5.78, 2.06), (329, 339))
    m.line("#cecbc3", 2, (-2.42, 2.06, 339), (2.42, 2.06, 339), (2.42, -5.78, 339))
    rail(m, ((2.81, 3.45), (2.81, -5.91)), 192, 11)
    ring(m, (-1.38, 3.46, 227))
    ring(m, (1.38, 3.46, 227))
    for x in (-2.6, 2.6):
        m.line(INK, 6, (x, 3.21, 194), (x, 3.21, 285))
        lamp(m, (x, 3.21, 288), x < 0)
    lamp(m, (0, 2.09, 333), False)


def _roof(m, rng):
    """Panel seams, exhaust streaks and the skylight over the wheel."""
    for i in range(-5, 3):
        m.line("#393a48", 2, (-2.42, i, 339), (2.41, i, 339))
        m.line("#81828b", 1, (-2.42, i, 340), (2.41, i, 340))
    for i in [-1.8, -0.5, 0.5, 1.8]:
        m.line("#353944", 1, (i, -5.78, 339), (i, 2, 339))
    for _ in range(360):
        x, y = rng.uniform(-2.2, 2.32), rng.uniform(-5.76, 1.95)
        m.line(
            rng.choice(("#464956", "#696b77", "#545762", "#353648")),
            2,
            (x, y, 339),
            (x - 0.136, y, 339),
        )
    for x in (-1.42, 0.5):
        m.box(STEEL, (x, x + 0.92), (0.25, 1.2), (339, 348))
        m.box((INK, INK, "#293947"), (x + 0.04, x + 0.87), (0.32, 1.13), (348, 350))
        for y in (0.44, 0.78, 1.12):
            m.line("#99a4ac", 2, (x + 0.05, y, 351), (x + 0.85, y, 351))
    for s in (-1, 1):
        rail(m, ((s * 2.24, -5.24), (s * 2.24, -1.7)), 339, 4)


def _aerials(m):
    """Draw the radar cranage, horn and running lamps in silhouette."""
    _aerial_cabin(m)
    for x in (-1.7, 1.7):
        m.line(INK, 5, (x, -2.8, 339), (x, -2.8, 416))
        m.line("#bab39e", 1, (x, -2.8, 339), (x, -2.8, 416))
        m.line(INK, 2, (x, -2.8, 416), (x, -2.8, 464))
        m.line("#38323b", 1, (x, -2.8, 428), (0, -0.68, 482))
    m.box(STEEL, (-0.34, 0.34), (-0.96, -0.4), (339, 366))
    for z in (403, 451):
        a = 1.18 if z == 403 else 0.72
        m.box(STEEL, (-a, a), (-0.74, -0.6), (z - 5, z + 1))
        m.line("#ddc595", 1, (-a, -0.66, z + 1), (a, -0.66, z + 1))
        m.line(INK, 3, (a, -0.66, z), (a, -0.66, z + 22))
    m.line(INK, 10, (0, -0.68, 349), (0, -0.68, 487))
    m.line("#cec1a3", 3, (0, -0.68, 350), (0, -0.68, 486))
    m.line(INK, 3, (0, -0.68, 485), (0, -0.68, 511))
    lamp(m, (0, -0.68, 495))


def _aerial_cabin(m):
    """Fit the aerial cabin and supporting cables."""
    for y in (-4.96, -4.02):
        m.box(STEEL, (-1.8, 1.8), (y - 0.34, y + 0.34), (339, 365))
        for i in range(15):
            a = -1.63 + i * 0.21
            m.line(INK, 5, (a, y + 0.29, 365), (a, y - 0.29, 365))


def ferryboat(source):
    """Build a 6 × 12 end-loading ferry whose passenger deck starts at 192 px."""
    m = Relief(1008, 880, 252)
    rng = Random(28)
    _hold(m)
    _broadside(m, rng)
    _portal(m)
    _bridge(m, rng)
    _roof(m, rng)
    _aerials(m)
    return finish(m, source)


def build(source, output):
    """Keep the ferry and the repeated glass link on compatible floor datums."""
    ferryboat(source).save(output / "p.ferryboat.png")
    lane(source).save(output / "p.lane.png")
    ticketing(source).save(output / "p.ticketing.png")
