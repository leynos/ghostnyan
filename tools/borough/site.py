"""Place terrain and solid volumes on three Voxel Forge layers, four voxels apart."""

from collections import defaultdict
from itertools import product

from voxel_forge.model import VoxelScene

from .deployment import ENTRIES
from .site_types import FenceRun, PropStyle, WallRun

# Ground pigmentation is independent of obstruction above the ground.
MATERIAL = {
    "slab": "#676977",
    "asphalt": "#232836",
    "granite": "#272937",
    "tread": "#454556",
    "redtrack": "#942e39",
    "maple": "#9e765b",
    "ballast": "#4c4549",
    "bronze": "#376362",
    "harbour": "#244d63",
    "veined": "#d8d3c0",
    "sandstone": "#a99688",
    "carpet": "#822135",
    "moss": "#446d49",
    "rust": "#91482a",
    "grating": "#495560",
    "lockers": "#a1becc",
    "pier": "#655550",
    "checker": "#ab9787",
    "clinker": "#763531",
    "ice": "#9ccce6",
    "oil": "#362d3b",
    "limestone": "#b7b7c1",
    "faience": "#4e9697",
    "terrazzo": "#484450",
    "corral": "#d5a947",
}
SURFACE = {value: key for key, value in MATERIAL.items()}
SOLID, STAIR, LADDER, SHAFT = "#a36549", "#ffaf21", "#ffee69", "#6b6875"
SYMBOL = {SOLID: "#", STAIR: "S", LADDER: "H", SHAFT: "^"}
LIMITS = (-14, -10, 14, 10)
MISSION = {(-3, 5), (0, 1), (-5, 2), (-2, -2)}
RESERVED = {(x, y, 0) for x, y in MISSION} | {(3, -7, 2), (4, -7, 2)}


DEFAULT_PROP_STYLE = PropStyle()
DEFAULT_WALL_RUN = WallRun()


def area(rect):
    """Yield each grid coordinate once, e.g. (0, 0, 1, 1) covers four cells."""
    x, y, u, v = rect
    if not (-14 <= x <= u <= 14 and -10 <= y <= v <= 10):
        raise ValueError(f"outside site: {rect}")
    return product(range(x, u + 1), range(y, v + 1))


def shoulder(x, y, size):
    """Centre a machinery plinth on a cell, extending even spans away from camera."""
    w, h = size
    return (x - w // 2, y - h // 2, x + (w - 1) // 2, y + (h - 1) // 2)


class Site:
    """Author one location. Add landings before placing furniture and parapets."""

    def __init__(self, number, paving, lip="girder", rail="night"):
        self.deployment = ENTRIES[number - 1]
        self.scene = VoxelScene(f"district-{number:02}")
        for layer in ["Gallery", "Crown"]:
            self.scene.add_layer(layer)
        self.pieces = []
        self.exposed = set()
        self.exits = set()
        self.ledges = set()
        self.curves = set()
        self.foreground = set()
        self.lip = lip
        self.rail = rail
        self.openings = set()
        self.deck(0, paving, LIMITS)

    def deck(self, z, key, *rects):
        """Lay horizontal surfaces, e.g. deck(1, 'tread', (-2,-2,2,-1))."""
        for rect in rects:
            x, y, u, v = rect
            area(rect)
            self.scene.fill_box(x, u, z * 4, z * 4, y, v, MATERIAL[key], z)

    def channel(self, bounds):
        """Sink water below an impassable gap, e.g. the spillway under a footbridge."""
        self.cut(0, bounds)
        x, y, u, v = bounds
        self.scene.fill_box(x, u, -4, -4, y, v, MATERIAL["harbour"], 0)
        self.mark("g.harbour", (x, y, -1), (u - x + 1, v - y + 1))

    def cut(self, z, *rects):
        """Cut air ducts or voids out of raw terrain, before adding props."""
        for rect in rects:
            for x, y in area(rect):
                if self.block(x, y, z, 1):
                    raise ValueError(f"cut through occupied space: {x, y, z}")
                self.scene.remove(x, z * 4, y, z)

    def block(self, x, y, z, height=0):
        """Inspect the actual voxel layer, e.g. block(0,0,1,1) tests headroom."""
        return self.scene.layers[z].blocks.get((x, z * 4 + height, y))

    def solid(self, z, rect, height=2):
        """Reserve a volume, e.g. solid(0, (6,0,8,2)) encloses a machine."""
        if height not in range(1, 4):
            raise ValueError(f"height {height} would leave the occupied storey")
        for x, y in area(rect):
            self._validate_solid_cell(x, y, z)
        x, y, u, v = rect
        self.scene.fill_box(x, u, z * 4 + 1, z * 4 + height, y, v, SOLID, z)

    def _validate_solid_cell(self, x, y, z):
        """Keep mission cells and unsupported volumes clear."""
        point = x, y, z
        if self._reserved_solid(point):
            raise ValueError(f"buried landing or mission cell: {point}")
        if self.block(x, y, z, 1) or not self.block(x, y, z):
            raise ValueError(f"overlapping or unsupported volume: {point}")

    def _reserved_solid(self, point):
        """Identify the cells reserved for objectives and route landings."""
        if point in RESERVED:
            return True
        if point in self.exits:
            return True
        x, y, z = point
        return z == 0 and (x, y) in self.deployment

    def terrace(self, key, bounds, *wall):
        """Support an exposed first storey with an unbroken, faced solid below."""
        self.solid(0, bounds, 3)
        self.deck(1, key, bounds)
        self.exposed.update((x, y, 1) for x, y in area(bounds))
        x, y, u, v = bounds
        if (u - x + 1) % 3 or (v - y + 1) % 3:
            raise ValueError("build terraces in three-cell bays")
        for index, left in enumerate(range(x, u + 1, 3)):
            self.wall(wall[index % len(wall)], (left, v + 1, 0))
        for index, back in enumerate(range(y, v + 1, 3)):
            self.wall(
                wall[(-index - 1) % len(wall)], (u + 1, back, 0), WallRun(side=True)
            )

    def mark(self, key, point, extent=(1, 1)):
        """Add a finish, e.g. mark('d.warm', (0, 1, 0), (2, 1))."""
        x, y, z = point
        w, h = extent
        self.pieces.append((key, x, y, z, w, h))

    def prop(self, name, point, style=DEFAULT_PROP_STYLE):
        """Register a solid and shadow, e.g. prop('elm', (8, 0, 0))."""
        x, y, z = point
        size, height, light = style
        try:
            self.solid(z, shoulder(x, y, size), height)
        except ValueError as error:
            raise ValueError(f"{name} at {x, y, z}: {error}") from error
        shade = min(5, (sum(size) + 1) // 2)
        self.mark(f"d.shadow{shade}", (x, y, z))
        self.mark(name if "." in name or name == "service" else "p." + name, (x, y, z))
        if light:
            self.mark("d." + light, (x + 1, y + 1, z))

    def wall(self, name, point, run=DEFAULT_WALL_RUN):
        """Mark bays, e.g. wall('arch', (-9, -10, 0), WallRun(6))."""
        x, y, z = point
        count, side = run
        for i in range(count):
            self.mark(
                ("-" if side else "") + "w." + name,
                (x if side else x + i * 3, y + i * 3 if side else y, z),
            )

    def fence(self, point, run: FenceRun):
        """Occupy a blocked fence line, e.g. fence((0, 0, 0), FenceRun(4))."""
        x, y, z = point
        count, side, style = run
        for i in range(count):
            a, b = (x, y + i) if side else (x + i, y)
            self.solid(z, (a, b, a, b))
            self.mark(("-" if side else "") + "r." + style, (a, b, z))

    def shelf(self, z, *rects):
        """Reveal a deck edge when looking up, e.g. the skybridge over the court."""
        for rect in rects:
            self.ledges.update((x, y, z) for x, y in area(rect) if self.block(x, y, z))

    def piers(self, z, name, *points):
        """Support one or more upper cells beneath a span, e.g. a bridge pile."""
        for x, y in points:
            if not self.block(x, y, z + 1):
                raise ValueError(f"pier missing roof: {x, y, z}")
            self.prop(name, (x, y, z), PropStyle(height=3))

    def flights(self, *pairs):
        """Use the foot of each stair and ladder, e.g. ((-8,2),(11,-2))."""
        if len(pairs) != 2:
            raise ValueError("supply a stair and ladder for each transition")
        for z, (stair, ladder) in enumerate(pairs):
            self._rise(z, *stair, 5)
            self._rise(z, *ladder, 1)

    def _rise(self, z, x, y, run):
        for p in ((x, y, z), (x, y - run, z + 1)):
            self._reserve_landing(p)
        self.cut(z + 1, (x, y - run + 1, x, y))
        # The camera looks along the positive diagonal. Cut back the near
        # edge on screen without removing viable floor from the upper board.
        self.foreground.update(
            (x + side, y - run + step + side, z + 1)
            for step in range(run + 1)
            for side in range(1, 4)
        )
        self.shelf(
            z + 1, (max(x - 1, -14), max(y - run - 1, -10), min(x + 1, 14), y - run)
        )
        self._place_shaft(z, x, y, run)

    def _reserve_landing(self, point):
        """Require each end of a climb to be supported and unused."""
        surface = self.block(*point)
        if not surface:
            raise ValueError(f"missing or double landing: {point}")
        if surface == MATERIAL["harbour"]:
            raise ValueError(f"missing or double landing: {point}")
        if point in self.exits:
            raise ValueError(f"missing or double landing: {point}")
        self.exits.add(point)

    def _place_shaft(self, z, x, y, run):
        """Draw the climb without allowing an obstacle inside its shaft."""
        for step in range(run):
            if self.block(x, y - step, z, 1):
                raise ValueError(f"obstruction in shaft: {x, y - step, z}")
            material = SHAFT if step else STAIR if run == 5 else LADDER
            self.scene.place(x, 4 * z + 1, y - step, material, z)
        for h in (2, 3):
            self.scene.place(
                x, 4 * z + h, y - (h * (run - 1)) // 4, STAIR if run == 5 else LADDER, z
            )

    def finish(self):
        """Freeze the cut planes and add trim to both near edges of each deck."""
        self.ledges.difference_update(self.foreground)
        self.ledges.update(self.exposed)
        self.pieces = [
            (
                ("+" if (x, y, z) in self.ledges and name != "service" else "") + name,
                x,
                y,
                z,
                w,
                h,
            )
            for name, x, y, z, w, h in self.pieces
        ]
        self._finish_edges()

    def _finish_edges(self):
        """Visit exposed sides after the cutaway and placements are final."""
        for z in (0, 1, 2):
            for x, y in area(LIMITS):
                if not self.block(x, y, z):
                    continue
                for u, v, sign in [(x + 1, y, "-"), (x, y + 1, "")]:
                    self._finish_edge((x, y, z), (u, v, z), sign)

    def _finish_edge(self, cell, neighbour, sign):
        """Choose a lip or rail only when the neighbouring deck permits it."""
        if cell[2] == 0:
            self._finish_ground_edge(neighbour, sign)
        else:
            self._finish_upper_edge(cell, neighbour, sign)

    def _finish_ground_edge(self, neighbour, sign):
        """Leave the curved road well open at street level."""
        u, v, z = neighbour
        if not self.block(*neighbour) and (u, v) not in self.curves:
            self.mark(sign + "e." + self.lip, (u, v, z))

    def _finish_upper_edge(self, cell, neighbour, sign):
        """Close a gallery face only when its support is visible."""
        x, y, z = cell
        u, v, _ = neighbour
        prefix = "+" if cell in self.ledges else ""
        if self.block(*neighbour):
            if prefix and neighbour not in self.ledges:
                self.mark(":" + sign + "e." + self.lip, (u, v, z))
            return
        landing = cell in self.exits
        if not landing:
            self.mark(prefix + sign + "e." + self.lip, (u, v, z))
        if landing:
            return
        if cell in self.openings:
            return
        if self.block(x, y, z, 1):
            return
        self.mark(prefix + sign + "r." + self.rail, (u, v, z))


def rows(site):
    """Read back walkability and surface rectangles from finished voxels."""
    terrain = defaultdict(dict)
    solids = {}
    for x, h, y, colour, _ in site.scene.all_blocks():
        z, offset = divmod(h, 4)
        if offset == 0:
            terrain[z, y][x] = SURFACE[colour]
        elif offset == 1:
            solids[x, y, z] = SYMBOL[colour]
    for z, y in product(range(3), range(-10, 11)):
        yield terrain[z, y], solids, y, z


def _symbol(material, obstacle):
    """A landing or shaft occupies the cell immediately above a walking surface."""
    if obstacle is not None:
        return obstacle
    return "-" if material in (None, "harbour") else "."


def encode(site):
    """Emit a fixed board then run-length encoded paint, e.g. g.slab 1 2 0 3 1."""
    lines = []
    stamps = []
    posts = {p: str(i) for i, p in enumerate(site.deployment, 1)}
    if len(posts) != 6 or set(posts) & MISSION:
        raise ValueError("overlapping deployment or objective")
    for row, solids, y, z in rows(site):
        lines.append(_encoded_row(row, solids, (y, z), posts))
        stamps.extend(_paint_runs(site, row, y, z))
    lines.extend(" ".join(map(str, piece)) for piece in stamps + site.pieces)
    return "\n".join(lines)


def _encoded_row(row, solids, location, posts):
    """Write walkability while validating each deployment post."""
    y, z = location
    symbols = []
    for x in range(-14, 15):
        symbol = _symbol(row.get(x), solids.get((x, y, z)))
        if z == 0 and (x, y) in posts:
            if symbol != ".":
                raise ValueError(f"deployment requires an open tile at {x, y}")
            symbol = posts[x, y]
        symbols.append(symbol)
    return "".join(symbols)


def _paint_runs(site, row, y, z):
    """Combine adjacent surface cells with matching exposure into one stamp."""
    stamps = []
    x = -14
    while x <= 14:
        end = x + 1
        exposed = (x, y, z) in site.ledges
        while _same_paint_run((site, y, z), row, (x, end), exposed):
            end += 1
        if x in row:
            stamps.append((("+g." if exposed else "g.") + row[x], x, y, z, end - x, 1))
        x = end
    return stamps


def _same_paint_run(level, row, span, exposed):
    """Stop a paint run at a material or cutaway boundary."""
    site, y, z = level
    x, end = span
    if end > 14:
        return False
    if row.get(end) != row.get(x):
        return False
    return ((end, y, z) in site.ledges) == exposed
