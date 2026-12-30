"""Place terrain and solid volumes on three Voxel Forge layers, four voxels apart."""

from collections import defaultdict
from itertools import product

from voxel_forge.model import VoxelScene

from .bays import course
from .deployment import ENTRIES
from .fittings import placement
from .headroom import crowns
from .wear import dress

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
        self.number = number
        self.deployment = ENTRIES[number - 1]
        self.scene = VoxelScene(f"district-{number:02}")
        for layer in ["Gallery", "Crown"]:
            self.scene.add_layer(layer)
        self.pieces = []
        self.elevations = {}
        self.crowns = {}
        self.exposed = set()
        self.plinths = {}
        self.exits = set()
        self.ledges = set()
        self.curves = set()
        self.trusses = set()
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
        self.mark("g.harbour", x, y, -1, u - x + 1, v - y + 1)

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
            if (
                (x, y, z) in RESERVED
                or (x, y, z) in self.exits
                or (z == 0 and (x, y) in self.deployment)
            ):
                raise ValueError(f"buried landing or mission cell: {x, y, z}")
            if self.block(x, y, z, 1) or not self.block(x, y, z):
                raise ValueError(f"overlapping or unsupported volume: {x, y, z}")
        x, y, u, v = rect
        self.scene.fill_box(x, u, z * 4 + 1, z * 4 + height, y, v, SOLID, z)

    def terrace(self, key, bounds, *wall):
        """Support an exposed first storey with an unbroken, faced solid below."""
        self.solid(0, bounds, 3)
        self.deck(1, key, bounds)
        self.exposed.update((x, y, 1) for x, y in area(bounds))
        x, y, u, v = bounds
        if (u - x + 1) % 3 or (v - y + 1) % 3:
            raise ValueError("build terraces in three-cell bays")
        if len(wall) == 1:
            self.wall(0, wall[0], x, v + 1, (u - x + 1) // 3)
            self.wall(0, wall[0], u + 1, y, (v - y + 1) // 3, side=True)
            return
        for index, left in enumerate(range(x, u + 1, 3)):
            self.wall(0, wall[index % len(wall)], left, v + 1)
        for index, back in enumerate(range(y, v + 1, 3)):
            self.wall(0, wall[(-index - 1) % len(wall)], u + 1, back, side=True)

    def mark(self, key, x, y, z=0, w=1, h=1):
        """Add a non-colliding finish such as mark('d.warm', 0, 1)."""
        self.pieces.append((key, x, y, z, w, h))

    def prop(self, name, x, y, z=0, size=(1, 1), *, height=2, light=None):
        """Register a solid and its contact shadow, e.g. prop('elm', 8, 0)."""
        key, footprint = placement(name, size)
        clearance = list(crowns(name, z))
        try:
            self.solid(z, shoulder(x, y, size), 3 if clearance else height)
        except ValueError as error:
            raise ValueError(f"{name} at {x, y, z}: {error}") from error
        for floor, span, levels in clearance:
            for a, b in area(shoulder(x, y, span)):
                point = (a, b, floor)
                if point in self.crowns:
                    raise ValueError(f"overlapping crowns: {name} at {point}")
                self.crowns[point] = name, levels
        if z > 0 and size != (1, 1):
            self.plinths[x, y, z] = shoulder(x, y, size)
        shade = min(5, (sum(size) + 1) // 2)
        self.mark(f"d.shadow{shade}{footprint}", x, y, z)
        self.mark(key + footprint, x, y, z)
        if light:
            self.mark("d." + light, x + 1, y + 1, z)

    def wall(self, z, name, x, y, count=1, *, side=False, pattern=None):
        """Run three-cell high bays on a rear boundary, e.g. wall(0,'arch',-9,-10,6)."""
        run = course(
            name, (x, y, z), count, side, previous=self.elevations, pattern=pattern
        )
        for i, panel in enumerate(run):
            a, b = (x, y + i * 3) if side else (x + i * 3, y)
            self.elevations[a, b, z, side] = panel
            self.mark(("-" if side else "") + "w." + panel, a, b, z)

    def room(self, z, rect):
        """Require a closed, accessible room, e.g. room(0, (8,1,13,9))."""
        x, y, u, v = rect
        area(rect)
        self.mark("@room", x, y, z, u - x + 1, v - y + 1)

    def fence(self, z, x, y, count, *, side=False, style="mesh"):
        """Occupy a blocked fence line. Leave a gap explicitly for a gate."""
        for i in range(count):
            a, b = (x, y + i) if side else (x + i, y)
            self.solid(z, (a, b, a, b))
            self.mark(("-" if side else "") + "r." + style, a, b, z)

    def shelf(self, z, *rects):
        """Reveal a deck edge when looking up, e.g. the skybridge over the court."""
        for rect in rects:
            self.ledges.update((x, y, z) for x, y in area(rect) if self.block(x, y, z))

    def piers(self, z, name, *points):
        """Support one or more upper cells beneath a span, e.g. a bridge pile."""
        for x, y in points:
            if not self.block(x, y, z + 1):
                raise ValueError(f"pier missing roof: {x, y, z}")
            self.prop(name, x, y, z, height=3)

    def flights(self, *pairs):
        """Use the foot of each stair and ladder, e.g. ((-8,2),(11,-2))."""
        if len(pairs) != 2:
            raise ValueError("supply a stair and ladder for each transition")
        for z, (stair, ladder) in enumerate(pairs):
            self._rise(z, *stair, 5)
            self._rise(z, *ladder, 1)

    def _rise(self, z, x, y, run):
        for p in ((x, y, z), (x, y - run, z + 1)):
            if (
                not self.block(*p)
                or self.block(*p) == MATERIAL["harbour"]
                or p in self.exits
            ):
                raise ValueError(f"missing or double landing: {p}")
            self.exits.add(p)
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
        for step in range(run):
            if self.block(x, y - step, z, 1):
                raise ValueError(f"obstruction in shaft: {x, y - step, z}")
            material = SHAFT if step else STAIR if run == 5 else LADDER
            self.scene.place(x, 4 * z + 1, y - step, material, z)
        for h in (2, 3):
            self.scene.place(
                x, 4 * z + h, y - (h * (run - 1)) // 4, STAIR if run == 5 else LADDER, z
            )

    def _clear(self):
        """Reserve the space above tall fittings before cutting open the floor."""
        conflicts = []
        for p, (name, _) in self.crowns.items():
            if p in self.exits or p in RESERVED or self.block(*p, 1):
                conflicts.append(f"{name} at {p}")
        if conflicts:
            raise ValueError("insufficient headroom: " + ", ".join(conflicts))
        for (x, y, z), (_, levels) in self.crowns.items():
            self.cut(z, (x, y, x, y))
            self.scene.fill_box(x, x, 4 * z + 1, 4 * z + levels, y, y, SOLID, z)
            self.ledges.discard((x, y, z))

    def _support(self):
        """Carry the whole plinth into the cutaway when its pivot is visible."""
        for (x, y, z), bounds in self.plinths.items():
            if (x, y, z) not in self.ledges:
                continue
            cells = {(a, b, z) for a, b in area(bounds)}
            if cells & self.foreground:
                raise ValueError(f"cutaway hides part of the plinth at {x, y, z}")
            self.ledges.update(cells)

    def finish(self):
        """Freeze the cut planes and add trim to both near edges of each deck."""
        self._clear()
        dress(self, list(area(LIMITS)), SURFACE, RESERVED, SOLID)
        self.ledges.difference_update(self.foreground)
        self.ledges.update(self.exposed)
        self._support()
        self.pieces = [
            (
                (
                    "+"
                    if (x, y, z) in self.ledges and name not in {"service", "@room"}
                    else ""
                )
                + name,
                x,
                y,
                z,
                w,
                h,
            )
            for name, x, y, z, w, h in self.pieces
        ]
        for z in (0, 1, 2):
            for x, y in area(LIMITS):
                if not self.block(x, y, z):
                    continue
                for u, v, sign in [(x + 1, y, "-"), (x, y + 1, "")]:
                    adjacent = self.block(u, v, z)
                    if z == 0:
                        if not adjacent and (u, v) not in self.curves:
                            lip = "lattice" if (x, y) in self.trusses else self.lip
                            self.mark(sign + "e." + lip, u, v, z)
                        continue
                    prefix = "+" if (x, y, z) in self.ledges else ""
                    if adjacent:
                        if prefix and (u, v, z) not in self.ledges:
                            self.mark(":" + sign + "e." + self.lip, u, v, z)
                        continue
                    landing = (x, y, z) in self.exits
                    if not landing:
                        self.mark(prefix + sign + "e." + self.lip, u, v, z)
                    if landing or (x, y, z) in self.openings:
                        continue
                    self.mark(prefix + sign + "r." + self.rail, u, v, z)
        self._cap_rail_ends()

    def _cap_rail_ends(self):
        """Put one post at a free vertex of each railing run and turn."""
        rails = []
        for name, x, y, z, _, _ in self.pieces:
            art = name.lstrip("+")
            if art.lstrip("-").startswith("r.") and not art.endswith("-post"):
                rails.append((name, x, y, z, art.startswith("-")))
        starts = {(x, y, z) for _, x, y, z, _ in rails}
        capped = set()
        for name, x, y, z, side in rails:
            end = (x, y + 1, z) if side else (x + 1, y, z)
            next_support = (x - 1, y + 1, z) if side else (x + 1, y - 1, z)
            if (
                end in starts
                or end in capped
                or end in self.exits
                or next_support in self.exits
            ):
                continue
            capped.add(end)
            self.mark(name + "-post", x, y, z)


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
    for z in range(3):
        for y in range(-10, 11):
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
        symbols = []
        for x in range(-14, 15):
            symbol = _symbol(row.get(x), solids.get((x, y, z)))
            if z == 0 and (x, y) in posts:
                if symbol != ".":
                    raise ValueError(f"deployment requires an open tile at {x, y}")
                symbol = posts[x, y]
            symbols.append(symbol)
        lines.append("".join(symbols))
        x = -14
        while x <= 14:
            end = x + 1
            exposed = (x, y, z) in site.ledges
            while (
                end <= 14
                and row.get(end) == row.get(x)
                and ((end, y, z) in site.ledges) == exposed
            ):
                end += 1
            if x in row:
                stamps.append(
                    (("+g." if exposed else "g.") + row[x], x, y, z, end - x, 1)
                )
            x = end
    lines.extend(" ".join(map(str, piece)) for piece in stamps + site.pieces)
    return "\n".join(lines)
